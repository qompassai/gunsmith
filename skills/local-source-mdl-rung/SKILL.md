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
metadata:
  evidence:
    strength: independent
    supporting-families: 0
    maturity: unrated
  content_label: sfw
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

## State correction — 2026-11-30 (post-closure)

This skill was authored for Lane A (the split route) before the
Crowbar programme's closures landed the same day. The state of
record now (programme tree
`~/workspace/ptejack-sfm-tutorials-20261129/`: PHASE1R-CLEANROOM-RECORD.md,
PHASE1-LANE-A-SPLIT.md closure, PHASE1-LANE-B-ALLMCP.md):

- **The product is the clean-room native build** (Phase 1R):
  fathom tools `inspect_vpk_archive`, `extract_vpk_archive`,
  `inspect_mdl_model`, and `extract_mdl_model` (native
  MDL+VVD+VTX → QC + reference SMD + flex VTA + animation SMDs;
  MDL 44–49 and 54 in scope), written from the published format
  specs only. Gate battery 43/43; workspace suite 829/0.
  Branch `pax/fathom-source-rung-20261130`, local commit
  `07f5446`.
- **Lane B's in-server wrap superseded Lane A's driver
  `decompile` verb**: `decompile_mdl_model` (Execute class,
  operator-configured `source_engine`, never a per-call
  argument) wraps Crowbar X 0.3 (pinned release zip, sha256 in
  the lane record) under .NET 8 roll-forward
  (`DOTNET_ROLL_FORWARD=LatestMajor` — **RAN**, proven by the
  quad decompile, twin-run byte-identical; reference set at
  `validation/lane-b-decompile-quad/` in the programme tree).
  Branch `pax/fathom-source-lane-b-20261130`, commit `4e09ced`.
- **The execution-risk flag is discharged.** The Crowbar X git
  clone was deleted unused on the Owner's order (verified
  absent); the ruling of record is Decision-walk item 17
  (2026-11-30). The fail-closed section below stands as the
  historical record of the stop, struck by this correction —
  do not treat the decompile leg as still blocked.
- ~~**Nothing is on fathom main.** All three implementations
  (Lane A census `b23b9b1`…, Lane B, clean-room native) live on
  local primo branches. A canonical landing — reconciling the
  three `source.rs` lineages into one — is a named remainder
  requiring its own gated act, not an implied next step.~~
  **Struck 2026-12-04** by the State correction at the head of
  this file: the canonical landing was performed as that gated
  act and sits on the landing branch
  `pax/fathom-source-rung-landing-20261204` (not main; the
  merge to main remains a separate gated Owner act).
- **Corpus gates remain NOT RUN**: the estate owns no Source
  corpus; SFM/TF2/SDK acquisition is the Owner's Steam act and
  gates the compile spike (plan §9.3) and all real-model proof.

## Purpose

The Crowbar programme needs Source-engine models and archives
read on primo. Decision 5 as reframed (Owner, 2026-11-30)
makes the clean-room native build inside fathom the product;
this rung is its **validation path**: a working wrap whose
outputs the clean-room build is checked against. Accuracy and
comparability of the outputs are the whole job.

The split shape: census/extraction live in fathom MCP tools
(clean-room, from the published format documentation); the
decompile leg wraps Crowbar X (by ZeqMacaw; the X fork by
nonunknown — derivation clearance for internal tool use,
attribution recorded in the lane record) behind a scripted
driver with a fail-closed manifest.

## The one command

```bash
~/.local/share/pax/source-mdl-rung-20261130/source-mdl-rung.sh \
  census-vpk <file.vpk> | extract-vpk <file.vpk> <out-dir> | \
  census-mdl <file.mdl> | decompile <file.mdl> <out-dir>
```

Lane home on primo: `~/.local/share/pax/source-mdl-rung-20261130/`
(driver, `fathom-source.toml` per-rung config, fixtures copy,
evidence/, out/). Fathom worktree: `fathom-wt/` in the lane
dir, branch `pax/source-rung-lane-a-20261130`. Programme tree:
`~/workspace/ptejack-sfm-tutorials-20261129/` (fixtures of
record + `reference-lane-a/` deposit).

## Discipline

- **Default-deny, per-rung config.** `fathom-source.toml`
  allows exactly the three source tools; target roots are the
  lane's fixtures/out/work dirs. The deny config
  (`allow_tools = []`) refuses with the tool absent from the
  catalog — proven before the first allowed run. The CLI needs
  `--profile full`: the `source` tool group is in no named
  D-910 pack yet.
