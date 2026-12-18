---
name: local-motion-library
description: "Grow an estate library of measured motion moves from studied reference films and clips, then recombine them into original work: the move-library data model (a move is a name, a technique family, measured parameters, job tags, and full source provenance), the study → measure → recombine workflow that feeds the animation-grammar atlas and the reference-frame intake pattern, the 45-family / 10-principle / 8-operator taxonomy, and the zero-dependency Rust checker that validates a library file against the model — a move with missing provenance, no real measurement, or an unknown family is refused by name. Use when breaking down a reference film or clip into reusable moves, growing or auditing a move library, or picking measured moves for a beat before authoring. Explicitly NOT an MCP tool."
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  category: animation-motion
  content_label: sfw
---

# Motion Library — measured moves, studied then recombined

## Purpose

One job: turn *watching* reference motion into a *vocabulary* an
author can build from. A reference film or clip is studied once,
with instruments; what survives is a library of **moves** — each
one named, assigned to a technique family, carrying the
measurements that prove what it does, tagged by the job it does,
and traceable to the exact source window it came from. Original
work is then composed by picking moves and running the remix
operators on them until the result is a move none of the
references made.

The method is adapted clean-room from ronkenx9's
*motion-library-skill* (MIT; see `references/TAXONOMY.md` for the
attribution and what was carried over). The estate adaptation
changes the evidence discipline, not the shape: the source
project's library is a brand-film corpus with hand-tagged
breakdowns; the estate's floor is the atlas's — **a move is
measured or it is not a move**, and provenance is complete or
the move is refused.

This is a method plus a file format plus a checker, not a
service: **explicitly not an MCP tool** (estate skill-first
doctrine).

## Where it sits

- **Measurement** is the atlas's, not this skill's:
  `local-animation-grammar-atlas` §3/§4 (measure.py pipeline,
  camera classes, the stated limits as law) produces the numbers
  a move cites; §6's per-clip analysis record is the breakdown
  the move is distilled from; the §7 beat-eval battery scores a
  recreation built from moves.
- **Intake** is the animate-a-character pattern's:
  `local-animate-a-character` "Intake — reference frames as
  provenance". Reference *images* enter only through an intake
  record with an Owner ruling per frame; a move distilled from
  intake frames carries `kind: intake-frames` and the intake
  copy's SHA-256. Films and clips studied in place carry their
  locator and window instead.
- **Screening gates run before study.** Brand films and public
  clips are studied as published works (locator + window, no
  download into any deliverable). Anything from the estate's
  screened corpora enters only through the owning skill's gate
  — the atlas §0 rule: an EXCLUDED work contributes no beat,
  grammar, or move, ever. If a work has not cleared its lane's
  screening, stop and screen it there first.
- **Nothing ships from a library.** Moves are grammar and
  numbers; reference pixels, frames, and designs never enter a
  deliverable (D-1397). What ships is authored motion that cites
  move ids as provenance.

## The model

`references/MOVE-FORMAT.md` is the format of record
(`motion-library/1`): one JSON document; each move carries
`id`, `name`, `family`, `uses`, `jobs`, `principles`,
`measured` (≥1 entry, ≥1 with `basis: "measured"`, each with
value + unit + method), `provenance` (`kind`, `locator`,
`window`, `studied_on`, `study_record`, `rights:
"analysis-only"`, plus `sha256` for intake frames), `spirit`
(the one element that must survive recombination), and optional
`remix` applications. `references/TAXONOMY.md` carries the
closed vocabulary: 45 technique families grouped by use, 10
principles with their field tests, 8 remix operators.

## Workflow

1. **Study one reference.** Run the atlas pipeline on the film
   or clip and write its breakdown record (atlas §6: shot table,
   measured summary, spirit spec). Only claim what was seen or
   measured; label visual reads as visual reads, in the record
   and in every move distilled from it.

2. **Distil moves.** For each distinct piece of motion the
   breakdown supports, write one move: name it for what it does,
   assign its family and the uses it was measured doing, tag its
   jobs, copy the measurements *with their methods* from the
   breakdown, fill provenance in full (the window is the span
   actually studied — a move claims only its window), and state
   the spirit in one line. A beat the instruments could not
   measure yields no move; it stays a note in the breakdown.

3. **Gate the library.** Every edit to a library file is gated
   before the file is cited anywhere:

   ```sh
   <skill-dir>/scripts/move-library-check check LIBRARY.json
   ```

   Exit 0 `verdict=VALID moves=N`; exit 1 prints one
   `DEFECT move=<id> class=<class> detail=<...>` per defect —
   the three refusals that carry the discipline are
   `missing-provenance`, `unmeasured-move`, and
   `unknown-family`; exit 2 means the file could not be read or
   parsed and no validation happened. An INVALID library is a
   defect to fix, never a verdict to argue with: the defect
   names its move, class, and field.

4. **Recombine for a beat.** Name the beat's use; pick the two
   principles the moment needs; pick one or two moves whose
   family and jobs fit; run the remix operators
   (`swap-actor`, `swap-scale`, `make-literal`, `reverse`,
   `constrain`, `combine-families`, `move-medium`, `give-cost`)
   and the families' invention prompts until the composed move
   is original. Record the composition — move ids, operators
   applied, the spirit each move contributes — in the beat's
   shot-plan or spec, so the recreation's provenance chain is
   moves → operators → authored keys, with no step by hand-wave.

5. **Score the recreation** with the atlas §7 battery against
   its reference under a written spec, as the atlas prescribes.
   A move library is an input to that loop, never a substitute
   verdict.

6. **Grow deliberately.** New families or principles are
   taxonomy amendments: edit `references/TAXONOMY.md` and the
   checker's canonical sets in the same act, with the study
   that justifies them cited in the amendment. One library's
   improvisation is not a taxonomy.

## Rules

- **Measurements keep their methods.** A move's number without
  its instrument is an assertion; the checker requires the
  method field, and a reviewer should refuse a method that
  could not have produced the number.
- **Chance baselines travel with their figures.** An
  onset-sync fraction is cited beside its chance expectation
  (`onset_sync_chance_frac`) or not cited — the source corpus's
  own lesson (52.4% measured vs 50.8% chance) is that the bare
  figure misleads.
- **Visual reads stay labelled.** `basis: "visual-read"` is
  honest evidence and welcome as a *secondary* entry; it never
  satisfies a move's measurement floor alone.
- **Provenance windows are exact.** A move studied from
  12.5–50 s of a film claims that window; extending the claim
  means re-studying the wider span.
- **Counts are exact.** Libraries are counted by their arrays
  (the checker's `moves=N`), never by a header or a memory.

## Checker maintenance

The checker is zero-dependency Rust (edition 2024, Tiger Style)
living with the skill — it validates files on any lane without a
repo, a daemon, or state, so it is a skill tool, not a repo
crate. After any edit to its source or to the taxonomy sets:

```sh
cd <skill-dir> && cargo test --release \
  && cargo clippy --release --all-targets -- -D warnings \
  && cargo fmt --check
cp target/release/move-library-check scripts/move-library-check
```

(Toolchain: the crate pins `nightly-2026-10-30` in
`rust-toolchain.toml`; on hatch, cargo lives at `~/.cargo/bin`
and builds run with `RUSTC_WRAPPER=` to bypass the sccache
wrapper.) The test suite is half validation, half adversarial:
planted defects — missing provenance, an emptied provenance
field, an unmeasured move, a visual-read-only move, an unknown
family/use/principle/operator, a duplicate id, a wrong format
tag — must each be refused with their class named, and the seed
library (`examples/library.json`, 3 moves) must stay VALID; it
is the standing control for the format itself.
