#!/usr/bin/env python3
"""Query the marcelscruz/public-apis index LIVE and print UNVERIFIED leads.

The index (db/resources.json) is fetched fresh on every run and held only in
memory. It is never saved, vendored, or snapshotted by this script: a result
is a lead, not evidence. The index's own validation checks entry format and
link reachability only; its six fields (API, Description, Auth, Cors, Link,
Category) carry no licence, pricing, rate limits, or terms. Every lead this
script prints is stamped UNVERIFIED for exactly that reason — licence,
pricing, limits, and terms must be established from the provider's own pages
before anything is built on a lead.

Usage:
    public_apis_leads.py [--query TEXT] [--category NAME] [--limit N]
    public_apis_leads.py --list-categories

Exit codes: 0 = query ran (zero leads is a valid result, printed as such);
2 = the index could not be fetched or parsed.
"""

import argparse
import json
import sys
import urllib.request
from datetime import datetime, timezone

INDEX_URL = (
    "https://raw.githubusercontent.com/marcelscruz/public-apis"
    "/main/db/resources.json"
)
USER_AGENT = "estate-connector-sourcing/1.0 (public-apis lead query)"

CAVEAT = (
    "UNVERIFIED LEADS — source: marcelscruz/public-apis index, queried live. "
    "The index validates entry format and link reachability only; it records "
    "no licence, pricing, rate limits, or terms, and its Auth/Cors values are "
    "maintainer claims. Verify licence, pricing, limits, and terms from the "
    "provider's own pages before building anything on any lead below."
)


def fetch_index():
    request = urllib.request.Request(INDEX_URL, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(request, timeout=30) as response:
        return json.load(response)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--query", help="keyword matched against name + description")
    parser.add_argument("--category", help="category name (case-insensitive, exact)")
    parser.add_argument("--limit", type=int, default=20)
    parser.add_argument("--list-categories", action="store_true")
    args = parser.parse_args()

    try:
        data = fetch_index()
    except Exception as exc:  # fetch/parse failure is an error, never empty leads
        print(f"error: could not fetch the live index: {exc}", file=sys.stderr)
        return 2
    entries = data.get("entries")
    if not isinstance(entries, list):
        print("error: index payload has no 'entries' list", file=sys.stderr)
        return 2

    if args.list_categories:
        counts = {}
        for entry in entries:
            counts[entry["Category"]] = counts.get(entry["Category"], 0) + 1
        for name in sorted(counts):
            print(f"{name}: {counts[name]}")
        print(f"({len(entries)} entries in the live index)")
        return 0

    leads = entries
    if args.category:
        leads = [e for e in leads if e["Category"].lower() == args.category.lower()]
    if args.query:
        needle = args.query.lower()
        leads = [
            e
            for e in leads
            if needle in e["API"].lower() or needle in e["Description"].lower()
        ]

    stamp = datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")
    print(CAVEAT)
    print(f"Queried: {stamp} | index size: {len(entries)} entries")
    print(f"Leads: {len(leads)} (showing at most {args.limit})")
    for entry in leads[: args.limit]:
        print(
            f"- [UNVERIFIED] {entry['API']} ({entry['Category']})"
            f" — auth (claimed): {entry['Auth']}, CORS: {entry['Cors']}"
        )
        print(f"    {entry['Description']}")
        print(f"    Source: {entry['Link']}")
    if not leads:
        print("No leads matched. That is a result, not an error.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
