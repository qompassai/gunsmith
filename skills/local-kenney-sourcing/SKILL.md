---
name: local-kenney-sourcing
description: "Source Kenney game-asset kits (kenney.nl — 2D sprites, 3D kits, UI, audio) with a mandatory verification gate: search results are UNVERIFIED licence claims (leads), and a kit becomes usable only when kenney_fetch.py confirms the CC0 assertion on that kit's OWN page, downloads that one kit through the site's own free-download flow, cross-checks the zip's bundled licence file, and writes a per-item terms ledger entry with the SHA-256. Use when the Owner wants coherent shippable kits for build-ahead trial titles (torogao/lumen/ardor) or meister example content. Kenney also hosts/sells non-CC0 content (the paid All-in-1 bundle, the Kenney logo) — never ship, download into a title tree, or catalogue a kit on the site-wide CC0 position alone."
metadata:
  content_label: sfw
---

# Kenney Sourcing — search-plus-verification for CC0 game kits

## Purpose

One job: bring Kenney kits into the estate **without ever mistaking
a licence position for licence evidence**. Kenney's support page
states that all game assets on the asset pages are public domain
(CC0), free for commercial use, attribution optional. That is a
site-wide position, not per-kit proof — and Kenney also sells a paid
All-in-1 bundle and reserves its logo. This skill is the two halves
that follow: search emits **leads**; the gate verifies **on the
kit's own page**, downloads that one kit, and writes the check into
the per-item terms ledger.

## The honesty rules (the skill is these rules)

- **A lead is a claim, never an asset.** Search output marks every
  kit `UNVERIFIED-CLAIM`. Nothing is downloaded, shipped, or
  catalogued on a lead. The only path to usable is a VERIFIED ledger
  entry from the gate.
- **The check happens on the kit's own page, not the support page.**
  The gate fetches `kenney.nl/assets/<slug>` and requires the page's
  own CC0 assertion (its "CC0 License" badge: a
  creativecommons.org/publicdomain/zero/1.0 licence URL).
- **Fail closed.** Page asserts a different licence or
  all-rights-reserved → **REFUSED-CONTRADICTION** (recorded, never
  usable). Page unreachable or asserts no readable licence →
  **HELD** (recorded, never usable until a re-check verifies).
- **The zip is a second witness.** After download, the gate reads
  the kit's bundled licence file. If it contradicts the page's CC0,
  the zip is quarantined by rename
  (**CONTRADICTION-AFTER-DOWNLOAD**) — never silently usable. If it
  agrees, both assertions are recorded in the ledger.
- **Every check is a ledger entry — pass, refusal, and hold alike.**
  Each entry states its route (`verified-claim via Kenney`), the kit
  name, licence, the page evidence, source URL, fetch date, size,
  SHA-256, zip file count, the zip-licence witness, and the checker.
  The doctrine changes usability, never the evidence.
- **One kit per run, through the site's own flow.** The download is
  resolved from the kit page itself: a direct .zip link, or the
  page's own "Continue without donating" exchange (the page's
  `data-download-id`, used only when it decodes to exactly that
  kit's path, exchanged at the page's own download-link endpoint in
  the same cookie session a browser would use). The gate never
  guesses URLs, never walks the catalogue, and never touches the
  paid bundle or the itch.io storefront.
- **The Kenney logo is not an asset.** It is excluded by Kenney's own
  terms regardless of any kit's CC0 status; never ingest it.

## Scope and limits — read before reaching for it

- **Kits, not individual files.** Kenney distributes themed kits
  (zip). This skill ingests whole kits, one at a time, as deliberate
  acts — the consumer for trial titles across torogao/lumen/ardor
  and meister example content.
- **Kenney publishes no per-file hash.** The ledger's SHA-256 is the
  estate's own record of the bytes fetched (unlike Poly Haven,
  whose API publishes an MD5 the gate checks against). A later
  re-fetch whose hash differs is a changed kit, not an error to
  wave through.
- **Free route only.** Individual kits on kenney.nl are free; the
  All-in-1 bundle is a purchase (NO-SPEND) and out of scope, as is
  everything on kenney.itch.io.
