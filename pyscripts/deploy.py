"""Application/box deploy primitives: EC2 boxes, syncs, DB handoff, ship + promote."""

import base64
import datetime as dt
import hashlib
import inspect
import os
import re
import secrets
import shutil
import subprocess
import time
from functools import cache
from dataclasses import dataclass
from pathlib import Path
from typing import Callable
from urllib.parse import quote_plus

import boto3
import pandas as pd
import requests
from dotenv import load_dotenv
from protocli import Dispatcher

from mcp_server import BACKENDS
from pyscripts import gitutil, migration_scripts, muwo, paths, services, userdb
from pyscripts.fleet import manifest
from pyscripts.hosts import (
    ALPHA_AUTH_VAR,
    ALPHA_BACKEND,
    ALPHA_DOMAIN,
    LIVE_BACKEND,
    LIVE_DOMAIN,
    LOADTEST_HEADER,
    MAIN_DOMAIN,
    alpha_login,
)
from wire.rankless_server.consts import PORT
from wire.rankless_server.responses import TREE_SPECS

load_dotenv()

SERIVCE_DIR = ".config/systemd/user"
BUN_PATH = "/.bun/bin/bun"
SSL_ETC_DIR = "/etc/letsencrypt/live"
LOCAL_SSL_TAR = "ssl_dir.tar.gz"

APTS = [
    "curl",
    "unzip",
    "certbot",
    "build-essential",
    "python3-certbot-nginx",
    "nginx",
    "btop",
    "tmux",
    # rsvg-convert rasterizes the OG share cards at runtime; fontconfig (fc-cache) registers the
    # vendored brand fonts so the rasterizer uses them.
    "librsvg2-bin",
    "fontconfig",
]


FW_DOMAIN = MAIN_DOMAIN
# Both public backend domains: the unit answers on whichever one the front
# door routes to the box, before and after a promote.
MCP_PUBLIC_HOSTS = f"{ALPHA_BACKEND},{LIVE_BACKEND}"

FE_UPSTREAM = "rankless_frontend"
BE_UPSTREAM = "rankless_backend"

# Cloudflare fronts www, so nginx sees edge addresses there; these are the ranges
# (cloudflare.com/ips) it trusts to hand over the visitor's address in
# CF-Connecting-IP. A request from anywhere else, such as one to the DNS-only API
# host, keeps its own address.
CLOUDFLARE_RANGES = [
    "173.245.48.0/20",
    "103.21.244.0/22",
    "103.22.200.0/22",
    "103.31.4.0/22",
    "141.101.64.0/18",
    "108.162.192.0/18",
    "190.93.240.0/20",
    "188.114.96.0/20",
    "197.234.240.0/22",
    "198.41.128.0/17",
    "162.158.0.0/15",
    "104.16.0.0/13",
    "104.24.0.0/14",
    "172.64.0.0/13",
    "131.0.72.0/22",
    "2400:cb00::/32",
    "2606:4700::/32",
    "2803:f800::/32",
    "2405:b500::/32",
    "2405:8100::/32",
    "2a06:98c0::/29",
    "2c0f:f248::/32",
]
CLOUDFLARE_API = "https://api.cloudflare.com/client/v4"
# Where src/lib/server/card-raster.ts writes rendered share cards (`tmpdir()/CARD_CACHE_NAME`);
# the module never evicts, so the box's tmpfiles rule ages them out.
CARD_CACHE_DIR = f"/tmp/{paths.CARD_CACHE_NAME}"
CARD_CACHE_MAX_AGE = "7d"
# Front-door limits: pages and the API get separate per-visitor budgets (the API's
# live in services.py), and page renders are also capped in flight, per visitor and
# for the whole box.
PAGE_RATE = "2r/s"
PAGE_BURST = 20
PAGE_CONN_PER_CLIENT = 8
PAGE_CONN_TOTAL = 96
PAGE_READ_TIMEOUT = "30s"
PAGE_UPSTREAM_TRIES = 2
ALPHA_HTPASSWD = "/etc/nginx/alpha.htpasswd"
# What the alpha shows a browser that does not sign in.
ALPHA_NOTE = f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>Rankless alpha</title>
</head>
<body style="font-family: sans-serif; line-height: 1.5; max-width: 32rem; margin: 20vh auto 0; padding: 0 1rem">
<h1>Rankless alpha</h1>
<p>This site is for internal testing. The public site is <a href="https://{LIVE_DOMAIN}">{LIVE_DOMAIN}</a>.</p>
</body>
</html>
"""

BE_URL_VAR = "PUBLIC_BACKEND_URL"
PUB_URL_VAR = "PUBLIC_ORIGIN"
MCP_SITE_VAR = "RANKLESS_SITE_URL"
OA_ROOT_VAR = "OA_ROOT"
# ORCID login creds, the admin allowlist and the OpenAlex key — read from the deploy host's env
# and written into the deployed frontend's .env so `$env/dynamic/private` can see them at runtime.
FE_PRIVATE_VARS = {
    k: os.environ.get(k)
    for k in [
        "ORCID_CLIENT_ID",
        "ORCID_CLIENT_SECRET",
        "ADMIN_ORCIDS",
        "OPENALEX_API_KEY",
    ]
}

BIG16 = "c6a.8xlarge"
SMALL = "c6a.large"

LARGE_INSTANCE_TYPE = BIG16
LARGE_STORAGE_GB = 800
# An uncached page reads its papers' names and DOIs from disk one by one, so under a
# crawl page throughput is bounded by the root volume's IOPS (gp3 baseline: 3000).
VOLUME_IOPS = 6000
VOLUME_THROUGHPUT_MBS = 250
SMOKE_BOOT_S = 300
SMOKE_POLL_S = 10
LARGE_FE_PROCS = 12
BACKEND_PROCESS = "rankless-server"

# Systemd unit shapes live in deploy/ (rendered by pyscripts/services.py); this
# module only feeds them remote-instance values and ships them over SSH.
FE_BUILD_NAMES = services.FE_BUILD_NAMES
FE_BUILD_PORTS_STARTS = [4000, 4200]
NGINX_AVDIR, NGINX_ENDIR = [f"/etc/nginx/sites-{s}" for s in ["available", "enabled"]]
UPSTREAM_ETC_FNAME = "app_upstreams"

be_service_name = services.BACKEND_UNIT
tunnel_service_name = "rankless-tunnel.service"
fe_service_template_frame = services.FE_UNIT_FRAME

local_tmp_home = Path("/tmp/rls-services")
local_service_path = local_tmp_home / SERIVCE_DIR
local_service_path.mkdir(exist_ok=True, parents=True)


# MCP + ledger transfer (sync/merge_db_*): curated tables move via pyscripts.userdb,
# the object-store bundles via rsync. Same relative layout (paths.py) on both ends.
LOCAL_REPO = services.REPO_ROOT
DB_XFER_TMP = f"{paths.DATA_DIR}/_dbxfer"


@cache
def key_name() -> str:
    return os.environ["RL_KEY_ID"]


@cache
def key_path() -> str:
    return os.environ["RL_KEY_PATH"]


ubuntu24_image_id = "ami-0f67ca03a667867bb"

line_rex = re.compile(
    r'(.*?) \-.*\-.*\[(.*)\].*"([A-Z]+) (.*?)" (\d\d\d) (\d+) "(.*)" "(.*)"'
    r'rt=(.*?) uct="(.*?)" uht="(.*?)" urt="(.*?)" cs=(\S+) host=(\S+)'
)

line_cols = [
    "addr",
    "time",
    "r",
    "p",
    "code",
    "size",
    "referrer",
    "agent",
    "rt",
    "uct",
    "uht",
    "urt",
    "cs",
    "host",
]


@dataclass
class IpAlloc:
    ip: str
    alloc_id: str


@dataclass
class UpstreamConf:
    fe_ports: list[int]
    ip: str = "127.0.0.1"
    be_port: int = PORT
    fe_timeout: int = 1
    suffix: str = ""

    def be_server(self):
        self.suffix = ""
        return self.sconf(self.be_port)

    def fe_servers(self):
        # max_fails=0: a slow render must not mark a worker dead, or one timeout per
        # worker blacks out the whole pool ("no live upstreams") under a burst.
        return (
            f"server {self.ip}:{port} max_fails=0{self.suffix};"
            for port in self.fe_ports
        )

    def sconf(self, port):
        return f"server {self.ip}:{port}{self.suffix};"


@dataclass
class FrontendServiceConf:
    start_port: int
    n_procs: int
    suffix: str

    def template_fname(self):
        return fe_service_template_frame.format(self.suffix)

    def build_dir(self):
        return f"built-{self.suffix}"


@dataclass(frozen=True)
class BoxSpec:
    """What distinguishes one serving box from another; everything else about
    a box follows from the ops definition."""

    domain: str
    fe_procs: int
    backend: bool  # runs its own rankless-server


@dataclass(frozen=True)
class PrivateSite:
    """`login` is the `user:password` the site asks for, `box_ip` the public address
    of the box serving it."""

    login: str
    box_ip: str


@dataclass(frozen=True)
class BoxStep:
    """One idempotent step of the ops definition: `touches` names what it writes
    on the box, `when` gates it on the spec."""

    name: str
    touches: str
    apply: Callable[["Transper", BoxSpec], None]
    when: Callable[[BoxSpec], bool] = lambda spec: True


def render_nginx_conf(
    fe_prefix: str,
    be_prefix: str,
    inst_domain: str,
    be_cache_dir: str,
    fe_cache_dir: str,
    private: PrivateSite | None = None,
) -> str:
    """The site conf: the frontend host behind Cloudflare, the API host DNS-only. No
    block sets an `access_log`, so each inherits ramore's http-level request log
    (`ramore box`). Behind the edge, visitor addresses come from CF-Connecting-IP, so
    every per-client zone keys on the visitor rather than the edge. Pages and the API
    get separate per-client budgets, and page renders are capped in flight
    (globally and per client) so a burst is shed with instant 503s instead of
    queueing into the bun workers and timing out.

    A `private` site's frontend asks for its login, and a signed-in request to either
    host has no per-client limit. One that also carries `LOADTEST_HEADER` skips the
    global in-flight cap and the proxy caches, so a load test picks between what live's
    visitors would get and what the box alone can do."""
    limit_key, global_key = "$binary_remote_addr", "$server_name"
    bypass_vars, no_cache_line = "$http_upgrade", ""
    login_maps, fe_gate, robots = "", "", ""
    if private:
        login_maps, fe_gate, robots = _private_site_directives(private)
        limit_key, global_key = "$login_limit_key", "$login_global_key"
        bypass_vars = "$http_upgrade $login_skip_cache"
        no_cache_line = "\n        proxy_no_cache $login_skip_cache;"
    real_ip = "\n".join(f"set_real_ip_from {r};" for r in CLOUDFLARE_RANGES)
    security_headers = """
    add_header Strict-Transport-Security "max-age=31536000; includeSubDomains" always;
    add_header X-Content-Type-Options "nosniff" always;
    add_header X-Frame-Options "SAMEORIGIN" always;
    add_header Referrer-Policy "strict-origin-when-cross-origin" always;"""
    server_prefix = f"""
    listen 443 ssl;

    gzip on;
    gzip_types text/plain text/css application/json application/javascript text/xml application/xml application/xml+rss text/javascript;
    gzip_min_length 1000;

    ssl_protocols TLSv1.2 TLSv1.3;
    ssl_ciphers HIGH:!aNULL:!MD5;
{security_headers}"""
    loc_suffix = f"""
        proxy_cache_use_stale error timeout http_500 http_502 http_503 http_504;
        proxy_http_version 1.1;
        proxy_set_header Upgrade $http_upgrade;
        proxy_set_header Connection 'upgrade';
        proxy_set_header Host $host;
        proxy_cache_bypass {bypass_vars};{no_cache_line}

        # SvelteKit ships a ~3.5KB Link (modulepreload) header that overflows the
        # default 4-8KB proxy header buffer on heavier pages -> "upstream sent too
        # big header" 502s. 16KB clears it.
        proxy_buffer_size 16k;
        proxy_buffers 8 16k;"""

    return f"""
