---
name: local-polyhaven-sourcing
description: "Source CC0 HDRIs, PBR textures, and 3D models from Poly Haven by per-asset ingest through the official API: search the catalogue for a named need (results are UNVERIFIED-CLAIM leads), then fetch ONE selected asset through a fail-closed gate that confirms the CC0 assertion on the asset's own page, downloads via dl.polyhaven.org, checks MD5 against the API and records SHA-256 in a per-item terms ledger. Use when the Owner or a lane needs environment lighting, ground/surface textures, or prop models for torogao/lumen environments or trial titles. NEVER bulk-download or mirror the catalogue — Poly Haven's site terms bar scraping/data-mining even though the assets are CC0; per-asset ingest is the only shape this skill offers."
metadata:
  content_label: sfw
---

# Poly Haven Sourcing — per-asset CC0 ingest with a verification gate

## Purpose

One job: bring Poly Haven's CC0 HDRIs, textures, and models into the
estate **one named asset at a time, with the licence evidence filed**.
Poly Haven's own position is that every asset it publishes is CC0 —
any purpose including commercial, no credit required, redistribution
allowed (verified in the batch-6 review from the project's licence
page, and re-verified per asset by the gate below). But the site's
terms bar scraping and data-mining, so the estate's route is the
project's official API and download host, at ordinary-use rates, for
assets a consumer has actually named. The batch-6 verdict this skill
executes: ADOPT, per-asset ingest with licence records — the
torori-style ledger discipline, not a bulk scrape.

## The honesty rules (the skill is these rules)

- **A lead is a claim, never an asset.** Search output stamps every
  result `UNVERIFIED-CLAIM`. Nothing is downloaded or catalogued on a
  lead. The only path to usable is a VERIFIED ledger entry.
- **The check happens on the asset's own page.** The gate fetches
  `https://polyhaven.com/a/<id>` and requires the page's own CC0
  assertion — its JSON-LD carries
  `"license": "https://creativecommons.org/publicdomain/zero/1.0/"`.
  The catalogue record is never evidence for itself.
- **Fail closed.** Page asserts a different licence or
  all-rights-reserved → **REFUSED-CONTRADICTION** (recorded, never
  usable, nothing downloaded). Page unreachable or asserts no
  readable licence → **HELD** (recorded, never usable until a
  re-check verifies). Only **VERIFIED** downloads.
- **Bytes are checked twice.** The downloaded file's MD5 must match
  the MD5 the files API publishes for it, and its SHA-256 is
  computed and written into the ledger. A mismatch is
  **HASH-MISMATCH**: the file is quarantined by rename and recorded
  as not usable.
- **Every outcome is a ledger entry — verified, refused, held, and
  mismatched alike.** Each entry states the route, asset id and name,
  the licence and the evidence the page presented, the source page
  and file URLs, the fetch date, sizes and hashes, the local path,
  and the checker. The doctrine changes usability, never the
  evidence.
- **One asset per run, by construction.** The fetch tool takes a
  single asset id and resolves a single file (one map / resolution /
  format). There is no batch mode, no catalogue walk, no mirror
  mode — that absence is the terms compliance, not a missing feature.
- **Official routes only, identified.** `api.polyhaven.com` for
  catalogue/info/files, `dl.polyhaven.org` for the file itself, a
  descriptive User-Agent
  (`PaxEstatePolyHavenSourcing/1.0 … contact via Qompass AI`), paced
  requests. No account, no key, no spend — self-sufficiency holds:
  every verified item's evidence lives in our own ledger, so losing
  the service loses nothing already banked.

## The two surfaces (dual-usability, both first-class)

**By code** — the scripts, resolved relative to this SKILL.md:

```sh
# 1. Search the catalogue for a named need -> leads (all UNVERIFIED-CLAIM)
scripts/polyhaven_search.py mud leaves --type textures --limit 10 --out leads.json
scripts/polyhaven_search.py --type hdris --category outdoor --out leads-hdri.json
scripts/polyhaven_search.py chair --type models --out leads-models.json

# 2. Verify + ingest ONE selected asset -> per-item terms ledger
scripts/polyhaven_fetch.py brown_mud_leaves_01 \
    --map Diffuse --res 1k --format jpg \
    --outdir ~/assets/polyhaven/brown_mud_leaves_01 --ledger LEDGER.md
```

