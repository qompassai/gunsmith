#!/usr/bin/env python3
"""Proofs on throwaway PostgreSQL clusters. Needs the server tools. Run: python3 tests/test_operations.py"""
import os
import pathlib
import subprocess
import sys
import tempfile
import time

SCRIPTS = pathlib.Path(__file__).resolve().parent.parent / "scripts"
failures = 0


def check(ok, label, detail=""):
    global failures
    failures += not ok
    print("PASS" if ok else f"FAIL {detail}", label)


def drill(folder):
    return subprocess.run(["bash", SCRIPTS / "restore_drill.sh", folder], capture_output=True, text=True, timeout=120)


with tempfile.TemporaryDirectory(prefix="pg") as tmp:
    run = drill(f"{tmp}/a")
    check(run.returncode == 0 and "PASS: recovered" in run.stdout, "the drill recovers to the moment before the mistake", run.stderr)
    check("rows after the mistake:  250" in run.stdout, "the mistake really happened on the primary")
    check(not list(pathlib.Path(tmp, "a").glob("*/postmaster.pid")), "the drill leaves no server running")
    check(drill(f"{tmp}/a").returncode == 2, "refused: a folder that already holds something")
    check(drill(f"{tmp}/it's").returncode == 2, "refused: a path with a quote in it")

    data, env = f"{tmp}/live", {**os.environ, "PGHOST": tmp, "PGPORT": "55433", "PGUSER": "t", "PGDATABASE": "postgres"}
    subprocess.run(["initdb", "-D", data, "-U", "t", "-A", "trust", "--no-sync"], check=True, capture_output=True)
    ctl = ["pg_ctl", "-D", data, "-w"]
    subprocess.run([*ctl, "-o", f"-p 55433 -k {tmp} -c listen_addresses=''", "-l", f"{tmp}/log", "start"], check=True, capture_output=True)
    try:
        def sql(text, **kw):
            return subprocess.run(["psql", "-XqAt", "-v", "ON_ERROR_STOP=1", *(["-f", text] if isinstance(text, pathlib.Path) else ["-c", text])],
                                  env=env, capture_output=True, text=True, timeout=60, **kw)

        sql("CREATE TABLE dive (id int); INSERT INTO dive VALUES (1)")
        change = SCRIPTS / "safe_change.sql"
        holder = subprocess.Popen(["psql", "-XqAt", "-c", "BEGIN; SELECT * FROM dive; SELECT pg_sleep(6); COMMIT"], env=env, stdout=subprocess.DEVNULL)
        time.sleep(1)
        start = time.monotonic()
        blocked = sql(change)
        check("lock timeout" in blocked.stderr and time.monotonic() - start < 4, "a blocked change gives up instead of queueing", blocked.stderr)
        check(sql("SELECT count(*) FROM dive").stdout.strip() == "1", "readers still get through after it gives up")
        check(sql("SELECT count(*) FROM information_schema.columns WHERE table_name='dive'").stdout.strip() == "1", "nothing of the change was left behind")
        holder.wait(20)
        check(sql(change).returncode == 0, "the same change goes through once the table is free")
        check("violates check" in sql("INSERT INTO dive VALUES (2, NULL)").stderr, "new rows obey the new rule at once")
        check("violated by some row" in sql("ALTER TABLE dive VALIDATE CONSTRAINT dive_diver_set").stderr, "caught: validating before the backfill")
        sql("UPDATE dive SET diver = 'unknown' WHERE diver IS NULL")
        check(sql("ALTER TABLE dive VALIDATE CONSTRAINT dive_diver_set").returncode == 0, "validating after the backfill succeeds")
    finally:
        subprocess.run([*ctl, "-m", "immediate", "stop"], capture_output=True)
print(f"RESULT: {'PASS' if not failures else 'FAIL'} ({failures} failures)")
sys.exit(bool(failures))
