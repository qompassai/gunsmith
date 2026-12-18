---
name: local-re-evidence-labels
description: >-
  Label every reverse-engineering claim with how it is known —
  observed, measured, inferred, or unknown — and the evidence behind
  it, so RE findings entering estate records, bloch, and clean-room
  contracts never carry more certainty than they earned. Use whenever
  a lane states what a studied program does, writes a census or
  extraction finding, drafts a behaviour contract, or reviews another
  lane's RE claims. Trigger keywords: evidence label, observed,
  measured, inferred, unknown, how do we know, claim provenance,
  static reading, ground truth.
metadata:
  content_label: sfw
  category: re-extraction
---

# RE Evidence Labels — every claim carries how it is known

A reverse-engineering finding is only as good as the evidence under
it. This skill is the estate's labelling discipline for RE claims:
four labels, each with a defined evidence burden. It applies to
census reports, extraction records, format decoders, behaviour
contracts, and any sentence of the form "the game does X" that lands
in a record, a tracker row, a bloch entry, or a gate report.

## The four labels

- **observed** — read directly in the shipped code or data. The
  claim names what was read: the function, the file, the offset, the
  table. "Observed in the event-graph asset for stage 3" is a claim;
  "the game probably reads this table" is not observed.
- **measured** — produced by running the original code or data
  through an instrument: an emulator, the isolated seat, a decoder
  over the whole file population, a dynamic census. The claim records
  the instrument and the inputs. A number without its run artefact is
  not measured — provenance-first (D-713) already binds gate numbers;
  this extends the same rule to RE claims.
- **inferred** — a reasoned conclusion from observed or measured
  evidence that has not itself been directly read or run. The claim
  states what would confirm it: the function to trace, the input to
  run, the file population to check. An inference with no named
  confirmation path is a guess and does not ship.
- **unknown** — an open question, written down as one. Unknowns are
  deliverables, not embarrassments: a census that lists its unknowns
  is complete; one that papers over them is not.

## The rules

1. **Label at the claim, not the document.** A record can hold all
   four labels in one paragraph. The label sits with the sentence it
   covers.
2. **Never state runtime behaviour from static reading alone.** Code
   that *could* run a branch is observed; that it *does*, under what
   inputs, is measured or it is inferred with the run named as its
   confirmation. This is the single most common RE overclaim.
3. **Measure what must be exact.** Arithmetic, random generation,
   procedural generation, physics, timing — anything a rebuild must
   match — is not settled by reading. It is measured by running the
   original (the estate's route: fathom's dynamic census, the
   isolated seat, an emulator of record), or it stays inferred.
4. **A decoder claim is population-shaped.** "This format field is
   the stage index" from one file is inferred. It becomes measured
   when the decoder reads every file of that type to the last byte
   and the field behaves as claimed across the population.
5. **Labels survive copying.** When a finding moves — lane record →
   bloch → tracker → contract — its label moves with it. A claim
   that loses its label in transit is treated as unknown until
   re-derived.
6. **Promotion is an act, not drift.** Inferred becomes measured only
   by running the named confirmation and filing the artefact. Nobody
   upgrades a label by re-reading the same evidence harder.
7. **The checker stance.** Reviewing another lane's RE work: find
   the claims whose labels outrun their cited evidence and mark them
   down. Doubt is recorded beside the claim, not in a side channel.

## Where the labels land

- **Lane records and gate reports** — claims in the findings carry
  labels inline.
- **bloch ingest** — the label is part of the entry's provenance;
  an unlabelled RE claim ingests as unknown.
- **Clean-room contracts** (`local-re-cleanroom`) — the specifier
  labels every contract clause; the porter treats inferred clauses
  as at-risk and unknowns as questions, never as licence to invent.
- **Verify reports** (`local-re-verify-tiers`) — a parity result is
  measured by construction; the compared/excluded lists state what
  the measurement does not cover, which is the unknown residue.

## Source

Adapted from the GameFrame reverse-engineering framework
(tanepiper/game-frame): its entry-point rules make every claim carry
one of these four labels with its evidence. Method re-expressed in
estate words under the estate's ADAPT-AS-SKILL ruling of 2026-12-16;
GameFrame's documentation and skills prose is CC0 1.0 and its code
Apache-2.0. No upstream text or code is copied here.
