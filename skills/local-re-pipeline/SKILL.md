---
name: local-re-pipeline
description: >-
  Take a studied game from intake to a landed clean-room rebuild:
  intake, census, extraction, measurement, behaviour specification,
  source-blind build, tiered verification, and landing, run on the
  estate's own surfaces (game-intake, fathom and its extract lane,
  the reader rungs, the clean-room split, verify tiers, the
  night-school tracker). Gates are evidence labels on every claim,
  population-complete decoders, parity evidence per slice, and a
  sealed record per stage. Trigger when the Owner asks to reverse
  engineer a game end-to-end, rebuild a title or system clean-room,
  start RE on a new title, or when the request is vague — "study
  this game", "make this ours", "extract and rebuild it".
metadata:
  content_label: sfw
  category: re-extraction
---

# RE Pipeline — from a studied game to a landed clean-room rebuild

## 1. Plain-English version

A studied game enters as files and leaves as estate-owned knowledge
and code: every format decoded, every mechanic that matters
measured, the rebuild implemented clean-room and proven against the
original, and the whole trail written down so no session re-derives
it. Done means the title's tracker row in night-school carries its
evidence and its rebuild state truthfully — and, at the corpus
end-state, the three-target build proof is banked and the E-21
preflight is clean. A summary of a game is not the deliverable; the
measured, labelled, reusable artefacts are.

## 2. Parameters

Set these before the first stage runs; they are part of the lane
brief.

| Parameter | Meaning | Example |
|---|---|---|
| TITLE | The title's key in the RE tree / tracker | `modification-app` |
| HOLDING | Where the original sits (never modified) | primo `/mnt/bulk2/originals/<dir>/` |
| RE_HOME | The title's canonical home | primo `/mnt/bulk2/re-homes/<key>/` |
| SCOPE | Understand / document / rebuild, and how deep per system | rebuild: saves + event graphs; document-only: audio |
| SECTION3 | The §3 determination of record for the title | CLEARED / EXCLUDED / unruled — unruled and EXCLUDED titles do not enter extraction |
| TARGETS | Build targets owed at the end-state | Linux native, Android, Windows |

## 3. The stages

One stage at a time, in order; a stage's artefact of record is the
next stage's input. Small tasks may enter mid-loop, but no stage is
skipped silently — the record names the stages not run and why.

| # | Stage | Question it answers | Artefact of record |
|---|---|---|---|
| 1 | Intake | What arrived, where does it live, is it already in the tree? | Intake manifest line; per-title RE home |
| 2 | Census | Which files hold the game's own code and data? Which engine, which containers, which versions exist? | Two-layer engine census; file census with hashes |
| 3 | Extract | What is in every container and format, field by field? | Decoders proven on the whole file population; extraction tree |
| 4 | Observe / measure | What does the original actually do, and what are the exact numbers? | Measured evidence: seat runs, dynamic census, ground-truth captures |
| 5 | Specify | What behaviour must the rebuild have, stated neutrally? | Behaviour contracts (clean-room), one per slice |
| 6 | Build | The estate implementation, source-blind where clean-room applies | Code in torogao/lumen/ardor or the owning reader rung |
| 7 | Verify | Does the rebuild match, at the risk tier the slice carries? | Parity report with compared/excluded lists and counts |
| 8 | Land | Is it written down, labelled, tracked, and sealed? | Sealed lane record; tracker row updated; bloch ingest |

Foundations first within a title: the save system, the random
generator, the game clock, and the main data container are measured
and specified before dependent systems — everything else reads them.

### Hand-offs between stages

Stages run as lanes under a coordinator. The estate's lane law
governs (brief_check before dispatch, sealed records, E-21/E-22
where they apply) and is stricter than any convention in this skill.
Within that law, RE lanes use this contract:

- One lane, one stage, one title-slice. A lane does only its stage.
- Every lane ends with a **hand-off block** in its record: the
  artefact produced (path + hash), its evidence labels' state, the
  **Decisions** taken, the **Open** items — each open item that asks
  the Owner something is surfaced by the coordinator before the next
  stage is dispatched.
