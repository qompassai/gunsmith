#!/usr/bin/env python3
"""Proofs for check_scope.py. Run: python3 tests/test_check_scope.py"""
import copy
import json
import pathlib
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent.parent
LISTING = json.loads((HERE / "references/instruments.json").read_text())["instruments"]
BASE = json.loads((HERE / "templates/scope.json").read_text())
TODAY = "2026-12-17"
failures = 0


def case(want, label, change=None, expect="", today=TODAY, raw=None):
    global failures
    record = copy.deepcopy(BASE)
    if change:
        change(record)
    with tempfile.TemporaryDirectory() as tmp:
        path = pathlib.Path(tmp, "scope.json")
        path.write_text(json.dumps(record) if raw is None else raw)
        run = subprocess.run([sys.executable, HERE / "scripts/check_scope.py", path, "--today", today], capture_output=True, text=True)
    ok = run.returncode == want and expect in run.stdout + run.stderr
    failures += not ok
    print("PASS" if ok else f"FAIL ({run.returncode}: {(run.stdout + run.stderr)[-200:]})", label)


def row(**fields):
    return lambda r: r["rows"][0].update(fields)


def source(**fields):
    return lambda r: r["rows"][0]["source"].update(fields)


case(0, "the shipped example is complete")
case(0, "an honest unknown with a next step is complete", row(status="unknown", next="Ask counsel which entity signs."))
case(0, "a source one day inside the limit still counts", today="2027-03-17")
case(1, "a source past the limit must be checked again", today="2027-03-18", expect="check it again")
case(1, "an unanswered instrument is named", lambda r: r["rows"].pop(), expect="not answered")
case(1, "a row with no owner is named", row(owner=""), expect="no owner")
assert all(i["hosts"] and i["question"] and i["facts"] for i in LISTING)
print("PASS every listed instrument has a question, a fact and an official host")
case(1, "caught: a blog quoted as the law", source(url="https://compliance-blog.example/gdpr"), expect="the source is not on")
case(1, "caught: an official name used as a prefix of another site",
     source(url=f"https://{LISTING[0]['hosts'][0]}.example.com/"), expect="the source is not on")
case(1, "caught: an official name hidden before an @ sign",
     source(url=f"https://{LISTING[0]['hosts'][0]}@example.com/"), expect="the source is not on")
case(1, "caught: a claim of compliance", row(fact="Our hosted service is compliant with all of this."), expect="cannot show")
case(1, "caught: a date in the future", source(checked="2027-01-01"), expect="check it again")
case(1, "caught: the same instrument answered twice", lambda r: r["rows"].append(dict(r["rows"][0])), expect="answered twice")
case(1, "caught: an instrument that does not exist", row(instrument="iso-99999"), expect="not in the instrument list")
case(1, "caught: a one-word reason", row(fact="No."), expect="the fact that decides it")
case(2, "a broken record is an error, not a pass", raw="[")
print(f"RESULT: {'PASS' if not failures else 'FAIL'} ({failures} failures)")
sys.exit(bool(failures))
