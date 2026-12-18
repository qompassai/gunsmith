---
name: local-motion-grammar-census
description: >
  Classify and census motion evidence with the typed motion
  grammar in motion-scene-core's `grammar` module
  (`motion-grammar/1`): held poses, steps (discrete ticks),
  continuous curves, expression vectors, whole-model swaps
  and runtime springs, with denominators and confidence
  preserved and no forced interpolation. Covers the channel
  classification rules and their tolerances, the census
  document, the spring-row admission independence law, and
  the spring-response comparison reading of record (Q-SECO,
  witnesses W1–W4) with its planted controls. Use when a
  lane must inventory what kinds of motion a corpus actually
  contains, emit the grammar rows the secondary-motion
  ladder consumes, reconcile held/step/continuous coverage
  across titles, or measure a chain's follower response.
  Trigger keywords: motion grammar, grammar census, held
  pose, step channel, discrete ticks, expression vector,
  whole-model swap, runtime spring census, seco_position,
  measure_response, motion-grammar/1.
metadata:
  origin_lane: qompassai
  evidence:
    strength: independent
    supporting-families: 2
    maturity: corroborated
  content_label: sfw
---

# Motion-Grammar Census — the typed grammar over motion evidence

Filed by ASTRA 6.3 audit proposal AN2 and built on the landed
secondary-motion stack (motion-scene-core R0–R3). The mechanism
lives in the shared core crate (`crates/motion-scene-core/src/
grammar.rs` in torogao; `vendor/motion-scene-core/src/grammar.rs`
in lumen — byte-identical copies, lumen's vendor copy is the
source of truth). This skill is the operating contract; the
module documentation is the reference.

## Why a grammar, not just curves

Unqualified continuous animation misses the dominant behaviour
of real corpora. The ASTRA corpus evidence (WS1–WS4, corpus-RE
record sealed `6fe7d4c1…`) is mostly NOT continuous curves:
WS4's held fractions run 0.758–0.995 by region (hair 0.995,
brow 0.929, face 0.883, mouth 0.813, chest 0.807, eye 0.802,
torso 0.774); much expression is a constant pose or a discrete
held channel; WS1's Live2D face parameters are held; WS2's
whole-model swaps are events, not curves; WS3's runtime springs
are authored parameter sets, not clip data. A census that only
counts curves misreports all of it. The grammar gives each
kind its own row, its own denominator, and its own rules.

## The classes

Channel-level (one sampled series, read as-is — classification
never resamples or interpolates):

- **held_pose** — max deviation from the median ≤ `HELD_TOL`
  (1e-6). A held channel is a pose, not missing motion.
- **step** — piecewise constant: ticks are successive-sample
  jumps > `HELD_TOL`; every segment between ticks is flat
  within `HELD_TOL`; at least one segment has length ≥ 2
  (a per-sample staircase is a curve at that sampling).
  Ticks and distinct levels are counted exactly.
- **continuous** — varies within segments; a curve.
- **unclassified** — examined, refused a class, named reason:
  `too_short` (< 4 samples), `non_finite_sample`,
  `drift_within_runs` (segment drift in (1e-6, 1e-3] — sloped
  treads are ambiguous and the grammar says so rather than
  forcing a class).

Clip-level: **expression vectors** (named channel sets forming
one morph vector — censused as sets, channels classified by
the same rules), **whole-model swaps** (discrete events with
clip/frame/from/to), **runtime springs** (authored sets per
source population, with converted (ω, ζ) ranges where a named
conversion ran).

Confidence is a declared function of the deciding margin
(1.0 exact-held, 0.95 within-tolerance, 0.8 borderline
continuous) — it travels with every verdict, and the census
keeps the unclassified row in the denominator. Channels
examined always equals held + step + continuous +
unclassified; the document refuses (TG-SECM-021) when its
accounting does not reconcile.

## The spring admission law

A spring row carries two INDEPENDENT admission evidences:
single-particle fits (evaluated/admitted) and chain admission
(evaluated/admitted). WS3's record is 6/6 single-particle fits
beside 0/6 chain admissions over 74 DynamicBone configurations
in 6 parameter sets. No constructor, conversion, or census
path derives one evidence from the other, and the census
schema has no field that could express such a derivation (a
document carrying one refuses field-strict). Admission
accounting is validated: admitted ≤ evaluated ≤ sets per fit
kind, else TG-SECM-023. When you file a spring row, both
evidences come from their own measurements or stay
`evaluated = 0` with provenance naming what the row does
claim (e.g. converted ranges only).

## The comparison reading (of record, D3)

Spring response is measured under the Owner's 2026-12-16
ruling, established by the lag-reading study (PRESENT
`bc471295…`): lag is read on the per-node ABSOLUTE series
(φ_i vs the node's own animated θ_i) with the position-form
Q-SECO — `grammar::seco_position`, the core's single
canonical copy of the landed gate definition — aggregated
per-clip median over nodes. Activity stays on the deviation
δ = φ − θ. The deviation series does NOT carry a follower
lag in any regime (below the plumb crossover Ω² = g/L it is
anti-phase; above it, it reads the error signal's phase);
never gate a chain's lag on δ.

Every lag claim carries the witnesses, all implemented in
`grammar::measure_response`:

- **W1 corr floor** — median corr < 0.5 ⇒ the lag is
  NotReadable, not failed.
- **W2 alias witness** — on tone-like drivers (dominant
  period < twice the ±0.5 s corr window) a sine-fit phase
  at the dominant frequency accompanies the corr reading.
- **W3 per-node profile** — every node's reading is in the
  report; a median alone is not a lag claim.
- **W4 regime declaration** — driver band vs Ω/ω and vs the
  plumb crossover, with the fitted-amplitude ratio, so
  "follows weakly" is never misread as "lags".

The report carries no bar and no pass/fail. Bars are set by
gate definitions over reports: at corpus parameters the
measured regime supports a tie-quality bar (|lag| ≤ 2 fr at
corr ≥ 0.9); a follower-lag bar in the production band's
shape must be planted at Ω/ω ≈ 0.6–1.2 before it is set.

## Planted controls (the validity pattern)

Before any corpus number from this module counts, the
controls must recover their ground truth (battery
`tests/grammar_battery.rs`): pure delay returns exactly
(+4.00 fr tones, +5.00 fr broadband at corr 1.0000); the RK4
scalar follower's sine-fit matches the analytic physical lag
within ±1.0 fr across regimes including gravity, the corr
reading within ±1.5 fr where it is not period-aliased; the
gravity case declares below-crossover with a crushed fitted
amplitude; a deviation-shaped pair reads NotReadable under
W1. Corpus runs replicate a known construction first (the
census gate's validity controls: R2 conversion ranges; the
study's absolute corr 0.9924 / lag +0.0000 over the R3
slice) before their new numbers are read.

## Operating rules

- Census documents are canonical: build with
  `CensusBuilder`, freeze with `sha256_hex()`, hand off the
  canonical bytes; consumers parse with
  `GrammarCensus::from_bytes` (field-strict).
- Never compare held fractions across populations without
  naming both denominators and any eligibility rule that
  shaped them (the gate's WS4 note is the example).
- New grammar classes or tolerance changes are a format
  revision (`motion-grammar/2`), never a silent edit: the
  rows already filed under /1 must stay reproducible.
- The module is mechanism only: no clips, titles, or fitted
  tables live in the core. Corpus data stays in lane seats;
  the census document is what travels.
