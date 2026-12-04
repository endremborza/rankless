"""End-to-end integration test, riding the real release path.

Flow
────
1. make nuke, then the refresh-data release stage with --from-snapshot
   --no-db-pull (nuke removed $OA_ROOT and the sqlite DB): to-csv → filter →
   scoped ladder force → stamp → lib data → restart backend → showcase.
2. Wait for the backend, start the SvelteKit dev server (bun run dev).
3. Playwright pre-pipeline: login, disown a paper, merge two papers, claim a
   paper by DOI and accept the claim, verify pending state.
4. refresh-data --no-db-pull (re-exports ledger → filter → forced ladder →
   stamp → restart), wait for backend.
5. Playwright post-pipeline: verify applied events (incl. the claim) + the
   pinned owner's restored oeuvre on the author page.
6. The Playwright suite (`playwright.config.ts`: every spec but the ledger's,
   on its own production build against a scratch user DB).
7. Tree bench (`pyscripts/tree_bench.py`): every warm tree of the rebuilt root,
   built cold one at a time by a trees-only backend, into logs/tree-bench/; the
   run is what `tree-bench compare` holds against another build's.

A failed Playwright phase is recorded and the run goes on; any other failure
stops it. Each phase's wall time goes into docs/mega-test-last-run.md on every
run, pass or fail.

With --coverage the run measures coverage instead of time: the Playwright
phases run against an instrumented `rankless-server` (built into its own
target dir before each start against the data of that moment, run here in
place of the backend unit) and collect the browser's coverage; step 7 is skipped, and the record goes to
docs/mega-test-coverage-last-run.md with the reports under coverage-mega/.

Usage
─────
    uv run -m pyscripts.mega_test [--coverage]
"""

import argparse
import json
import os
import shutil
import signal
import socket
import subprocess
import sys
import time
import urllib.request
from collections.abc import Callable, Iterator
from contextlib import contextmanager, nullcontext
from dataclasses import dataclass, field
from datetime import datetime
from functools import cache
from pathlib import Path

from wire.rankless_rs.user_ledger import FORCED_WORKS

from . import paths, services, tree_bench
from .deploy import be_service_name
from .dev._common import FRONTEND_PORT, TEST_ORCID
from .server_ops import DEFAULT_BE_ADDR, DEFAULT_BINARY, ServerConfig, ServerProcess

BASE_URL = f"http://localhost:{FRONTEND_PORT}"
BE_URL = f"{DEFAULT_BE_ADDR}/v1"
REPO_ROOT = Path(__file__).parent.parent
LOG_DIR = REPO_ROOT / "logs"
DEV_SERVER_LOG = LOG_DIR / "dev-server.log"
LEDGER_CONFIG = "playwright.ledger.config.ts"
RUN_RECORD = REPO_ROOT / "docs" / "mega-test-last-run.md"
COVERAGE_RECORD = REPO_ROOT / "docs" / "mega-test-coverage-last-run.md"

COVERAGE_DIR = REPO_ROOT / "coverage-mega"
SVELTE_COVERAGE = COVERAGE_DIR / "svelte"
RUST_COVERAGE = COVERAGE_DIR / "rust"
PROFRAW_DIR = RUST_COVERAGE / "profraw"
COVERAGE_TARGET = REPO_ROOT / "target" / "instrumented"
# Release optimisation without LTO, so the instrumented build stays quick to link.
COVERAGE_PROFILE = "profiling"
COVERAGE_BACKEND_LOG = LOG_DIR / "mega-coverage-backend.log"
# Dependencies, the standard library and the generated dmove entities.
IGNORED_SOURCES = r"/\.cargo/|/\.rustup/|^/rustc/|/src/gen/"


@dataclass
class Run:
    phases: list[tuple[str, float]] = field(default_factory=list)
    failures: list[str] = field(default_factory=list)

    @contextmanager
    def phase(self, name: str) -> Iterator[None]:
        start = time.monotonic()
        try:
            yield
        finally:
            elapsed = time.monotonic() - start
            self.phases.append((name, elapsed))
            print(f"\n[{name}] {_fmt_duration(elapsed)}", flush=True)

    def playwright(self, name: str, args: list[str], env: dict[str, str]) -> None:
        with self.phase(name):
            cmd = ["npx", "playwright", "test", *args, "--reporter", "line"]
            print(f"\n>>> {' '.join(cmd)}", flush=True)
            rc = subprocess.run(
                cmd, cwd=REPO_ROOT, env={**os.environ, **env}
            ).returncode
        if rc != 0:
            self.failures.append(f"{name} exited {rc}")
            print(f"\n[FAIL] {name} exited {rc}", flush=True)

    def timings(self) -> str:
        return " · ".join(f"{n} {_fmt_duration(s)}" for n, s in self.phases)