proxy_cache_path {be_cache_dir} levels=1:2 keys_zone=be-cache:50m max_size=20g;
proxy_cache_path {fe_cache_dir} levels=1:2 keys_zone=fe-cache:50m max_size=10g;

{real_ip}
real_ip_header CF-Connecting-IP;
{login_maps}
limit_req_zone {limit_key} zone=pagelimit:10m rate={PAGE_RATE};
limit_req_zone {limit_key} zone=apilimit:10m rate={services.API_RATE};
limit_conn_zone {limit_key} zone=pageconn:10m;
limit_conn_zone {global_key} zone=pageload:1m;
limit_req_status 429;
limit_conn_status 503;

# User-agent strings no browser has sent in a decade; the burst scrapers rotate
# through them, real traffic never carries them.
map $http_user_agent $junk_ua {{
    default 0;
    "~MSIE [5-9]\\." 1;
    "~PPC Mac OS X" 1;
    "~Windows 98" 1;
    "~Sogou" 1;
}}

server {{

    {fe_prefix}
    {server_prefix}
    {fe_gate}
    {robots}

    # Hashed build assets are not page renders: a box with no edge in front, or
    # an edge on a cache miss, pulls a page's whole chunk set at once, so they
    # stay off the visitor's page budget; their immutable Cache-Control keeps
    # them in fe-cache.
    location ^~ /_app/immutable/ {{
        if ($junk_ua) {{
            return 429;
        }}
        proxy_pass http://{FE_UPSTREAM};
        proxy_cache fe-cache;
        {loc_suffix}
    }}

    location / {{
        if ($junk_ua) {{
            return 429;
        }}
        proxy_pass http://{FE_UPSTREAM};
        proxy_cache fe-cache;
        {loc_suffix}

        limit_req zone=pagelimit burst={PAGE_BURST} nodelay;
        limit_conn pageconn {PAGE_CONN_PER_CLIENT};
        limit_conn pageload {PAGE_CONN_TOTAL};
        # A render past this is a queue, not a page; and a bun 500 is a render
        # error, so only a dead worker is worth a second try.
        proxy_read_timeout {PAGE_READ_TIMEOUT};
        proxy_next_upstream error invalid_header;
        proxy_next_upstream_tries {PAGE_UPSTREAM_TRIES};
    }}
}}

server {{
    {be_prefix}
    {server_prefix}
    {robots}

    location / {{
        proxy_pass http://{BE_UPSTREAM};
        proxy_cache be-cache;
        {loc_suffix}
        {services.API_LIMIT_REQ}
        # `always`: without it nginx adds the header to 2xx/3xx only, and a browser reads the
        # limit's 429 as a network error.
        add_header Access-Control-Allow-Origin * always;
        {security_headers}
    }}

    {services.render_nginx_mcp()}
}}

server {{
   listen 80;
   server_name {inst_domain};
   return 301 https://$server_name$request_uri;
}}

"""


def _private_site_directives(site: PrivateSite) -> tuple[str, str, str]:
    """A private site's maps of what its login lifts, its frontend gate with the note
    a refused browser shows, and the robots.txt location both its hosts serve. `return`
    runs in the rewrite phase, before auth_basic's access phase, so robots.txt answers
    without credentials; the limits run before it too, so they match the whole header
    rather than trust the user name in it."""
    signed_in = f"Basic {base64.b64encode(site.login.encode()).decode()}"
    load_test = "$http_" + LOADTEST_HEADER.lower().replace("-", "_")
    maps = f"""
map $http_authorization $login_limit_key {{
    default $binary_remote_addr;
    "{signed_in}" "";
}}

map "{load_test} $http_authorization" $login_skip_cache {{
    default 0;
    "1 {signed_in}" 1;
}}

map $login_skip_cache $login_global_key {{
    default $server_name;
    1 "";
}}
"""
    gate = f"""
    # The MCP server fetches the cards it makes from this host, so the box's own
    # address needs no login.
    satisfy any;
    allow {site.box_ip};
    deny all;
    auth_basic "rankless alpha";
    auth_basic_user_file {ALPHA_HTPASSWD};
    error_page 401 @private;
    location @private {{
        default_type text/html;
        return 401 '{ALPHA_NOTE}';
    }}"""
    robots = """
    location = /robots.txt {
        default_type text/plain;
        return 200 "User-agent: *\\nDisallow: /\\n";
    }"""
    return maps, gate, robots


def htpasswd_line(credentials: str) -> str:
    """`user:password` as an nginx user-file line, the password salted and SHA-1
    hashed in RFC 2307's `{SSHA}` form."""
    user, password = credentials.split(":", 1)
    salt = secrets.token_bytes(8)
    digest = hashlib.sha1(password.encode() + salt).digest()
    return f"{user}:{{SSHA}}{base64.b64encode(digest + salt).decode()}\n"


