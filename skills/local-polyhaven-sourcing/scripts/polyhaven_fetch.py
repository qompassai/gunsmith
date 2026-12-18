#!/usr/bin/env python3
"""The Poly Haven gate + single-asset ingest.

One asset per run, never a batch, never a mirror — Poly Haven's site
terms bar scraping/data-mining even though its assets are CC0, so
this tool exists to make per-asset ingest the only shape available.

Gate (fail-closed; only VERIFIED downloads anything):
  1. Fetch the asset's own page (https://polyhaven.com/a/<id>) and
     read the licence IT asserts. VERIFIED requires the page's CC0
     assertion: a creativecommons.org/publicdomain/zero/1.0 licence
     URL (the page's JSON-LD `license` field carries exactly this).
  2. Page asserts a different licence, or all-rights-reserved ->
     REFUSED-CONTRADICTION (ledger entry, no download, exit 1).
  3. Page unreachable or asserts no readable licence -> HELD
     (ledger entry, no download, exit 2).
  4. VERIFIED -> resolve ONE file via the official API
     (https://api.polyhaven.com/files/<id>), download it from
     dl.polyhaven.org, and check the bytes twice: MD5 against the
     API's published MD5, and a computed SHA-256 recorded in the
     ledger. MD5 mismatch -> HASH-MISMATCH (ledger entry, file
     quarantined by rename, exit 3) — never silently usable.

Every outcome — verified, refused, held, mismatched — is a per-item
terms-ledger entry. The ledger is the evidence; the doctrine changes
usability, never the evidence.

Test hooks (used by the planted controls, never needed in real runs):
  --page-file PATH   read the asset page from a local file instead of
                     fetching it (the files API + download still run
                     only if the fixture page verifies).

Stdlib only. Polite pacing, descriptive User-Agent, bounded sizes.
Exit codes: 0 = VERIFIED + downloaded + hashes match; 1 = REFUSED;
2 = HELD; 3 = usage/input error or HASH-MISMATCH.
"""
import argparse
import hashlib
import json
import re
import sys
import time
import urllib.request
from datetime import datetime
from pathlib import Path
from zoneinfo import ZoneInfo

UA = ("PaxEstatePolyHavenSourcing/1.0 (local-polyhaven-sourcing skill; "
      "per-asset CC0 ingest; contact via Qompass AI)")
API = "https://api.polyhaven.com"
REQ_TIMEOUT = 30
MAX_PAGE_BYTES = 5_000_000
MAX_FILE_BYTES = 512 * 1024 * 1024  # per-asset ingest is a deliberate act; proofs stay small
PACE = 1.0

CC0_RE = re.compile(r"creativecommons\.org/publicdomain/zero/(\d+\.\d+)", re.I)
CC_LIC_RE = re.compile(r"creativecommons\.org/licenses/([a-z0-9-]+)/(\d+\.\d+)", re.I)
ARR_RE = re.compile(r"all rights reserved", re.I)


def now_pt():
    try:
        return datetime.now(ZoneInfo("America/Los_Angeles"))
    except Exception:  # noqa: BLE001
        return datetime.now().astimezone()


def fetch(url, max_bytes):
    req = urllib.request.Request(url, headers={"User-Agent": UA})
    with urllib.request.urlopen(req, timeout=REQ_TIMEOUT) as resp:
        data = resp.read(max_bytes + 1)
        if len(data) > max_bytes:
            raise ValueError(f"response exceeds {max_bytes} bytes: {url}")
        return resp.status, data


def page_verdict(html):
    """(verdict, evidence) from the asset page's own licence assertion."""
    if CC0_RE.search(html):
        v = CC0_RE.search(html).group(1)
        return "VERIFIED", f"page asserts CC0 {v} (creativecommons.org/publicdomain/zero/{v}/)"
    other = CC_LIC_RE.findall(html)
    if other:
        ev = ", ".join(f"{c.upper()} {v}" for c, v in sorted(set(other)))
        return "REFUSED-CONTRADICTION", f"page asserts {ev}, not CC0"
    if ARR_RE.search(html):
        return "REFUSED-CONTRADICTION", "page asserts all-rights-reserved and no CC licence"
    return "HELD", "page asserts no licence the gate can read (no creativecommons.org licence URL); fail-closed"


def flatten_files(node, prefix=()):
    """Yield (path_tuple, leaf) for every downloadable leaf in the files tree."""
    if isinstance(node, dict):
        if "url" in node:
            yield prefix, node
        else:
            for key, val in node.items():
                yield from flatten_files(val, prefix + (str(key),))


