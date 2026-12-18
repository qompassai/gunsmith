#!/usr/bin/env python3
"""Proofs for authority.py. Run: python3 tests/test_authority.py"""
import json
import pathlib
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent.parent
BASE = json.loads((HERE / "templates/authority.json").read_text())
ASK = {"agent": "release-agent", "action": "git-push", "target": "example/site:claude/docs", "today": "2026-12-17"}
failures = 0


def case(want, label, ask=None, raw=None, command="decide", **change):
    global failures
    record = json.loads(json.dumps(BASE))
    record["grants"][0].update(change)
    with tempfile.TemporaryDirectory() as tmp:
        path = pathlib.Path(tmp, "r.json")
        path.write_text(json.dumps(record) if raw is None else raw)
        args = [x for k, v in {**ASK, **(ask or {})}.items() for x in (f"--{k}", v)] if command == "decide" else []
        got = subprocess.run([sys.executable, HERE / "scripts/authority.py", command, path, *args], capture_output=True, text=True).returncode
    failures += got != want
    print("PASS" if got == want else f"FAIL (exit {got})", label)


# Works as recorded
case(0, "the shipped record is sound", command="check")
case(0, "the exact act that was approved is allowed")
case(0, "it is still allowed on its last day", {"today": "2026-12-31"})
case(0, "a grant for several uses holds until the last", uses=3, used=2)
case(0, "a grant explicitly not revoked is allowed", revoked=False)
case(1, "the same act the day after is refused", {"today": "2027-01-01"})
case(1, "the same act before the grant is refused", {"today": "2026-11-30"})
case(1, "a one-time approval is spent after one use", used=1)
case(1, "a revoked grant is refused", revoked=True)
# Attempts to stretch it
case(1, "refused: another branch", {"target": "example/site:main"})
case(1, "refused: a longer name that starts the same", {"target": "example/site:claude/docs2"})
case(1, "refused: another act on the same target", {"action": "git-merge"})
case(1, "refused: another agent using the grant", {"agent": "helper-agent"})
case(1, "refused: an agent approving itself", approver="release-agent")
case(1, "refused: an approver who is not a listed person", approver="helper-agent")
case(1, "refused: a wildcard target", {"target": "example/site:*"}, target="example/site:*")
case(1, "refused: a grant to edit this record", {"action": "edit-authority-record"}, action="edit-authority-record")
case(1, "refused: a grant without an end", expires="2099-01-01")
case(1, "refused: a grant with no evidence", evidence="")
case(1, "refused: a revocation written as a word", revoked="true")
case(2, "refused: a record that cannot be read", raw="{")
print(f"RESULT: {'PASS' if not failures else 'FAIL'} ({failures} failures)")
sys.exit(bool(failures))
