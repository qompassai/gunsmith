---
name: local-openverse-sourcing
description: "Source openly licensed media (images and audio) through Openverse with a mandatory verification gate: search results are UNVERIFIED licence claims (leads), and an item becomes usable only when openverse_verify.py confirms the licence on the work's own page at the source provider and writes a per-item terms ledger entry. Use when the Owner wants reference photos, textures, trailer stills, or affirmatively licensed SFX/music discovered beside torori. Openverse does NOT verify licensing itself — never ship, download into a title tree, or catalogue anything on an Openverse claim alone. No video exists in Openverse; audio is thin (Wikimedia Commons, Jamendo, Freesound only)."
metadata:
  content_label: sfw
---

# Openverse Sourcing — search-plus-verification for openly licensed media

## Purpose

One job: find openly licensed media through Openverse **without ever
mistaking a licence claim for licence evidence**. Openverse (WordPress's
successor to CC Search) indexes ~915M images across ~52 sources and
~5.19M audio tracks from exactly three (Wikimedia Commons, Jamendo,
Freesound). Every result carries first-class `license`,
`license_version`, `creator`, `provider`, and a ready-made `attribution`
string. That is a discovery record, not proof — Openverse's own About
page states it does not verify licensing information for individual
works. This skill is the two halves that follow from that sentence:
search emits **leads**; the gate verifies **at the source page** and
writes the check into the per-item terms ledger.

## The honesty rules (the skill is these rules)

- **A lead is a claim, never an asset.** Search output marks every
  result `UNVERIFIED-CLAIM`. Nothing is downloaded, shipped, or
  catalogued on a lead. The only path to usable is a VERIFIED ledger
  entry from the gate.
- **The check happens at the source, not at Openverse.** The gate
  fetches the work's page at the source provider and compares the
  licence *that page asserts* (its creativecommons.org licence URLs)
  against the claimed code + version. The Openverse record is never
  evidence for itself.
- **Fail closed.** Source page asserts a different licence or
  all-rights-reserved → **REFUSED-CONTRADICTION** (recorded, never
  usable). Source page unreachable or asserts no readable licence →
  **HELD** (recorded, never usable until a re-check verifies).
  Only **VERIFIED** is usable, and only under the licence the source
  page confirmed.
- **Every check is a ledger entry — pass, refusal, and hold alike.**
  The ledger is where this route meets the estate's other inflow
  routes (no-licence doctrine, credit-held): each entry states its
  route (`verified-claim via Openverse`), the source URL, licence,
  creator, source class, the evidence the page presented, the verdict,
  the checker, and the date. The doctrine changes usability, never
  the evidence — and neither does a search engine.
- **Source class is recorded, not just the licence code.**
  Institutional providers (Smithsonian, Cleveland Museum of Art,
  Europeana, the Met, …) carry materially stronger claims than
  anonymous user uploads (Flickr, Freesound). The map lives in
  `openverse_search.py`; unlisted providers default to `user-upload`,
  never upgraded silently.
- **The gate reads pages; it does not fetch media.** Downloading a
  VERIFIED item into a title tree is the consumer's downstream act.
  This skill never downloads the media file.

## Scope and limits — read before reaching for it

- **Images and audio only. There is no video in Openverse** — trailer
  *footage* sourcing is not served at all; trailer *stills* are.
- **Audio is thin:** ~5.19M tracks, three sources. Freesound is
  SFX-shaped and Jamendo music-shaped; both are directly searchable
  at source — Openverse's added value is the unified licence filter
  and the claim record, not exclusive reach.
- **Anonymous API access is the route of record** (no account, no key,
  no spend; rate-limited, 240-result cap per query in the anonymous
  tier's search behaviour — the scripts page-size at ≤50 and pace
  requests). Self-sufficiency holds anyway: the index is a discovery
  convenience; every verified item's evidence lives in our own ledger,
  so losing the service loses nothing already banked.
- **Default licence posture for shippable use: CC0 + CC-BY**
  (`--license cc0,by`), NC/ND excluded. Widening the filter is a
  deliberate act by the searcher, and the gate still decides per item.
- **Mature-flagged results are dropped by default** (this skill
  sources for the SFW/shared side; see Placement).

## The two surfaces (dual-usability, both first-class)

**By code** — the scripts, resolved relative to this SKILL.md:

```sh
# 1. Search -> leads (all UNVERIFIED-CLAIM)
scripts/openverse_search.py "granite rock texture" \
    --media images --license cc0,by --source wikimedia \
    --page-size 10 --out leads.json
scripts/openverse_search.py "rain ambience" --media audio --out leads-audio.json

# 2. Verify leads at their source pages -> per-item terms ledger
scripts/openverse_verify.py leads.json --ledger LEDGER.md
scripts/openverse_verify.py leads.json --index 0 --ledger LEDGER.md
```

Search filters exposed: `--license` (CC codes), `--license-type`
(`all|commercial|modification`), `--source`, `--categories`,
`--include-mature` (off by default). Audio searches are stamped
`provenance_class: audio-discovery`; image searches `media`.

Verify exit codes: `0` every lead VERIFIED · `1` any REFUSED ·
`2` any HELD (none refused) · `3` input error. A run caps at 20 leads.

**By hand** — openverse.org is the same index in a browser; the Owner can
browse and shortlist there, then hand the source-page URLs to the
gate's discipline: a by-hand find is still a lead until a ledger entry
verifies it. The gate is not optional for hand finds.

## Workflow

1. **Name the consumer and the provenance class first.** Reference /
   texture / trailer stills → `media`. SFX/music discovery → audio,
   `audio-discovery` class (see Placement — it never merges into
   torori's catalogue).
2. **Search.** Keep the licence filter at the default posture unless
   the task names a reason to widen it. Read the leads as claims:
   title, creator, provider, source class, claimed licence.
3. **Verify.** Run the gate over the shortlist. Only VERIFIED items
   proceed, under the confirmed licence, with the entry's attribution
   string of record carried wherever the item is used.
4. **File the ledger with the work.** The ledger the gate appended to
   lives beside the consuming title/project's records — it is that
   title's per-item terms ledger for this route.
5. **REFUSED and HELD items stop there.** A refusal is final for that
   item (the source contradicted the claim). A hold may be re-checked
   later; a re-check is a new ledger entry, never an edit of the old.

## Provenance classes and placement (Bloch law)

- **Media class** (reference, textures, trailer stills): SFW/shared
  side by default — this skill's content is openly licensed general
  media, and mature-flagged results are excluded by default.
- **Audio-discovery class** (torori-adjacent): a *separate* provenance
  class, permanently. Openverse audio finds are discovery **leads
  only**; they are never ingested into torori's catalogue rows and
  never merge with torori's holdings classes (doctrine, credit-held).
  If an audio find is ever to be used, it is used under its own
  VERIFIED ledger entry in the consuming project's records — not as a
  torori row.
- **Nothing crosses sides.** Candidates sourced for one side's title
  are that side's searches, ledger, and tree. The mechanism (these
  scripts) is shared-layer; the media and the ledgers are not.

## Re-validating the gate (positive controls)

Fixtures live in the lane record
(`~/workspace/openverse-skill-20261206/fixtures/`): a source page
asserting BY-NC against a CC0 claim, a clean CC0 page, an unreachable
URL, and a page asserting no licence. From the lane dir:

```sh
V=scripts/openverse_verify.py   # (skill dir)
python3 $V fixtures/leads-contradiction.json --ledger /tmp/l.md  # REFUSED, exit 1
python3 $V fixtures/leads-clean.json         --ledger /tmp/l.md  # VERIFIED, exit 0
python3 $V fixtures/leads-unreachable.json   --ledger /tmp/l.md  # HELD, exit 2
python3 $V fixtures/leads-ambiguous.json     --ledger /tmp/l.md  # HELD, exit 2
```

All four tripped as specified on 2026-12-06, alongside a live proof
run (Wikimedia Commons image leads ×2 and a Freesound audio lead, all
VERIFIED against their real source pages; artefacts in the lane
record's `proof/`). If a control ever stops tripping, the gate is
broken — stop and fix the gate before trusting any VERIFIED it emits.

## Provenance

Commissioned by the Owner 2026-12-06 (decision walk 7) under the
repo-review ADAPT verdict for WordPress/openverse
(`~/workspace/repo-review-20261206/REPORT-BATCH3.md` §6). Lane record:
`~/workspace/openverse-skill-20261206/RECORD.md` — design, gate
semantics, control results, the live proof run, stated limits.