def _run(
    cmd: str | list[str], *, check: bool = True, **kw
) -> subprocess.CompletedProcess:
    if isinstance(cmd, str):
        cmd = cmd.split()
    print(f"\n>>> {' '.join(cmd)}", flush=True)
    return subprocess.run(cmd, check=check, cwd=REPO_ROOT, **kw)


def _tail(path: Path, n: int = 40) -> str:
    try:
        lines = path.read_text(errors="replace").splitlines()
        return "\n".join(lines[-n:])
    except Exception as e:
        return f"(could not read {path}: {e})"


def _port_in_use(port: int) -> bool:
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as s:
        return s.connect_ex(("127.0.0.1", port)) == 0


def _wait_http(
    url: str,
    timeout: int = 120,
    interval: float = 2.0,
    dead_check: "Callable[[], bool] | None" = None,
) -> bool:
    deadline = time.monotonic() + timeout
    while time.monotonic() < deadline:
        try:
            with urllib.request.urlopen(url, timeout=3):
                return True
        except Exception:
            pass
        if dead_check is not None and not dead_check():
            return False
        time.sleep(interval)
    return False


def _start_dev_server() -> subprocess.Popen:
    if _port_in_use(FRONTEND_PORT):
        sys.exit(
            f"Port {FRONTEND_PORT} already in use before starting dev server. "
            "Kill the existing process and retry."
        )

    LOG_DIR.mkdir(exist_ok=True)
    log_fh = DEV_SERVER_LOG.open("wb")
    env = {**os.environ, "NODE_ENV": "development", "ADMIN_ORCIDS": TEST_ORCID}
    proc = subprocess.Popen(
        ["bun", "run", "dev", "--port", str(FRONTEND_PORT)],
        cwd=REPO_ROOT,
        env=env,
        stdout=log_fh,
        stderr=subprocess.STDOUT,
    )
    print(
        f"Dev server PID {proc.pid} started (log: {DEV_SERVER_LOG}), "
        f"waiting for {BASE_URL} …",
        flush=True,
    )

    def alive() -> bool:
        return proc.poll() is None

    ready = _wait_http(BASE_URL, dead_check=alive)

    log_fh.flush()
    log_fh.close()

    if not ready:
        rc = proc.poll()
        proc.kill()
        tail = _tail(DEV_SERVER_LOG)
        if rc is not None:
            sys.exit(
                f"Dev server (PID {proc.pid}) exited early with code {rc}.\n"
                f"--- last lines of {DEV_SERVER_LOG} ---\n{tail}"
            )
        sys.exit(
            f"Dev server did not come up within 120 s at {BASE_URL}.\n"
            f"--- last lines of {DEV_SERVER_LOG} ---\n{tail}"
        )

    print("Dev server ready.", flush=True)
    return proc


def _wait_backend(timeout: int = 180) -> None:
    # The backend has no /health route; /tops is a cheap always-present endpoint
    # that only answers once the server has finished loading its data.
    url = f"{BE_URL}/tops"
    print(f"Waiting for backend at {url} …", flush=True)
    if not _wait_http(url, timeout=timeout):
        try:
            log = subprocess.check_output(
                ["journalctl", "--user", "-n", "50", "-u", be_service_name],
                text=True,
            )
        except Exception:
            log = "(could not read journalctl)"
        sys.exit(
            f"Backend did not come up in time after restart.\n"
            f"--- journalctl (last 50 lines) ---\n{log}"
        )
    print("Backend ready.", flush=True)


def _ledger_args(grep: str) -> list[str]:
    return ["--config", LEDGER_CONFIG, "--grep", grep]


def _refresh_data(*flags: str) -> None:
    _run(["uv", "run", "-m", "pyscripts", "recalc", "refresh-data", *flags])


def _assert_release_record() -> None:
    """Served version ↔ release manifest ↔ what the run actually did."""
    from .recalc import documented_release

    with urllib.request.urlopen(f"{BE_URL}/specs", timeout=10) as resp:
        served = json.load(resp)["version"]
    rel = documented_release(served)

    works = rel["filter_counts"]["10"]["works"]["kept"]
    assert works > 0, "filter_counts: no works survived step 10"
    # the pre-pipeline Playwright run drove a disown, a paper merge and a claim
    assert rel["applied"].get("disown_paper", 0) >= 1, rel["applied"]
    assert rel["applied"].get("merge_papers", 0) >= 1, rel["applied"]
    assert rel["applied"].get("claim_paper", 0) >= 1, rel["applied"]
    assert rel["ledger"].get("site"), rel["ledger"]

    sidecar_path = Path(os.environ["OA_ROOT"]) / paths.USER_LEDGER_DIR / FORCED_WORKS
    assert sidecar_path.exists(), f"forced-works sidecar missing: {sidecar_path}"
    forced = json.loads(sidecar_path.read_text())
    assert rel["forced_works"]["cohort"] == forced["cohort"], (
        rel["forced_works"],
        forced,
    )

    from .release_report import ASSET_PATH

    report = json.loads(ASSET_PATH.read_text())
    assert report["run_id"] == rel["run_id"], (report["run_id"], rel["run_id"])
    assert report["restored"] is not None, "report must carry the restored aggregates"
    print(
        f"[OK] release record chain: {rel['run_id']} (works kept: {works})", flush=True
    )