def get_ip_alloc(live: bool):
    mode = "LIVE" if live else "ALPHA"
    return IpAlloc(os.environ[f"RL_{mode}_IP"], os.environ[f"RL_{mode}_ALLOC_ID"])


def get_tpr(inst):
    return Transper(SSHrer(inst.public_ip_address, "ubuntu", key_path(), True))


@cache
def live_ip_alloc() -> IpAlloc:
    return get_ip_alloc(True)


@cache
def alpha_ip_alloc() -> IpAlloc:
    return get_ip_alloc(False)


@cache
def session() -> "boto3.Session":
    return boto3.Session(profile_name=os.environ.get("AWS_PROFILE"))


@cache
def ec2():
    return session().resource("ec2")


@cache
def ec2c():
    return session().client("ec2")


def get_running_inst(live: bool):
    ip_alloc = live_ip_alloc() if live else alpha_ip_alloc()
    ip = ip_alloc.ip
    for inst in ec2().instances.all():  # pyright: ignore[reportAttributeAccessIssue]
        if inst.public_ip_address == ip:
            return inst


def get_dangling_instances():
    ips = [live_ip_alloc().ip, alpha_ip_alloc().ip]
    all_insts = ec2().instances.all()  # pyright: ignore[reportAttributeAccessIssue]

    def filt(inst):
        return inst.public_ip_address not in ips

    return list(filter(filt, all_insts))


def get_block_device(size: int):
    return {
        "DeviceName": "/dev/sda1",
        "Ebs": {
            "VolumeSize": size,
            "VolumeType": "gp3",
            "Iops": VOLUME_IOPS,
            "Throughput": VOLUME_THROUGHPUT_MBS,
            "DeleteOnTermination": True,
        },
    }


def get_new_inst(vol_size: int, itype: str, img: str = ubuntu24_image_id):
    block_device = get_block_device(vol_size)
    inst = ec2().create_instances(  # pyright: ignore[reportAttributeAccessIssue]
        ImageId=img,
        InstanceType=itype,
        KeyName=key_name(),
        MinCount=1,
        MaxCount=1,
        BlockDeviceMappings=[block_device],
    )[0]

    inst.wait_until_running()
    inst.reload()
    return inst


def run_logged(cmd: list[str], label: str | None = None, verbose: bool = False) -> str:
    print(f"[{dt.datetime.now():%Y-%m-%d %H:%M:%S}] {label or ' '.join(cmd)}")
    try:
        out = subprocess.check_output(cmd, stderr=subprocess.STDOUT, text=True)
    except subprocess.CalledProcessError as e:
        print(f"  failed (exit {e.returncode}):\n{e.output}")
        raise
    if verbose:
        print(out, end="")
    return out


class SSHrer:
    def __init__(self, host, user=None, key_path=None, reset=False, port=None):
        if reset:
            hp = Path.home() / ".ssh" / "known_hosts"
            phost = host if port is None else f"[{host}]:{port}"
            subprocess.check_output(["ssh-keygen", "-f", hp.as_posix(), "-R", phost])
        self.basis = ["ssh", "-o", "StrictHostKeyChecking=no"]
        self.key_extend = []
        self.rsync_basis = ["rsync", "-rav", "-z"]
        if key_path:
            self.key_extend.extend(["-i", key_path])
        self.rsync_basis.extend(
            ["-e", f"ssh -i {key_path or '~/.ssh/id_rsa'} -p {port or 22}"]
        )
        if port:
            self.basis.extend(["-p", str(port)])
        self.basis.extend(self.key_extend)
        self.full_host = host if user is None else f"{user}@{host}"
        self.basis.append(self.full_host)

    def run(self, comm, verbose=False):
        return run_logged([*self.basis, comm], comm, verbose)

    def remote_exists(self, path):
        return subprocess.run([*self.basis, f"test -e {path}"]).returncode == 0

    def rsync(self, src, target, excludes=[], verbose=False, delete=False):
        comm = self.rsync_basis + self._rsync_opts(excludes, delete)
        comm += [src, f"{self.full_host}:{target}/"]
        return run_logged(comm, verbose=verbose)

    def rsync_from(self, src, target, excludes=[], verbose=False, delete=False):
        comm = self.rsync_basis + self._rsync_opts(excludes, delete)
        comm += [f"{self.full_host}:{src}", target]
        return run_logged(comm, verbose=verbose)

    def _rsync_opts(self, excludes, delete):
        return (["--delete"] if delete else []) + [f"--exclude={e}" for e in excludes]

    def download(self, fpath):
        return run_logged(["scp", *self.basis[1:-1], f"{self.full_host}:{fpath}", "./"])


class ServiceMan:
    def __init__(self, name, ssh: SSHrer) -> None:
        self.name = name
        self.ssh = ssh

    def restart(self):
        self._run("restart")

    def start(self):
        self._run("start")

    def stop(self):
        self._run("stop")

    def status(self):
        self._run("status")

    def enable(self):
        self._run("enable")

    def disable(self):
        self._run("disable")

    def daemon_reload(self):
        self.ssh.run("systemctl daemon-reload")

    def _run(self, comm):
        self.ssh.run(f"systemctl {comm} --user {self.name}")


