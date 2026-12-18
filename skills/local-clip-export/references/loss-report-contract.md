# Loss-report contract — detail of record

Source: `~/workspace/animation-gap-g8-20261211/RECORD.md`
(sealed `4ddca9a1…`). Worked exports live in that workdir's
`worked/` (clip `g8-worked-wave`).

## Probe set and prediction

For every exported channel the exporter computes
`predicted_max_delta` by simulating its own export representation
in f64 — built from the f32-rounded values actually written —
sampled at **every key frame + every segment midpoint**, against
the source motion-clip/2 evaluator. Verification (`verify-gltf` /
`verify-unity`) re-reads the artefact through an independent
reader, samples the same probe set, and requires per channel:

- measured ≤ predicted + 1e-6, and
- |measured − predicted| ≤ max(1e-6, 5% of predicted) when
  predicted > 0; predicted-exact-zero must measure exact-zero.

Dropped channels must be named dropped in the report and absent
from the artefact. Any mismatch fails by name.

## glTF dispositions

- Joint translation/scale: absolute f32.
- Joint rotation: clip values are pose deltas, composed
  `rest * delta` and renormalised (as `inject_glb.py` did — now
  reported).
- Uniform-interp channels map exactly: step→STEP, linear→LINEAR,
  cubic→CUBICSPLINE (tangents ×fps; lossless up to f32).
- Mixed-interp channels: LINEARised; loss entry names the max
  deviation at segment midpoints.
- Morph channels: grouped per node into one `weights` channel;
  mismatched key frames resampled onto the union of key frames
  (named, magnitude measured).
- Parameter channels: dropped, named; magnitude = value range ×
  key count.
- Unknown joint node: refusal `TG-EXPORT-UNKNOWN-NODE`.

## Unity Humanoid dispositions (`torogao-unity-humanoid/1`)

- Humanoid-mapped rotation deltas → per-axis muscle values:
  delta quaternion → Euler XYZ (degrees) → ÷ per-axis muscle
  limit, clamped to [-1, 1]; every clamp is a named loss entry
  with the clamped magnitude in degrees.
- Hips translation → RootT curves in metres (exact up to f32).
- Non-Hips translation/scale: dropped, named.
- Non-Humanoid (aux) bone channels: dropped, named per bone —
  hair/skirt/breast chains are precisely this population;
  Humanoid has no muscles for them.
- Morph channels → `blendShape.<name>` curves rescaled
  0..1 → 0..100 (Unity convention), f32-quantised.
- Parameter channels: dropped, named.
- `predicted_max_delta` from simulating the muscle round-trip
  (Euler→muscle→clamp→Euler→quaternion) at the probe set.

## Worked-export numbers of record

Clip `g8-worked-wave` (Hips root translation, cubic Spine sway,
linear arm wave, aux hair, two morphs on mismatched key frames,
one parameter):

- glTF: exported 6 / dropped 1 (parameter). Measured round-trip
  deltas: Hips translation 1.19e-8 · Spine rotation 3.26e-9 ·
  LeftUpperArm rotation 6.84e-9 · Hair1 rotation 1.81e-8 ·
  Fac_MouthSmile 0.0 · **Fac_EyeBlink_L 5.0e-1** (step segment
  LINEARised inside the shared weights channel; named at exactly
  the measured magnitude). Reconciliation PASS.
- Unity: exported 5 / dropped 2 (parameter + Hair1 aux rotation).
  Measured: Hips 1.19e-8 · Spine 8.28e-8 · LeftUpperArm 2.94e-7 ·
  Fac_MouthSmile 0.0 · Fac_EyeBlink_L 5.0e-1 (same cause, named).
  Reconciliation PASS.

## Adversarial results of record

- Float-frame clip → `TG-CLIP-FLOAT-FRAME` (both exporters).
- Freeze mismatch → `TG-CLIP-FREEZE-MISMATCH`.
- Unknown joint → `TG-EXPORT-UNKNOWN-NODE`.
- Tampered (understated) report → `TG-EXPORT-RECONCILE-UNDERSTATED`;
  report with a channel entry removed fails by name.
- Mixed-interp channel linearisation named at magnitude > 1.0
  and reconciled.
- 170° arm swing vs 90° muscle limit clamps exactly 80.0°,
  named in degrees, reconciles. (Euler branch continuity was
  added after the first battery run showed naive extraction
  clamping the wrong axes; the fix is in the branch tip.)
