# FACIAL-RIGGING — facial expression and rigging across Blender, Unity, Unreal Engine

Blink/expression legibility under motion, and making the defects
the Owner sees impossible by construction, not unlikely by tuning.
Mechanism names are stable; other documents cite them.

Leg 0 of the engine Tiger Style guides (2026-11-02; programme record
`~/workspace/engine-tiger-guides-20261102/PROGRAM-REPORT.md`).

**Binding: Prima avatar rig v2 is NOT Owner-approved.** The approval
was an accidental tap, corrected 2026-11-02 08:49 PST; his verdict
stands: "still wrong" on facial performance. Nothing here is derived
from, compared against, or calibrated to the v2 takes; no v2 file was
opened. The takes appear only as failure instances (below), cited by
number, never as a reference.

**Evidence tags**, strongest first: **[S path:line]** static read of
an installed primo file (2026-11-02); **[R … Probe N]** run-verified
headless (2026-11-02, four probes, all PASS; records
`VERIFY-facial-runs.md`/`VERIFY-facial.md`); **[E]** estate document,
not re-measured; **[A]** Azoth draft claim, not re-verified (its
cited doc set was not found on primo) — a hypothesis; **[U]**
unverified — do not build on it unchecked (see
register at the end).

**Version basis.** Findings rest on Blender 5.2.3 LTS (Arch),
Unity 6000.6.6f1 (XML API docs; CLI 1.0.0-beta.13), Unreal 5.8.0 at
`/opt/Unreal` (upstream 5.8.4 [A]). Primo now differs: Arch and
official Blender builds are gone; the estate full build at
`/opt/Blender` (5.3.0, IK-load-clean) is the only 5.3.0 and the
connector pin (moved to `/opt/Blender` 2026-12-15; qualified
2026-12-16 — `TOOLCHAIN-DESCRIPTOR.md` in this skill's
references). Blender paths/`skin_eye.py` lines below
cite the 5.2.3 tree — re-verify on 5.3.0 before citing a path.
`/opt/Unreal` is a held oracle (2026-12-12), never cleanup.

## The defects and the shape of every fix

Owner's instances (2026-11-02 08:55 PST), causes undetermined: **A**
take 1, eyelids above the eyes (lid loose from its eye); **B** takes
2–3, blurry superimposed eyes (more than one feature set per eye at
partial strength). B candidates, none confirmed: crossfade between
states; painted eye under the moving eye; temporal blending in
render/encode [U] — that last no rig fix removes; only final encoded
frames catch it.

Both are **plausibility** failures (a face that cannot exist), not
legibility. **Structural**: property holds for every parameter value;
only a rig edit breaks it, and a lint can check that edit. **Tuning**:
some reachable value breaks it. Prefer structural; else name the
lint. Plausibility = layer order, singularity, state possibility;
gate: `local-face-plausibility-gate`, alongside measurement and
D-216 legibility under D-221. Per-engine strength for A/B:
`FACIAL-TOROGAO-DETAIL.md`.

Defect classes and their mechanisms (mechanisms detailed below):

| Defect | Primary | Supporting |
|---|---|---|
| (i) Texture-squash aperture | Aperture by occlusion; Decoupled iris scale | Gaze inside the clip; Hard swap |
| (ii) Static-face ghosting (instance B) | Single-source eye | Draw-order lint; Hard swap, no crossfade |
| (iii) Lid under-travel (instance A in part) | Lid overshoot; Corner-falloff follow | Eye-anchored lid; Sampling-safe hold; Hard swap |
| (iv) Iris/sclera layering (instance A in part) | Draw-order role lint | Aperture by occlusion; Eye-anchored lid |

## Blender — the reference eye mechanism

Rigify's `face.skin_eye`, verified line by line in 5.2.3 source, is
the structural precedent. Eye is a ball, lids skin sliding over it;
only skin moves, so the iris never stretches and no unpainted
geometry is ever uncovered.

