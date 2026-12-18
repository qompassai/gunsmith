#!/usr/bin/env python3
"""The Openverse verification gate: source-page licence check of record.

Takes leads emitted by openverse_search.py (UNVERIFIED-CLAIMs) and, for
each one, fetches the work's page AT THE SOURCE PROVIDER — never the
Openverse record — and compares the licence the source page itself
asserts against the licence Openverse claimed.

Verdicts (fail-closed; only VERIFIED is usable):
  VERIFIED               source page asserts the claimed licence
                         (code + version). A per-item terms ledger
                         entry is written.
  REFUSED-CONTRADICTION  source page asserts a different licence, or
                         all-rights-reserved. The contradiction is
                         written to the ledger. Never usable.
  HELD                   source page unreachable, or asserts no licence
                         the gate can read. Ambiguity never passes.
                         Written to the ledger as HELD.

The gate fetches the source *page* only; it never downloads the media
file. Downloading into a title tree happens downstream of a VERIFIED
ledger entry, by the consumer, not by this skill.

Stdlib only. Bounded fetches, polite pacing, per-run lead cap.
Exit codes: 0 = every lead VERIFIED; 1 = any REFUSED; 2 = any HELD
(and none refused); 3 = usage/input error.
"""
import argparse
import json
import re
import sys
import time
import urllib.request
from datetime import datetime
from zoneinfo import ZoneInfo

UA = "estate-openverse-sourcing/1.0 (local-openverse-sourcing skill; contact via workspace record)"
REQ_TIMEOUT = 25
MAX_PAGE_BYTES = 3_000_000
PACE = 1.0
MAX_LEADS = 20

CC_URL_RES = [
    (re.compile(r"creativecommons\.org/licenses/([a-z0-9-]+)/(\d+\.\d+)", re.I), None),
    (re.compile(r"creativecommons\.org/publicdomain/zero/(\d+\.\d+)", re.I), "cc0"),
    (re.compile(r"creativecommons\.org/publicdomain/mark/(\d+\.\d+)", re.I), "pdm"),
]
ARR_RE = re.compile(r"all rights reserved", re.I)


def now_pt():
    try:
        return datetime.now(ZoneInfo("America/Los_Angeles"))
    except Exception:  # noqa: BLE001
        return datetime.now().astimezone()


def find_licences(html):
    """Return a set of (code, version) the page asserts via CC URLs."""
    found = set()
    for rx, fixed in CC_URL_RES:
        for m in rx.finditer(html):
            if fixed:
                found.add((fixed, m.group(1)))
            else:
                found.add((m.group(1).lower(), m.group(2)))
    return found


def fetch_page(url):
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=REQ_TIMEOUT) as resp:
        status = getattr(resp, "status", 200)
        data = resp.read(MAX_PAGE_BYTES + 1)
    if len(data) > MAX_PAGE_BYTES:
        data = data[:MAX_PAGE_BYTES]
    return status, data.decode("utf-8", "replace")


def ledger_entry(lead, verdict, detail, when):
    lic = f"{(lead.get('claimed_license') or '?').upper()} {lead.get('claimed_license_version') or ''}".strip()
    lines = [
        f"## {when:%Y-%m-%d} — {lead.get('title') or '(untitled)'}",
        "",
        f"- Item: {lead.get('title') or '(untitled)'} ({lead.get('media') or 'media'})",
        "- Route: verified-claim via Openverse — Openverse lead, then source-page licence check of record (this entry).",
        f"- Source page: {lead.get('source_page_url')}",
        f"- Source: {lead.get('provider')} (source class: {lead.get('source_class')})",
        f"- Creator: {lead.get('creator')} ({lead.get('creator_url')})",
        f"- Claimed licence (Openverse record, UNVERIFIED CLAIM at lead time): {lic} — {lead.get('license_url')}",
        f"- Source-page evidence: {detail}",
        f"- Provenance class: {lead.get('provenance_class')}",
        f"- Attribution string of record: {lead.get('attribution')}",
        f"- Verdict: **{verdict}**",
        f"- Checker: openverse_verify.py (local-openverse-sourcing skill), {when:%Y-%m-%d %H:%M %Z}",
        "",
    ]
    return "\n".join(lines)


def check_lead(lead, when):
    claimed = ((lead.get("claimed_license") or "").lower(),
               str(lead.get("claimed_license_version") or ""))
    url = lead.get("source_page_url")
    if not url:
        return "HELD", "no source page URL on the lead; nothing to check against"
    try:
        status, html = fetch_page(url)
    except Exception as e:  # noqa: BLE001 - unreachable fails closed, named
        return "HELD", f"source page unreachable ({type(e).__name__}: {e}); fail-closed"
    found = find_licences(html)
    where = f"HTTP {status}" if status else "local file"
    creator = (lead.get("creator") or "").strip()
    creator_note = ""
    if creator:
        hit = creator.lower() in html.lower()
        creator_note = f" Creator name {'found' if hit else 'NOT found'} on source page (evidence note only)."
    if claimed in found:
        ev = ", ".join(f"{c.upper()} {v}" for c, v in sorted(found))
        return "VERIFIED", (f"page ({where}) asserts the claimed licence; "
                            f"licence(s) asserted on page: {ev}.{creator_note}")
    if found:
        ev = ", ".join(f"{c.upper()} {v}" for c, v in sorted(found))
        return "REFUSED-CONTRADICTION", (f"page ({where}) asserts {ev}, "
                                         f"not the claimed {claimed[0].upper()} {claimed[1]}.{creator_note}")
    if ARR_RE.search(html):
        return "REFUSED-CONTRADICTION", (f"page ({where}) asserts all-rights-reserved "
                                         f"and no CC licence; contradicts the claimed "
                                         f"{claimed[0].upper()} {claimed[1]}.{creator_note}")
    return "HELD", (f"page ({where}) asserts no licence the gate can read "
                    f"(no creativecommons.org licence URL found); ambiguous, fail-closed.{creator_note}")


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("leads", help="leads JSON from openverse_search.py")
    ap.add_argument("--ledger", required=True,
                    help="per-item terms ledger file to append entries to")
    ap.add_argument("--index", type=int, default=None,
                    help="check only this lead index (default: all, capped)")
    args = ap.parse_args()

    try:
        with open(args.leads, encoding="utf-8") as f:
            doc = json.load(f)
        leads = doc["leads"] if isinstance(doc, dict) else doc
    except Exception as e:  # noqa: BLE001
        print(f"error: cannot read leads: {e}", file=sys.stderr)
        return 3
    if args.index is not None:
        leads = [leads[args.index]]
    if len(leads) > MAX_LEADS:
        print(f"error: {len(leads)} leads exceeds per-run cap {MAX_LEADS}; split the run",
              file=sys.stderr)
        return 3

    when = now_pt()
    worst = 0
    entries = []
    for i, lead in enumerate(leads):
        if i:
            time.sleep(PACE)
        verdict, detail = check_lead(lead, when)
        print(f"[{verdict}] {lead.get('title')!r} — {detail}")
        entries.append(ledger_entry(lead, verdict, detail, when))
        if verdict == "REFUSED-CONTRADICTION":
            worst = max(worst, 1)
        elif verdict == "HELD":
            worst = max(worst, 2) if worst != 1 else 1
    with open(args.ledger, "a", encoding="utf-8") as f:
        f.write("\n".join(entries))
    print(f"ledger: {len(entries)} entr(ies) appended to {args.ledger}")
    return worst


if __name__ == "__main__":
    sys.exit(main())
