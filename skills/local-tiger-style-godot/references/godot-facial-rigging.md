# Godot facial and rigging

Detail file for `TIGER_STYLE_GODOT.md`. Version basis Godot 4.7.2.stable, evidence 2026-11-02; legend B/R/S/D/U is defined in the main guide. Open when building or linting blend shapes, blinks, eye/lid mechanics, gaze, or bone facial rigs in Godot. Mechanisms cross-referenced are in Leg 0's FACIAL-RIGGING.md.

Leg 0's FACIAL-RIGGING.md measured Blender, Unity, and Unreal
against the estate's facial-performance defects; Godot was not a
Leg 0 engine. This file states Godot's own surface at the same
depth, cross-referencing the Leg 0 mechanisms. **Prima avatar rig v2 is not
an approved reference** (Owner correction, 2026-11-02 08:49 PST;
verdict "still wrong"); nothing here cites or uses it.

## ARKit-52 mapping

Godot ships **no facial framework and no channel-name standard**. The
strings `eyeBlinkLeft`, `eyeLookDownLeft`, `jawOpen`, and `ARKit`
occur zero times in the dumped extension API (**S**:
`extension_api.json`, 1,036 classes). Blend shapes are free-form
`StringName`s on `ArrayMesh`. Consequences:

- Any ARKit-52 discipline (the channel list in FACIAL-RIGGING.md's
  mapping tables) reaches a Godot project only as an **estate naming
  convention**: author the 52 names (or the project's subset) exactly,
  and lint the mesh — every expected name present, no extras — in a
  tool script (`get_blend_shape_count` / `get_blend_shape_name` are
  **R**-verified, so the lint is a verified route).
- There is no engine remapping layer to lean on (no equivalent of
  Unreal's ARKit curve names or Unity's `blendShape.<name>` clip
  paths). A name typo is a silent no-op at the value level unless the
  lint catches it — FACIAL-RIGGING.md's "name identity" discipline
  applies with no engine backstop.

## Blink construction

A blink is blend-shape weight over time: one shape per eye (or one
shared shape), 0 → 1 → 0, with a fully closed hold. Godot-verified
mechanics:

- Shapes are registered on the mesh (`add_blend_shape`, **R**) and
  valued on the instance (`set_blend_shape_value`, **R**), by index;
  the name-addressed dynamic property is `blend_shapes/<name>` (**R**).
- Driving: a TYPE_VALUE animation track on that property through
  `AnimationPlayer.advance()` reached exactly 1.0 at the keyed time
  (**R**). Offline evaluation of a blend-shape track
  (`blend_shape_track_interpolate`) also returned exactly 1.0 (**R**).
- The editor-canonical TYPE_BLEND_SHAPE track did **not** drive the
  value in code-built probes (mixer name-resolution error, three
  variants) — **U** for editor-authored scenes; see
  `godot-gdscript-api.md`.
- Timing discipline (closed hold ≥ 1 frame at target fps, overshoot,
  curved in-betweens) is construction discipline from FACIAL-RIGGING.md
  ("Blink construction", "Sampling-safe closed hold"); Godot's
  animation curve editor is where the Owner authors it (GUI), and the
  values are checkable headless by interpolation probes like the ones
  above.

## Bone-based facial rigs

- `Skeleton3D` bones are fully code-buildable: `add_bone`,
  `set_bone_parent`, name/parent read-back all **R**. A jaw bone, eye
  bones, and lid bones are ordinary bones; nothing facial is special.
- `BoneAttachment3D` (exists, **R**) pins a node to a bone — the node
  form of FACIAL-RIGGING.md's "Eye-anchored lid": parent the lid's
  attachment under the eye bone's chain and the lid cannot detach from
  the eye without a rig edit a lint can catch.
- `SkeletonIK3D` and the `SkeletonModifier3D` stack (including
  `SpringBoneSimulator3D` for secondary motion) exist (**R**) but
  their evaluation was not probed headless (**U**). A facial rig that
  depends on them is gated on a probe before it carries load.

## Eye and eyelid mechanics

- **Layering.** Godot gives no structural guarantee about the eye
  stack (sclera, iris, lid). In 2D it is draw order / `CanvasItem`
  z-index; in 3D it is mesh and transparency discipline. That makes
  layering a *tuning* property in Godot unless the project builds the
  structural forms from FACIAL-RIGGING.md: single-source eye,
  aperture-by-occlusion via a mask/clip, an eye-anchored lid. The
  plausibility gates (layer order, singularity, state possibility)
  apply unchanged and are checked on real renders — never on dummy
  rendering (**R**: it cannot even record a movie).
- **Lid travel.** A lid is a blend shape, a bone, or a 2D part; all
  three are driven by the same animation machinery verified above.
  Lid under-travel (defect class iii in FACIAL-RIGGING.md) is measured
  the same way: at blink = 1, visible iris must be 0 — a render gate,
  not a numeric one.

## Gaze implementation

- The primitive is aiming: `Transform3D.looking_at` (**R**: from
  `(0,0,2)` toward the origin, `basis.z` = `(0,0,1)` — Godot nodes
  look down their −Z, so the eye node's −Z is its gaze direction).
  `Node3D.look_at` is the in-tree form (**D**).
- Two-bone eye aiming via `SkeletonIK3D` is **U** headless.
- Iris-in-socket gaze (translate the iris inside a fixed aperture, the
  2D pattern in FACIAL-RIGGING.md) has no first-party Godot feature;
  in a 2D project it is authored as a clipped iris part — project
  discipline, **D** as a pattern, **U** as an engine feature (absence
  from the API dump, **S**).

## Morph channels (Godot name: blend shapes)

- Storage: names and target shapes on `ArrayMesh`; one blend array
  per name per surface, enforced by the engine with an error, not a
  silent drop (**R**).
- Modes: `BLEND_SHAPE_MODE_NORMALIZED` (set in probes, **R**) vs
  `RELATIVE` (semantics **D**). The mode is a mesh property; a
  converter that rebuilds a mesh must carry it explicitly.
- Values: per-instance float array addressed by index, mirrored by
  the `blend_shapes/<name>` property (**R**). Values are **not**
  clamped by `set_blend_shape_value` in any way a probe tested beyond
  0.75/1.0 (**U** for out-of-range behaviour).