Search: one API call per invocation (`/assets?t=…`, optional
`&c=<category>`); the need words filter client-side against id, name,
categories, and tags. Types: `hdris | textures | models`.

Fetch selectors pick exactly one file from the asset's files tree:
`--map` (textures: Diffuse, nor_gl, nor_dx, Rough, Displacement, AO,
arm, blend, gltf; HDRIs/models: their map names as the API lists
them), `--res` (1k/2k/4k/8k, plus HDRI tonemapped variants where
offered), `--format` (jpg/png/exr/hdr/…). An ambiguous or absent
selector is an error with the candidates named — never a guess.

Fetch exit codes: `0` VERIFIED + downloaded + hashes match ·
`1` any REFUSED · `2` any HELD · `3` input error or HASH-MISMATCH.

**By hand** — polyhaven.com is the same catalogue in a browser; the Owner
can browse and shortlist there, then hand the asset id to the fetch
tool. A by-hand find is still a lead until the gate writes its
VERIFIED ledger entry. The gate is not optional for hand finds.

## Workflow

1. **Name the consumer and the need first** (environment HDRI for a
   scene, a ground texture for a trial title, a prop model). No
   speculative stockpiling: an asset enters because a consumer named
   it.
2. **Search.** Read the leads as claims: id, name, categories, tags,
   authors.
3. **Fetch the one selected asset** at the resolution the consumer
   needs (default 1k jpg — reach for higher only on a named need).
   Only a VERIFIED entry with matching hashes proceeds.
4. **File the ledger with the work.** The ledger lives beside the
   consuming title/project's records — it is that title's per-item
   terms ledger for this route.
5. **REFUSED and HELD items stop there.** A refusal is final for
   that item. A hold may be re-checked later; a re-check is a new
   ledger entry, never an edit of the old.

## Placement (Bloch law)

Poly Haven assets are CC0 general-purpose environment/prop material
— shared-layer mechanism, and the assets themselves land per-title
under each title's own terms ledger (CC0 crosses freely). Nothing
about this route is NSFW-side content; if a title on either side
consumes an asset, its ledger entry travels with that title's
records, not into a shared pool.

## Re-validating the gate (positive controls)

Fixtures live in the lane record
(`~/workspace/polyhaven-sourcing-20261206/fixtures/`): a page
asserting CC BY-NC 4.0, and a page asserting no licence. From the
lane dir:

```sh
F=scripts/polyhaven_fetch.py   # (skill dir)
python3 $F brown_mud_leaves_01 --page-file fixtures/page-noncc0.html \
    --outdir /tmp/o --ledger /tmp/l.md   # REFUSED-CONTRADICTION, exit 1, no download
python3 $F brown_mud_leaves_01 --page-file fixtures/page-nolicense.html \
    --outdir /tmp/o --ledger /tmp/l.md   # HELD, exit 2, no download
```

Both tripped as specified on 2026-12-06 (zero files in the control
outdir), alongside the live proof: `brown_mud_leaves_01` Diffuse 1k
jpg fetched end-to-end, MD5 matching the API's published value,
SHA-256 in `proof/LEDGER.md` (lane record `proof/`). If a control
ever stops tripping, the gate is broken — stop and fix the gate
before trusting any VERIFIED it emits.

## Provenance

Commissioned by the Owner 2026-12-06 (awesome batch 6, rank 1:
ADOPT) under the repo-review verdict for Poly Haven
(`~/workspace/repo-review-20261206/REPORT-BATCH6.md` rank 1;
`batch6-partB.md` §3). Lane record:
`~/workspace/polyhaven-sourcing-20261206/RECORD.md` — design, gate
semantics, control results, the live proof run, stated limits.
Sibling pattern: `local-openverse-sourcing` (same leads/gate/ledger
discipline for Openverse media).
