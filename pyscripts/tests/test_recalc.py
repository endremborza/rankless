import json
import subprocess
from pathlib import Path

import pytest

from ccl_science_data.gen import StowC

from pyscripts import geonames, paths, recalc, services, snapshot
from pyscripts.fleet.manifest import STAMP_NAME
from wire.rankless_rs.user_ledger import (
    APPLIED_MANIFEST,
    DERIVED_MANIFEST,
    FORCED_WORKS,
    SNAPSHOT_MANIFEST,
)
from wire.rankless_server.consts import COMMIT_HASH_LEN


def _git(cwd: Path, *args: str) -> str:
    return subprocess.check_output(["git", *args], cwd=cwd, text=True).strip()


@pytest.fixture
def repo(tmp_path: Path) -> Path:
    origin = tmp_path / "origin.git"
    subprocess.run(["git", "init", "--bare", "-b", "main", str(origin)], check=True)
    repo = tmp_path / "repo"
    repo.mkdir()
    _git(repo, "init", "-b", "main")
    _git(repo, "config", "user.email", "t@t.t")
    _git(repo, "config", "user.name", "t")
    _git(repo, "remote", "add", "origin", str(origin))
    for rel in [f"{p}/keep.txt" for p in recalc.ARTIFACT_PATHS] + ["hand_written.rs"]:
        f = repo / rel
        f.parent.mkdir(parents=True, exist_ok=True)
        f.write_text("v1")
    _git(repo, "add", "-A")
    _git(repo, "commit", "-m", "init")
    _git(repo, "push", "-u", "origin", "main")
    return repo


def test_commit_artifacts_scopes_to_generated_paths(repo: Path) -> None:
    (repo / recalc.ARTIFACT_PATHS[0] / "keep.txt").write_text("v2")
    (repo / recalc.ARTIFACT_PATHS[1] / "new.json").write_text("{}")
    (repo / "hand_written.rs").write_text("v2")

    recalc.commit_artifacts(cwd=repo)

    committed = _git(repo, "show", "--name-only", "--format=", "HEAD").splitlines()
    assert sorted(committed) == sorted(
        [
            f"{recalc.ARTIFACT_PATHS[0]}/keep.txt",
            f"{recalc.ARTIFACT_PATHS[1]}/new.json",
        ]
    )
    # hand-written change untouched, commit pushed
    assert "hand_written.rs" in _git(repo, "status", "--porcelain")
    assert _git(repo, "rev-parse", "HEAD") == _git(repo, "rev-parse", "origin/main")


def test_commit_artifacts_aborts_on_staged_junk(repo: Path) -> None:
    (repo / "hand_written.rs").write_text("v2")
    _git(repo, "add", "hand_written.rs")
    with pytest.raises(SystemExit, match="staged"):
        recalc.commit_artifacts(cwd=repo)


def test_commit_artifacts_noop_when_clean(repo: Path) -> None:
    head = _git(repo, "rev-parse", "HEAD")
    recalc.commit_artifacts(cwd=repo)
    assert _git(repo, "rev-parse", "HEAD") == head


def test_commit_artifacts_aborts_when_behind(repo: Path, tmp_path: Path) -> None:
    other = tmp_path / "other"
    subprocess.run(
        ["git", "clone", str(tmp_path / "origin.git"), str(other)], check=True
    )
    _git(other, "config", "user.email", "o@o.o")
    _git(other, "config", "user.name", "o")
    (other / "hand_written.rs").write_text("upstream")
    _git(other, "commit", "-am", "upstream")
    _git(other, "push")

    (repo / recalc.ARTIFACT_PATHS[0] / "keep.txt").write_text("v2")
    with pytest.raises(SystemExit, match="behind"):
        recalc.commit_artifacts(cwd=repo)