def ledger_entry(fields):
    lines = [f"## {fields['asset_id']} — {fields['verdict']}"]
    for key in ("route", "asset_name", "licence", "evidence", "page_url",
                "file_url", "file", "fetch_date", "size_bytes",
                "md5_api", "md5_computed", "sha256", "local_path",
                "checker", "note"):
        if fields.get(key) is not None:
            lines.append(f"- {key}: {fields[key]}")
    return "\n".join(lines) + "\n"


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("asset_id", help="Poly Haven asset id, e.g. brown_mud_leaves_01")
    ap.add_argument("--map", default="Diffuse", help="file map to fetch (default: Diffuse)")
    ap.add_argument("--res", default="1k", help="resolution (default: 1k)")
    ap.add_argument("--format", default="jpg", help="file format (default: jpg)")
    ap.add_argument("--outdir", required=True, help="directory the one file lands in")
    ap.add_argument("--ledger", required=True, help="per-item terms ledger to append to")
    ap.add_argument("--page-file", default=None, help="test hook: read asset page from local file")
    args = ap.parse_args()

    when = now_pt()
    base = {
        "asset_id": args.asset_id,
        "route": "verified-claim via Poly Haven (per-asset ingest, official API)",
        "page_url": f"https://polyhaven.com/a/{args.asset_id}",
        "fetch_date": when.strftime("%Y-%m-%d %H:%M %Z"),
        "checker": "local-polyhaven-sourcing/scripts/polyhaven_fetch.py",
    }

    def finish(verdict, code, **extra):
        entry = ledger_entry({**base, "verdict": verdict, **extra})
        Path(args.ledger).parent.mkdir(parents=True, exist_ok=True)
        with open(args.ledger, "a", encoding="utf-8") as f:
            f.write(entry + "\n")
        print(f"[{verdict}] {args.asset_id} — ledger entry appended to {args.ledger}")
        return code

    # --- Gate: the asset page's own licence assertion -------------------
    if args.page_file:
        try:
            html = Path(args.page_file).read_text(encoding="utf-8", errors="replace")
            where = f"local page file {args.page_file}"
        except OSError as e:
            print(f"error: cannot read --page-file: {e}", file=sys.stderr)
            return 3
    else:
        try:
            _, raw = fetch(base["page_url"], MAX_PAGE_BYTES)
            html = raw.decode("utf-8", errors="replace")
            where = "live asset page"
        except Exception as e:  # noqa: BLE001 - unreachable fails closed, named
            return finish("HELD", 2, licence="unverified",
                          evidence=f"asset page unreachable ({type(e).__name__}: {e}); fail-closed")
    verdict, evidence = page_verdict(html)
    if verdict == "REFUSED-CONTRADICTION":
        return finish(verdict, 1, licence="NOT CC0", evidence=f"{evidence} ({where})")
    if verdict == "HELD":
        return finish(verdict, 2, licence="unverified", evidence=f"{evidence} ({where})")

    # --- VERIFIED: resolve exactly one file through the official API ----
    time.sleep(PACE)
    try:
        _, raw = fetch(f"{API}/files/{args.asset_id}", MAX_PAGE_BYTES)
        files = json.loads(raw.decode("utf-8"))
        _, raw = fetch(f"{API}/info/{args.asset_id}", MAX_PAGE_BYTES)
        info = json.loads(raw.decode("utf-8"))
    except Exception as e:  # noqa: BLE001
        return finish("HELD", 2, licence="CC0 (page-verified)",
                      evidence=f"{evidence}; files/info API failed ({type(e).__name__}: {e})")

    wanted = (args.map.lower(), args.res.lower(), args.format.lower())
    matches = []
    for path, leaf in flatten_files(files):
        low = tuple(p.lower() for p in path)
        if all(w in low for w in wanted) and "include" not in low:
            matches.append((path, leaf))
    if len(matches) != 1:
        cands = "; ".join("/".join(p) for p, _ in matches) or "none"
        print(f"error: selector map={args.map} res={args.res} format={args.format} "
              f"matched {len(matches)} file(s): {cands}", file=sys.stderr)
        return finish("HELD", 2, licence="CC0 (page-verified)", evidence=evidence,
                      note=f"file selector ambiguous/absent: {cands}")

    path, leaf = matches[0]
    url = leaf["url"]
    time.sleep(PACE)
    try:
        _, data = fetch(url, MAX_FILE_BYTES)
    except Exception as e:  # noqa: BLE001
        return finish("HELD", 2, licence="CC0 (page-verified)", evidence=evidence,
                      file_url=url, note=f"download failed ({type(e).__name__}: {e})")

    outdir = Path(args.outdir)
    outdir.mkdir(parents=True, exist_ok=True)
    dest = outdir / Path(url).name
    dest.write_bytes(data)
    md5_computed = hashlib.md5(data).hexdigest()
    sha256 = hashlib.sha256(data).hexdigest()
    common = dict(licence="CC0", evidence=evidence, file_url=url,
                  file="/".join(path), size_bytes=len(data),
                  asset_name=info.get("name"), md5_api=leaf.get("md5"),
                  md5_computed=md5_computed, sha256=sha256)
    if leaf.get("md5") and md5_computed != leaf["md5"]:
        bad = dest.with_suffix(dest.suffix + ".hash-mismatch")
        dest.rename(bad)
        return finish("HASH-MISMATCH", 3, local_path=str(bad),
                      note="downloaded bytes do not match the API MD5; quarantined, NOT usable",
                      **common)
    print(f"VERIFIED + downloaded: {dest} ({len(data)} bytes, sha256 {sha256[:16]}...)")
    return finish("VERIFIED", 0, local_path=str(dest), **common)


if __name__ == "__main__":
    sys.exit(main())
