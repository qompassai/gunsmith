#!/usr/bin/env python3
"""Check a scoping record: every instrument answered, every answer backed by a fact, a fresh official source and an owner.

It checks the record, not the law. A pass means the questions were answered, never that anyone is compliant.
"""
import argparse
import datetime
import json
import pathlib
import re
import sys
from urllib.parse import urlsplit

STATUSES = ("applies", "does-not-apply", "unknown")
FRESH = datetime.timedelta(days=90)
CLAIM = re.compile(r"\b(?:is|are|fully|now|we're|be)\s+(?:compliant|certified)\b|\bguarantee[sd]?\b|合规|已认证", re.I)


def words(row, field):
    value = row.get(field)
    return value.strip() if isinstance(value, str) else ""


def official(url, hosts):
    parts = urlsplit(url)
    host = (parts.hostname or "").lower()
    return parts.scheme == "https" and any(host == h or host.endswith("." + h) for h in hosts)


def check(record, known, today):
    if record.get("format") != "compliance-scope/1":
        raise ValueError("not a compliance-scope/1 record")
    problems, rows = [], {}
    if not words(record, "subject") or not words(record, "activity"):
        problems.append("record: subject and activity must say who and what is in scope")
    for row in record["rows"]:
        name = row.get("instrument")
        if name not in known:
            problems.append(f"{name}: not in the instrument list; add it there with its official source first")
        elif name in rows:
            problems.append(f"{name}: answered twice")
        else:
            rows[name] = row
    for name, instrument in known.items():
        row = rows.get(name)
        if row is None:
            problems.append(f"{name}: not answered")
            continue
        status = row.get("status")
        if status not in STATUSES:
            problems.append(f"{name}: status must be one of {', '.join(STATUSES)}")
        if len(words(row, "fact").split()) < 4:
            problems.append(f"{name}: state the fact that decides it")
        if not words(row, "owner"):
            problems.append(f"{name}: no owner")
        if status in ("applies", "unknown") and not words(row, "next"):
            problems.append(f"{name}: no next step")
        source = row.get("source") or {}
        if not official(words(source, "url"), instrument["hosts"]):
            problems.append(f"{name}: the source is not on {' or '.join(instrument['hosts'])}")
        try:
            age = today - datetime.date.fromisoformat(words(source, "checked"))
        except ValueError:
            problems.append(f"{name}: no date for when the source was checked")
        else:
            if not datetime.timedelta(0) <= age <= FRESH:
                problems.append(f"{name}: the source was checked {age.days} days ago; check it again")
        if any(CLAIM.search(words(row, f)) for f in ("fact", "next")):
            problems.append(f"{name}: claims a result this record cannot show")
    counts = {s: sum(r.get("status") == s for r in rows.values()) for s in STATUSES}
    return problems, counts


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("record", type=pathlib.Path)
    parser.add_argument("--today", type=datetime.date.fromisoformat, default=datetime.date.today())
    args = parser.parse_args()
    listing = pathlib.Path(__file__).resolve().parent.parent / "references/instruments.json"
    try:
        known = {i["id"]: i for i in json.loads(listing.read_text(encoding="utf-8"))["instruments"]}
        problems, counts = check(json.loads(args.record.read_text(encoding="utf-8")), known, args.today)
    except (OSError, ValueError, KeyError, TypeError, AttributeError) as error:
        print(f"cannot check: {type(error).__name__}: {error}", file=sys.stderr)
        return 2
    print("\n".join(problems + [", ".join(f"{n} {s}" for s, n in counts.items()),
                                f"{'INCOMPLETE' if problems else 'COMPLETE'}: {len(known)} instruments, {len(problems)} problems"]))
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
