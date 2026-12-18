#!/usr/bin/env python3
"""Search the Openverse API and emit licence-claim LEADS.

A lead is an UNVERIFIED CLAIM, never a usable asset. Openverse itself
states it does not verify licensing for individual works; every lead
this script emits must pass openverse_verify.py (source-page licence
check of record) before the item it names may be used for anything.

Stdlib only. Anonymous API access is the route of record (no account,
no key, no spend). Polite pacing, bounded sizes, run deadline.
"""
import argparse
import json
import sys
import time
import urllib.parse
import urllib.request

API = "https://api.openverse.org/v1"
UA = "estate-openverse-sourcing/1.0 (local-openverse-sourcing skill; contact via workspace record)"
REQ_TIMEOUT = 20          # seconds per request
MAX_BYTES = 4_000_000     # response size cap
PACE = 1.0                # seconds between requests
DEADLINE = 300            # whole-run seconds

# Provider -> source class, per the batch-3 review: institutional
# sources (GLAM / agency collections) carry materially stronger
# licence claims than anonymous user uploads. Anything unlisted is
# recorded as user-upload (the weaker class) — never upgraded silently.
INSTITUTIONAL = {
    "smithsonian", "clevelandmuseum", "brooklynmuseum", "europeana",
    "met", "rijksmuseum", "nasa", "si", "nationalgallery", "wellcome",
    "biodiversitylibrary", "geograph", "svgsilh", "wordpress",
    "stocksnap", "rawpixel",
}


def source_class(provider):
    return "institutional" if provider in INSTITUTIONAL else "user-upload"


def fetch_json(url):
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=REQ_TIMEOUT) as resp:
        data = resp.read(MAX_BYTES + 1)
    if len(data) > MAX_BYTES:
        raise ValueError("response exceeds size cap")
    return json.loads(data.decode("utf-8", "replace"))


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("query")
    ap.add_argument("--media", choices=["images", "audio"], default="images")
    ap.add_argument("--license", dest="license", default="cc0,by",
                    help="comma-separated CC codes (default cc0,by: NC/ND excluded)")
    ap.add_argument("--license-type", default=None,
                    choices=["all", "commercial", "modification"],
                    help="Openverse license_type filter (optional)")
    ap.add_argument("--source", default=None, help="provider filter, e.g. wikimedia")
    ap.add_argument("--categories", default=None)
    ap.add_argument("--page-size", type=int, default=10)
    ap.add_argument("--include-mature", action="store_true",
                    help="keep results Openverse flags mature (default: excluded; "
                         "this skill sources for the SFW/shared side)")
    ap.add_argument("--out", default=None, help="write leads JSON here (default stdout)")
    args = ap.parse_args()

    if args.page_size < 1 or args.page_size > 50:
        print("error: --page-size must be 1..50", file=sys.stderr)
        return 2

    provenance = "audio-discovery" if args.media == "audio" else "media"
    params = {"q": args.query, "license": args.license,
              "page_size": args.page_size, "filter_dead": "true"}
    if args.license_type:
        params["license_type"] = args.license_type
    if args.source:
        params["source"] = args.source
    if args.categories:
        params["categories"] = args.categories
    url = f"{API}/{args.media}/?{urllib.parse.urlencode(params)}"

    t0 = time.time()
    try:
        data = fetch_json(url)
    except Exception as e:  # noqa: BLE001 - named failure is the contract
        print(f"error: Openverse API request failed: {e}", file=sys.stderr)
        return 1
    if time.time() - t0 > DEADLINE:
        print("error: run deadline exceeded", file=sys.stderr)
        return 1

    leads = []
    dropped_mature = 0
    for r in data.get("results", []):
        if r.get("mature") and not args.include_mature:
            dropped_mature += 1
            continue
        leads.append({
            "status": "UNVERIFIED-CLAIM",
            "provenance_class": provenance,
            "media": args.media,
            "openverse_id": r.get("id"),
            "title": (r.get("title") or "").strip(),
            "creator": r.get("creator"),
            "creator_url": r.get("creator_url"),
            "provider": r.get("provider"),
            "source_class": source_class(r.get("provider") or ""),
            "source_page_url": r.get("foreign_landing_url"),
            "media_url": r.get("url"),
            "claimed_license": r.get("license"),
            "claimed_license_version": r.get("license_version"),
            "license_url": r.get("license_url"),
            "attribution": r.get("attribution"),
        })

    out = {"query": args.query, "media": args.media,
           "license_filter": args.license,
           "result_count": data.get("result_count"),
           "leads_returned": len(leads),
           "mature_dropped": dropped_mature,
           "leads": leads}
    text = json.dumps(out, indent=2, ensure_ascii=False)
    if args.out:
        with open(args.out, "w", encoding="utf-8") as f:
            f.write(text + "\n")
        print(f"{len(leads)} lead(s) written to {args.out} "
              f"(all UNVERIFIED-CLAIM; {dropped_mature} mature dropped)",
              file=sys.stderr)
    else:
        print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
