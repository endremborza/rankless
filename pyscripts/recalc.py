"""Data recalculation stages, run in order (see docs/deploy.md).

Shipping the recalculated data (`ship_alpha`, `promote`) lives in
pyscripts/deploy.py — those deploy the application; these rebuild its data.

Stages are idempotent — rerunning resumes/verifies rather than redoing work.
`refresh-data` and `warm-caches` take the pipeline lock: they share the box's
data root and backend, two data pipelines on one box corrupt each other.
"""

import json
import os
import subprocess
from collections import Counter
from contextlib import contextmanager
from pathlib import Path

from dotenv import load_dotenv
from protocli import Dispatcher

from pyscripts import author_names, fleet, geonames, gitutil, paths, services, snapshot
from pyscripts.fleet import manifest
from wire.rankless_rs.user_ledger import (
    APPLIED_MANIFEST,
    DERIVED_MANIFEST,
    FORCED_WORKS,
    SNAPSHOT_MANIFEST,
)

load_dotenv()
# The pipeline's outputs, and the env's wire constants `make types` writes from this box's build.
ARTIFACT_PATHS = (
    paths.GEN_DIR,
    "src/lib/assets/data",
    "src/lib/wire/rankless_rs/env_consts.ts",
    "wire/rankless_rs/env_consts.py",
)
LOCK_PATH = Path("/tmp/rankless-pipeline.lock")


