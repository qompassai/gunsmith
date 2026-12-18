# Worked example — Poly Haven sourcing-step adoption (2026-12-06)

One real unit written in the `local-p3-production` shape. The unit
ran before this skill existed, so the card below is reconstructed
from the commission exactly as it would have been written at
initiation — every field is taken from the commissioning brief or
the lane record, nothing is invented for tidiness — and the
closure act is traced, criterion by criterion, to the evidence in
the unit's own record:
`~/workspace/polyhaven-sourcing-20261206/RECORD.md`.

## The card (as at initiation)

- **Opened:** 2026-12-06, on the Owner's ruling in the batch-6
  decision walk (rank 1: ADOPT, ~0.5–1 lane-day).
- **Decider:** the Owner (the Owner) — adoption ruled in the walk; the
  lane executes, Pax gates.
- **Home:** awesome batch-6 follow-through · record:
  `~/workspace/polyhaven-sourcing-20261206/RECORD.md`
- **Cycle:** session (single-cycle unit).

### Hats

- **Direction:** Pax (brief, gate read-back, walk reporting).
- **Investment:** the Owner — cost ~0.5–1 lane-day against a
  standing CC0 environment-asset route for torogao/lumen and
  trial titles.
- **Maker:** the sourcing lane, gated by Pax — skill-first build,
  fail-closed gate, planted controls.
- **User:** the consuming lanes and titles (environment lighting,
  surfaces, props) and the Owner's hand via the catalogue site.

### Why

The environments pipeline had no CC0 asset source of record. Poly
Haven's assets are CC0, but the site's terms bar scraping — so the
unit builds the per-asset ingest route (leads → gate → ledger)
rather than downloading anything in bulk.

### Done-criteria (stated before work starts)

1. A skill `local-polyhaven-sourcing` exists in the sibling
   Openverse shape: search produces leads stamped as claims, a
   fetch gate verifies, a per-item terms ledger records every
   outcome — evidence: the skill directory and the record's Built
   section.
2. The gate fails closed: a page asserting a non-CC0 licence is
   refused and a page asserting no licence is held, with zero
   files downloaded in either case — evidence: two planted-control
   results in the record's Gates section.
3. One real asset is fetched end-to-end and its bytes check out
   twice: MD5 equal to the API's published MD5, SHA-256 written
   into the ledger — evidence: the proof ledger and independent
   `md5sum`/`sha256sum` read-back in the record.
4. Terms compliance holds by construction: the tool takes one
   asset and one file, uses only the official API and download
   host, and carries a descriptive User-Agent; there is no batch
   or mirror mode — evidence: the record's terms-compliance
   paragraph and the tool's own interface.
5. The skill is discoverable: skill search ranks it first on the
   natural probe queries — evidence: the record's Gates section.

### Scope edges (explicitly NOT in this unit)

- No starter-set curation for any title — consumer work, per title.
- No bulk download or catalogue mirror — barred by the source's
  terms, permanently out of scope for this route.

## The closure act (traced to the record)

- **Shipped:**
  1. Skill built — `~/workspace/custom-skills/local-polyhaven-sourcing/`
     (SKILL.md + search and fetch scripts); record §"Built".
  2. Gate fail-closed — planted control 1 (CC BY-NC 4.0 fixture
     page): REFUSED-CONTRADICTION, exit 1, zero downloads; planted
     control 2 (no-licence fixture page): HELD, exit 2, zero
     downloads; control ledger at `fixtures/ctrl-ledger.md`;
     record §"Gates".
  3. Live proof — `brown_mud_leaves_01` Diffuse 1k jpg, 1,206,953
     bytes; `md5sum` `5340848384f9bb19bfa6e7ac459683d7` equals the
     API's published MD5; `sha256sum`
     `c598c555f13cd5328409fd5e2a45496a26e319e52299e3959042f1449c2f1b06`
     equals the ledger entry in `proof/LEDGER.md`; record §"Gates".
  4. Terms compliance — official API + download host only,
     descriptive User-Agent, paced requests, one asset per run by
     construction; record §"Built" (terms paragraph).
  5. Discoverability — skill search ranked the new skill #1 on
     both probe queries; record §"Gates".
- **Culled:** nothing in scope was culled. The two scope-edged
  items stayed out, as carded.
- **Banked:** the HDRI and model fetch paths — the selector
  grammar is generic over the files tree but only a texture map
  was exercised live; banked as HELD-UNTESTED, trigger: the first
  title need for an HDRI or model through this route exercises
  them under the same gate. The live HASH-MISMATCH trip is banked
  the same way (tripping it would require corrupting a download;
  the code path is the ledger/exit machinery the controls already
  exercised).
- **Owner acts outstanding:** none — the commission authorised no
  push and none was needed.
- **Closed:** 2026-12-06, with the lane's report delivered in the
  decision walk the same session.

Note what the shape bought: the unit's success claim is exactly
the five criteria, no more — the record's HELD-UNTESTED items are
visible *as* banked-with-trigger instead of reading as quiet gaps,
and "nothing culled" is a stated fact rather than an absence.