def _bench_trees() -> str:
    """Bench the rebuilt root's warm trees; returns the run record's summary."""
    label = f"mega-{datetime.now():%Y%m%d-%H%M}"
    out = tree_bench.run(
        binary=str(REPO_ROOT / DEFAULT_BINARY),
        root=os.environ["OA_ROOT"],
        label=label,
        trees_only=True,
    )
    rec = json.loads((out / tree_bench.RECORD).read_text())
    gb = tree_bench.GB_KB
    trees = rec["trees"]
    return (
        f"{len(trees)} trees in {sum(t['wall_s'] for t in trees):.0f} s, "
        f"largest peak {max(t['peak_kb'] for t in trees) / gb:.2f} GB; resident at startup "
        f"{rec['full_startup']['rss_kb'] / gb:.2f} GB full, {rec['startup']['rss_kb'] / gb:.2f} GB "
        f"trees-only (`tree-bench compare <base> {label}`)"
    )


def _build_instrumented_server() -> None:
    # --config appends to the rustflags .cargo/config.toml sets, where RUSTFLAGS would replace them;
    # an explicit --target keeps them off build scripts and proc macros, which run at build time.
    _run(
        [
            "cargo",
            "build",
            "-p",
            "rankless-server",
            "--profile",
            COVERAGE_PROFILE,
            "--target",
            _rustc("host-tuple"),
            "--config",
            'build.rustflags=["-C", "instrument-coverage"]',
        ],
        env={**os.environ, "CARGO_TARGET_DIR": str(COVERAGE_TARGET)},
    )


@contextmanager
def _instrumented_backend(run: Run) -> Iterator[None]:
    """The instrumented server in the backend unit's place; SIGINT lets it write
    its profile, and the unit is back up afterwards. Built afresh each time, since
    the entity sizes in `gen/` are compiled in and a refresh changes them; each
    build is kept, as its profile maps only onto it."""
    with run.phase("instrumented build"):
        _build_instrumented_server()
        build = RUST_COVERAGE / f"{DEFAULT_BINARY.name}-{len(_instrumented_builds())}"
        target = COVERAGE_TARGET / _rustc("host-tuple") / COVERAGE_PROFILE
        shutil.copy2(target / DEFAULT_BINARY.name, build)
    services.systemctl("stop", services.BACKEND_UNIT)
    server = ServerProcess(
        ServerConfig(
            data_root=Path(os.environ["OA_ROOT"]),
            binary=build,
            env={"LLVM_PROFILE_FILE": str(PROFRAW_DIR / "server-%p-%m.profraw")},
        )
    )
    server.start(COVERAGE_BACKEND_LOG)
    try:
        server.wait_ready()
        yield
    finally:
        server.stop(signal.SIGINT)
        services.systemctl("start", services.BACKEND_UNIT)


def _instrumented_builds() -> list[Path]:
    return sorted(RUST_COVERAGE.glob(f"{DEFAULT_BINARY.name}-*"))


@cache
def _rustc(what: str) -> str:
    return subprocess.check_output(
        ["rustc", "--print", what], text=True, cwd=REPO_ROOT
    ).strip()


def _llvm_tool(name: str) -> str:
    """A tool of the toolchain's llvm-tools component."""
    sysroot, host = _rustc("sysroot"), _rustc("host-tuple")
    return str(Path(sysroot) / "lib" / "rustlib" / host / "bin" / name)