- Only the lander lands: commits, tracker updates, and bloch ingest
  happen in the landing stage, not opportunistically mid-stage.
- A lane never spawns the next stage itself; the coordinator reads
  the hand-off, checks the evidence, and dispatches.

## 4. The gate stack

In order; a gate that cannot run is a named hand-off, never a
silently dropped gate.

1. **§3 gate** — the title's determination of record stands before
   any extraction. Fail closed: unruled means unextracted.
2. **Evidence gate** — every claim in every stage artefact carries
   its label (`local-re-evidence-labels`); a stage whose findings
   are unlabelled does not land.
3. **Population gate** — a decoder is done when it reads every file
   of its type to the last byte; single-sample decoders are
   prototypes and are recorded as such.
4. **Originals gate** — originals are never modified; corpus
   binaries run only in the isolated seat, only for named gaps.
5. **Clean-room gate** — for rebuild slices, the specifier/porter
   split ran as specified (`local-re-cleanroom`): contract reviewed
   for leakage, packet manifested, porter fresh and source-blind.
6. **Parity gate** — verification at the slice's tier with counts
   (`local-re-verify-tiers`); parity-or-better (D-456) for engine
   surfaces; zero-compared runs fail.
7. **Landing gate** — sealed record, tracker row truthful, bloch
   ingest done; at the corpus end-state, three-target build proof
   banked and E-21 preflight clean before any removal.

## 5. Which sibling skill, when

Intake and census:

- `local-game-intake` — new archives or builds arrived; re-homing;
  engine census of the tree; the extraction-pilot pick.
- `local-fathom` — driving the fathom server itself: profiles, tool
  surfaces, intake scans of model artefacts.
- `local-fathom-game-extract` — the extraction stage proper:
  per-engine census/extraction tools over a shipped tree.
- `local-fathom-dyn-census` — ground truth from a core file;
  launch/attach questions are refusals without a per-title Owner
  execution ruling.

Format rungs (extraction stage, per format):

- `local-bundle-native-reader` — Unity bundles and SerializedFiles,
  the default Unity path.
- `local-assetripper-rung` — Unity extraction where the differential
  oracle is the point.
- `local-iostore-rung` — Unreal IoStore containers.

Method skills (every stage):

- `local-re-evidence-labels` — labelling claims; reviewing another
  lane's RE findings.
- `local-re-cleanroom` — specifying and building a rebuild slice
  under the split.
- `local-re-verify-tiers` — proving a slice before it lands.

## 6. Exit conditions

The task exits when the title's tracker row states its true
position — census complete, extraction complete to the last
reverse-engineerable byte, rebuild state per system, parity evidence
filed — and the lane records seal. At the corpus end-state the exit
is the removal standard: three-target build proof banked with
fleet-general tools only, E-21 preflight clean, then the original
removed in its entirety. Non-exits: a census without labels, a
decoder proven on samples, a rebuild without a parity report, a
stage summary written instead of the stage run.

## 7. Failure-mode catalogue

The family's proven failures live in the method skills and the
programme records, not in this body: unlabelled certainty
(`local-re-evidence-labels` §rules), contract leakage and
boundary theatre (`local-re-cleanroom`), zero-compared passes and
out-of-domain fuzz (`local-re-verify-tiers`), plus the estate's own
standing traps — records that drift from live state (verify paths
firsthand), seats mistaken for homes, and per-game one-off tools
that do not count toward the end-state proof.

## Source

The pipeline shape and method are adapted from the GameFrame
reverse-engineering framework (tanepiper/game-frame): its
inventory → profile → observe → decompile → trace → format →
emulate → port → verify → land loop, re-expressed onto the estate's
own surfaces and law under the estate's ADAPT-AS-SKILL ruling of
2026-12-16. GameFrame's documentation and skills prose is CC0 1.0
and its code Apache-2.0. No upstream text or code is copied here.