- **Rate is ordinary use.** Search reads at most 3 listing pages;
  fetch downloads one kit. Descriptive User-Agent, polite pacing,
  no mirroring, ever.

## The two surfaces (dual-usability, both first-class)

**By code** — the scripts, resolved relative to this SKILL.md:

```sh
# 1. Search/browse -> leads (all UNVERIFIED-CLAIM)
scripts/kenney_search.py platformer --category 2D --out leads.json
scripts/kenney_search.py --category Audio --pages 2 --out leads-audio.json

# 2. Verify + ingest ONE kit -> per-item terms ledger
scripts/kenney_fetch.py crosshair-pack \
    --outdir <proof-or-title-dir> --ledger LEDGER.md
```

Search filters exposed: positional need terms (all must hit the kit
name/slug), `--category` (2D|3D|UI|Audio|Pixel|Textures), `--pages`
(1–3), `--limit` (≤50).

Fetch exit codes: `0` VERIFIED + downloaded + hash recorded ·
`1` any REFUSED · `2` any HELD · `3` input error or
CONTRADICTION-AFTER-DOWNLOAD.

**By hand** — kenney.nl/assets is the same catalogue in a browser;
The Owner can browse and shortlist there, then hand the kit slug to the
gate: a by-hand find is still a lead until a ledger entry verifies
it. The gate is not optional for hand finds.

## Workflow

1. **Name the consumer first.** A named trial title or meister
   example need — kits are banked per consumer, with the ledger
   filed beside that title/project's records.
2. **Search.** Read the leads as claims: kit name, category, the
   site position. Shortlist deliberately; kits are coherent sets,
   so one right kit beats five near ones.
3. **Fetch the selected kit through the gate.** Only a VERIFIED
   ledger entry proceeds, under CC0, with the kit's bundled
   License.txt kept beside the kit wherever it lands (the
   ASSET_CREDITS pattern).
4. **REFUSED and HELD items stop there.** A refusal is final for
   that kit (its page contradicted CC0). A hold may be re-checked
   later; a re-check is a new ledger entry, never an edit of the old.

## Provenance and placement (Bloch law)

- Kenney kits are CC0 general game assets: they cross freely and
  land **per-title**, under each consuming title's own terms ledger
  (batch-6 ruling). The mechanism (these scripts) is shared-layer;
  the kits and ledgers live with their consumer.
- Audio kits sourced here are ordinary per-title assets under their
  VERIFIED ledger entry — they are **not** torori catalogue rows and
  never merge with torori's holdings classes.

## Re-validating the gate (positive controls)

Fixtures live in the lane record
(`~/workspace/kenney-sourcing-20261206/fixtures/`): a page asserting
CC BY 4.0, a page asserting no licence, and a CC0 page carrying no
download route. From the lane dir:

```sh
F=scripts/kenney_fetch.py   # (skill dir)
python3 $F fixture-bypack  --page-file fixtures/page-noncc0.html    --outdir /tmp/k --ledger /tmp/l.md  # REFUSED, exit 1
python3 $F fixture-mystery --page-file fixtures/page-nolicence.html --outdir /tmp/k --ledger /tmp/l.md  # HELD, exit 2
python3 $F fixture-nozip   --page-file fixtures/page-cc0-nozip.html --outdir /tmp/k --ledger /tmp/l.md  # HELD, exit 2
```

All three tripped as specified on 2026-12-06 (zero files downloaded),
alongside a live proof run: the Crosshair Pack kit VERIFIED against
its real page, downloaded through the site's own flow, its bundled
License.txt agreeing with the page, SHA-256 recorded and
independently re-verified (artefacts in the lane record's `proof/`).
If a control ever stops tripping, the gate is broken — stop and fix
the gate before trusting any VERIFIED it emits.

## Provenance

Commissioned by the Owner 2026-12-06 (awesome batch 6 rank 3,
ADOPT) under the repo-review verdict for Kenney
(`~/workspace/repo-review-20261206/REPORT-BATCH6.md` rank 3;
`batch6-partB.md` §3). Lane record:
`~/workspace/kenney-sourcing-20261206/RECORD.md` — design, gate
semantics, control results, the live proof run, stated limits.
