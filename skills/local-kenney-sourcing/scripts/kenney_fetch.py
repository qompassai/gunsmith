#!/usr/bin/env python3
"""The Kenney gate + single-kit ingest.

One kit per run, never a batch, never a mirror. Kenney's site-wide
position is that all game assets on the asset pages are public
domain (CC0) — but a position is a claim, and some content Kenney
hosts or sells is NOT a free CC0 kit (the paid All-in-1 bundle, the
Kenney logo). So this tool makes per-kit ingest the only shape
available, and gates it on the kit's OWN page:

Gate (fail-closed; only VERIFIED downloads anything):
  1. Fetch the kit's own page (https://kenney.nl/assets/<slug>) and
     read the licence IT asserts. VERIFIED requires the page's CC0
     assertion: a creativecommons.org/publicdomain/zero/1.0 licence
     URL (the page's "CC0 License" badge links exactly this).
  2. Page asserts a different CC licence, or all-rights-reserved ->
     REFUSED-CONTRADICTION (ledger entry, no download, exit 1).
  3. Page unreachable or asserts no readable licence -> HELD
     (ledger entry, no download, exit 2).
  4. VERIFIED -> resolve the kit's ONE zip from that same page —
     a direct .zip link, or the site's own free-download flow (the
     page's data-download-id, exchanged at the page's own
     download-link endpoint in the same session, exactly as the
     page's script does for "Continue without donating") — download
     it, and compute its SHA-256 for the ledger (Kenney publishes
     no per-file hash, so the ledger hash is the estate's own
     record of the bytes fetched). The zip's
     bundled licence file is then read as a second witness: if it
     contradicts CC0, the zip is quarantined by rename and the
     verdict is CONTRADICTION-AFTER-DOWNLOAD (exit 3) — never
     silently usable.

Every outcome — verified, refused, held, contradicted — is a
per-item terms-ledger entry. The ledger is the evidence; the
doctrine changes usability, never the evidence.

Test hooks (used by the planted controls, never needed in real runs):
  --page-file PATH   read the kit page from a local file instead of
                     fetching it (the download still runs only if
                     the fixture page verifies AND carries a zip
                     link; fixtures normally refuse/hold first).

Stdlib only. Polite pacing, descriptive User-Agent, bounded sizes.
Exit codes: 0 = VERIFIED + downloaded + hash recorded;
1 = REFUSED; 2 = HELD; 3 = usage/input error or
CONTRADICTION-AFTER-DOWNLOAD.
"""
import argparse
import hashlib
import html as html_mod
import io
import json
import re
import sys
import time
import urllib.request
import zipfile
from http.cookiejar import CookieJar
from datetime import datetime
from pathlib import Path
from zoneinfo import ZoneInfo

UA = ("PaxEstateKenneySourcing/1.0 (local-kenney-sourcing skill; "
      "per-kit CC0 ingest; contact via Qompass AI)")
BASE = "https://kenney.nl/assets"
REQ_TIMEOUT = 30
MAX_PAGE_BYTES = 5_000_000
MAX_FILE_BYTES = 512 * 1024 * 1024  # per-kit ingest is a deliberate act; proofs stay small
PACE = 1.0

CC0_RE = re.compile(r"creativecommons\.org/publicdomain/zero/(\d+\.\d+)", re.I)
CC_LIC_RE = re.compile(r"creativecommons\.org/licenses/([a-z0-9-]+)/(\d+\.\d+)", re.I)
ARR_RE = re.compile(r"all rights reserved", re.I)
TITLE_RE = re.compile(r"<title>(.*?)</title>", re.S | re.I)
ZIP_RE = re.compile(r"""href=['"]([^'"]+\.zip)['"]""", re.I)
LICENCE_FILE_RE = re.compile(r"(?i)(^|/)licen[cs]e[^/]*\.txt$|(^|/)license\.md$")


def now_pt():
    try:
        return datetime.now(ZoneInfo("America/Los_Angeles"))
    except Exception:  # noqa: BLE001
        return datetime.now().astimezone()


class Fetcher:
    """One cookie-aware session, mirroring what a browser does on the
    kit page: the page fetch primes the session cookie, and the
    download-link request carries the kit page as Referer — the
    site's own 'Continue without donating' flow, nothing more."""

    def __init__(self):
        self.opener = urllib.request.build_opener(
            urllib.request.HTTPCookieProcessor(CookieJar()))

    def fetch(self, url, max_bytes, referer=None):
        headers = {"User-Agent": UA}
        if referer:
            headers["Referer"] = referer
        req = urllib.request.Request(url, headers=headers)
        with self.opener.open(req, timeout=REQ_TIMEOUT) as resp:
            data = resp.read(max_bytes + 1)
            if len(data) > max_bytes:
                raise ValueError(f"response exceeds {max_bytes} bytes: {url}")
            return resp.status, data


# Module-level default session (the CLI's one run = one session).
_default_fetcher = Fetcher()


