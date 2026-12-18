---
name: local-re-verify-tiers
description: >-
  Verify a reimplementation against its original in risk-matched
  tiers: compared/excluded state lists written before comparing,
  bit-level comparison with ULP diagnosis, random draw-order
  diffing, checkpoint-digest determinism, fuzzing from real captured
  states, and real-save round trips — with compared-case counts so a
  test that checked nothing cannot pass. Use after any rebuilt slice
  (reader, mechanic, system) and before it lands. Trigger keywords:
  verify parity, bit-exact, bit exact, ULP, draw order, determinism
  check, fuzz from real states, save round trip, test tiers,
  compared cases.
metadata:
  content_label: sfw
  category: re-extraction
---

# RE Verify Tiers — parity proven at the risk the code carries

"It builds" is not verification, and neither is a test run that
compared nothing. This skill is the estate's verify discipline for
rebuilt behaviour: match the checking effort to the risk, write down
what a comparison covers before running it, and report counts —
compared, declined, mismatched — with every result. It generalises
the estate's existing determinism discipline (D-1397: frozen spec,
double-render byte-identical) and the parity-or-better gate (D-456)
from shipped animation to rebuilt behaviour generally.

## Step 0 — the compared / excluded lists

Before the first comparison of a slice, write two lists beside the
test:

- **Compared**: the state that must match after each unit of work (a
  call, a block, a frame, a decoded file) — registers and flags
  callers test, every written byte, decoded field values, emitted
  events.
- **Excluded**: the state left out, each item with its reason —
  allocator-chosen addresses, interrupt- or host-owned counters, dead
  slots, padding. An exclusion without a reason is a hole; a field on
  neither list is a gap in the test. Never exclude a byte you have
  not explained.

When a difference appears, the lists say at once whether it matters.

## The tiers — effort matched to risk

Every rebuilt slice gets at least tier 1.

| Tier | Applies to | The check |
|---|---|---|
| 1 — Replay | Any rebuilt routine | Recorded inputs (a demo, a session, a captured call sequence) run through both sides; resulting state compared per the lists |
| 2 — Ground truth | Arithmetic, float/fixed-point maths, RNG, procgen, physics, parsers — anything a simulation depends on | Direct calls on many inputs (thousands) against ground truth measured from the original (`local-re-evidence-labels`: this is what *measured* means); bit-level comparison, below |
| 3 — State fuzz | Branchy code, modes or record types a recording never reaches | Fuzz from real captured states (below) |
| 4 — Artefact round trip | Formats, saves, containers | Every real file of the type decoded to the last byte; originals' saves loaded, values checked, written back and byte-compared |
| Pictures | Rendering and interface | Compare at the seams, earliest first: (1) the numbers after geometry, bit-compared; (2) the call stream at the device seam, sequence-compared; (3) the pixels — exact against a software reference, tolerance against a GPU, with a difference image. Fix the earliest seam that differs |

Cadence: a quick tier on every change, the standard tier before a
slice lands, the long tier (full replays, cross-version runs) before
a release-grade claim. A baseline that changes is a behaviour
change: find the cause; record a new baseline only when the change
is intended.

## Bit-level comparison and its diagnosis

Compare by bits, not by approximate equality: 0.0 and −0.0 differ,
and a float that is "close" is a different float. Report the match
count, the first mismatches, and the largest difference in ULP
(units in the last place). Read the shape of a failure before
debugging it:

| Shape | Usual cause |
|---|---|
| All match | Done for these inputs — widen the inputs |
| Off by 1 to a few ULP, starting partway | Order of operations, a fused multiply-add, a maths-library difference, double where the original used float |
| Large differences from the first value | Wrong formula, wrong constant, wrong input layout |
| Matches, then diverges for good | A random draw out of order, or state carried between steps |

**Draw order.** Where randomness is involved, both sides log each
draw with a label (what drew, where). Diff the two sequences: the
first divergence, with both call sites, usually names the bug
directly. A rebuild can match every individual value and still
diverge by drawing in the wrong order.

## Determinism

- Run the rebuild twice on the same seed and inputs; compare
  everything it outputs. Any difference is hidden nondeterminism:
  wall-clock, hash-map iteration order, uninitialised memory,
  threads, a clock-seeded generator. This check needs no original —
  run it on every change.
- Compare **digests at checkpoints**, not only at the end: hash the
  whole state every N units of work. The first differing checkpoint
  bounds the search to N units; halve N to the step, then compare
  field by field.
- Every platform the rebuild ships on must produce the same digests.
  Differences come from platform maths libraries, target-only FMA,
  or hash iteration order.
- Threaded code is compared in a fixed-hand-over mode first (threads
  exchange at fixed points), on an idle and on a busy machine; only
  then in free-running mode.
- A recording of commands plus its checkpoint digests is a
  regression test for every later change. Keep it.

## Fuzzing from real states

Recordings cover only the branches their session took. For the rest:

1. Capture real states at the fragment's start, from the original
   actually running (seat run, emulator, dynamic census).
2. Mutate only the inputs the fragment reads: plant a random record,
   set random mode flags. Draw the values the code tests for —
   sentinels, zero, range boundaries — as often as purely random
   ones.
3. Run the original fragment on the mutated state; drop cases where
   the original never finishes, and report how many were dropped.
4. Replay the surviving cases through the same comparison as the
   recorded ones; report which inputs the passing cases covered.

Pitfalls, all learned the hard way somewhere:

- **Stay inside the real input domain.** Random registers can drive
  the original down paths no real caller takes; a difference there
  proves nothing.
- **Count what was compared.** A test whose every case skips (no
  files, module unloaded, calls declined) passes in milliseconds.
  Assert a minimum compared-case count; print compared / declined /
  mismatched with every run. A zero-compared run is a failure of the
  test, never a pass.
- **Bound the rebuild's loops.** Random state makes cyclic chains
  and self-referencing tables; the rebuild must stop at a bound and
  decline, or it hangs the test runner.

## Version against version

When a rebuild is optimised or restructured, its results must not
change: run fixed scenarios on the old and new builds and compare.
Also run the old build against **itself** first, to learn what
"identical" looks like on this machine — some surfaces (GPU drivers
on large scenes) differ slightly run-to-run with identical state.
If a build differs from itself, record the case (how often, how
large) so nobody chases it later; if the difference repeats exactly,
it is real.

## Reporting

Report only what was run and looked at: test names with pass/skip
counts, files compared, pictures opened, the compared/excluded lists'
coverage, and the counts. The result files into the lane record and,
for clean-room work, is the verifier's whole output to the porter:
failing inputs and values, no source-derived explanations
(`local-re-cleanroom`).

## Source

Adapted from the GameFrame reverse-engineering framework
(tanepiper/game-frame): its verify step contributes the risk-matched
effort table, the compared/excluded list discipline, the ULP
diagnosis table, draw-order diffing, checkpoint digests, and the
fuzz-from-real-states protocol. Method re-expressed in estate words
under the estate's ADAPT-AS-SKILL ruling of 2026-12-16; GameFrame's
documentation and skills prose is CC0 1.0 and its code Apache-2.0.
No upstream text or code is copied here.
