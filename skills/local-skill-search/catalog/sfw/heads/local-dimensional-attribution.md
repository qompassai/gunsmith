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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-dimensional-attribution/SKILL.md (~1773 est. tokens)