class Transper:
    def __init__(self, sshc: SSHrer):
        self.ssh = sshc
        for _ in range(12):
            try:
                sshc.run("echo working")
                self.inst_home = sshc.run("pwd").strip()
                break
            except Exception as e:
                print(e)
                time.sleep(5)
        else:
            raise RuntimeError(f"could not establish ssh to {sshc.full_host}")
        self.deploy_dir = self.inst_home + "/rankless-deploy"
        self.data_dir = self.inst_home + "/rankless-data"
        self.systemd_dir = f"{self.inst_home}/{SERIVCE_DIR}/"
        cache_dir = "/var/cache"
        self.be_cache_dir = f"{cache_dir}/rankless-be"
        self.fe_cache_dir = f"{cache_dir}/rankless-fe"
        self.ssh.run(f"mkdir -p {self.data_dir} {self.deploy_dir} {self.systemd_dir}")
        for cd in [self.be_cache_dir, self.fe_cache_dir]:
            self.ssh.run(f"sudo mkdir -p {cd}")
            self.ssh.run(f"sudo chown -R www-data:www-data {cd}")
        self.be_service = ServiceMan(be_service_name, sshc)
        self.sync_txt("test", "___test", self.inst_home)
        self.bun_exc = f"{self.inst_home}{BUN_PATH}"
        self.venv_python = f"{self.deploy_dir}/.venv/bin/python"

    def bun_run(self, comm):
        self.ssh.run(f"{self.bun_exc} {comm}")

    def validate(self, backend=True):
        self.bun_run("--version")
        if backend:
            self.ssh.run("source .profile;cargo --version")

    def clean_caches(self):
        self.ssh.run(f"rm -rf {self.data_dir}/cache")
        self.ssh.run(f"sudo rm -rf {self.be_cache_dir}/*")
        self.purge_fe_cache()

    def install_apts(self):
        self.ssh.run("sudo apt update")
        self.ssh.run(
            f"sudo DEBIAN_FRONTEND=noninteractive TZ=Etc/UTC apt install {' '.join(APTS)} -y"
        )

    def install_fonts(self):
        # Register the vendored brand fonts (static/fonts/) into the deploy user's fontconfig so the
        # share-card rasterizer (rsvg-convert) renders them.
        font_dir = f"{self.inst_home}/.local/share/fonts/rankless"
        self.ssh.run(
            f"mkdir -p {font_dir} && cp {self.deploy_dir}/static/fonts/*.ttf {font_dir}/ && "
            f"fc-cache -f {font_dir}"
        )

    def setup(self, backend=True):
        self.install_apts()
        if backend:
            self.ssh.run(
                "curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y"
            )
        self.ssh.run("curl -fsSL https://bun.sh/install | bash")
        # uv drives the python side (the mcp server) on the instance.
        self.ssh.run("curl -LsSf https://astral.sh/uv/install.sh | sh")

    def sync_txt(self, txt, name, dir):
        p = Path(name)
        existed = p.exists()
        past_blob = b""
        if existed:
            past_blob = p.read_bytes()
        p.write_text(txt)
        self.ssh.rsync(p.as_posix(), dir)
        p.unlink()
        if existed:
            p.write_bytes(past_blob)

    def sync_service(self, txt, name):
        self.sync_txt(txt, name, self.systemd_dir)

    def render_be_unit(self):
        # A running backend keeps its old unit until `make restart-service`.
        self.sync_service(
            services.render_backend(self.deploy_dir, self.data_dir), be_service_name
        )
        self.reload_systemctl()

    def start_backend(self):
        self.be_service.enable()
        self.be_service.start()

    def box_spec(self) -> BoxSpec:
        return BoxSpec(
            self.get_domain(),
            self.get_fe_systems()[0].n_procs,
            self.ssh.remote_exists(f"{self.systemd_dir}/{be_service_name}"),
        )

    def setup_mcp_services(self):
        """The MCP server unit on the instance (venv must be synced); it reads
        the box's own backend port, what nginx serves as its `/v1`."""
        self.sync_service(
            services.render_mcp_server(
                self.deploy_dir,
                self.venv_python,
                BACKENDS["local"],
                public_hosts=MCP_PUBLIC_HOSTS,
            ),
            services.MCP_SERVER_UNIT,
        )
        self.reload_systemctl()
        ServiceMan(services.MCP_SERVER_UNIT, self.ssh).enable()
        self.restart_mcp()

    def restart_mcp(self):
        ServiceMan(services.MCP_SERVER_UNIT, self.ssh).restart()

    def setup_fe_services(self, inst_domain: str, procs: int = 2):
        confs = [
            FrontendServiceConf(sport, procs, suff)
            for sport, suff in zip(FE_BUILD_PORTS_STARTS, FE_BUILD_NAMES)
        ]
        for conf in confs:
            fe_service_txt = services.render_frontend(
                self.deploy_dir,
                inst_domain,
                conf.suffix,
                conf.build_dir(),
                f"%h{BUN_PATH}",
            )
            self.sync_service(fe_service_txt, conf.template_fname())
            for service in self._iter_conf_services(conf):
                service.enable()
        self.reload_systemctl()

    def get_fe_systems(self):
        fe_rex = fe_service_template_frame.format("([a-z]+)").replace("@", r"@(\d+)")
        out = []
        for name, port in sorted(
            re.findall(fe_rex, self.ssh.run(f"ls {SERIVCE_DIR}/default.target.wants/"))
        ):
            if len(out) == 0 or out[-1][0] != name:
                out.append((name, [int(port)]))
            else:
                out[-1][1].append(int(port))
        confiter = [
            FrontendServiceConf(ports[0], len(ports), name) for name, ports in out
        ]
        active_start_port = 0
        try:
            usconf = self.ssh.run(f"cat {NGINX_AVDIR}/{UPSTREAM_ETC_FNAME}")
            upnext = False
            for line in usconf.split("\n"):
                if upnext:
                    found = re.findall(r"server \d+\.\d+\.\d+\.\d+\:(\d+)", line)
                    active_start_port = int(found[0])
                    break
                if FE_UPSTREAM in line:
                    upnext = True
        except Exception:
            pass
        return sorted(confiter, key=lambda c: c.start_port == active_start_port)

    def get_domain(self):
        fname_wc = fe_service_template_frame.format("*")
        cato = self.ssh.run(f"cat ~/{SERIVCE_DIR}/{fname_wc}")
        return re.findall("ORIGIN=https://(.*) ", cato)[0]

    def get_backend_domain(self, domain: str | None = None):
        domain = domain or self.get_domain()
        if domain == ALPHA_DOMAIN:
            return ALPHA_BACKEND
        if domain == LIVE_DOMAIN:
            return LIVE_BACKEND
        raise ValueError(f"{domain} is not recognized")

    def setup_nginx(self, inst_domain=None, cert=True):
        if inst_domain is None:
            inst_domain = self.get_domain()
        if cert:
            self.get_cert(inst_domain)
        self._add_upstreams_from_conf(self.get_fe_systems()[1])
        private = None
        if inst_domain == ALPHA_DOMAIN:
            private = PrivateSite(os.environ[ALPHA_AUTH_VAR], alpha_ip_alloc().ip)
            self._send_htpasswd(private.login)
        conf = render_nginx_conf(
            self.get_server_prefix(inst_domain),
            self.get_server_prefix(self.get_backend_domain(inst_domain)),
            inst_domain,
            self.be_cache_dir,
            self.fe_cache_dir,
            private,
        )
        self._send_nginx_conf(conf, inst_domain)

    def _send_htpasswd(self, credentials: str):
        name = Path(ALPHA_HTPASSWD).name
        self.sync_txt(htpasswd_line(credentials), name, self.inst_home)
        self.ssh.run(
            f"sudo install -m 640 -o root -g www-data {self.inst_home}/{name} {ALPHA_HTPASSWD}"
            f" && rm {self.inst_home}/{name}"
        )

    def setup_site(self, domain: str):
        """The front door for `domain`: its site conf, the other public domain's
        conf gone, the apex redirect when live; then a restart."""
        self.setup_nginx(domain, cert=False)
        other = LIVE_DOMAIN if domain == ALPHA_DOMAIN else ALPHA_DOMAIN
        self.ssh.run(f"sudo rm -f {NGINX_ENDIR}/{other} {NGINX_AVDIR}/{other}")
        if domain == LIVE_DOMAIN:
            self.add_domain_fw(FW_DOMAIN, cert=False)
        self.restart_nginx()

    def has_certs(self, domain: str) -> bool:
        # the letsencrypt tree is root-only, so a plain `test -e` cannot see it
        try:
            self.ssh.run(f"sudo ls {SSL_ETC_DIR}/{domain}")
            return True
        except Exception:
            return False

    def ensure_certs(self, domain: str):
        """A box without certificates for its domain takes every running public
        box's copy (each push is additive); certbot refreshes them once the
        address moves."""
        if self.has_certs(domain):
            return
        for live in [False, True]:
            try:
                get_running_tpr(live).pull_certs()
                self.push_certs()
            except Exception:
                pass

    def get_server_prefix(self, domain):
        cert_dir = f"{SSL_ETC_DIR}/{domain}"
        suffix = ""
        try:
            self.ssh.run(f"sudo ls {cert_dir}")
            suffix = f"""ssl_certificate {cert_dir}/fullchain.pem;
    ssl_certificate_key {cert_dir}/privkey.pem;"""
        except Exception:
            pass

        return f"""
    server_name {domain};
    {suffix}"""

    def clean_cert_default(self):
        self._send_nginx_conf("", "default")

    def get_cert(self, domain):
        self.ssh.run(
            f"sudo certbot --nginx --non-interactive --agree-tos --register-unsafely-without-email -d {domain}"
        )
        self.clean_cert_default()

    def pull_certs(self):
        self.ssh.run(f"sudo tar zpcvf {LOCAL_SSL_TAR} /etc/letsencrypt/")
        self.ssh.download(f"{self.inst_home}/{LOCAL_SSL_TAR}")

    def push_certs(self):
        self.ssh.rsync(LOCAL_SSL_TAR, self.inst_home)
        self.ssh.run(f"sudo tar zxvf {LOCAL_SSL_TAR} -C /")

    def refresh_certs(self, *other_domains):
        for domain in [self.get_domain(), self.get_backend_domain(), *other_domains]:
            self.get_cert(domain)

    def add_domain_fw(self, domain_to_fw: str, cert=True):
        orig_domain = self.get_domain()
        nginx_conf = f"""
server {{
    listen 80;
    listen [::]:80;
    server_name {domain_to_fw};
    return 301 https://{orig_domain}$request_uri;
}}

server {{
    listen 443 ssl;
    listen [::]:443 ssl;
    {self.get_server_prefix(domain_to_fw)}
    
    include /etc/letsencrypt/options-ssl-nginx.conf;
    return 301 https://{orig_domain}$request_uri;
}}
"""
        self._send_nginx_conf(nginx_conf, domain_to_fw)
        if cert:
            self.get_cert(domain_to_fw)

    def nginx_add_upstreams(self, upstreams: list[UpstreamConf]):
        fe_servers = []
        be_servers = []
        for conf in upstreams:
            fe_servers.extend(conf.fe_servers())
            be_servers.append(conf.be_server())

        fe_conf = "\n    ".join(fe_servers)
        be_conf = "\n    ".join(be_servers)
        conf_txt = f"""
upstream {FE_UPSTREAM} {{
    {fe_conf}
}}

upstream {BE_UPSTREAM} {{
     {be_conf}
}}
"""
        self._send_nginx_conf(conf_txt, UPSTREAM_ETC_FNAME)

    def restart_nginx(self):
        self._nginx_run(["reload", "restart", "status"])

    def reload_nginx(self):
        self._nginx_run(["reload", "status"])

    def sync_data_to(self):
        manifest.push_data(self._rsync_dir, os.environ[OA_ROOT_VAR], self.data_dir)

    def merge_db_to(self):
        self._push_db(mirror=False)

    def sync_db_to(self):
        # Destructive on a live box: REPLACES its ledger_events/mcp_objects
        self._push_db(mirror=True)

    def merge_db_from(self):
        self._pull_db(mirror=False)

    def sync_db_from(self):
        self._pull_db(mirror=True)

    def _push_db(self, mirror):
        local_db = LOCAL_REPO / paths.DB_REL
        if not local_db.exists():
            print(f"local DB {local_db} not found; nothing to push")
            return
        mode = "mirror" if mirror else "merge"
        db_name = Path(paths.DB_REL).name
        (LOCAL_REPO / paths.MCP_OBJECTS_REL).mkdir(parents=True, exist_ok=True)
        # Ship a hot snapshot, never the live local file: a WAL-mode writer would
        # leave un-checkpointed commits in the -wal sidecar and risk a torn image.
        local_tmp = LOCAL_REPO / DB_XFER_TMP
        local_tmp.mkdir(parents=True, exist_ok=True)
        userdb.snapshot(str(local_db), str(local_tmp / db_name))
        tmp = f"{self.deploy_dir}/{DB_XFER_TMP}"
        incoming = f"{tmp}/{db_name}"
        self.ssh.run(f"rm -rf {tmp} && mkdir -p {tmp}")
        self.ssh.rsync(str(local_tmp / db_name), tmp)
        self.run_userdb(
            f"transfer --target {self.deploy_dir}/{paths.DB_REL}"
            f" --incoming {incoming} --mode {mode}"
        )
        self.ssh.run(f"rm -rf {tmp}")
        shutil.rmtree(local_tmp)
        self.ssh.rsync(
            str(LOCAL_REPO / paths.MCP_OBJECTS_REL),
            f"{self.deploy_dir}/{paths.DATA_DIR}",
            delete=mirror,
        )

    def _pull_db(self, mirror):
        remote_db = f"{self.deploy_dir}/{paths.DB_REL}"
        if not self.ssh.remote_exists(remote_db):
            print(
                f"remote DB {remote_db} not found (MCP not deployed?); nothing to pull"
            )
            return
        mode = "mirror" if mirror else "merge"
        db_name = Path(paths.DB_REL).name
        # Hot-snapshot the live (WAL-mode) DB on the remote, then pull the snapshot:
        # rsync'ing the raw file could miss un-checkpointed commits or tear the image.
        remote_tmp = f"{self.deploy_dir}/{DB_XFER_TMP}"
        self.ssh.run(f"rm -rf {remote_tmp} && mkdir -p {remote_tmp}")
        self.run_userdb(f"snapshot --src {paths.DB_REL} --dst {DB_XFER_TMP}/{db_name}")
        tmp = LOCAL_REPO / DB_XFER_TMP
        tmp.mkdir(parents=True, exist_ok=True)
        self.ssh.rsync_from(f"{remote_tmp}/{db_name}", str(tmp))
        self.ssh.run(f"rm -rf {remote_tmp}")
        userdb.transfer(str(LOCAL_REPO / paths.DB_REL), str(tmp / db_name), mode)
        shutil.rmtree(tmp)
        remote_dir = f"{self.deploy_dir}/{paths.MCP_OBJECTS_REL}"
        if self.ssh.remote_exists(remote_dir):
            self.ssh.rsync_from(
                remote_dir, str(LOCAL_REPO / paths.DATA_DIR), delete=mirror
            )

    def setup_code(self, branch=None, domain: str | None = None):
        self.ssh.run(f"rm -rf {self.deploy_dir}")
        self.ssh.run(
            f"git clone https://github.com/endremborza/rankless {self.deploy_dir}"
        )
        # Deploy whatever the caller is on, not the remote's default branch — the
        # branch must be pushed to origin first.
        self._depcomm(f"git checkout {branch or gitutil.current_branch()}")
        self.update_env(domain)

    def sync_code(self):
        self._depcomm("git pull")
        self.update_env()

    def build_js(self):
        self._depcomm(f"{self.bun_exc} install;{self.bun_exc} run build")

    def build_rs(self):
        muwo.push_lib(self._rsync_dir, self.deploy_dir)
        self._depcomm("cargo build --release")

    def sync_py(self):
        # Serving box: MCP runtime only. `--no-default-groups` drops the
        # `pipeline` group (which pins the `libs/ccl-science-data` path source,
        # absent here) + `dev`; `--frozen` uses the committed lock without a
        # re-resolve that would still try to read that missing path.
        self._depcomm("~/.local/bin/uv sync --frozen --no-default-groups")

    def run_migrations(self):
        """Bring the box's deployed state up to the checked-out code's schema:
        every `migration_scripts/` script, in order, with the box's own venv (each
        is a no-op once applied). A box without a user DB has nothing to catch up."""
        if not self.ssh.remote_exists(f"{self.deploy_dir}/{paths.DB_REL}"):
            print("no user DB on the box yet — nothing to migrate")
            return
        for name in migration_scripts.module_names():
            self._depcomm(f"{self.venv_python} -m pyscripts.migration_scripts.{name}")

    def assert_backend_owns_port(self, port: int = PORT):
        """Every listener on the backend port must be the backend binary itself. A
        reverse tunnel (`ssh -R`) from another box can hold the port and answer
        `/v1/specs` with that box's version, so a gate that talks to this box over
        the network proves nothing until the socket is its own."""
        owners = listeners(self.ssh.run(f"sudo ss -lntpH 'sport = :{port}'"), port)
        if not owners or any(proc != BACKEND_PROCESS for _, proc in owners):
            raise SystemExit(
                f"{self.ssh.full_host}: port {port} is held by "
                f"{owners or 'nobody'}, expected only {BACKEND_PROCESS} — an sshd "
                "owner is a reverse tunnel from another box; stop its unit there"
            )

    def update_env(self, domain: str | None = None):
        # The box's own frontend unit names its domain; a box that has none yet
        # takes it from the caller.
        domain = domain or self.get_domain()
        be_url = "https://" + self.get_backend_domain(domain)
        origin = f"https://{domain}"
        txt = f"{PUB_URL_VAR}={origin}\n{MCP_SITE_VAR}={origin}\n{BE_URL_VAR}={be_url}\n{OA_ROOT_VAR}={self.data_dir}\n"
        txt += "\n".join(
            f"{k}={v}" for k, v in FE_PRIVATE_VARS.items() if v is not None
        )
        self.sync_txt(txt, ".env", self.deploy_dir)

    def purge_fe_cache(self):
        # nginx keeps filling the cache while it is purged; a directory it
        # refills mid-purge is left to expire on its own
        self.ssh.run(f"sudo rm -rf {self.fe_cache_dir}/* || true")

    def update_fe(self, pull=True):
        if pull:
            self.sync_code()
        else:
            self.update_env()
        self.run_migrations()
        self.install_fonts()
        self.build_js()
        stage_conf, live_conf = self.get_fe_systems()
        self._depcomm(f"rm -rf {stage_conf.build_dir()}")
        self._depcomm(f"cp -r build {stage_conf.build_dir()}")
        for service in self._iter_conf_services(stage_conf):
            service.restart()
        while self._validate_fe(stage_conf):
            pass
        self._add_upstreams_from_conf(stage_conf)
        self.reload_nginx()
        self.purge_fe_cache()
        time.sleep(10)
        for service in self._iter_conf_services(live_conf):
            service.stop()
        self.sync_py()
        self.restart_mcp()

    def update_data(self):
        self.sync_code()
        self.build_rs()
        self.sync_data_to()
        self.be_service.restart()
        # after the backend: the MCP describes its tools from the backend's registry
        self.sync_py()
        self.restart_mcp()

    def rolling_restart_live_fe(self):
        # Sickest first: an at-cap worker is the pressure source and must
        # recycle before the restart concentrates load on it.
        _stage_conf, live_conf = self.get_fe_systems()
        by_name = {s.name: s for s in self._iter_conf_services(live_conf)}
        order = (
            self.get_fe_memory_df()
            .loc[lambda df: df["unit"].isin(by_name)]
            .assign(mem=lambda df: pd.to_numeric(df["MemoryCurrent"], errors="coerce"))
            .sort_values("mem", ascending=False)["unit"]
        )
        for name in order:
            by_name[name].restart()
            time.sleep(30)
            by_name[name].status()

    def setup_observability(self):
        self.ssh.run("tmux kill-session -t ops 2>/dev/null || true")
        self.ssh.run("tmux new-session -d -s ops btop")
        self.ssh.run("tmux split-window -h -t ops 'journalctl --user -f'")

    def harden_host(self):
        # oomd must never PSI-kill user@.service: that takes init.scope — the
        # session manager itself — down with it, and without linger nothing
        # comes back until a manual login. Linger the session, exempt the user
        # manager from oomd (set-property applies it to the running user@
        # without a session restart); containment lives on the per-unit
        # MemoryMax walls in the deploy/ templates.
        dropin = "/etc/systemd/system/user@.service.d/10-rankless-no-oomd-kill.conf"
        for comm in [
            "sudo loginctl enable-linger $(whoami)",
            f"sudo mkdir -p {os.path.dirname(dropin)}",
            f"printf '[Service]\\nManagedOOMMemoryPressure=auto\\n' | sudo tee {dropin}",
            "sudo systemctl daemon-reload",
            "sudo systemctl set-property --runtime user@$(id -u).service"
            " ManagedOOMMemoryPressure=auto",
        ]:
            self.ssh.run(comm)
        state = self.ssh.run(
            "systemctl show user@$(id -u).service -p ManagedOOMMemoryPressure"
        ).strip()
        assert state == "ManagedOOMMemoryPressure=auto", state

    def cap_card_cache(self):
        # systemd-tmpfiles-clean.timer ages the share-card cache out daily; the
        # rasterizer treats a missing file as a miss and re-renders.
        owner = self.ssh.run("whoami").strip()
        rule = f"d {CARD_CACHE_DIR} 0755 {owner} {owner} {CARD_CACHE_MAX_AGE}"
        conf = "/etc/tmpfiles.d/rankless-cards.conf"
        self.ssh.run(f"printf '{rule}\\n' | sudo tee {conf}")
        self.ssh.run(f"sudo systemd-tmpfiles --create {conf}")

    def reload_systemctl(self):
        self.ssh.run("sudo systemctl daemon-reload")

    def get_backend_open_files_df(self):
        comm = f"cat /sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice/{be_service_name}/cgroup.procs"
        fdfs = []
        for pid in self.ssh.run(comm).strip().split():
            fdfs.append(
                pd.DataFrame(
                    map(
                        lambda s: s.split(),
                        self.ssh.run(f"ls -l /proc/{pid}/fd").strip().split("\n")[1:],
                    )
                )
                .assign(n=lambda df: df.loc[:, 8].astype(int))
                .loc[:, [7, "n", 10]]
                .sort_values("n")
            )
        return pd.concat(fdfs, ignore_index=True)

    def get_free_memory(self):
        ks = ["total", "used", "free", "shared", "buff/cache", "available"]
        vs = re.findall(
            r"Mem: +(\d+) +(\d+) +(\d+) +(\d+) +(\d+) +(\d+)", self.ssh.run("free")
        )[0]
        return dict(zip(ks, map(int, vs)))

    def get_unit_props(self, unit: str, props: list[str]) -> dict[str, str]:
        out = self.ssh.run(f"systemctl --user show {unit} -p {','.join(props)}")
        parsed = dict(re.findall(r"^([A-Za-z]+)=(.*)$", out, re.M))
        return {p: parsed.get(p, "") for p in props}

    def get_fe_memory_df(self):
        # Per-FE-proc cgroup memory + restart state — the runtime view that pins which worker grows
        # (MemoryPeak is the high-water mark since start, MemoryCurrent the live footprint).
        props = [
            "ActiveState",
            "SubState",
            "MemoryCurrent",
            "MemoryPeak",
            "MemoryHigh",
            "MemoryMax",
            "OOMPolicy",
            "NRestarts",
        ]
        rows = []
        for conf in self.get_fe_systems():
            for service in self._iter_conf_services(conf):
                rows.append(
                    {"unit": service.name, **self.get_unit_props(service.name, props)}
                )
        return pd.DataFrame(rows)

    def get_storage_stats(self):
        cmatch = re.findall(r"/dev/root.*?(\d+)\s+(\d+)% /\n", self.ssh.run("df"))[0]
        rem_bytes, full_pct = map(int, cmatch)
        return rem_bytes, full_pct

    def get_nginx_logs_df(self, minutes=3, n=10_000):
        logtail = self.ssh.run(f"tail -{n} /var/log/nginx/access.log")
        return (
            pd.DataFrame(
                map(
                    lambda e: e[0],
                    filter(None, map(line_rex.findall, logtail.split("\n"))),
                ),
                columns=line_cols,  # pyright: ignore[reportArgumentType]
            )
            .assign(
                t=lambda df: df["time"].pipe(
                    pd.to_datetime, format="%d/%b/%Y:%H:%M:%S %z"
                ),
                rt=lambda df: df["rt"].apply(tryfloat),
                urt=lambda df: df["urt"].apply(tryfloat),
                code=lambda df: df["code"].astype(int),
            )
            .loc[lambda df: df["t"] > (df["t"].max() - dt.timedelta(minutes=minutes))]
        )

    def _depcomm(self, comm: str):
        self.ssh.run(f"cd {self.deploy_dir};source ~/.profile;{comm}")

    def _rsync_dir(self, src: str, dst: str, excludes=(), delete: bool = False):
        self.ssh.rsync(src, dst.rstrip("/"), list(excludes), delete=delete)

    def run_userdb(self, args: str):
        self._depcomm(f"{self.venv_python} -m pyscripts userdb {args}")

    def _get_fe_service(self, conf: FrontendServiceConf, port):
        return ServiceMan(conf.template_fname().replace("@", f"@{port}"), self.ssh)

    def _validate_fe(self, conf: FrontendServiceConf):
        time.sleep(0.5)
        for i in range(conf.n_procs):
            port = conf.start_port + i
            try:
                self.ssh.run(
                    'curl -s -o /dev/null -w "%{http_code}" localhost:' + str(port)
                )
            except Exception:
                return True
        return False

    def _add_upstreams_from_conf(self, conf: FrontendServiceConf):
        ports = [conf.start_port + i for i in range(conf.n_procs)]
        self.nginx_add_upstreams([UpstreamConf(ports)])

    def _iter_conf_services(self, conf: FrontendServiceConf):
        for i in range(conf.n_procs):
            yield self._get_fe_service(conf, conf.start_port + i)

    def _nginx_run(self, comms):
        self.ssh.run("sudo nginx -t")
        self.reload_systemctl()
        for comm in comms:
            self.ssh.run(f"sudo systemctl {comm} nginx")

    def _send_nginx_conf(self, conf_txt, slug):
        self.ssh.run(f"sudo rm -f {NGINX_AVDIR}/{slug} {NGINX_ENDIR}/{slug}")
        if conf_txt:
            self.sync_txt(conf_txt, slug, self.inst_home)
            # a private site's conf carries its login
            self.ssh.run(
                f"chmod 640 {self.inst_home}/{slug}"
                f" && sudo mv {self.inst_home}/{slug} {NGINX_AVDIR}/"
            )
            self.ssh.run(f"sudo ln -s {NGINX_AVDIR}/{slug} {NGINX_ENDIR}/")


