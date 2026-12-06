import argparse
import gzip
import json
from pathlib import Path
from types import SimpleNamespace

import pandas as pd
import pytest

from pyscripts import hosts, stress


def _log_df(entries: list[tuple[float, str, int, float | None, str]]) -> pd.DataFrame:
    df = pd.DataFrame(entries, columns=["t", "path", "status", "urt", "cs"])
    return df.assign(ua=stress.driver_ua("capacity"))


def test_merge_log_windows_splits_levels():
    rows = [{"t0": 100.0, "t1": 110.0}, {"t0": 120.0, "t1": 130.0}]
    df = _log_df(
        [(101.0, "/authors/a", 200, 0.2, "BYPASS")] * 100  # level 1
        + [(125.0, "/authors/a", 200, 0.4, "HIT")] * 50  # level 2, HIT!
        + [(126.0, "/authors/a", 200, None, "HIT")] * 10  # no upstream: urt missing
        + [(127.0, "/authors/a", 502, 1.0, "MISS")] * 3
        + [(150.0, "/authors/a", 500, 1.0, "MISS")] * 9  # outside both windows
    )
    stress.merge_log_windows(df, rows)
    assert rows[0]["log_rps"] == 10.0 and rows[0]["urt_p50_ms"] == 200
    assert rows[0]["log_5xx"] == 0 and rows[0]["hits"] == 0
    assert rows[1]["urt_p50_ms"] == 400 and rows[1]["log_5xx"] == 3
    assert rows[1]["hits"] == 60  # cache bypass broken -> flagged


def test_log_report_counts_the_drivers_and_tells_shed_from_failed(capsys):
    df = _log_df(
        [(100.0 + i, "/authors/a?x=1", 200, 0.2, "MISS") for i in range(8)]
        + [(101.0, "/authors/a", 503, None, "")] * 5  # nginx's own
        + [(101.0, "/authors/a", 503, 0.3, "MISS")] * 2  # a worker's
        + [(102.0, "/v1/trees/authors/a", 200, 0.01, "HIT")]
    )
    strangers = df.assign(ua="GoogleBot")
    stress.log_report(pd.concat([df, strangers]))
    out = {ln.split()[0]: ln.split()[1:] for ln in capsys.readouterr().out.splitlines()}
    n, *_, failed, shed, _, _ = out["/authors"]
    assert (n, failed, shed) == ("15", "2", "5")
    assert out["/v1/trees"][0] == "1"
    with pytest.raises(SystemExit, match="no driver request"):
        stress.log_report(strangers)


def test_yardsticks_onsets_use_urt():
    rows = [
        {"conc": 1, "urt_p50_ms": 200, "p50_ms": 999, "err_pct": 0.0, "log_5xx": 0},
        {"conc": 2, "urt_p50_ms": 290, "p50_ms": 999, "err_pct": 0.0, "log_5xx": 0},
        {"conc": 4, "urt_p50_ms": 310, "p50_ms": 999, "err_pct": 0.0, "log_5xx": 0},
        {"conc": 8, "urt_p50_ms": 700, "p50_ms": 999, "err_pct": 0.0, "log_5xx": 2},
    ]
    degrade, first_err, key = stress.yardsticks(rows)
    assert key == "urt_p50_ms"
    assert degrade is not None and degrade["conc"] == 4  # 310 > 1.5x200; 290 is not
    assert first_err is not None and first_err["conc"] == 8


def test_yardsticks_client_fallback_and_not_reached():
    rows = [
        {"conc": 1, "urt_p50_ms": None, "p50_ms": 200, "err_pct": 0.0, "log_5xx": 0},
        {"conc": 2, "urt_p50_ms": None, "p50_ms": 250, "err_pct": 0.0, "log_5xx": 0},
    ]
    degrade, first_err, key = stress.yardsticks(rows)
    assert key == "p50_ms"
    assert degrade is None and first_err is None


def test_request_log_sums_a_retried_request_and_takes_an_empty_window(monkeypatch):
    line = {"t": "100.5", "path": "/a", "status": "503", "ua": "x", "cs": "", "rt": "1"}
    lines = [line | {"urt": urt} for urt in ("0.100, 0.200", "-", "")]
    log = "".join(json.dumps(ln) + "\n" for ln in lines).encode()
    monkeypatch.setattr(
        stress.subprocess, "check_output", lambda *_, **__: gzip.compress(log)
    )
    df = stress.request_log("box", 100.0)
    assert df["urt"].iloc[0] == pytest.approx(0.3) and df["urt"].isna().sum() == 2
    log = b""
    empty = stress.request_log("box", 100.0)
    with pytest.raises(SystemExit, match="no driver request"):
        stress.log_report(empty)
    rows = [{"t0": 100.0, "t1": 110.0}]
    stress.merge_log_windows(empty, rows)
    assert rows[0]["log_rps"] == 0 and rows[0]["urt_p50_ms"] is None


def test_a_client_signs_in_on_the_alpha_only(monkeypatch):
    monkeypatch.setenv(hosts.ALPHA_AUTH_VAR, "alice:s3cret")
    args = argparse.Namespace(phase="churn", timeout=1.0)
    for host in (hosts.ALPHA_DOMAIN, hosts.ALPHA_BACKEND):
        assert stress.make_client(args, f"https://{host}", 1).auth
    local = stress.make_client(args, "http://127.0.0.1:1", 1)
    assert local.auth is None
    header, value = hosts.LOADTEST_HEADER
    assert header not in local.headers
    raw = stress.make_client(args, "http://127.0.0.1:1", 1, raw=True)
    assert raw.headers[header] == value


def test_a_corpus_ends_before_its_end_and_a_failed_replay_fails(tmp_path, monkeypatch):
    (tmp_path / "ramore.toml").write_text('store = "reports"')
    monkeypatch.setattr(stress, "REPO", tmp_path)
    day = stress.archive_dir() / "year_month=2026-12" / "day=05"
    day.mkdir(parents=True)
    times = pd.to_datetime(["2026-12-05T17:59", "2026-12-05T18:01"], utc=True)
    pd.DataFrame(
        {"t": times, "method": "GET", "path": "/a", "status": 200, "urt": 0.1}
    ).to_parquet(day / "data.parquet")
    window = {"start": "2026-12-05T18:00", "end": "2026-12-06T00:00"}
    args = argparse.Namespace(
        corpus=str(tmp_path / "day"), shard="0/1", procs=1, speedup=1.0, **window
    )
    stress.corpus(args)
    assert gzip.decompress(Path(args.corpus).read_bytes()) == b"60.000\t/a\n"
    crashed = SimpleNamespace(start=lambda: None, join=lambda: None, exitcode=1)
    monkeypatch.setattr(stress.multiprocessing, "Process", lambda **_: crashed)
    with pytest.raises(SystemExit, match="1 of 1"):
        stress.replay(args)