| Layer | Construction | Evidence |
|---|---|---|
| Eye (`DEF-eye`) | Complete textured sphere; rotates only, parented to `mch.master`, which Damped-Tracks the target | [S skin_eye.py:152-155, :324, :384] |
| Iris (`DEF-…_iris`) | At the eye bone's tail (front of ball), rides rotation; scales X/Z only, `COPY_SCALE` `use_y=False` from the gaze target — a deliberate pupil/iris size channel | [S :155, :375-376, :385, :390-394] |
| Lid chains (top/bottom) | Bone chains (`skin.stretchy_chain`, B-Bones, 5 segments) riding the surface; handles `LOCKED_TRACK` Z at eye centre; mid-lid controls `LIMIT_DISTANCE` mode `LIMITDIST_ONSURFACE` at eye radius | [S :221-227, :466-473, :748, :759] |
| Lid corners (canthi) | T/B chains merge; no gaze follow (influence 0) | [S :80-83, :126-139] |

**Why detachment is structurally impossible at the bone layer.** The
clamp sits at rest distance from eye centre, `use_transform_limit=True`
[S :218-227]; without opt-in `eyelid_detach_option` (default off
[S :407-411]) nothing drives its influence, so any keyed location
evaluates onto the surface. With detach on, influence follows a
`lid_attach` slider (default 1.0) [S :229-231, :258-260] and the
guarantee drops to "unlikely if left at 1" (a second limit still
holds the parent on the ball, `ensure_order` [S :204-214]). It stops
at bones: mesh skin weights (manual [A]) plus shape keys are tuning
and can lift skin off the ball. Tests: (1) lint — enabled
`LIMITDIST_ONSURFACE`, influence 1, no driver, on every eye-control
node; (2) pose — lid-edge vertices within ε of radius + lid
thickness. No topology is assigned; lid loops following the chain is
practice [U].

**Blink and shape keys.** A blink is a relative key (`EyeBlinkLeft`)
moving the upper lid down, lower slightly up; the eyeball never
scales. Fields: `relative_key`, `slider_min`/`slider_max` (may exceed
1.0 — overshoot room), `value` (non-basis only), `vertex_group` mask
(splits a symmetric sculpt Left/Right) [S properties_data_mesh.py:279-291].
Absolute keys evaluate along `eval_time` [S :293-297] but have no
glTF morph form (exporter emits weighted targets, Basis/muted
skipped, no `eval_time` path). No blink timing constants ship [U].
Bone blink: mid-lid controls move, corners pinned.

**Gaze.** `DAMPED_TRACK` to `ctrl.target` [S :324, :384] (clean on
both 5.2.3 builds [R]). Targets: cluster control 5× eye length ahead,
parent-switchable, translate-only [S :537-538, :614-638]. Lid follow
copies the eye tip via separate X/Z `COPY_LOCATION` [S :326-339],
`lid_follow` default (X 0.2, Z 0.7) [S :342-355, :419-424], scaled by
`1 − (angle/corner_angle)²` to zero at corners [S :126-139]. No
UV/texture-swap gaze in Rigify; first-party UV gaze [U].

**ARKit-52 in Blender.** No ARKit mode and no first-party name table
or retarget tool; an ARKit face is 52 relative shape keys (0..1)
named per Apple's list (canonical names: the UE enum, in
`FACIAL-ENGINE-DETAIL.md`). glTF morph targets import back as shape
keys [R Probe 1: `seraphine.glb` 28 targets → 28 keys on `BaseMesh`].
glTF export: `export_apply` (default False) warns it "prevents
exporting shape keys" — **never apply modifiers on a face export**;
`export_frame_step` >1 can skip a blink's closed frame. Full verified
parameter list: `FACIAL-ENGINE-DETAIL.md`.

**Running it.** Agents never click in Blender: headless via
`custom.blender` (census incl. morph counts per primitive, image
extraction, single-frame renders — frame number only, no shape-key
parameter, so fixed-key renders need bpy) or deterministic bpy under
the canonical argv. Record binary+version, script/input/output
sha256, argv, key values — no key values, not blink evidence.
Rigging-class work: proven build pinned by path (the full 5.3.0;
Arch segfaulted rc 139 on Rigify/IK, official passed [A]/[R]).
Census scripts: `FACIAL-CENSUS-SCRIPTS.md`. A blink key whose peak
delta is under the open eye's height cannot close it — under-travel,
found before any render.

## Candidate mechanisms (alphabetical)

Torogao assumed Live2D-class (parts, parameters, deformers, draw
order). Verified 2026-11-02: clip masks in all layers (LRF no
inversion; one mask/mesh at intake); keyforms partial (engine-full,
LRF/author geometry-only); multilinear interpolation; single-slot
declared, unenforced. Detail: `FACIAL-TOROGAO-DETAIL.md`.

