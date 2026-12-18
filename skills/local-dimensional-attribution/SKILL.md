---
name: local-dimensional-attribution
description: >-
  Attribute a clip's per-joint residual field to its cause — rig dimensions
  vs source-track error vs solver/IK behaviour vs unexplained — and convert
  only the proven dimensional part into a rig adjustment sheet, using the
  dimfit.py + scenespec.py fitter in the mocap validity toolchain. Trigger
  when a replica/retarget residual needs a cause, not just a size; a rig
  adjustment is proposed from a photographic track; or a validity verdict
  rests on analyst elimination and should be a measurement instead.
metadata:
  category: animation-motion
  content_label: sfw
---
# Dimensional Attribution — attribute a residual to its cause, then (only then) adjust the rig

The estate's metrics localize error (per-joint px, per-bone degrees,
reach/skate mm, Chamfer). This skill is the layer above them: given
a clip's per-joint residual field, **attribute** it — rig dimensions
vs source-track error vs solver/IK behaviour vs unexplained — and
convert only the proven dimensional part into an adjustment sheet.
Tools: `dimfit.py` + `scenespec.py` in the mocap validity toolchain
(`~/workspace/mocap-transposition-test-20261130/phase2/`, mirrored on
primo). Worked record: `DIMENSIONAL-ATTRIBUTION-RECORD.md` in the
same tree. Lesson: L-147.

Trigger when: a replica/retarget residual needs a cause, not just a
size; a rig adjustment is proposed from a photographic track; a
validity verdict rests on analyst elimination and should be a
measurement instead.

## The fitter (dimfit.py)

Weighted linear least squares over exact FK, in the hip-centred 3D
frame, per character:

1. **Noise model from the source itself.** If the source loops,
   per-phase cross-loop disagreement *is* the estimator noise —
   derive per-joint σ from it and weight 1/σ². Otherwise measure σ
   from a stated witness; never fit unweighted against photographic
   landmarks (hands/feet are ~10× noisier than hips).
2. **Nuisance inside the fit.** Alignment (scale/rotation), frame
   offsets, and any registration the pipeline applies are columns
   of the joint design, never a preprocessing step — pre-alignment
   understates every covariance (clean-control χ² 351 → 14.5 when
   this was fixed).
3. **Parameterization.** M1: per-segment length scales, fitted
   cycle-folded (primary) and unfolded (cross-check). M2:
   per-segment translation vectors — a scale and an offset on the
   same segment are exactly collinear, so length-delta and pivot
   offset ride in one vec parameter. Folded M2 proximal offsets are
   unidentifiable on short cycles; M2 runs unfolded only, and spine
   M2 offsets are indicative only (rotation jitter is partially
   degenerate with them).
4. **Gates.** Visibility gate stated up front; dof = count(w>0) −
   npar (zero-weight rows in dof silently shrink every SE).

## Verifier discipline (mandatory — a fitter that fails its controls judges nothing)

Planted controls on synthetic data through the *real* pipeline,
run and passed **before** any real rig is read:

- **A (recovery):** a known injected error (e.g. forearm −8 mm,
  ankle offset (0,0,−5) mm) on a clean track is recovered within
  2 SE / χ²₃ bound. Synthetic motion composes ≥ 2 sinusoids about
  ≥ 2 different axes per joint — fixed-axis motion fabricates exact
  degeneracies real motion doesn't have.
- **B (clean):** clean rig + clean track yields no significant
  deltas (folded max|t| < 3; unfolded χ² under bound).
- **C (track degradation):** a planted seam-ward noise ramp is
  attributed to the track (trend share over bound), not to
  dimensions.
- Bounds are calibrated from measured control responses, never
  wished. A zero-noise run must recover injections to machine
  precision — that is the machinery proof under the noisy controls.

## The adjustment-sheet certification rule

A delta is certified only when **all three** hold: folded |t| ≥ 3;
unfolded fit agrees in sign; and applying the certified set
*jointly* to the rig and recomputing the exact residual improves
it materially. Deltas from one fit are a set, never cherry-picked.
A candidate rig artefact is prepared beside the pin (never over
it) only for a certified sheet; admission is a separate gate.
**An empty sheet with its rejection evidence is a valid, often
correct, outcome** — on the validity test's clip both rigs earned
empty sheets: Prima's candidates went non-physical (a +1049 mm
spine segment) and worsened the recompute 2.4×; Lana's residuals
were solver construction, proven by counterfactual.

## Solver-side attribution (no track to fit)

When the residual lives in a solver/replica rather than a track,
replicate the solver exactly first (verify against the record's
numbers to ~0.001 px on by-construction landmarks), then run
**counterfactuals**: vary one cause at a time (a reach factor, an
anchor origin, a segment length — scan it) and recompute exactly.
A dimension-shaped knob existing does not make a residual
dimensional: Lana's toe fired a length clamp every phase, yet the
per-phase optimal foot length still left 7.8–15.9 px standing,
because the construction over-constrains the tip (a photographic
read gives a ray, not a point). Price the counterfactual before
proposing the dimension.

## Traps (each cost real time once)

- Blender bone frames ≠ B-conjugated glTF rest rotations. Read
  `matrix_local` from the serving artefact (estate rule 4).
- Landmarks a solver anchors from their own reads read 0.00 by
  construction — never evidence of fit.
- Observation poverty is a finding: report per-joint gated counts;
  a segment whose endpoint is observed 30/894 frames has no
  dimensional verdict, and the fitter must say so.
- Asymmetric or oversized "dimensions" (12:1 hip asymmetry, −28%
  thigh) are the signature of rotation-side mismatch being absorbed
  — suspect a frame/rotation layer before believing a length.

## Scene-spec layer (scenespec.py)

Reads a validity-check video and emits a measured scene spec the
fitter and replica gates consume: cast, wardrobe, actions, cadence,
expressions, effects, audio — each item with evidence, confidence,
and an explicit UNDETERMINED where the video cannot decide. The
existing record is a cross-check, never a source; agreements and
disagreements are flagged. Discipline:

- **Cadence control first:** a synthetic loop of known period
  through the same encode/estimate path must be recovered before
  the real reading is trusted. Read the loop from a cycle-averaged
  brightness series (motion-energy autocorrelation peaks at every
  multiple of the action period), and protect the period against
  |diff| folding by checking the reads are not half-cycle
  symmetric.
- **Audio is established, not assumed:** probe for the track;
  decode to samples for envelope analysis only (never played);
  a folded-envelope ratio is not a beat — require envelope
  autocorrelation before claiming cycle-locked events.
- Colour proxies under coloured light are low-confidence by
  construction; a mask whose centroid lands outside the expected
  region is contaminated — report partially determined, never
  clean it up silently.
