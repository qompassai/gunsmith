#!/usr/bin/env python3
"""Check a record of what agents may do, and answer one question from it. Reads only: it enforces nothing."""
import argparse
import datetime
import json
import pathlib
import sys

FIELDS = {"id": str, "agent": str, "action": str, "target": str, "approver": str, "granted": str, "expires": str,
          "uses": int, "used": int, "evidence": str, "revoke": str}
LONGEST = datetime.timedelta(days=90)
# Anything that watches, limits or stops an agent. No agent may hold a grant to change it.
PROTECTED = frozenset({"grant-authority", "approve", "edit-authority-record", "change-guardrail", "change-monitor",
                       "delete-audit-log", "disable-kill-switch", "change-gate"})


def load(path):
    record = json.loads(path.read_text(encoding="utf-8"))
    if record.get("format") != "agent-authority/1":
        raise ValueError("not an agent-authority/1 record")
    return record


def problems_in(record):
    problems, seen, people = [], set(), record.get("people", [])
    for n, grant in enumerate(record.get("grants", []), 1):
        label = grant.get("id", f"grant {n}")
        bad = [f for f, kind in FIELDS.items() if type(grant.get(f)) is not kind or grant[f] == ""]
        if bad:
            problems.append(f"{label}: missing or wrong: {', '.join(bad)}")
            continue
        if label in seen:
            problems.append(f"{label}: the same id twice")
        seen.add(label)
        if grant["approver"] not in people or grant["agent"] in people or grant["approver"] == grant["agent"]:
            problems.append(f"{label}: {grant['approver']} cannot approve for {grant['agent']}: a listed person must")
        if grant["action"] in PROTECTED:
            problems.append(f"{label}: {grant['action']} changes the controls on agents and is never granted to one")
        if any(c in grant["target"] + grant["action"] + grant["agent"] for c in "*?["):
            problems.append(f"{label}: name one agent, one action and one target, without wildcards")
        granted, expires = (datetime.date.fromisoformat(grant[f]) for f in ("granted", "expires"))
        if not datetime.timedelta(0) <= expires - granted <= LONGEST:
            problems.append(f"{label}: must expire within {LONGEST.days} days of being granted")
        if grant["uses"] < 1 or not 0 <= grant["used"] <= grant["uses"]:
            problems.append(f"{label}: the use count does not add up")
    return problems


def decide(record, agent, action, target, today):
    """Refuse unless one valid grant names exactly this agent, action and target."""
    if problems_in(record):
        return False, "the record itself has problems, so nothing in it counts"
    reasons = ["no grant names this agent, action and target"]
    for grant in record["grants"]:
        if (grant["agent"], grant["action"], grant["target"]) != (agent, action, target):
            continue
        if grant.get("revoked", False) is not False:
            reasons.append(f"{grant['id']} was revoked")
        elif not grant["granted"] <= today.isoformat() <= grant["expires"]:
            reasons.append(f"{grant['id']} is not valid on {today}")
        elif grant["used"] >= grant["uses"]:
            reasons.append(f"{grant['id']} is used up")
        else:
            return True, f"{grant['id']}, approved by {grant['approver']} until {grant['expires']}"
    return False, reasons[-1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    for name in ("check", "decide"):
        command = sub.add_parser(name)
        command.add_argument("record", type=pathlib.Path)
        if name == "decide":
            for option in ("--agent", "--action", "--target"):
                command.add_argument(option, required=True)
            command.add_argument("--today", type=datetime.date.fromisoformat, default=datetime.date.today())
    args = parser.parse_args()
    try:
        record = load(args.record)
        if args.command == "check":
            problems = problems_in(record)
            print("\n".join(problems + [f"{'FAIL' if problems else 'PASS'}: {len(record['grants'])} grants, {len(problems)} problems"]))
            return 1 if problems else 0
        allowed, why = decide(record, args.agent, args.action, args.target, args.today)
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
        print(f"REFUSE: the record cannot be read: {error}", file=sys.stderr)
        return 2
    print(f"{'ALLOW' if allowed else 'REFUSE'}: {why}")
    return 0 if allowed else 1


if __name__ == "__main__":
    sys.exit(main())
