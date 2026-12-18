#!/usr/bin/env python3
"""Kenney catalogue browse/search — emits leads, never assets.

Fetches a bounded number of kenney.nl asset-listing pages (the main
listing, or one category listing: 2D, 3D, UI, Audio, Pixel,
Textures), parses the kit cards, and filters them client-side
against the query terms. Every emitted kit is a lead stamped
UNVERIFIED-CLAIM: Kenney's site-wide position is that game assets on
the asset pages are CC0, but this skill never trusts a position —
a kit becomes usable only when kenney_fetch.py verifies the CC0
assertion on that kit's OWN page and writes the ledger entry.

Bounded by design (ordinary use, not a mirror): at most 3 listing
pages per run, at most 50 leads out, polite pacing, descriptive
User-Agent. The full catalogue is never walked.

Stdlib only. Exit codes: 0 = leads written; 3 = usage/input error.
"""
import argparse
import json
import re
import sys
import time
import urllib.request
from datetime import datetime
from zoneinfo import ZoneInfo

UA = ("PaxEstateKenneySourcing/1.0 (local-kenney-sourcing skill; "
      "per-kit CC0 ingest; contact via Qompass AI)")
BASE = "https://kenney.nl/assets"
REQ_TIMEOUT = 30
MAX_PAGE_BYTES = 5_000_000
MAX_PAGES = 3
MAX_LEADS = 50
PACE = 1.0
CATEGORIES = ("2D", "3D", "UI", "Audio", "Pixel", "Textures")

# Listing cards carry two anchors per kit: a cover-image anchor (no
# text) and an <h2> name anchor. Both quote styles occur. The slug
# pattern cannot match the category:/series: links (their next char
# after the word is ':'), so those never become leads.
CARD_RE = re.compile(
    r"href=['\"](?:https://kenney\.nl)?/assets/([a-z0-9][a-z0-9-]*)['\"][^>]*>(.*?)</a>",
    re.S | re.I)
TAG_RE = re.compile(r"<[^>]+>")


def now_pt():
    try:
        return datetime.now(ZoneInfo("America/Los_Angeles"))
    except Exception:  # noqa: BLE001
        return datetime.now().astimezone()


def fetch(url):
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=REQ_TIMEOUT) as resp:
        data = resp.read(MAX_PAGE_BYTES + 1)
        if len(data) > MAX_PAGE_BYTES:
            raise ValueError(f"response exceeds {MAX_PAGE_BYTES} bytes: {url}")
        return data.decode("utf-8", errors="replace")


def parse_cards(html):
    """Yield (slug, name) for each kit card on a listing page."""
    seen = set()
    for slug, inner in CARD_RE.findall(html):
        if slug in ("category:2d",) or ":" in slug or slug in seen:
            continue
        name = TAG_RE.sub(" ", inner)
        name = re.sub(r"\s+", " ", name).strip()
        # Cards carry the kit name as their heading text; skip nav-like
        # anchors whose text is a bare category word.
        if not name or name in CATEGORIES or len(name) < 3:
            continue
        seen.add(slug)
        yield slug, name


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("query", nargs="*", help="need terms, matched against kit name/slug (all must hit; empty = browse)")
    ap.add_argument("--category", choices=CATEGORIES, default=None,
                    help="restrict to one catalogue category listing")
    ap.add_argument("--pages", type=int, default=1,
                    help=f"listing pages to read (default 1, max {MAX_PAGES})")
    ap.add_argument("--limit", type=int, default=20,
                    help=f"max leads out (default 20, max {MAX_LEADS})")
    ap.add_argument("--out", default=None, help="write leads JSON here (default: stdout)")
    args = ap.parse_args()

    if not (1 <= args.pages <= MAX_PAGES):
        print(f"error: --pages must be 1..{MAX_PAGES}", file=sys.stderr)
        return 3
    if not (1 <= args.limit <= MAX_LEADS):
        print(f"error: --limit must be 1..{MAX_LEADS}", file=sys.stderr)
        return 3

    base = f"{BASE}/category:{args.category}" if args.category else BASE
    terms = [t.lower() for t in args.query]
    kits = {}
    for page in range(1, args.pages + 1):
        url = base if page == 1 else f"{base}/page:{page}"
        if page > 1:
            time.sleep(PACE)
        try:
            html = fetch(url)
        except Exception as e:  # noqa: BLE001 - a later page failing just ends the browse
            if page == 1:
                print(f"error: listing unreachable ({type(e).__name__}: {e})", file=sys.stderr)
                return 3
            break
        new = 0
        for slug, name in parse_cards(html):
            if slug not in kits:
                kits[slug] = name
                new += 1
        if new == 0:
            break

    leads = []
    for slug, name in sorted(kits.items(), key=lambda kv: kv[1].lower()):
        hay = f"{name} {slug.replace('-', ' ')}".lower()
        if terms and not all(t in hay for t in terms):
            continue
        leads.append({
            "kit_name": name,
            "slug": slug,
            "page_url": f"{BASE}/{slug}",
            "category": args.category or "browse",
            "claimed_licence": "CC0 (Kenney site position — UNVERIFIED until the gate checks this kit's own page)",
            "status": "UNVERIFIED-CLAIM",
        })
        if len(leads) >= args.limit:
            break

    doc = {
        "source": "kenney.nl asset listing (leads only; nothing downloaded)",
        "generated": now_pt().strftime("%Y-%m-%d %H:%M %Z"),
        "query": args.query,
        "category": args.category,
        "leads": leads,
    }
    text = json.dumps(doc, indent=2, ensure_ascii=False)
    if args.out:
        with open(args.out, "w", encoding="utf-8") as f:
            f.write(text + "\n")
        print(f"{len(leads)} lead(s) written to {args.out} — all UNVERIFIED-CLAIM; "
              f"run kenney_fetch.py per selected kit to verify + ingest")
    else:
        print(text)
    return 0


if __name__ == "__main__":
    sys.exit(main())
