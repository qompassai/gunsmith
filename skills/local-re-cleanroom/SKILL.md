---
name: local-re-cleanroom
description: >-
  Run a clean-room rebuild as a specifier/porter split: a
  source-visible specifier writes a neutral behaviour contract and
  keeps its evidence in a separate ledger, and a source-blind porter
  implements from an allow-listed, hash-manifested packet in a fresh
  lane — so estate rebuilds of studied behaviour are independent
  implementations, not transcriptions. Use when clean-room building
  a game system, mechanic, format reader, or behaviour slice for the
  corpus end-state, or when a rebuild's independence is questioned.
  Trigger keywords: clean-room, clean room, specifier, porter,
  behaviour contract, behavior contract, source-blind, packet,
  independent reimplementation.
metadata:
  content_label: sfw
  category: re-extraction
---

# Clean-Room Rebuilds — the specifier/porter split

The estate's corpus end-state is a clean-room build of each studied
title with fleet-general tools. "Clean-room" is a working method,
not a label a lane pins on itself afterwards: two roles with
different inputs, a contract between them, and a verifier who
compares behaviour without leaking source. This skill is that
method, in estate lane terms.

## The roles

- **Specifier** (source-visible). Studies the original — shipped
  binaries and data, census and extraction output, seat runs — and
  writes a **behaviour contract**: what the behaviour does, from the
  caller's view. Source addresses, traces, and the reasoning trail go
  in a separate **evidence ledger**. The specifier writes no
  implementation code.
- **Porter** (source-blind). Receives only the packet (below) in a
  **fresh lane** and implements the contract in estate tooling. The
  porter never sees the original, the extraction tree, or the
  evidence ledger during the build.
- **Verifier**. Compares the porter's observable results against the
  contract — and against the original where a measurement route
  exists (`local-re-verify-tiers`). Reports failing inputs and values
  only, never source-derived explanations: an explanation that quotes
  the original's internals would contaminate the porter's next round.
- **Lander**. Records provenance, the contract revision built, the
  verification result and its limits. In estate terms the lander is
  the coordinator who seals the record; only the lander lands.

## The contract

One bounded slice at a time: one interface, one mechanic, one format,
one behaviour. The contract states, in neutral terms:

- inputs, outputs, and the types on both sides;
- state transitions, ordering guarantees, callback results, and
  error behaviour;
- every clause labelled per `local-re-evidence-labels` — measured
  clauses are buildable ground; inferred clauses are flagged at-risk;
- the **unknowns**, listed as unknowns, each with the probe that
  would settle it where one exists.

The contract contains **no** source code, pseudocode transcribed
from the original, decompiler output, or asset content. Before a
packet is built, the contract is reviewed for exactly that leakage,
plus unexplained assumptions and missing unknowns.

## The packet

The porter's entire world, allow-listed and hash-manifested:

- the contract (one named revision);
- the implementation workspace and the estate skills/tools the build
  runs on;
- public references the porter may consult, named one by one.

Paths and hashes of every packet member are recorded in the lane
record (the manifest discipline is the same one E-22 banks use: a
claim is not a copy, and a packet is not a packet without its
manifest). The evidence ledger is **never** a packet member.

## The boundary, stated honestly

- A lane that has read the source is never reused as the porter for
  the same slice. The porter is a fresh lane, every time.
- If the porter's environment can in practice reach the source
  material, the boundary is **procedural** and the record says so.
  A stronger boundary needs a packet-only workspace; where the work
  warrants it, build one rather than claiming one.
- Questions flow one way: the porter writes the exact question; the
  coordinator carries it to the specifier; the answer returns as a
  **revised contract** (new revision, new manifest) in a fresh porter
  task if the build already started. The porter never answers its own
  question by reading source.
- The method creates no legal conclusion by itself. Scope and
  licence posture for a title are the determinations of record; this
  skill governs only how the work is done.

## The run, in order

1. Bound the slice; record the source artefact version and the
   desired result.
2. Specifier studies and writes contract + ledger (separate files,
   separate homes; the ledger stays on the study side).
3. Leakage review of the contract.
4. Build the packet; record its manifest.
5. Fresh porter lane implements from the packet alone; unknowns stay
   visible in the code as named gaps, never filled with guesses.
6. Verifier compares behaviour per `local-re-verify-tiers`; failures
   return as inputs and values.
7. Lander seals the record: contract revision, packet manifest,
   verification result and limits, and the boundary's honest class
   (procedural or packet-only).

## Where this sits in the estate

The pipeline that feeds it is `local-re-pipeline`: intake and census
(`local-game-intake`, fathom) produce the study material; extraction
produces the specifier's evidence; the rebuild lands in
torogao/lumen/ardor under the parity-or-better gate (D-456). The
estate's RE lessons already assume this split in places (the
clean-room reader rungs, the D-1563 spec route); this skill names it
as one method so every lane runs the same one.

## Source

Adapted from the GameFrame reverse-engineering framework
(tanepiper/game-frame): its clean-room workflow separates a
source-visible specifier (neutral contract, private evidence ledger)
from a source-blind implementer working from an allow-listed packet.
Method re-expressed in estate words under the estate's
ADAPT-AS-SKILL ruling of 2026-12-16; GameFrame's documentation and
skills prose is CC0 1.0 and its code Apache-2.0. No upstream text or
code is copied here.