**Aperture by occlusion** — (i), (iv). Sclera/iris/pupil/highlight
never change scale with aperture; lids moving over them produce it
(Rigify; UE channel separation; Unity `SpriteMask`). Torogao:
interior parts inside one aperture-shaped clip; one lid parameter
deforms clip and lid art together; delete any deformer
scaling interior parts on the aperture parameter; overpaint sclera/
iris beyond the clip's max-open extent so no transparent pixel can
appear inside it (the 2D "never uncover flat geometry"). Transfer:
direct for clip/channel separation; analogy for the sphere (authored
arc path instead of a surface).

**Corner-falloff lid follow** — (iii). Lid controls follow eye
movement with weight `1 − (θ/θ_corner)²`, zero at both corners;
vertical ≈0.7, horizontal ≈0.2 (Rigify defaults, above). Torogao:
per-point deformer weights with this falloff, corners pinned; define
blink closure *after* follow ("lid edge reaches lower lid edge from
wherever follow put it") or looking up turns a full blink into
under-travel. Transfer direct as a weight formula; θ is the point's
angle around the 2D eye centre.

**Decoupled iris scale channel** — (i). Iris/pupil size is its own
channel and nothing else writes it (Rigify `COPY_SCALE` from target
only). Torogao: dedicated `iris_scale` (optionally `pupil_scale`)
parameter plus a lint — no deformer puts iris/pupil under the
aperture parameter's scale keys. Transfer direct.

**Draw-order role lint** — (iv). Legal back-to-front order: socket
interior, sclera, iris, pupil, highlight, lid shadow, lower lid,
upper lid, lashes (2–6 inside the clip, 7–9 outside). 3D gets this
from depth; Unity from `SpriteMask` sorting ranges; UE sort [U].
Torogao: `project_validate` lint by part tag over sampled vectors,
including parameter-driven order changes (right at rest, wrong in
motion). Tuning made safe by the lint — detectable, not impossible;
structural only if order is derived from role tags (design option,
unverified). Test: z(upper) > z(lower) > z(highlight) > z(pupil) >
z(iris) > z(sclera) > z(socket) at every sampled vector.

**Eye-anchored lid** — A, (iii), (iv). Three parts together: (1)
lid-edge deformer child of its eye's deformer — no second transform
to drift; (2) aperture clip shape *is* the lid-edge geometry — edges
cannot disagree; (3) bounded reach — clamped parameters + multilinear
interpolation confine each lid point to its keyforms' convex hull;
hull inside the eye region ⇒ no vector takes the lid out (non-convex
region: check the hull, not just keyforms). Precedent: Rigify's
clamp; no Unity/UE equivalent verified. Torogao: parent to eye, clip
reads lid points, clamp parameters, intake rule — no lid keyform
outside the eye region. Structural only with all three; hand-keyed
positions or a separate aperture shape degrade to tuning. Tests:
static hull ⊆ region + parent is own eye; dynamic distance(lid edge,
clip edge) = 0. Analogy: bounds to a region, not a surface.

**Gaze inside the clip** — (i), (iv). Gaze translates the
iris/pupil/highlight group within the fixed aperture clip, never
moving the clip apart from lid follow. Extreme-gaze iris
foreshortening (ball rotation in 3D) is physically correct and keys
to the *gaze* parameter, never aperture (Blender track; UE `EyeLook*`
+ rotation curves; Unity `eyesWeight`). Highlight at a reduced
factor is practice [U]. Transfer analogy: rotation → translation plus
foreshortening.

**Hard swap to painted extremes** — (i), (iii), caution (ii). Closed
states are painted art swapped hard at a threshold (e.g. blink
≥ 0.85); never deform open art into closed. **No crossfade** — it
shows both at partial alpha and *creates* ghosting. Precedent:
RJ318915 `eyeLv0–4` tier swap [E]; blink use is adaptation.
Structural only in one selected-art slot (Unity `SpriteRenderer.sprite`
[S CoreModule.xml:58179-58183]); two opacity-keyed parts are tuning —
any interpolated frame draws both — and Torogao's one-shows contract
is unenforced. Test: one visible part per role per eye, including
in-between swap values. Transfer direct.

**Lid overshoot and curved in-betweens** — (iii). The closed keyform
drives the upper lid edge *past* the lower, guaranteeing overlap under
interpolation or follow offset; a mid-blink keyform makes the edge
travel an arc, not a straight line. Precedents: Blender
`slider_max` > 1; Rigify lids arc on the sphere. Torogao: key blink
at 0 / 0.5 (curved mid) / 1 (closed, overlap margin of a few pixels
at reference resolution); gate — at blink = 1, visible iris pixels =
0 across gaze extremes × head angles. Transfer direct; arc by
analogy.

**Sampling-safe closed hold** — (iii) under motion. The closed state
holds for at least one *rendered* frame at playback rate, and no
resampling stage drops it. Hazards: Blender `export_frame_step` > 1;
UE Sequencer and FBX import resample at 30 fps by default [A],
rich-curve compression error defaults to 0 [A], compressed tracks
are not bit-exact [A]. Torogao: author blink curves in ticks; gate
renders the blink at target fps *with motion* (head turn + gaze) and
asserts ≥1 frame with visible iris = 0. This catches the failure the
Owner sees: numeric position gates pass, motion reads wrong.
Transfer direct.

**Single-source eye (cut socket)** — (ii). Only the eye stack draws
eyes; base face eye region is alpha 0 or socket colour. Morph engines
get this free (deltas on one mesh). Torogao: lint plus ghost render —
hide the stack, eye region must measure socket-interior level.
Structural once cut; covering a painted eye is tuning. Scene
singularity still needs a census. Tests: one part per role per eye;
socket alpha 0/socket colour; final *encoded* frames in motion, one
iris + one pupil per eye — the only check catching downstream
temporal blending. Transfer direct.

## Gates that would have caught the defects

Proposals, on rendered frames *in motion* (static numeric gates
pass this defect class). Feed D-221; never replace the Owner's eye.

| Gate | Pass condition | Defect |
|---|---|---|
| Closed-eye occlusion | Blink = 1 → visible iris pixels = 0, every gaze-extreme × head-angle sample | (iii) |
| Draw-order lint (plausibility: layer order) | No role inversion at any sampled vector | (iv) |
| Ghost render | Eye stack hidden → eye region shows only socket interior | (ii) |
| Iris aspect | Iris bbox aspect constant (± tolerance) across aperture 0→1 at fixed gaze | (i) |
| Lid anchoring (plausibility: state possibility) | Hull ⊆ eye region + lid parented to own eye (static); lid edge ≡ clip edge (dynamic); Blender surface-clamp lint | (iii), (iv), A |
| Overpaint coverage | No transparent pixel inside aperture clip at any sampled vector | (i) |
| Rendered closed hold | ≥1 frame visible iris = 0 per blink, target fps, with motion | (iii) |
| Singularity (plausibility) | One visible part per role per eye incl. in-between swap values; final encoded frames: one iris, one pupil per eye | (ii), B |
| State possibility (plausibility) | No sampled vector is jointly unlawful: closed art + visible iris; lid outside eye region; two states of one role at partial alpha | (ii), (iii), A, B |

## Unity — essentials (6000.6.6f1)

No built-in ARKit table: channels are blendshapes named by convention
(UE list) on a `SkinnedMeshRenderer`, driven by index via
`SetBlendShapeWeight`, range 0–100 [R Probe 3; doc states no range].
`Mesh.AddBlendShapeFrame` gives multi-frame in-betweens [R Probe 3].
Blink is a clip/script moving the weight (clip path
`blendShape.<name>` [U]) or a 2D painted swap; the lid's shape does
the work, nothing scales the eye.

2D is the Torogao-relevant part: `SpriteMask` with `alphaCutoff` and
front/back sorting ranges [S SpriteMaskModule.xml:7-41] is aperture
by occlusion plus draw-order in one primitive — aperture sprite is
the mask, interior parts inside its range, lids above.
`maskInteraction` enum {None, VisibleInsideMask, VisibleOutsideMask}
verified [S CoreModule.xml:58021-58041, :58169-58173]. 3D: separate
eyeballs plus lid blendshape [U]; blendshape normals need FBX
smoothing groups [A] or a closing lid smears. Instances A/B: weaker
claim only — mask/sorting are authored values, tuning plus lint.

Gaze: `Animator.SetLookAtWeight(..., eyesWeight, ...)`, weights 0–1
[S AnimationModule.xml:4387-4406], `SetLookAtPosition`, IK pass
(`iKPass` → `OnAnimatorIK`); or `EyeLook*` blendshapes. Material-swap
expression estate-measured (RJ318915 [E]); UV gaze [U]. Agents:
batchmode census via `custom.unity`, judged by logs/outputs, never
exit code alone. Tables/packages/brokers/RE: `FACIAL-ENGINE-DETAIL.md`.

## Unreal Engine — essentials (5.8.0)

UE carries the canonical list in source: `EARFaceBlendShape`
[S ARTrackable.h:261-335], exactly 52 (brow 5, cheek 3, eye 7+7, jaw
4, mouth 23, nose 2, tongue 1; names in `FACIAL-ENGINE-DETAIL.md`),
then nine curves `HeadYaw/Pitch/Roll`, `LeftEyeYaw/Pitch/Roll`,
`RightEyeYaw/Pitch/Roll` [S :323-333]. Lesson: **blink (aperture),
eye look (morph), eye rotation (curve), head rotation are four
separate channel families.** `EARFaceTrackingDirection` mirrored
mapping swaps Left/Right blinks [S :252-259] — adopt as an explicit
mirror flag on imported face data.

Blink is the `EyeBlinkLeft/Right` curve (0..1 [U]) driving a
same-name morph target (name matching verified [S AnimCurveTypes.h:32;
AnimInstanceProxy.cpp:3597-3625]) or Control Rig control [U]. Eye
transforms sit apart from the blendshape map [S :386-402] — aperture
by occlusion in the data model, singular data, but no rig/render
guarantee read: A/B get the weaker claim. Gaze: 8 `EyeLook*` morphs,
per-eye rotation curves, `LookAtTarget` [S :377-379], head curves
independent. Translucency sort, lid topology, MetaHuman internals,
Control Rig morph driving: [U]. Seahawk GUI only to *see* a blink;
headless census to measure. Adoption: ARKit-52 + nine-curve split as
Torogao vocabulary, rigs declaring implemented channels; Apple's
names as parameter names is unruled licensing.

## UNVERIFIED register

Also marked [U] at point of use. (Damped Track crash conditions,
once here, settled [R] — skill core.)

- ARKit 0..1 channel range (not stated in the UE header or
  AppleARKitFaceSupport source; Apple's docs not on primo).
- Blender corrective shape-key driver mechanics beyond Rigify's
  verified driver use; first-party UV-offset gaze (searched in
  Rigify, not found; absence is not provable).
- Blink timing constants: none ship in any source read.
- Highlight reduced-factor gaze translation (no first-party factor).
- Lid-edge loop topology requirements, all engines (modelling
  practice, stated in no installed source read).
- Temporal blending in render/encode as instance B's cause
  (hypothesis; no render/encode path probed). The final-render
  singularity check itself now lives in `local-face-plausibility-gate`.
- Unity `blendShape.<name>` clip property path; 3D lid blendshape
  construction as general practice; UV-offset gaze.
- Unreal Control Rig lid constraints and Control Rig → morph driving;
  Live Link Face app details; MetaHuman ARKit mapping pose asset and
  facial-rig internals (binary DNA); render-level singularity; eye
  material translucency sort; UV-offset gaze.
- Commands no probe covered: Rigify metarig generation and the
  Seahawk GUI facial workflow remain designed, not run.

## Detail Files

- `references/FACIAL-CENSUS-SCRIPTS.md` — headless census procedures
  (Blender shape-key/peak-delta, Unity blendshape, Unreal morph).
  Open with `muse.read` when running or adapting a facial census.
- `references/FACIAL-ENGINE-DETAIL.md` — API tables, full ARKit-52
  names, glTF export parameters, Unity packages, broker routes
  (Seahawk, tackle, Blender Lab MCP, Unity MCP), RE/adoption notes.
  Open when the essentials above are not enough.
- `references/FACIAL-TOROGAO-DETAIL.md` — Torogao verified
  capabilities/limits and the per-engine structural-vs-tuning table
  for A/B. Open when designing or gating a Torogao face rig.
