---
name: local-source-mdl-rung
description: >
  Run the estate's Source-engine rung (Crowbar programme Phase 1,
  Lane A — the split route): census and extract Source VPK
  archives and census Source MDL model headers through fathom's
  clean-room tools (inspect_vpk_archive, extract_vpk_archive,
  inspect_mdl_model) under a per-rung default-deny config, and
  decompile MDLs through the pinned Crowbar X wrap (Lane B's
  in-server `decompile_mdl_model`; the 2026-11-30 execution-risk
  flag was discharged by Decision-walk item 17 the same day —
  see the State correction at the head of the body) whose outputs
  are cross-examined by the fathom census and deposited as the
  clean-room build's validation reference set. The rung is the
  validation path for the clean-room fathom Source build, not
  the product. Trigger keywords: source mdl, vpk census, vpk
  extract, mdl census, crowbar, crowbar x, source engine rung,
  mdl decompile, sfm model census.
content_label: sfw
metadata:
  evidence:
    strength: independent
    supporting-families: 0
    maturity: unrated
---


# Source MDL Rung (split route)

## State correction — 2026-12-04 (canonical landing; read first)

The three `source.rs` lineages are reconciled into ONE rung on
the landing branch **`pax/fathom-source-rung-landing-20261204`**
(primo mirror `~/.GH/Qompass/fathom`, head `ee10fff`), off
fathom main `0322a7d`. **The landing branch is not main** —
nothing in this correction claims a main landing; merging the
branch is a separate gated Owner act (no push was made).
Record: `~/workspace/full-incorporation-20261204/LANE-R16-SOURCE-RUNG.md`.

- Product of record: the clean-room native build (the four
  tools below), cherry-picked onto current main (catalog
  211 → 216).
- **Carried from Lane B**: `decompile_mdl_model` (the Crowbar X
  wrap) as the validation/oracle path, ported onto the
  clean-room census (`source_wrap.rs`); `source_engine`
  operator config; its decompile limits. Lane B battery
  re-run on the landing tree: 31/31, quad decompile twin-run
  byte-identical, cross-check agreement bones/modelname/
  sequences all true.
- **Carried from Lane B into the clean-room parser**: the
  `resolve_table` rule (relative-first, absolute-fallback,
  divergence named in evidence) for bodypart→model and
  model→mesh table indexes — the shared fixture builder writes
  those indexes absolute, studio.h defines them relative;
  Lane A read absolute outright, the clean-room read strictly
  relative and refused the shared fixtures. Both readings now
  land, the divergence on record.
- **Dropped by name**: VPK v2 MD5-section verification
  (Lane A/B capability; the clean-room product of record
  scoped it out — CRC-32 content integrity is retained).
  Follow-on: port Lane B's md5 module. Named in the lane
  record, not silently dropped.
- Gates on the landing tree: clean-room gate battery 43/43;
  Lane A agreement census 45 checks ALL PASS (44 substantive
  + 1 dropped-by-name disposition line replacing the 3 MD5
  checks of the original 47); Lane B battery 31/31; verifier
  planted corruptions (truncated MDL, bad MDL magic,
  CRC-flipped VPK entry) all refused by name. Corpus gates
  remain NOT RUN (Owner's Steam act, unchanged).


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-source-mdl-rung/SKILL.md (~2900 est. tokens)
- references/materials-repair.md — 5741 bytes