def test_pipeline_lock(tmp_path: Path, monkeypatch: pytest.MonkeyPatch) -> None:
    monkeypatch.setattr(recalc, "LOCK_PATH", tmp_path / "lock")
    with recalc.pipeline_lock():
        with pytest.raises(SystemExit, match="lock held"):
            with recalc.pipeline_lock():
                pass
    assert not recalc.LOCK_PATH.exists()

    # a dead holder's lock is stolen
    dead = subprocess.Popen(["true"])
    dead.wait()
    recalc.LOCK_PATH.write_text(str(dead.pid))
    with recalc.pipeline_lock():
        assert recalc.LOCK_PATH.read_text() != str(dead.pid)


def test_refresh_data_stops_backend_before_compute(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    calls: list[str] = []
    monkeypatch.setattr(recalc, "LOCK_PATH", tmp_path / "lock")
    monkeypatch.setattr(recalc, "_make", lambda *g: calls.append(f"make {' '.join(g)}"))
    monkeypatch.setattr(recalc, "_pull_db", lambda: calls.append("pull_db"))
    monkeypatch.setattr(
        services, "systemctl", lambda *a: calls.append(f"systemctl {' '.join(a)}")
    )
    monkeypatch.setattr(recalc.manifest, "write_stamp", lambda root, rid: "r:abc")
    monkeypatch.setattr(recalc, "write_release_manifest", lambda root: root)
    monkeypatch.setattr(recalc.author_names, "main", lambda root: None)
    monkeypatch.setenv("OA_ROOT", str(tmp_path))

    recalc.refresh_data(from_snapshot=True)

    # the DB pull needs no RAM and may fail on AWS — the box keeps serving
    # until the data-building goals are about to run
    stop = calls.index(f"systemctl stop {services.BACKEND_UNIT}")
    first_make = next(i for i, c in enumerate(calls) if c.startswith("make"))
    assert calls.index("pull_db") < stop < first_make
    assert calls[first_make] == "make to-csv"
    assert "restart-service" in calls[-1]


def test_deploy_primitives_derived() -> None:
    from pyscripts import deploy

    prims = deploy.primitives()
    assert {"new_large_alpha", "merge_db_from_live", "ship_alpha", "promote"} <= set(
        prims
    )
    # helpers with required args and privates stay out
    assert not {"run_logged", "primitives", "_last_vns"} & set(prims)


def _seed_sidecars(root: Path, run_id: str = "2026-08-12T10:00:00Z") -> None:
    (root / StowC.entity_csvs).mkdir(parents=True)
    snapshot.record(root, Path("/somewhere/openalex-snapshot-2026-06"))
    geonames.record(root, Path("/kept/geonames/2026-06-02") / geonames.DUMP_NAME)
    ul = root / paths.USER_LEDGER_DIR
    ul.mkdir(parents=True)
    (ul / SNAPSHOT_MANIFEST).write_text(
        json.dumps({"run_id": run_id, "event_ids": [1, 2, 3], "sources": {"site": 3}})
    )
    (ul / APPLIED_MANIFEST).write_text(
        json.dumps(
            {
                "run_id": run_id,
                "applied_keys": [
                    "0000-1|disown_paper|aa",
                    "0000-1|merge_papers|bb",
                    "0000-2|disown_paper|cc",
                ],
                "skipped": [
                    {
                        "key": "0000-3|claim_paper|dd",
                        "reason": "claimant_not_attributed",
                    },
                    {
                        "key": "0000-4|merge_authors|ee",
                        "reason": "oa_id_not_in_dataset",
                    },
                    {
                        "key": "0000-5|merge_authors|ff",
                        "reason": "oa_id_not_in_dataset",
                    },
                ],
            }
        )
    )
    (ul / DERIVED_MANIFEST).write_text(
        json.dumps(
            {
                "author_rows": 500,
                "orcids": 20,
                "records": 47,
                "registered_names": True,
                "owner_by": {"registered_name": 18, "most_works": 2},
                "merges": {"registered_name": 30, "most_works": 12},
                "strips": {"name_mismatch": 4, "over_work_bound": 1},
                "paper_merges": {"edition_twin": 3},
            }
        )
    )
    (ul / FORCED_WORKS).write_text(
        json.dumps(
            {
                "run_id": run_id,
                "cohort": 2,
                "forced_total": 40,
                "outside_standard": 12,
                "outside_type": 9,
                "outside_citations": 5,
                "claimed": 1,
                "author_rescues": 1,
                "outside_wids": [3, 5, 8],
            }
        )
    )
    (root / STAMP_NAME).write_text(f"{run_id}:abcdef123456\n")
    for step, entities in (
        ("10", {"works": 100}),
        ("11", {"works": 80}),
        ("20", {"authors": 7}),
    ):
        d = root / "filter-steps" / step
        d.mkdir(parents=True)
        for name, n in entities.items():
            (d / name).write_bytes(b"\0" * 8 * n)


def test_release_manifest_assembly(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    _seed_sidecars(tmp_path)
    monkeypatch.setenv("RANKLESS_ENV", "mini")

    out = recalc.write_release_manifest(tmp_path)
    assert out == tmp_path / "releases" / "2026-08-12T10:00:00Z.json"
    m = json.loads(out.read_text())
    assert m == json.loads((tmp_path / "releases" / "release.json").read_text())

    assert m["stamp"] == "2026-08-12T10:00:00Z:abcdef123456"
    assert m["rankless_env"] == "mini"
    assert len(m["git_commit"]) == COMMIT_HASH_LEN
    assert m["snapshot"] == {"name": "openalex-snapshot-2026-06", "date": "2026-06"}
    assert m["geonames"] == {"dump": "2026-06-02"}
    assert m["ledger"] == {"site": 3}
    assert m["applied"] == {"disown_paper": 2, "merge_papers": 1}
    assert m["skipped"] == {
        "claimant_not_attributed": 1,
        "oa_id_not_in_dataset": 2,
    }
    assert m["derived"] == {
        "merges": {"registered_name": 30, "most_works": 12},
        "strips": {"name_mismatch": 4, "over_work_bound": 1},
        "paper_merges": {"edition_twin": 3},
    }
    # aggregates only — the private wid list never enters the release record
    assert m["forced_works"] == {
        "cohort": 2,
        "forced_total": 40,
        "outside_standard": 12,
        "outside_type": 9,
        "outside_citations": 5,
        "claimed": 1,
        "author_rescues": 1,
    }
    assert m["filter_counts"]["10"]["works"] == {"in": None, "kept": 100}
    assert m["filter_counts"]["11"]["works"] == {"in": 100, "kept": 80}
    assert m["filter_counts"]["20"]["authors"] == {"in": None, "kept": 7}


def test_release_manifest_folds_claims_sidecar(tmp_path: Path) -> None:
    run_id = "2026-08-12T10:00:00Z"
    _seed_sidecars(tmp_path, run_id)
    rdir = tmp_path / "releases"
    rdir.mkdir()
    (rdir / f"{run_id}.claims.json").write_text(
        json.dumps(
            {
                "run_id": run_id,
                "submitted": 5,
                "applied": 3,
                "unresolved": 2,
                "unresolved_by_cause": {"DOI absent from this snapshot": 2},
                "merges_reviewed": 1,
                "merges_approved": 1,
                "detail": [{"orcid": "0000-1", "doi": "10.1/x", "applied": True}],
            }
        )
    )

    m = json.loads(recalc.write_release_manifest(tmp_path).read_text())
    # aggregates only — per-claim detail never enters the release record
    assert m["claims_review"] == {
        "submitted": 5,
        "applied": 3,
        "unresolved": 2,
        "unresolved_by_cause": {"DOI absent from this snapshot": 2},
        "merges_reviewed": 1,
        "merges_approved": 1,
    }

    # re-assembly keeps the commit that built the run, not the current HEAD
    (rdir / f"{run_id}.json").write_text(
        json.dumps({**m, "git_commit": "0123456789ab"})
    )
    assert (
        json.loads(recalc.write_release_manifest(tmp_path).read_text())["git_commit"]
        == "0123456789ab"
    )


def test_release_manifest_torn_state(tmp_path: Path) -> None:
    _seed_sidecars(tmp_path)
    (tmp_path / STAMP_NAME).write_text("2000-01-01T00:00:00Z:000000000000\n")
    with pytest.raises(SystemExit, match="torn state"):
        recalc.build_release_manifest(tmp_path)