# The ops definition: everything a serving box carries besides its checkout,
# its frontend build and its data, in apply order. A fresh box, a running box
# (`sync_ops_to_*`) and a promote all converge on this list, so the tree never
# needs to know what an older box looked like.
OPS_STEPS: list[BoxStep] = [
    BoxStep(
        "harden_host",
        "linger for the deploy user, user@ exempt from oomd",
        lambda tpr, spec: tpr.harden_host(),
    ),
    BoxStep(
        "card_cache",
        f"tmpfiles rule ageing {CARD_CACHE_DIR} out at {CARD_CACHE_MAX_AGE}",
        lambda tpr, spec: tpr.cap_card_cache(),
    ),
    BoxStep(
        "python_env",
        "the checkout's venv for the MCP units (uv sync --frozen)",
        lambda tpr, spec: tpr.sync_py(),
    ),
    BoxStep(
        "fe_units",
        "frontend unit templates for the box's domain (serving slot untouched)",
        lambda tpr, spec: tpr.setup_fe_services(spec.domain, procs=spec.fe_procs),
    ),
    BoxStep(
        "backend_unit",
        f"{be_service_name} template (a running backend keeps its old one)",
        lambda tpr, spec: tpr.render_be_unit(),
        when=lambda spec: spec.backend,
    ),
    BoxStep(
        "mcp_units",
        "MCP server unit, restarted",
        lambda tpr, spec: tpr.setup_mcp_services(),
    ),
    BoxStep(
        "certs",
        "certificates copied from a running public box when this one has none",
        lambda tpr, spec: tpr.ensure_certs(spec.domain),
    ),
    BoxStep(
        "site",
        "nginx site conf for the box's domain, other domain retired, nginx restarted",
        lambda tpr, spec: tpr.setup_site(spec.domain),
    ),
    BoxStep(
        "ops_tmux",
        "detached `ops` tmux session (btop + user-unit journal)",
        lambda tpr, spec: tpr.setup_observability(),
    ),
]


