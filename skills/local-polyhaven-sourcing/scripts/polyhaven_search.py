#!/usr/bin/env python3
"""Poly Haven catalogue search: named-need browsing that emits LEADS.

Uses the official public API (https://api.polyhaven.com/assets?t=...)
only — the per-type catalogue index the API itself documents. This is
not site scraping: one API call per invocation, descriptive
User-Agent, no crawling of asset pages.

Every result is stamped UNVERIFIED-CLAIM. Poly Haven's position is
that all its assets are CC0, but in this estate a catalogue record is
a claim, not evidence: an asset becomes usable only when
polyhaven_fetch.py's gate confirms the CC0 assertion on the asset's
own page and writes the per-item terms ledger entry.

Stdlib only. Exit codes: 0 = ok (leads may be empty); 3 = input/API error.
"""
import argparse
import json
import sys
import time
import urllib.request

UA = ("PaxEstatePolyHavenSourcing/1.0 (local-polyhaven-sourcing skill; "
      "per-asset CC0 ingest; contact via Qompass AI)")
API = "https://api.polyhaven.com/assets"
REQ_TIMEOUT = 25
TYPE_NAMES = {0: "hdri", 1: "texture", 2: "model"}
TYPE_PARAMS = {"hdris": "hdris", "textures": "textures", "models": "models"}


def fetch_json(url):
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=REQ_TIMEOUT) as resp:
        return json.loads(resp.read().decode("utf-8"))


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("query", nargs="*", help="need words, e.g. 'mud leaves ground'")
    ap.add_argument("--type", choices=sorted(TYPE_PARAMS), default="textures",
                    help="asset class to browse (default: textures)")
    ap.add_argument("--category", default=None,
                    help="API category filter, e.g. --category terrain")
    ap.add_argument("--limit", type=int, default=20)
    ap.add_argument("--out", default=None, help="write leads JSON here (default: stdout)")
    args = ap.parse_args()
    if args.limit < 1 or args.limit > 100:
        print("error: --limit must be 1..100", file=sys.stderr)
        return 3

    url = f"{API}?t={TYPE_PARAMS[args.type]}"
    if args.category:
        url += f"&c={urllib.parse.quote(args.category)}"
    try:
        catalogue = fetch_json(url)
    except Exception as e:  # noqa: BLE001 - named, fail-closed
        print(f"error: catalogue fetch failed ({type(e).__name__}: {e})", file=sys.stderr)
        return 3

    tokens = [t.lower() for t in args.query]
    leads = []
    for asset_id, meta in sorted(catalogue.items()):
        haystack = " ".join([
            asset_id.replace("_", " "),
            str(meta.get("name", "")),
            " ".join(meta.get("categories", [])),
            " ".join(meta.get("tags", [])),
        ]).lower()
        if tokens and not all(t in haystack for t in tokens):
            continue
        leads.append({
            "asset_id": asset_id,
            "name": meta.get("name"),
            "type": TYPE_NAMES.get(meta.get("type"), str(meta.get("type"))),
            "categories": meta.get("categories", []),
            "tags": meta.get("tags", []),
            "authors": meta.get("authors", {}),
            "page_url": f"https://polyhaven.com/a/{asset_id}",
            "claimed_license": "CC0",
            "status": "UNVERIFIED-CLAIM",
        })
        if len(leads) >= args.limit:
            break

    doc = {"source": "api.polyhaven.com", "type": args.type,
           "query": args.query, "leads": leads}
    text = json.dumps(doc, indent=2)
    if args.out:
        with open(args.out, "w", encoding="utf-8") as f:
            f.write(text + "\n")
        print(f"{len(leads)} lead(s) written to {args.out} — all UNVERIFIED-CLAIM; "
              f"run polyhaven_fetch.py to verify + ingest one asset")
    else:
        print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