def fetch(url, max_bytes, referer=None):
    return _default_fetcher.fetch(url, max_bytes, referer=referer)


def page_verdict(html):
    """(verdict, evidence) from the kit page's own licence assertion."""
    m = CC0_RE.search(html)
    if m:
        v = m.group(1)
        return "VERIFIED", f"page asserts CC0 {v} (creativecommons.org/publicdomain/zero/{v}/)"
    other = CC_LIC_RE.findall(html)
    if other:
        ev = ", ".join(f"{c.upper()} {v}" for c, v in sorted(set(other)))
        return "REFUSED-CONTRADICTION", f"page asserts {ev}, not CC0"
    if ARR_RE.search(html):
        return "REFUSED-CONTRADICTION", "page asserts all-rights-reserved and no CC licence"
    return "HELD", "page asserts no licence the gate can read (no creativecommons.org licence URL); fail-closed"


def kit_name(html, slug):
    m = TITLE_RE.search(html)
    if m:
        name = re.sub(r"\s+", " ", html_mod.unescape(m.group(1))).strip()
        name = re.sub(r"\s*·\s*Kenney\s*$", "", name)
        if name:
            return name
    return slug


DOWNLOAD_ID_RE = re.compile(r"""data-download-id=['"]([0-9a-fA-F]+)['"]""")


def resolve_zip(fetcher, html, slug, page_url):
    """Resolve the kit's one download URL from its own page.

    Stage 1: a direct .zip href on the page, uniquely the kit's.
    Stage 2: the site's own free-download flow — the page's
    "Continue without donating" anchor carries a data-download-id
    (hex of 'assets/<slug>'), which the page's own script exchanges
    at https://kenney.nl/download-link/<id> for a JSON {url}. The
    id is used only when it decodes to exactly this kit's path;
    anything else is refused, never guessed around.
    Returns (url, None) or (None, why).
    """
    urls = []
    for u in ZIP_RE.findall(html):
        if u.startswith("/"):
            u = "https://kenney.nl" + u
        if u not in urls:
            urls.append(u)
    own = [u for u in urls if f"/assets/{slug}/" in u]
    pool = own or urls
    if len(pool) == 1:
        return pool[0], None
    if len(pool) > 1:
        return None, f"{len(pool)} distinct .zip links on the page, none uniquely the kit's: {'; '.join(pool)}"
    m = DOWNLOAD_ID_RE.search(html)
    if not m:
        return None, "no .zip link and no data-download-id on the kit page; the gate never guesses URLs"
    dlid = m.group(1)
    try:
        decoded = bytes.fromhex(dlid).decode("utf-8")
    except Exception:  # noqa: BLE001
        return None, "data-download-id is not valid hex; refusing to use it"
    if decoded != f"assets/{slug}":
        return None, f"data-download-id decodes to {decoded!r}, not this kit's path; refusing to use it"
    try:
        _, raw = fetcher.fetch(f"https://kenney.nl/download-link/{dlid}",
                               MAX_PAGE_BYTES, referer=page_url)
        doc = json.loads(raw.decode("utf-8", errors="replace"))
    except Exception as e:  # noqa: BLE001
        return None, f"download-link exchange failed ({type(e).__name__}: {e})"
    url = doc.get("url") if isinstance(doc, dict) else None
    if not url or not isinstance(url, str) or not url.startswith("https://"):
        return None, "download-link response carried no https url"
    return url, None


def zip_licence_witness(data):
    """Read the zip's bundled licence file as a second witness.

    Returns (status, detail, listing) where status is one of
    'cc0', 'contradiction', 'absent', 'unreadable'; listing is
    (count, first_names) of the zip contents.
    """
    try:
        zf = zipfile.ZipFile(io.BytesIO(data))
    except zipfile.BadZipFile:
        return "unreadable", "downloaded file is not a readable zip", (0, [])
    names = zf.namelist()
    listing = (len(names), names[:20])
    lic = [n for n in names if LICENCE_FILE_RE.search(n)]
    if not lic:
        return "absent", "zip bundles no licence file; the page assertion stands as the evidence of record", listing
    try:
        text = zf.read(lic[0]).decode("utf-8", errors="replace")
    except Exception as e:  # noqa: BLE001
        return "unreadable", f"licence file {lic[0]} unreadable ({type(e).__name__}: {e})", listing
    if CC0_RE.search(text) or re.search(r"\bCC0\b", text) or "public domain" in text.lower():
        return "cc0", f"zip licence file {lic[0]} asserts CC0/public domain, agreeing with the page", listing
    other = CC_LIC_RE.findall(text)
    if other:
        ev = ", ".join(f"{c.upper()} {v}" for c, v in sorted(set(other)))
        return "contradiction", f"zip licence file {lic[0]} asserts {ev}, contradicting the page's CC0", listing
    return "contradiction", f"zip licence file {lic[0]} asserts no CC0/public-domain terms the gate can read", listing