def ops_plan(spec: BoxSpec, only: str | None = None) -> list[tuple[BoxStep, bool]]:
    """(step, applies) in order; `only` narrows to one named step."""
    names = {s.name for s in OPS_STEPS}
    if only is not None and only not in names:
        raise SystemExit(f"unknown ops step {only!r}; one of {sorted(names)}")
    return [
        (step, step.when(spec))
        for step in OPS_STEPS
        if only is None or step.name == only
    ]


def apply_ops(tpr, spec: BoxSpec, *, only: str | None = None, explain=False):
    """Converge `tpr` on the ops definition for `spec`. Prints the plan first;
    `explain` stops there."""
    plan = ops_plan(spec, only)
    for step, applies in plan:
        print(f"{'ops ' if applies else 'skip'} {step.name}: {step.touches}")
    if explain:
        return
    for step, applies in plan:
        if applies:
            step.apply(tpr, spec)


def pull_live_certs():
    get_tpr(get_running_inst(True)).pull_certs()


def get_running_tpr(live: bool):
    return get_tpr(get_running_inst(live))


def sync_fe_to_alpha():
    get_running_tpr(False).update_fe()


def sync_fe_to_alpha_nopull():
    get_running_tpr(False).update_fe(pull=False)


def sync_fe_to_local():
    _local_tpr().update_fe()


