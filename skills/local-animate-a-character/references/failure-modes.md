# Failure modes and their cures

Every entry here was paid for by a real estate failure or a
surveyed tool's documented behaviour. When a run fails, match
the symptom before inventing a cure; when a cure is applied,
the invalidation goes into the record that carried the original
claim, struck through and dated (Rule 13).

## Authoring failures

**A model invented the motion.** Symptom: contact slides,
identity drifts mid-clip, loops do not close, an occluded
partner vanishes. Evidence: the Kama bake-off — every
generative route failed the bar; an estimator route could not
see an occluded partner at all. Cure: hand-author the motion
into spec data. Generation is reference and intake only
(D-1397). There is no prompt-side fix; do not re-roll hoping.

**Poses inferred from drawings automatically.** Symptom: a
pipeline quietly converts a drawn pose into rig values with no
human freeze point. Cure: forbidden in v1 by design. A vision
model may propose, op-logged, and a hand freezes — never a
silent converter (DESIGN.md §5.3).

**Seed-held composition assumed.** Symptom: a generated
reference frame's composition is treated as stable because its
seed is recorded; any prompt change re-rolls it (the Umbra
Angle A finding: c1 landed the wraps and bare head while the
top re-rolled to a centre strip). Cure: intake records carry
defects by name and posing work treats the frame as a
statement to interpret, not a stencil. Composition is held by
posing on the rig, not by seeds.

## Data-model failures

**Float time in a stored artefact.** Symptom: hashes that
differ across machines, loops that almost close, editor types
leaking float ticks into storage (`egui-keyframe`'s float
TimeTick; the `splines` crate's float keys). Cure: integer
frames and a rational rate everywhere in stored data; fork or
reject any component whose core type is float time.

**Derived tangents stored as data.** Symptom: a frozen clip
whose curves change when a tool updates — Catmull-Rom-style
tangents are computed from neighbours at sample time, so the
artefact never owned them. Cure: explicit per-key Hermite
tangents at freeze; reject data models whose tangents are
derived (the `splines` rejection, TOOLING.md B2).

**Automatic handles and easing presets surviving a freeze.**
Symptom: the same document evaluating differently in two
editors, or after an upgrade (Blender's Continuous Acceleration
smoothing propagates changes along a curve by design). Cure:
the freeze resolves all automatic modes to explicit tangents
and bakes presets at a stated density and tolerance, with the
preset recorded as provenance (DESIGN.md §3.3, §3.4).

**IK results frozen as if they were keys.** Symptom: clips
that cannot be re-posed or retargeted because constraint
solutions were baked invisibly. Cure: IK is a posing aid; the
converter reads evaluated transforms and freezes FK keys.

**NLA or layer data entering the format.** Symptom: a clip
that only exists inside one editor's layer stack. Cure:
composition is flattened by evaluation at conversion; the
strip layout rides in provenance. The format has no layer
concept because no target but Blender does.

**Legacy Blender API in converter code.** Symptom: a converter
dead on Blender 5.x — slotted actions removed `action.fcurves`.
Cure: walk channelbags; audit any add-on for slotted-action
support before it touches the bench.

## Rig and bench failures

**Animation judged on an unbatteried rig.** Symptom: beautiful
clips on a rig whose elbow collapses at 110°, discovered at
export. Cure: A10.1 per derived rig before animation verdicts;
unbatteried work is captioned construction-class.

**The wrong Blender build.** Symptom: headless segfault opening
any IK-carrying file. Cause: primo's Arch build crashes on
active IK pose-bone constraints; the official build opens them
cleanly. Cure: official build for anything with IK
(`local-tiger-style-blender`'s two-build rule). Never unmute IK
constraints to appease the Arch build.

**Paid or duplicated bench add-ons.** Symptom: a million
plugins, three graph editors, no idea which is load-bearing.
Cure: the adopted minimal stack (TOOLING.md DECISION) — stock
core, Copy Global Transform, AnimAll, Commotion, one estate
extension. Animation Layers is not adopted (paid, Owner
ruling); its absence is absorbed by the bench panel's NLA
layer front.

## Export failures

**Verdict taken in the editor, not the export.** Symptom:
leaf bones change the bone census, import compression rewrites
curves, sampling flattens tangents — all discovered downstream.
Cure: A10.2 census on the exported artefact, every time; the
spot render comes from the GLB, not the scene.

**A loss missing from the loss report.** Symptom: a consumer
discovers a dropped channel the exporter never named. Cure:
gate failure by definition. Audit reports against DESIGN.md
§6's named losses per target before the artefact ships.

**FBX treated as a format of record.** Symptom: sampled data
with axis and scale conversions, no tangents, no face channels,
and no specification to appeal to. Cure: FBX is transport
through Blender's exporter under named settings only; glTF is
the interchange wherever a consumer can take it.

**Retarget by name-matching.** Symptom: silently skipped or
wrongly bound joints on external motion; rest-pose mismatch
artefacts. Cure: versioned chain mapping plus retarget pose;
unmapped joint refuses typed, in the open (H5 gate).

**Unity import settings overridden.** Symptom: Anim.
Compression quietly reduces the curves on import. Cure: the
exporter ships the required import settings with the clip and
the loss report flags any project that overrides them;
weighted tangents export unweighted and say so.

## Shader failures

**A wall-clock uniform.** Symptom: a take that cannot be
replayed — the module read ambient time. Cure: contract lint
at freeze refuses any float time uniform under any name. The
tick is the only time (DESIGN.md §7.3).

**Cross-vendor divergence treated as a bug to patch per
driver.** Symptom: chasing last-bit differences between NVIDIA
and Mesa. Cause: the Vulkan SPIR-V environment permits FMA
contraction, reassociation, ULP-bounded results, and denormal
flushing — divergence is spec-compliant behaviour. Cure:
measure a frame band and gate against it; `NoContraction` and
conservative module style narrow the band, they never zero it.
Byte-identity is promised only same-target, under the twin
criterion with its recorded noise floor.

**Shader output feeding state.** Symptom: gameplay, a save, or
a hash depends on a vertex result. Cure: forbidden by
construction — shaders are presentation (Tier 2); anything
that must be true is computed in Tier 1. The H6 gate includes
the corpus test that proves the boundary.

**A VAT treated as source.** Symptom: someone paints the
texture to fix a pose. Cure: the clip is the artefact; edit it
and re-bake. The bake manifest carries the clip hash and its
own quantization loss.

## Judgement failures

**A morph's name read as its effect.** Symptom: an expression
passes because a channel is called the right thing. Cure:
Rule 10 — pass an expression only from judged-size stills with
the moving mechanism named and probe-verified. Names are never
evidence.

**Quality language on construction frames.** Symptom: a
fixture or battery render described as finished work. Cure:
Rule 9 captions — fixture, construction, finished — with
quality language only on finished-class frames.

**A stale anchor applied to a new artefact.** Symptom: a
calibration derived on one rig or frame judging another.
Cure: Rule 4 — re-derive on the artefact served, cross-check
against an independent derivation, and label degenerate-source
derivations non-transferable at first recording.

**Numeric proxy carrying a verdict.** Symptom: a green metric
beside a frame the Owner's eye rejects. Cure: D-221 — numbers
support, the rubric-scored judged-size comparison against the
SHOULD statement carries, and the Owner's eye overrules any
agent PASS.

**Foot-slide cited as a gate.** Symptom: a verdict resting on
a centimetre metric the estate has not adopted. Cure: A10
records it noted, not adopted; contact is judged through the
bake-off rubric's contact-fidelity item until the Owner rules
otherwise.
