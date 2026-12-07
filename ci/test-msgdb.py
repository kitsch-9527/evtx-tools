"""Exercise the production Go writer and Rust CLI against the same EVTX log."""
import csv
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
from tempfile import TemporaryDirectory

project = Path(__file__).resolve().parents[1]
producer = Path(sys.argv[1]).resolve()


def run(args, cwd, **kwargs):
    return subprocess.run(args, cwd=cwd, check=True, **kwargs)


run([sys.executable, "ci/prepare-fixture.py"], project)
log = project / "data/test-dataset/evtx/DE_WinEventLogSvc_Crash_System_7036.evtx"
cli = ["cargo", "run", "--locked", "--quiet", "-p", "evtx-tools-cli", "--"]
with TemporaryDirectory() as directory:
    database = Path(directory) / "messages.db"
    run(["go", "test", "-mod=readonly", "-count=1", "./schema"], producer)
    run(["go", "test", "-mod=readonly", "-count=1", "dump/types.go",
         "dump/writer_variants.go", "dump/writer_sys_test.go",
         "dump/evtx_contract_test.go"], producer,
        env={**os.environ, "EVTX_CONTRACT_DB": str(database)})

    run([*cli, "info", database, "--provider", "Service Control Manager"], project)
    for lang, message in [("en-US", "contract service event"), ("zh-CN", "契约服务事件")]:
        output = Path(directory) / f"{lang}.db"
        run([*cli, "parse", log, "--msg-db", database, "--lang", lang, "--format", "both", "-o", output], project)
        with sqlite3.connect(output) as conn:
            rows = conn.execute(
                "SELECT event_id, provider_name, message, render_via FROM events"
            ).fetchall()
        conn.close()
        expected = [(7036, "Service Control Manager", message, "variant")] * 6
        if rows != expected:
            raise AssertionError(f"{lang}: expected six rendered service events, got {rows!r}")
        with output.with_suffix(".csv").open(encoding="utf-8-sig", newline="") as stream:
            messages = [row["message"] for row in csv.DictReader(stream)]
        if messages != [message] * len(expected):
            raise AssertionError(f"{lang}: CSV output disagrees with SQLite: {messages!r}")

if os.name == "nt":
    with TemporaryDirectory() as directory:
        run(["go", "run", "./cmd/msgdb-dump", "--providers", "Service Control Manager",
             "--lang", "1033", "--out-dir", directory], producer)
        run(["cargo", "build", "--locked", "--release"], project)
        db, = Path(directory).glob("hotech-msg-*.db")
        run(["pwsh", "-NoProfile", "-File", "scripts/benchmark-windows.ps1",
             "-Log", str(log), "-MessageDb", str(db)], project)
        snapshot = Path(directory) / "system-scm.evtx"
        run(["wevtutil", "epl", "System", str(snapshot),
             "/q:*[System[Provider[@Name='Service Control Manager']]]"], project)
        run(["pwsh", "-NoProfile", "-File", "scripts/benchmark-windows.ps1",
             "-Log", str(snapshot), "-MessageDb", str(db)], project)