def sync_fe_to_live():
    get_running_tpr(True).update_fe()


def sync_data_to_alpha():
    get_running_tpr(False).update_data()


def sync_data_to_live():
    get_running_tpr(True).update_data()


def _sync_ops(live: bool, only: str | None, explain: bool, pull=True):
    tpr = get_running_tpr(live)
    spec = tpr.box_spec()
    ops_plan(spec, only)  # an unknown step name fails before the box is touched
    if pull and not explain:
        tpr.sync_code()
    apply_ops(tpr, spec, only=only, explain=explain)


def sync_ops_to_alpha(*, only: str = "", explain: bool = False):
    """Pull, then converge the alpha on the ops definition (`--explain` prints
    the steps and stops; `--only <step>` applies one)."""
    _sync_ops(False, only or None, explain)


def sync_ops_to_live(*, only: str = "", explain: bool = False):
    """Pull, then converge live on the ops definition (`--explain`, `--only`)."""
    _sync_ops(True, only or None, explain)


def sync_nginx_to_alpha():
    _sync_ops(False, "site", False, pull=False)


def sync_nginx_to_live():
    _sync_ops(True, "site", False, pull=False)


def merge_db_from_live():
    get_running_tpr(True).merge_db_from()


def sync_db_from_live():
    get_running_tpr(True).sync_db_from()


def merge_db_to_live():
    get_running_tpr(True).merge_db_to()


def sync_db_to_live():
    get_running_tpr(True).sync_db_to()


def merge_db_from_alpha():
    get_running_tpr(False).merge_db_from()


def sync_db_from_alpha():
    get_running_tpr(False).sync_db_from()


def merge_db_to_alpha():
    get_running_tpr(False).merge_db_to()


def sync_db_to_alpha():
    get_running_tpr(False).sync_db_to()


def full_setup_from_nothing(
    tpr: Transper, domain, procn: int, backend=True, branch=None
):
    spec = BoxSpec(domain, procn, backend)
    tpr.setup(backend=backend)
    tpr.validate(backend=backend)
    tpr.setup_code(branch, spec.domain)
    apply_ops(tpr, spec)
    tpr.update_fe()
    if backend:
        tpr.build_rs()
        tpr.sync_data_to()
        tpr.start_backend()


def new_small_alpha():
    return _new_alpha(30, SMALL, 2, False)


def new_large_alpha():
    return _new_alpha(LARGE_STORAGE_GB, LARGE_INSTANCE_TYPE, LARGE_FE_PROCS, True)


def kill_dangling():
    n = 0
    for inst in get_dangling_instances():
        print("terminating", inst)
        n += 1
        inst.terminate()
    print(n, "terminated")


def kill_alpha():
    get_running_inst(False).terminate()


def purge_cloudflare():
    """Drop everything Cloudflare caches for the site's zone. `CLOUDFLARE_API_TOKEN`
    needs Zone Read and Cache Purge on that zone."""
    zones = _cloudflare("GET", "/zones", params={"name": MAIN_DOMAIN})
    if not zones:
        raise SystemExit(f"CLOUDFLARE_API_TOKEN cannot read the zone {MAIN_DOMAIN}")
    _cloudflare(
        "POST", f"/zones/{zones[0]['id']}/purge_cache", json={"purge_everything": True}
    )
    print(f"purged the Cloudflare cache of {MAIN_DOMAIN}")


def _cloudflare(method: str, path: str, **kwargs) -> list | dict:
    token = os.environ["CLOUDFLARE_API_TOKEN"]
    resp = requests.request(
        method,
        CLOUDFLARE_API + path,
        headers={"Authorization": f"Bearer {token}"},
        timeout=30,
        **kwargs,
    )
    body = resp.json()
    if not body["success"]:
        raise SystemExit(f"Cloudflare {method} {path}: {body['errors']}")
    return body["result"]


def _handoff_db_to(target_tpr: Transper):
    # Pull the live DB onto this deploy host, then push the merged local DB to the
    # target: a failed catch-up aborts rather than handing over stale data.
    live_inst = get_running_inst(True)
    if live_inst is None:
        print("no live box to pull DB from; pushing local DB as-is")
    else:
        get_tpr(live_inst).merge_db_from()
    target_tpr.merge_db_to()


def _new_alpha(storage, itype, fe_procn, backend):
    inst = get_new_inst(storage, itype)
    tpr = get_tpr(inst)
    full_setup_from_nothing(tpr, ALPHA_DOMAIN, fe_procn, backend=backend)
    _handoff_db_to(tpr)
    associate_id(inst, False)
    time.sleep(15)
    new_tpr = get_tpr(inst)
    new_tpr.refresh_certs()
    new_tpr.restart_nginx()
    return new_tpr


def setup_local_test():
    full_setup_from_nothing(_local_tpr(), ALPHA_DOMAIN, 3, True)


def bump_v(i=2):
    vns = _last_vns()
    vns[i] += 1
    for j in range(i + 1, 3):
        vns[j] = 0
    next_v = f"v{vns[0]}.{vns[1]}.{vns[2]}"
    v_const_ts = "src/lib/v_constants.ts"
    const_v_txt = f"""export const LAST_MOD = '{dt.date.today().isoformat()}';
export const VERSION = '{next_v}';
"""
    Path(v_const_ts).write_text(const_v_txt)
    pack_json = Path("package.json")
    ptxt = re.sub(
        r'version": "\d+\.\d+\.\d+', f'version": "{next_v[1:]}', pack_json.read_text()
    )
    pack_json.write_text(ptxt)
    subprocess.call(["git", "add", v_const_ts, pack_json.as_posix()])
    subprocess.call(["git", "commit", "-m", f"{next_v} consts"])
    subprocess.call(["git", "tag", next_v])
    subprocess.call(["git", "push", "origin", "tag", next_v])


