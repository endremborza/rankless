import base64
import hashlib
import re
import sqlite3
from pathlib import Path
from types import SimpleNamespace

import pytest

from pyscripts import deploy, migration_scripts, muwo, paths, services, userdb
from pyscripts.fleet import manifest
from pyscripts.fleet.remote import Host
from wire.rankless_server.consts import PORT

SS_TUNNEL = (
    f'LISTEN 0 128 127.0.0.1:{PORT} 0.0.0.0:* users:(("sshd",pid=1201,fd=9))\n'
    f'LISTEN 0 128 [::1]:{PORT} [::]:* users:(("sshd",pid=1201,fd=8))\n'
)
SS_OWN = f'LISTEN 0 4096 127.0.0.1:{PORT} 0.0.0.0:* users:(("{deploy.BACKEND_PROCESS}",pid=2210,fd=12))\n'


def _box(ss_output: str):
    return SimpleNamespace(
        ssh=SimpleNamespace(run=lambda comm: ss_output, full_host="ubuntu@box")
    )


def test_listeners_name_the_socket_owner() -> None:
    assert deploy.listeners(SS_TUNNEL, PORT) == [
        (f"127.0.0.1:{PORT}", "sshd"),
        (f"[::1]:{PORT}", "sshd"),
    ]
    assert deploy.listeners(SS_OWN, PORT) == [
        (f"127.0.0.1:{PORT}", deploy.BACKEND_PROCESS)
    ]
    assert deploy.listeners(SS_OWN, PORT + 1) == []
    assert deploy.listeners(f"LISTEN 0 128 127.0.0.1:{PORT} 0.0.0.0:*\n", PORT) == [
        (f"127.0.0.1:{PORT}", "")
    ]


def test_backend_port_gate_rejects_a_tunnel_and_an_empty_port() -> None:
    deploy.Transper.assert_backend_owns_port(_box(SS_OWN))
    with pytest.raises(SystemExit, match="sshd"):
        deploy.Transper.assert_backend_owns_port(_box(SS_TUNNEL))
    with pytest.raises(SystemExit, match="nobody"):
        deploy.Transper.assert_backend_owns_port(_box(""))


def test_push_data_is_the_fleet_definition() -> None:
    calls = []

    def rsync(src, dst, excludes=(), delete=False):
        calls.append((src, dst, tuple(excludes), delete))

    manifest.push_data(rsync, "/oa", "box:/data")
    assert calls == [
        ("/oa/", "box:/data/", manifest.PUSH_EXCLUDES, True),
        ("/oa/cache/", "box:/data/cache/", (), False),
    ]
    # the digest set ships whole: ledger + stamp ride along, per-box dirs stay put
    assert paths.USER_LEDGER_DIR not in manifest.PUSH_EXCLUDES
    assert manifest.STAMP_NAME not in manifest.PUSH_EXCLUDES
    assert "cache" in manifest.PUSH_EXCLUDES


def test_a_box_gets_the_search_library_before_it_builds_the_backend() -> None:
    calls = []
    box = SimpleNamespace(
        deploy_dir="/home/u/rankless-deploy/",
        _rsync_dir=lambda src, dst: calls.append(("push", src, dst)),
        _depcomm=lambda comm: calls.append(("run", comm)),
    )
    deploy.Transper.build_rs(box)
    lib = muwo.lib_dir()
    assert calls[0] == (
        "push",
        f"{lib}/",
        f"/home/u/rankless-deploy/{lib.relative_to(muwo.REPO)}/",
    )
    assert [c[0] for c in calls] == ["push", "run"]


def test_push_peak_is_the_largest_pushed_file(tmp_path: Path) -> None:
    local = Host("t", None)
    assert manifest.largest_file(local, str(tmp_path)) == 0
    for rel, size in [("a1/names", 3), ("top.bin", 10), ("cache/x/resp", 100)]:
        p = tmp_path / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_bytes(b"\0" * size)
    # the per-box cache is seeded additively, never replaced: it is not the peak
    assert manifest.largest_file(local, str(tmp_path)) == 10


def test_migration_scripts_are_enumerated_in_order() -> None:
    names = migration_scripts.module_names()
    assert names == sorted(names) and "__init__" not in names
    for name in names:
        assert (Path(migration_scripts.__file__).parent / f"{name}.py").exists()