@contextmanager
def pipeline_lock():
    if LOCK_PATH.exists():
        pid = int(LOCK_PATH.read_text().strip() or 0)
        if pid and _alive(pid):
            raise SystemExit(
                f"pipeline lock held by pid {pid} ({LOCK_PATH}) — "
                "pipelines share the data root and backend, never run two at once"
            )
        print(f"stealing stale pipeline lock (pid {pid} is gone)")
        LOCK_PATH.unlink()
    fd = os.open(LOCK_PATH, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
    os.write(fd, str(os.getpid()).encode())
    os.close(fd)
    try:
        yield
    finally:
        LOCK_PATH.unlink(missing_ok=True)


def refresh_data(*, from_snapshot: bool = False, no_db_pull: bool = False) -> None:
    """Pull user DB from live, rebuild the data + backend + showcase
    (--from-snapshot runs to-csv first; --no-db-pull skips AWS)."""
    # Fail before the hours of work: the snapshot to flatten, or the record of the one
    # the existing entity CSVs came from, which the release manifest names.
    if from_snapshot:
        snapshot.current()
    else:
        snapshot.recorded(Path(os.environ["OA_ROOT"]))
    with pipeline_lock():
        if not no_db_pull:
            _pull_db()
        # The resident backend holds tens of GB the filter step needs;
        # restart-service at the end brings it back.
        services.systemctl("stop", services.BACKEND_UNIT)
        if from_snapshot:
            _make("to-csv")
        _make("filter", "extend_csvs")
        # The gen ladder's make deps only see steps/*.rs — it cannot know the
        # data changed under it, and after `filter` it always has. Force it,
        # and only it.
        _make("-B", paths.LADDER_TOP)
        # Stamp before restart-service: the backend reads the stamp at startup
        # and echoes it in /v1/specs — the warm fleet's version handshake.
        root = os.environ["OA_ROOT"]
        print(f"stamped {root}: {manifest.write_stamp(root, manifest.run_id(root))}")
        # After the stamp: the manifest records it (and releases/ is
        # digest-excluded, so writing it keeps the stamp valid).
        write_release_manifest(Path(root))
        _make("types", "lib_data_generation", "restart-service", "homepage_showcase")
        author_names.main(root=root)
    print("refresh-data done — next: `make commit-artifacts`")


def commit_artifacts(*, cwd: Path = Path(".")) -> None:
    """Commit + push exactly the generated files (`ARTIFACT_PATHS`)."""
    branch = gitutil.current_branch(cwd)
    staged = gitutil.git_lines(cwd, "diff", "--cached", "--name-only")
    if staged:
        raise SystemExit(
            f"index already has {len(staged)} staged file(s) — the artifact "
            "commit must contain only generated files; commit or unstage first"
        )
    if not gitutil.git_lines(cwd, "status", "--porcelain", "--", *ARTIFACT_PATHS):
        print("no artifact changes to commit")
        return
    gitutil.git(cwd, "fetch", "origin", branch)
    behind = gitutil.git_out(cwd, "rev-list", "--count", f"HEAD..origin/{branch}")
    if behind != "0":
        raise SystemExit(f"{behind} commit(s) behind origin/{branch} — pull first")
    gitutil.git(cwd, "add", "--", *ARTIFACT_PATHS)
    run_id = manifest.run_id(os.environ.get("OA_ROOT"))
    gitutil.git(cwd, "commit", "-m", f"data artifacts: {run_id}")
    gitutil.git(cwd, "push", "origin", branch)


def warm_caches(
    *,
    config: str = fleet.DEFAULT_CONFIG,
    only: str | None = None,
    no_push: bool = False,
    gate_only: bool = False,
) -> None:
    """Drive the data/warm.toml fleet (machine-local, gitignored config)."""
    if gate_only:
        cfg = fleet.load_config(config, require_bands=False)
        fleet.coverage_gate(os.environ["OA_ROOT"], cfg.min_citations)
        return
    with pipeline_lock():
        fleet.warm(config, only=only, push=not no_push)


FORCED_AGGREGATES = (
    "cohort",
    "forced_total",
    "outside_standard",
    "outside_type",
    "outside_citations",
    "claimed",
    "author_rescues",
)


CLAIMS_AGGREGATES = (
    "submitted",
    "applied",
    "unresolved",
    "unresolved_by_cause",
    "merges_reviewed",
    "merges_approved",
)


def _claims_review(rdir: Path, run_id: str) -> dict | None:
    """Optional sidecar from `pyscripts claims record`: every submitted paper
    claim and what stopped the unresolved ones (a claim that was never accepted
    is never exported, so applied_manifest cannot account for it). It lives in
    `releases/` — written after the stamp, so it must stay out of the pushed,
    digested data. Public aggregates only — the per-claim detail stays here."""
    path = rdir / f"{run_id}.claims.json"
    if not path.exists():
        return None
    data = json.loads(path.read_text())
    return {k: data[k] for k in CLAIMS_AGGREGATES}


def _build_commit(rdir: Path, run_id: str) -> str:
    """The commit that built this run — kept from the run's own record when
    re-assembling, so a later checkout can't relabel finished data."""
    path = rdir / f"{run_id}.json"
    if path.exists():
        return json.loads(path.read_text())["git_commit"]
    return gitutil.head_commit()


def build_release_manifest(root: Path) -> dict:
    """Aggregate the sidecars a refresh-data run leaves behind (per-source
    detail and event keys stay in the internal manifests)."""
    ul = root / paths.USER_LEDGER_DIR
    snap = json.loads((ul / SNAPSHOT_MANIFEST).read_text())
    applied = json.loads((ul / APPLIED_MANIFEST).read_text())
    forced = json.loads((ul / FORCED_WORKS).read_text())
    derived = json.loads((ul / DERIVED_MANIFEST).read_text())
    stamp = (root / manifest.STAMP_NAME).read_text().strip()

    run_id = snap["run_id"]
    for label, other in (
        (APPLIED_MANIFEST, applied["run_id"]),
        (FORCED_WORKS, forced["run_id"]),
        ("stamp", stamp),
    ):
        if not other.startswith(run_id):
            raise SystemExit(
                f"release manifest: {label} run_id {other!r} != snapshot {run_id!r} "
                "— torn state, rerun refresh-data"
            )

    rdir = root / "releases"
    return {
        "run_id": run_id,
        "stamp": stamp,
        "git_commit": _build_commit(rdir, run_id),
        "rankless_env": manifest.rankless_env(),
        "snapshot": snapshot.recorded(root),
        "geonames": geonames.recorded(root),
        "ledger": snap.get("sources", {}),
        "filter_counts": _filter_counts(root / "filter-steps"),
        "applied": dict(Counter(k.split("|")[1] for k in applied["applied_keys"])),
        "skipped": dict(Counter(s["reason"] for s in applied["skipped"])),
        # The derived identity source (author records sharing an ORCID, Angewandte's
        # two editions of a paper) by reason; the row counts and owner choices stay in
        # the sidecar.
        "derived": {k: derived[k] for k in ("merges", "strips", "paper_merges")},
        # Public aggregates only — the private wid list stays in the sidecar.
        "forced_works": {k: forced[k] for k in FORCED_AGGREGATES},
        "claims_review": _claims_review(rdir, run_id),
    }


def write_release_manifest(root: Path | None = None) -> Path:
    """Assemble $OA_ROOT/releases/<run_id>.json (+ latest copy at release.json)."""
    root = root or Path(os.environ["OA_ROOT"])
    built = build_release_manifest(root)
    rdir = root / "releases"
    rdir.mkdir(exist_ok=True)
    text = json.dumps(built, indent=1)
    out = rdir / f"{built['run_id']}.json"
    out.write_text(text)
    (rdir / "release.json").write_text(text)
    print(f"release manifest: {out}")
    return out


def documented_release(version: str) -> dict:
    """releases/release.json, asserted to document the served version."""
    path = Path(os.environ["OA_ROOT"]) / "releases" / "release.json"
    built = json.loads(path.read_text())
    run_id = built["run_id"]
    if not version.rsplit("|", 1)[-1].startswith(run_id):
        raise SystemExit(
            f"served version {version!r} is not the documented release "
            f"{run_id!r} ({path})"
        )
    print(f"serving documented release {run_id}")
    return built


def _filter_counts(steps_dir: Path) -> dict:
    """Entity type → (in, kept) per filter step, from the id files (8-byte
    ids, so kept = size/8; `in` = the previous step's kept, None at first)."""
    counts: dict[str, dict] = {}
    last_kept: dict[str, int] = {}
    if not steps_dir.is_dir():
        raise SystemExit(f"release manifest: {steps_dir} missing — run `make filter`")
    for step in sorted(steps_dir.iterdir(), key=lambda p: int(p.name)):
        counts[step.name] = {}
        for f in sorted(step.iterdir()):
            kept = f.stat().st_size // 8
            counts[step.name][f.name] = {"in": last_kept.get(f.name), "kept": kept}
            last_kept[f.name] = kept
    return counts


_dispatcher = Dispatcher(
    "pyscripts recalc",
    {
        "refresh-data": refresh_data,
        "commit-artifacts": commit_artifacts,
        "warm-caches": warm_caches,
        "manifest": write_release_manifest,
    },
)


def _pull_db() -> None:
    from pyscripts import deploy

    try:
        deploy.merge_db_from_live()
    except Exception as e:
        raise SystemExit(
            f"pulling the user DB from live failed ({e}) — the ledger export "
            "would miss recent claims; pass --no-db-pull to build without it"
        )


def assert_released() -> None:
    """Everything commit-artifacts owns is committed + pushed (used by ship_alpha)."""
    cwd = Path(".")
    dirty = gitutil.git_lines(cwd, "status", "--porcelain", "--", *ARTIFACT_PATHS)
    if dirty:
        raise SystemExit(
            f"{len(dirty)} uncommitted artifact file(s) — run commit-artifacts "
            "first, the box clones from origin"
        )
    gitutil.assert_pushed(cwd)


def _make(*goals: str) -> None:
    print(f"$ make {' '.join(goals)}", flush=True)
    subprocess.run(["make", *goals], check=True)


def _alive(pid: int) -> bool:
    try:
        os.kill(pid, 0)
    except OSError:
        return False
    return True