- **Shared fixtures only.** All Crowbar lanes consume the one
  fixture set in the programme tree (`fixtures/`, sha256
  manifest). Verify hashes; never silently regenerate a
  fixture that exists — divergent inputs void the comparisons.
- **Cross-examination.** Any engine output is censused BY THE
  FATHOM TOOLS before it counts as reference material, and
  inputs are hashed into the manifest.
- **Extraction semantics.** A VPK entry's content is its
  preload bytes followed by its data bytes; the entry CRC-32
  covers that concatenation, extraction writes the
  concatenation, and a CRC mismatch is recorded and never
  written. Studio name offsets are signed — the string pool
  may precede the struct that names it.
- **No game content.** The estate owns no Source corpus (the
  Steam corpus is the Owner's act). Do not download game
  content to feed this rung.

## The decompile verb is fail-closed (2026-11-30) — SUPERSEDED, see the state correction above

*(Historical record of the stop, kept per rule 13. The closure:
Lane B's pinned release-zip route ran under .NET 8 roll-forward
and decompiled its quad fixture twin-run byte-identical; this
driver verb is superseded by Lane B's in-server
`decompile_mdl_model`; the clone was deleted unused on the
Owner's order.)*

The Crowbar X clone (`engine/crowbarx-src`, HEAD
`ee34b35d2811d0f182ff55e8f74cdf91c56810a6`, matching the
Phase 0 pin, per the acquiring agent's report) was flagged by
an execution-risk check during acquisition and stopped
before inspection, build, or run. Per estate doctrine, that
flag is not retried or routed around without the Owner's
explicit ruling in light of it. The driver's `decompile` verb
refuses (exit 3) naming the pending ruling until an
`engine/APPROVED` marker exists — and refuses again, by
design, until the post-ruling quarantine inspection wires the
invocation. The decompile reference set is therefore EMPTY;
live-output validation waits on the ruling (and, for real
models, on the corpus).

## Gate state (2026-11-30, Lane A record)

- Fixture census agreement (fathom tools vs the fixtures'
  independent Python parsers, plus authored values): **47/47
  PASS** (`agreement.py` in the lane dir).
- Planted-defect refusals by name: truncated tree, bad
  signature, not-a-VPK, truncated MDL, bad magic refuse;
  CRC-mismatch and missing-archive surface as named
  extraction statuses; MDL version 52 returns vitals with the
  detail refusal named.
- Twin-run byte-identity: census evidence and extraction
  trees byte-identical across runs.
- Fathom suite: 450/450 (445 prior + 5 new module tests);
  clippy clean on the new module.
- Roll-forward verdict (.NET 8): ~~**NOT RUN** — execution-risk
  stop; the clone hash is the datum.~~ **RAN (Lane B,
  2026-11-30):** Crowbar X 0.3 executes on primo's .NET 8.0.33
  with `DOTNET_ROLL_FORWARD=LatestMajor`; without the variable
  it refuses rc=150 naming the missing 3.1 framework — a clean
  positive/negative pair, re-proven by the quad decompile.
- Corpus gates: NOT RUN — no corpus on primo.

## Materials annex (M-4)

VTF/VMT symptom diagnosis for Source models lives at
`references/materials-repair.md` in this skill: the first-found
hierarchy law, the console-names-the-path procedure (cold
session — SFM caches errors per session), the `$mostlyopaque`
compile-time opacity rule, and the symptom table codified from
the study programme's Wave 3 records (A-7/A-11/A-17/A-18/A-19/
A-21/A-22/A-29/A-32/A-33/A-38/A-41). Read it before diagnosing
any Source material symptom; per-flag VMT spellings stay in
the extraction records it cites.

## The honest ceiling

- MDL census reads the header-stable prefix (versions 44–49
  and 54 in detail). Sequence/animation record strides are
  version-variable, so only the first record's prefix is read
  and the rest are counted — a named unknown in the tool
  output, to be pinned per-version when the corpus lands.
- Flex rules are counted, not reconstructed: their
  corrective expressions are a documented loss class of any
  text decompile.
- The synthetic MDL fixtures carry no VVD/VTX payloads;
  whether Crowbar X loads them at all is an open empirical
  question the corpus (or the post-ruling engine run) answers.
- Bloch: SFW mechanism; nothing here crosses lane content
  boundaries.