def test_run_migrations_runs_each_script_once_a_db_exists() -> None:
    ran: list[str] = []
    box = SimpleNamespace(
        ssh=SimpleNamespace(remote_exists=lambda p: False),
        deploy_dir="/home/ubuntu/rankless-deploy",
        venv_python="/venv/bin/python",
        _depcomm=ran.append,
    )
    deploy.Transper.run_migrations(box)
    assert ran == []
    box.ssh.remote_exists = lambda p: True
    deploy.Transper.run_migrations(box)
    assert ran == [
        f"/venv/bin/python -m pyscripts.migration_scripts.{n}"
        for n in migration_scripts.module_names()
    ]


def test_release_tree_gate(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(deploy, "LOCAL_REPO", tmp_path)
    with pytest.raises(SystemExit, match="holds no users"):
        deploy._assert_release_tree()
    db = tmp_path / deploy.paths.DB_REL
    db.parent.mkdir(parents=True)
    con = sqlite3.connect(db)
    con.execute("CREATE TABLE users (orcid TEXT)")
    con.execute("INSERT INTO users VALUES ('a')")
    con.commit()
    con.close()
    monkeypatch.setattr(migration_scripts, "module_names", lambda: ["add_x"])
    with pytest.raises(SystemExit, match="add_x"):
        deploy._assert_release_tree()
    monkeypatch.setattr(migration_scripts, "module_names", list)
    deploy._assert_release_tree()


def test_user_count(tmp_path: Path) -> None:
    db = tmp_path / "u.sqlite"
    assert userdb.user_count(str(db)) == 0
    assert not db.exists()
    con = sqlite3.connect(db)
    con.execute("CREATE TABLE users (orcid TEXT)")
    con.commit()
    assert userdb.user_count(str(db)) == 0
    con.executemany("INSERT INTO users VALUES (?)", [("a",), ("b",)])
    con.commit()
    con.close()
    assert userdb.user_count(str(db)) == 2


def test_the_routed_frontend_ports_are_read_back_from_the_upstreams() -> None:
    sent = []
    box = SimpleNamespace(_send_nginx_conf=lambda txt, _: sent.append(txt))
    deploy.Transper.nginx_add_upstreams(box, [deploy.UpstreamConf([4200, 4201])])
    assert deploy.routed_fe_ports(sent[0]) == [4200, 4201]


def test_nginx_conf_keys_on_the_visitor_and_caps_renders() -> None:
    conf = deploy.render_nginx_conf(
        "server_name www.x;", "server_name api.x;", "www.x", "/c/be", "/c/fe"
    )
    for line in [
        "set_real_ip_from 104.16.0.0/13;",
        "set_real_ip_from 2606:4700::/32;",
        "real_ip_header CF-Connecting-IP;",
        f"limit_req_zone $binary_remote_addr zone=pagelimit:10m rate={deploy.PAGE_RATE};",
        f"limit_req_zone $binary_remote_addr zone=apilimit:10m rate={services.API_RATE};",
        "limit_conn_zone $binary_remote_addr zone=pageconn:10m;",
        "limit_conn_zone $server_name zone=pageload:1m;",
        f"limit_req zone=pagelimit burst={deploy.PAGE_BURST} nodelay;",
        f"limit_conn pageconn {deploy.PAGE_CONN_PER_CLIENT};",
        f"limit_conn pageload {deploy.PAGE_CONN_TOTAL};",
        "limit_conn_status 503;",
        f"proxy_read_timeout {deploy.PAGE_READ_TIMEOUT};",
        "proxy_next_upstream error invalid_header;",
        f"proxy_next_upstream_tries {deploy.PAGE_UPSTREAM_TRIES};",
        f"limit_req zone=apilimit burst={services.API_BURST} nodelay;",
        "add_header Access-Control-Allow-Origin * always;",
        '"~MSIE [5-9]\\." 1;',
    ]:
        assert line in conf, line
    assert "access_log" not in conf
    assert "baselimit" not in conf
    assert "$login_" not in conf
    # hashed assets are cached and never draw on the page budget
    assets = conf[
        conf.index("location ^~ /_app/immutable/ {") : conf.index("location / {")
    ]
    assert "proxy_cache fe-cache;" in assets and "limit_" not in assets
    # a slow worker is retried, never marked dead; the single backend keeps the default
    assert list(deploy.UpstreamConf([4200, 4201]).fe_servers()) == [
        "server 127.0.0.1:4200 max_fails=0;",
        "server 127.0.0.1:4201 max_fails=0;",
    ]
    assert deploy.UpstreamConf([4200]).be_server() == f"server 127.0.0.1:{PORT};"


def test_private_conf_gates_the_frontend_and_turns_crawlers_away() -> None:
    args = ("server_name www.x;", "server_name api.x;", "www.x", "/c/be", "/c/fe")
    public = deploy.render_nginx_conf(*args)
    assert "auth_basic" not in public and "robots.txt" not in public
    site = deploy.PrivateSite("alice:s>>>3cret", "10.0.0.1")  # its base64 has a "+"
    conf = deploy.render_nginx_conf(*args, site)
    fe, be = conf.split("server_name api.x;")[0], conf.split("server_name api.x;")[1]
    for line in [
        f"auth_basic_user_file {deploy.ALPHA_HTPASSWD};",
        "allow 10.0.0.1;",
        f"return 401 '{deploy.ALPHA_NOTE}';",
    ]:
        assert line in fe, line
    assert deploy.LIVE_DOMAIN in deploy.ALPHA_NOTE
    assert "'" not in deploy.ALPHA_NOTE and "$" not in deploy.ALPHA_NOTE
    assert "auth_basic" not in be and "deny all" not in be
    # the whole header lifts the limits, not the unverified user name in it
    signed_in = "Basic " + base64.b64encode(site.login.encode()).decode()
    _, load_test = deploy.LOADTEST_HEADER
    [visitor] = re.findall(r'"~(.*)" "";', conf)
    [box] = re.findall(r'"~(.*Basic.*)" 1;', conf)
    assert re.search(visitor, signed_in) and re.search(box, f"{load_test} {signed_in}")
    for other in (signed_in.swapcase(), signed_in + "x", "Basic"):
        assert not re.search(visitor, other)
    assert conf.count("$binary_remote_addr") == 1
    assert "limit_req_zone $login_limit_key zone=pagelimit" in conf
    assert "limit_conn_zone $login_global_key zone=pageload" in conf
    assert "proxy_no_cache $login_skip_cache;" in conf
    for block in (fe, be):
        assert 'return 200 "User-agent: *\\nDisallow: /\\n";' in block


def test_htpasswd_line_is_salted_sha1() -> None:
    user, hashed = deploy.htpasswd_line("alice:s3cret:x").rstrip("\n").split(":", 1)
    raw = base64.b64decode(hashed.removeprefix("{SSHA}"))
    digest, salt = raw[:20], raw[20:]
    assert user == "alice"
    assert hashlib.sha1(b"s3cret:x" + salt).digest() == digest


def test_ops_plan_is_ordered_and_gated_on_the_spec() -> None:
    names = [s.name for s in deploy.OPS_STEPS]
    assert names.index("fe_units") < names.index("site")  # site reads the FE domain
    assert names.index("certs") < names.index("site")  # site conf names the cert files
    assert names.index("python_env") < names.index("mcp_units")
    full = deploy.BoxSpec("www.x", 12, backend=True)
    small = deploy.BoxSpec("alpha.x", 2, backend=False)
    assert dict((s.name, ok) for s, ok in deploy.ops_plan(full))["backend_unit"]
    assert not dict((s.name, ok) for s, ok in deploy.ops_plan(small))["backend_unit"]
    assert [s.name for s, _ in deploy.ops_plan(full, "site")] == ["site"]
    with pytest.raises(SystemExit, match="unknown ops step"):
        deploy.ops_plan(full, "nope")


def test_apply_ops_explains_without_touching_the_box(capsys) -> None:
    class Untouchable:
        def __getattr__(self, name):
            raise AssertionError(f"explain touched the box: {name}")

    spec = deploy.BoxSpec("alpha.x", 2, backend=False)
    deploy.apply_ops(Untouchable(), spec, explain=True)
    out = capsys.readouterr().out.splitlines()
    assert len(out) == len(deploy.OPS_STEPS)
    assert any(line.startswith("skip backend_unit") for line in out)
    assert all(line.startswith(("ops ", "skip ")) for line in out)


def test_apply_ops_runs_the_applicable_steps_in_order() -> None:
    calls: list[str] = []
    steps = [
        deploy.BoxStep("a", "", lambda t, s: calls.append("a")),
        deploy.BoxStep("b", "", lambda t, s: calls.append("b"), when=lambda s: False),
        deploy.BoxStep("c", "", lambda t, s: calls.append("c")),
    ]
    spec = deploy.BoxSpec("alpha.x", 2, backend=False)
    orig = deploy.OPS_STEPS
    deploy.OPS_STEPS = steps
    try:
        deploy.apply_ops(None, spec)
        assert calls == ["a", "c"]
        deploy.apply_ops(None, spec, only="c")
        assert calls == ["a", "c", "c"]
    finally:
        deploy.OPS_STEPS = orig