def ledger_entry(fields):
    lines = [f"## {fields['slug']} — {fields['verdict']}"]
    for key in ("route", "kit_name", "licence", "evidence", "page_url",
                "file_url", "fetch_date", "size_bytes", "sha256",
                "zip_files", "zip_licence", "local_path",
                "checker", "note"):
        if fields.get(key) is not None:
            lines.append(f"- {key}: {fields[key]}")
    return "\n".join(lines) + "\n"


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("slug", help="Kenney kit slug, e.g. crosshair-pack (or a full kenney.nl/assets/<slug> URL)")
    ap.add_argument("--outdir", required=True, help="directory the one zip lands in")
    ap.add_argument("--ledger", required=True, help="per-item terms ledger to append to")
    ap.add_argument("--page-file", default=None, help="test hook: read kit page from local file")
    args = ap.parse_args()

    slug = args.slug.rstrip("/")
    if "/assets/" in slug:
        slug = slug.split("/assets/")[-1]
    if not re.fullmatch(r"[a-z0-9][a-z0-9-]*", slug):
        print(f"error: not a kit slug: {args.slug!r}", file=sys.stderr)
        return 3

    when = now_pt()
    base = {
        "slug": slug,
        "route": "verified-claim via Kenney (per-kit ingest, official page)",
        "page_url": f"{BASE}/{slug}",
        "fetch_date": when.strftime("%Y-%m-%d %H:%M %Z"),
        "checker": "local-kenney-sourcing/scripts/kenney_fetch.py",
    }

    def finish(verdict, code, **extra):
        entry = ledger_entry({**base, "verdict": verdict, **extra})
        Path(args.ledger).parent.mkdir(parents=True, exist_ok=True)
        with open(args.ledger, "a", encoding="utf-8") as f:
            f.write(entry + "\n")
        print(f"[{verdict}] {slug} — ledger entry appended to {args.ledger}")
        return code

    # --- Gate: the kit page's own licence assertion ---------------------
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
            where = "live kit page"
        except Exception as e:  # noqa: BLE001 - unreachable fails closed, named
            return finish("HELD", 2, licence="unverified",
                          evidence=f"kit page unreachable ({type(e).__name__}: {e}); fail-closed")
    name = kit_name(html, slug)
    verdict, evidence = page_verdict(html)
    if verdict == "REFUSED-CONTRADICTION":
        return finish(verdict, 1, kit_name=name, licence="NOT CC0",
                      evidence=f"{evidence} ({where})")
    if verdict == "HELD":
        return finish(verdict, 2, kit_name=name, licence="unverified",
                      evidence=f"{evidence} ({where})")

    # --- VERIFIED: resolve exactly one zip from the same page -----------
    url, why = resolve_zip(_default_fetcher, html, slug, base["page_url"])
    if url is None:
        return finish("HELD", 2, kit_name=name, licence="CC0 (page-verified)",
                      evidence=evidence, note=why)
    time.sleep(PACE)
    try:
        _, data = fetch(url, MAX_FILE_BYTES, referer=base["page_url"])
    except Exception as e:  # noqa: BLE001
        return finish("HELD", 2, kit_name=name, licence="CC0 (page-verified)",
                      evidence=evidence, file_url=url,
                      note=f"download failed ({type(e).__name__}: {e})")

    outdir = Path(args.outdir)
    outdir.mkdir(parents=True, exist_ok=True)
    dest_name = Path(url.split("?")[0]).name
    if not dest_name.lower().endswith(".zip"):
        # Signed download URLs end in a bare token; give the kit its
        # own name so the file on disk says what it is.
        dest_name = f"{slug}.zip"
    dest = outdir / dest_name
    dest.write_bytes(data)
    sha256 = hashlib.sha256(data).hexdigest()
    status, detail, (count, _first) = zip_licence_witness(data)
    common = dict(kit_name=name, licence="CC0", evidence=evidence, file_url=url,
                  size_bytes=len(data), sha256=sha256, zip_files=count,
                  zip_licence=detail)
    if status == "contradiction":
        bad = dest.with_suffix(dest.suffix + ".licence-contradiction")
        dest.rename(bad)
        return finish("CONTRADICTION-AFTER-DOWNLOAD", 3, local_path=str(bad),
                      note="zip licence file contradicts the page's CC0 assertion; quarantined, NOT usable",
                      **common)
    if status == "unreadable":
        bad = dest.with_suffix(dest.suffix + ".unreadable")
        dest.rename(bad)
        return finish("HELD", 2, local_path=str(bad),
                      note="downloaded file could not be read as a zip; quarantined pending a human look, NOT usable",
                      **common)
    print(f"VERIFIED + downloaded: {dest} ({len(data)} bytes, {count} files, sha256 {sha256[:16]}...)")
    return finish("VERIFIED", 0, local_path=str(dest), **common)


if __name__ == "__main__":
    sys.exit(main())