def _rust_report() -> str:
    """HTML under coverage-mega/rust/html; returns the line coverage, per crate."""
    profdata = RUST_COVERAGE / "server.profdata"
    profraws = sorted(str(p) for p in PROFRAW_DIR.glob("*.profraw"))
    assert profraws, f"the instrumented server wrote no profile into {PROFRAW_DIR}"
    _run(
        [
            _llvm_tool("llvm-profdata"),
            "merge",
            "-sparse",
            *profraws,
            "-o",
            str(profdata),
        ]
    )
    cov = _llvm_tool("llvm-cov")
    first, *rest = _instrumented_builds()
    common = [
        str(first),
        *(f"-object={b}" for b in rest),
        f"-instr-profile={profdata}",
        f"-ignore-filename-regex={IGNORED_SOURCES}",
    ]
    _run(
        [cov, "show", *common, "-format=html", f"-output-dir={RUST_COVERAGE / 'html'}"]
    )
    export = json.loads(
        subprocess.check_output([cov, "export", *common, "-summary-only"], text=True)
    )["data"][0]
    crates: dict[str, tuple[int, int]] = {}
    for f in export["files"]:
        crate = Path(f["filename"]).resolve().relative_to(REPO_ROOT.resolve()).parts[0]
        covered, count = crates.get(crate, (0, 0))
        lines = f["summary"]["lines"]
        crates[crate] = (covered + lines["covered"], count + lines["count"])
    total = export["totals"]["lines"]
    per_crate = ", ".join(
        f"{c} {cov / n:.1%}" for c, (cov, n) in sorted(crates.items()) if n
    )
    return f"{total['percent']:.1f}% of {total['count']:,} lines ({per_crate})"


def _svelte_report(env: dict[str, str]) -> str:
    """HTML under coverage-mega/svelte; returns its totals."""
    _run(["bun", "tests/coverage/report.ts"], env={**os.environ, **env})
    summary = json.loads((SVELTE_COVERAGE / "summary.json").read_text())
    kinds = ("lines", "functions", "branches")
    return (
        ", ".join(f"{k} {summary[k]['pct']}%" for k in kinds) + " (browser-side code)"
    )


def _fmt_duration(elapsed: float) -> str:
    minutes, seconds = divmod(int(elapsed), 60)
    return f"{minutes}m {seconds}s" if minutes else f"{seconds}s"


def _write_record(path: Path, title: str, fields: dict[str, str]) -> None:
    stamp = datetime.now().astimezone().strftime("%Y-%m-%d %H:%M:%S %Z")
    body = "".join(f"- **{k}:** {v}\n" for k, v in {"When": stamp, **fields}.items())
    path.write_text(f"# {title}\n\n{body}")
    print(f"Run record written to {path}", flush=True)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument(
        "--coverage", action="store_true", help="measure coverage, not time"
    )
    coverage = parser.parse_args().coverage

    start_time = time.monotonic()
    run = Run()
    outcome, detail = "FAILED", "did not complete"
    results: dict[str, str] = {}
    env = {"COVERAGE": str(SVELTE_COVERAGE)} if coverage else {}
    backend = (lambda: _instrumented_backend(run)) if coverage else nullcontext
    dev_server: "subprocess.Popen | None" = None
    try:
        with run.phase("rebuild"):
            _run(["make", "nuke"])
            _refresh_data("--from-snapshot", "--no-db-pull")
            _wait_backend()
        if coverage:
            shutil.rmtree(COVERAGE_DIR, ignore_errors=True)
            PROFRAW_DIR.mkdir(parents=True)

        dev_server = _start_dev_server()
        with backend():
            run.playwright("ledger pre", _ledger_args("pre-pipeline"), env)

        with run.phase("refresh"):
            _refresh_data("--no-db-pull")
            _wait_backend()
            _assert_release_record()

        with backend():
            run.playwright("ledger post", _ledger_args("post-pipeline"), env)
            run.playwright("suite", [], env)

        if coverage:
            with run.phase("report"):
                results["Rust"] = _rust_report()
                results["Svelte"] = _svelte_report(env)
        else:
            with run.phase("tree bench"):
                results["Tree bench"] = _bench_trees()
        if run.failures:
            detail = f"failed: {'; '.join(run.failures)}"
        else:
            outcome, detail = "PASSED", "every phase green"
        print(f"\n[{outcome}] mega-test: {detail}", flush=True)
    except BaseException as e:
        detail = f"{type(e).__name__}: {e}".strip()
        raise
    finally:
        elapsed = time.monotonic() - start_time
        if dev_server is not None:
            dev_server.send_signal(signal.SIGTERM)
            try:
                dev_server.wait(timeout=10)
            except subprocess.TimeoutExpired:
                dev_server.kill()
        _write_record(
            COVERAGE_RECORD if coverage else RUN_RECORD,
            "Mega-test with coverage — last run"
            if coverage
            else "Mega-test — last run",
            {
                "Result": outcome,
                "Duration": _fmt_duration(elapsed),
                "Phases": run.timings(),
                "Detail": detail,
                **results,
            },
        )
        print(f"\nTotal time: {_fmt_duration(elapsed)}", flush=True)
    if run.failures:
        sys.exit(1)


if __name__ == "__main__":
    main()