def rolling_restart_live_fe():
    get_running_tpr(True).rolling_restart_live_fe()


def bump_v_minor():
    bump_v(1)


def promote_alpha_to_live():
    alpha_inst = get_running_inst(False)
    assert alpha_inst is not None
    old_live_inst = get_running_inst(True)
    tpr = get_tpr(alpha_inst)
    _handoff_db_to(tpr)
    # The box changes domain: every ops step re-renders for live, then the
    # frontend is rebuilt for it (update_fe pulls and rewrites .env first).
    apply_ops(tpr, BoxSpec(LIVE_DOMAIN, LARGE_FE_PROCS, tpr.box_spec().backend))
    tpr.update_fe()
    time.sleep(10)
    associate_id(alpha_inst, True)
    time.sleep(5)
    get_running_tpr(True).refresh_certs(FW_DOMAIN)
    _post_flip_db_catchup(old_live_inst)


def _post_flip_db_catchup(old_live_inst):
    # Events written to the old live box between the pre-flip catch-up and the
    # EIP flip. The old box stays up on a fresh ephemeral IP until kill_dangling.
    if old_live_inst is None:
        return
    try:
        old_live_inst.reload()
        get_tpr(old_live_inst).merge_db_from()
        get_running_tpr(True).merge_db_to()
    except Exception as e:
        print(
            f"post-flip DB catch-up failed ({e}); before kill_dangling, "
            "merge_db_from the old box manually via its new public IP"
        )


def associate_id(inst, live: bool):
    ipa = live_ip_alloc() if live else alpha_ip_alloc()
    ec2c().associate_address(InstanceId=inst.id, AllocationId=ipa.alloc_id)
    inst.reload()
    return inst


def tryfloat(s):
    try:
        return float(s)
    except Exception:
        return float("nan")


def _local_tpr():
    return Transper(SSHrer("127.0.0.1", "ubuntu", reset=True, port=2223))


def _last_vns():
    tag_str = subprocess.check_output(
        ["git", "describe", "--tags", "--abbrev=0"]
    ).decode()
    return _parse_v(tag_str)


def _parse_v(tag_str):
    return list(map(int, re.findall(r"^v(\d+)\.(\d+)\.(\d+)$", tag_str)[0]))


def ship_alpha() -> None:
    """Fresh large alpha box + smoke checks (recalc artifacts must be pushed)."""
    from pyscripts.recalc import assert_released

    assert_released()
    _assert_release_tree()
    new_large_alpha()
    smoke(live=False)
    print("alpha up — validate by hand, then `make promote`")


def promote() -> None:
    """Flip alpha to live + smoke checks (gated on the release report)."""
    from pyscripts.release_report import assert_report_documents

    _assert_release_tree()
    alpha = get_running_tpr(False)
    alpha.assert_backend_owns_port()
    specs = _check_json(f"https://{ALPHA_BACKEND}/v1/specs", "alpha specs")
    assert_report_documents(specs.get("version", ""))
    promote_alpha_to_live()
    smoke(live=True)
    print(
        "promoted — the old live box keeps running (DB safety net); "
        "once satisfied, run `make kill_dangling`"
    )


def smoke(live: bool) -> None:
    """FE + BE reachable, serving the documented release's real data;
    per-FE-worker memory sane."""
    from pyscripts.recalc import documented_release

    fe = LIVE_DOMAIN if live else ALPHA_DOMAIN
    be = LIVE_BACKEND if live else ALPHA_BACKEND
    auth = None if live else alpha_login()
    _check_ok(f"https://{fe}/", "frontend root", SMOKE_BOOT_S, auth=auth)
    specs_resp = _check_json(f"https://{be}/v1/specs", "specs", SMOKE_BOOT_S)
    documented_release(specs_resp.get("version", ""))
    rt = next(iter(TREE_SPECS["specs"]))
    rows = _check_json(f"https://{be}/v1/slice/{rt}/0/2", f"slice {rt}")["rows"]
    sid = quote_plus(rows[0]["semanticId"])
    tree = _check_json(f"https://{be}/v1/trees/{rt}/{sid}?tid=0", f"tree {rt}/{sid}")
    if not tree:
        raise SystemExit("smoke: tree response empty")
    _check_mcp(f"https://{be}/mcp")
    tpr = get_running_tpr(live)
    tpr.assert_backend_owns_port()
    print(tpr.get_fe_memory_df().to_string())
    print(f"smoke checks passed for {fe}")


def _check_ok(
    url: str,
    desc: str,
    wait_s: int = 0,
    *,
    method: str = "GET",
    json: dict | None = None,
    headers: dict[str, str] | None = None,
    auth: tuple[str, str] | None = None,
    accept: Callable[[requests.Response], bool] = lambda r: r.ok,
) -> requests.Response:
    deadline = time.monotonic() + wait_s
    while True:
        try:
            r = requests.request(
                method, url, json=json, headers=headers, auth=auth, timeout=300
            )
            if accept(r):
                print(f"smoke: {desc} ok")
                return r
            status = f"{r.status_code} {r.text[:200]}" if json else r.status_code
        except requests.RequestException as e:
            status = type(e).__name__
        if time.monotonic() >= deadline:
            raise SystemExit(f"smoke: {desc} → {status} ({url})")
        print(f"smoke: {desc} → {status}, still coming up")
        time.sleep(SMOKE_POLL_S)


def _check_json(url: str, desc: str, wait_s: int = 0):
    return _check_ok(url, desc, wait_s).json()


def check_mcp(*, live: bool = False) -> None:
    """One `initialize` against the public MCP endpoint."""
    _check_mcp(f"https://{LIVE_BACKEND if live else ALPHA_BACKEND}/mcp")


def _check_mcp(url: str) -> None:
    """The hosted MCP server answers `initialize` through the proxy: it is up
    and its host guard admits the forwarded Host header (421 otherwise)."""
    init = {
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-06-18",
            "capabilities": {},
            "clientInfo": {"name": "rankless-smoke", "version": "0"},
        },
    }
    r = _check_ok(
        url,
        "mcp initialize",
        method="POST",
        json=init,
        headers={"Accept": "application/json, text/event-stream"},
        accept=lambda r: r.ok and "serverInfo" in r.text,
    )
    if sid := r.headers.get("mcp-session-id"):
        requests.delete(url, headers={"mcp-session-id": sid}, timeout=30)


def listeners(ss_output: str, port: int) -> list[tuple[str, str]]:
    """(local address, owning process) per listening socket on `port`, from
    `ss -lntpH` output; the process is '' when ss shows no owner."""
    rows = []
    for line in ss_output.splitlines():
        cols = line.split()
        if len(cols) < 4 or not cols[3].endswith(f":{port}"):
            continue
        owner = re.search(r'users:\(\("([^"]+)"', line)
        rows.append((cols[3], owner.group(1) if owner else ""))
    return rows


def _assert_release_tree():
    """What ship/promote may run from: the host holding the real user DB (a dev
    checkout carries the mega_test fixture: events, no users — and this DB is what
    gets pushed toward production), with no catch-up script left in the tree (a
    release never carries one; the running boxes already applied it, and a fresh
    box takes its schema from this host's DB)."""
    db = LOCAL_REPO / paths.DB_REL
    if userdb.user_count(str(db)) == 0:
        raise SystemExit(
            f"{db} holds no users — run this on the host that holds the user DB "
            "(the one that drove the release), not a dev checkout"
        )
    if pending := migration_scripts.module_names():
        raise SystemExit(
            f"migration_scripts/ still holds {pending} — run them on this host's DB, "
            "delete them, commit; the boxes applied them at their code deploy"
        )


def primitives() -> list[str]:
    """Public zero-required-arg functions here — the CLI-dispatchable set."""
    return sorted(
        n
        for n, f in globals().items()
        if inspect.isfunction(f)
        and f.__module__ == __name__
        and not n.startswith("_")
        and n != "primitives"
        and all(
            p.default is not p.empty for p in inspect.signature(f).parameters.values()
        )
    )


_dispatcher = Dispatcher("pyscripts deploy", {n: globals()[n] for n in primitives()})
