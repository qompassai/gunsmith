# FACIAL-TOROGAO-DETAIL — Torogao capability verdict and structural claims

Detail file for `FACIAL-RIGGING.md`. Open when designing or gating a
Torogao (2D-part) face rig against the candidate mechanisms: what
Torogao was verified to support (2026-11-02), and how strong each
engine's structural claim is for the Owner's two named defect
instances. The mechanisms themselves, the defect map, and the gates
live in the main document. Evidence tags are defined there.

## Torogao rig assumption and verified capabilities

The staged sources describe torogao-engine as owning "the puppet
model, parameter/deformer evaluation, physics, and rendering"
[E UNIFIED-ENGINE-MAP §2], with expressions reached through
`rig_set_expression` ids at the §G4 seam [E §6 slice 4]. The
mechanisms assume a Live2D-class model: 2D art parts, parameters,
deformers, draw order. Two capabilities the staged sources left open
were settled by the Torogao verdict (`VERIFY-torogao.md`, sandbox
programme tree, 2026-11-02):

- **Clip masks are supported** in all three layers
  [S torogao-author/src/model.rs:225; torogao-engine/src/node.rs:26;
  torogao-format/src/model.rs:306], with two limits: LRF has no mask
  inversion, and author intake accepts one mask per mesh. No clip-mask
  work item is needed.
- **Per-parameter keyforms are partial**: full in the engine payload
  [S torogao-engine/src/param.rs:143-162], geometry-only in LRF and
  the author project.
- **Keyform interpolation is multilinear**
  [S lumen-rig-core/src/pose.rs:306; torogao-engine/src/param.rs:529]
  — the fact "Eye-anchored lid" bounded reach rests on.
- **Single-slot parts are partial**: author variant sets declare a
  one-shows contract, but nothing enforces or stores a selection
  [S VERIFY-torogao.md Q4] — so "Hard swap" in Torogao is tuning until
  a selected-art slot exists and is enforced.

These are 2026-11-02 readings of a moving tree; re-verify before
building on the limits.

## Structural vs tuning, per engine, for instances A and B

Structural vs tuning and instances A/B are defined in the main
document. A asks: can the lid leave its eye? B asks: is there exactly
one feature set per eye?

| Engine | Instance A | Instance B |
|---|---|---|
| Blender | **Structural at the bone layer**: Rigify's default `LIMIT_DISTANCE` `LIMITDIST_ONSURFACE` clamp at full strength, no driver unless the opt-in `eyelid_detach_option` is on [S skin_eye.py:204-231, :407-411]. **Tuning** at the mesh layer (skin weights, shape keys) and whenever detach is on. | **Structural within one mesh**: shape keys are deltas on one mesh (`relative_key`), so blending yields one vertex set, never a second copy; Rigify declares exactly one `eye` and one `iris` deform slot, each a single `str` [S skin_eye.py:152-155]. **Not structural at scene level**: nothing stops a second eye object or a painted eye in the face texture; only a role-count lint catches that. |
| Torogao (2D target) | **Structural if built as "Eye-anchored lid"** (clip masks supported, keyforms partial — above). Hand-keyed lid positions without it are tuning. | **Structural if built as "Single-source eye" plus a single-slot "Hard swap"** — but the slot is currently unenforced (above), so today this is tuning in practice. Two parts with keyed opacity are tuning: any in-between alpha shows both. Temporal blending downstream is outside the rig. |
| Unity | **Weaker claim only.** No verified surface/position constraint; `RotationConstraint` couples rotation only [S AnimationModule.xml:3000-3029]. Parenting a lid sprite under an eye transform anchors the frame (child position/rotation/scale are parent-relative [S CoreModule.xml:62320, :62598-62613]) — still tuning, local values are authored. | **Weaker claim only.** `SpriteMask` confines interior parts to the aperture [S SpriteMaskModule.xml:7-41] — stops ghosts outside it, not a duplicate inside. One `SpriteRenderer` shows one sprite at a time [S CoreModule.xml:58179-58183], so the single-slot form is available, but nothing forces a rig to use it. |
| Unreal Engine | **Weaker claim only.** The data model keeps eye transforms apart from the blink value [S ARTrackable.h:386-402]; no rig-level constraint was read; Control Rig and MetaHuman internals are [U]. | **Weaker claim only.** Exactly one `LeftEyeTransform` and one `RightEyeTransform` [S :386-402]: singular data, which says nothing about what renders. Render-level singularity is [U]. |

## Plausibility vs legibility

The owning gate is
`~/workspace/custom-skills/local-face-plausibility-gate/SKILL.md`:
a vision evaluator answers a five-item checklist (singularity, layer
order, positional possibility, state possibility, temporal
consistency) on crops from the final encoded artifact. It
complements face-state measurement (where things are) and the D-216
legibility gate (whether paint survives), all inside D-221. The main
document's gates table marks plausibility vs legibility rows; both
kinds are needed.
