---
name: local-blender-rigify
description: "Rig Blender characters in the Owner's Tiger Style. The production route is parametric: the D-654 builder (build_character.py) authors skeleton and weights by construction from a foundry spec, verified by the A10.1 rotation-from-rest battery and the A10.2 export census. Rigify is a named legacy/special-case route in this skill — meta-rig placement, the bone-roll gate, weight painting, IK/FK conventions — for characters the parametric route does not cover. Use when building or verifying a parametric fleet rig, running the A10 gates, diagnosing a weight-transfer failure, or rigging a special case with Rigify in Blender. Distilled in part from Noggi's beginner Rigify tutorial (YouTube KgAdfoa32IA), with the Blender manual as primary source where the two differ."
metadata:
  content_label: sfw
---

<!-- SPLIT AT NEXT MATERIAL EDIT — this SKILL.md exceeds the Agent Skills 500-line recommendation (639 body lines at the 2026-12-12 census). At the next material edit, split the overflow into references/ rather than growing the body (Owner ruling 2026-12-12, conventions audit §11). -->

# Blender Character Rigging — parametric route primary, Rigify legacy

## Purpose

Produce character rigs that deform correctly, survive adversarial poses,
and export cleanly into the estate's hub format. Safety order, always:
**Safety > Performance > Developer Experience.** Two routes live in this
skill, in this order:

1. **The parametric route (production, primary).** The D-654 parametric
   builder (`build_character.py`) authors the skeleton, skin weights and
   morph panel from the character's foundry spec in one pass — the rig
   is carried by construction, there is no skeleton fit and no weight
   transfer, and the A10 gates (§Production verification surface) are the
   verification surface. This is how the fleet is built
   (`~/workspace/fleet-buildout-20261201/RIGS-BATCH1-RECORD.md`,
   `RIGS-BATCH2-RECORD.md`; ledger L-159).
2. **The Rigify route (legacy / special-case).** Place a meta-rig,
   generate the control rig, customize, weight-paint, gate — the full
   craft in §§1–8 below. It is retained for characters and jobs the
   parametric route does not cover (one-off control-rig authoring,
   non-spec characters, the Source annex's export discipline). It is
   **not** the production doctrine for fleet characters any more; do
   not start a fleet rig here.

Anything this file states about Blender behavior that matters to a
gate gets verified on primo's actual Blender before it is relied on (see
Determinism and version rules).

## Production verification surface — A10.1 battery and A10.2 census

For a parametric build there is nothing to fit or transfer; the gates
below are what prove the artefact. Both ran per girl in the fleet
batches, each with its positive control in the same session.

- **A10.1 bend battery (rotation-from-rest).** The battery instrument of
  record poses 5 joints (elbow, knee, hip, shoulder, spine) by
  rotation-from-rest and reads the articulation back, plus a weight-leak
  check. Fleet result of record: PASS 5/5 + leak PASS per girl
  (RIGS-BATCH1/2); on Alma's produced artefact, 5/5 with 0.0° read-back
  error each (`PRINCIPALS-RECORD.md` §2.5).
- **A10.2 export census.** Blend census (joints, per-mesh morphs,
  weight coverage — 0 zero-weight, 0 over-4 required) must agree with
  the GLB census. Planted controls are part of the gate: 50 planted
  zeroed verts detected exactly by the coverage census; a planted bone
  rename detected by name (census rc 2). **L-160 caveat:** a GLB
  zero-weight count alone never carries A10.2 — Blender's glTF exporter
  binds unskinned vertices to an added `neutral_bone` joint with real
  weight, so a planted-bad artefact reads 0 zero-weight on the GLB side
  while its skin grows (162 → 163 joints on Alma's plant). The census
  trips on the pair of signals — blend-side zero count and GLB
  joint-count agreement — never on GLB weight sums alone.

## Weight-transfer failure modes (ledger L-157, L-159, L-160)

These bind every lane that still transfers weights (Wrap/Data Transfer
fits of likeness meshes), and their *tells* run as census checks even on
parametric builds, where the failure modes themselves cannot occur.

- **L-157 (1) — Data Transfer writes NOTHING silently.** Blender's Data
  Transfer operator reports success while writing nothing when the
  target mesh lacks pre-created vertex groups (proven: 0/10,243 verts
  weighted; pre-creating the 54 groups first gave 10,243/10,243). Any
  transfer script must create the groups explicitly and verify coverage
  by count, never by the operator's return.
- **L-157 (2) — nearest-surface fails across rest-pose divergence.**
  Where the two bodies' rest poses diverge, nearest-surface
  correspondence maps verts onto the wrong body region (palm/forearm
  verts took thigh weights; hand+finger mass exactly 0.0 while coverage
  read "0 zero-weight verts" — full but wrong). The tell is per-joint
  weight-mass comparison against the source. **Cure: region-scoped
  transfer** — deterministic segment-proximity weights (inverse-square
  over the fitted chain, capsule region, smooth blend band at the
  boundary), plus re-transfer of any garment that inherited the broken
  region.
- **L-159 — a parametric build carries its rig by construction.** The
  builder authors skeleton + weights + panel from the spec in one pass;
  there is no transfer, so the L-157 modes cannot occur. Do not
  re-derive a transfer for a parametric build; run the gates as the
  verification surface, including the L-157 tells as census checks
  (0 zero-weight verts on every mesh; hand/finger mass present on all
  hand groups).
- **L-160 — the `neutral_bone` sink.** See the A10.2 caveat above:
  GLB zero-weight counts alone never carry the census verdict.

Primary sources, in order of authority:

- Estate terminology register
  (`~/workspace/engine-terminology-20261103/TERMINOLOGY.md`, D-655) —
  platform terms and crosswalks for everything this skill names.
- Blender manual, Rigify add-on documentation and its **Bone Placement
  Guide** — primary source wherever it and any tutorial differ.
- Noggi, "The Character Rigging Tutorial I Wish I Had As A Beginner"
  (YouTube `KgAdfoa32IA`) — the workflow skeleton and the practical
  disciplines (notably the bone-roll / axis-orientation section) that this
  skill turns into named gates. Techniques and structure only; this skill
  is an original synthesis, not a transcript.
- A Guilty Gear bone-placement guide circulates in the community and is
  referenced by the tutorial; treat it as a secondary cross-check on joint
  placement, never as authority over the Blender manual.

## Doctrine

0. **Parametric first for fleet characters.** A character with a foundry
   spec is built by the D-654 builder (§Purpose, route 1) and verified
   by the A10 surface — not rigged by hand in Blender. The doctrines
   below govern the Rigify legacy/special-case route and any manual
   rigging work.
1. **Meta-rig first, always (Rigify route).** On the Rigify route, never
   build a production rig bone-by-bone from scratch when a Rigify
   meta-rig fits the character. A hand-built rig re-solves problems
   Rigify already solved (limb systems, IK/FK switching, snapping,
   control shapes) and solves them worse. Start from
   the stock Human meta-rig (or the closest stock meta-rig), place it,
   generate, then customize the generated rig.
2. **The meta-rig is data, not sculpture.** Joint positions live in a
   recorded joint table (see Determinism), so a rig can be rebuilt from
   scratch by script and diffed. Clicking is for exploration; the
   deliverable rig is always the output of a rerunnable script.
3. **Gates before artistry.** A rig does not advance past a failed gate
   because it "looks fine in the viewport." The bone-roll gate (§4) and
   the weight census (§6) are pass/fail, with evidence.
4. **Blender is an instrument, not the truth.** The hub format
   (lumen / Torogao records) is the source of truth for a character. A
   `.blend` file is a derived, rebuildable artifact. Rig decisions that
   the hub cannot represent are escalated, not silently kept in Blender.

## Workflow — Rigify route (legacy / special-case)

The stages follow the tutorial's chapter order, hardened into estate
gates. Do not reorder stages 2–4: placement, then the roll gate, then
Generate. (Fleet characters do not enter this workflow — see Doctrine 0.)

### 1. Set up the meta-rig

- Enable the Rigify add-on by script (`addon_enable(module="rigify")` on
  the stock Blender Python API). Verify the enable succeeded; Rigify is a
  bundled add-on, not a pip package — if it is absent, stop and report,
  do not install anything.
- Add the Human meta-rig (`bpy.ops.object.armature_human_metarig_add()`)
  and scale/position it to the character, which stands in its bind pose
  (A-pose or T-pose, matching the mesh's own rest pose).
- The meta-rig is the *definition* rig: its bones carry `rigify_type`
  properties that tell Generate what to build. Do not rename meta-rig
  bones casually and do not delete bones Rigify expects — a missing or
  renamed bone is a Generate error, and Generate errors are stop
  conditions, not warnings.

### 2. Place the bones (per the Rigify Bone Placement Guide)

Placement rules — every one is checked before Generate:

- **Joints on pivots.** Every meta-rig joint sits at the character's
  anatomical pivot: shoulder ball center, elbow hinge, wrist, hip ball,
  knee hinge, ankle, plus the spine chain following the character's
  actual spine curve, neck at the skull base, head bone through the
  skull's center of rotation.
- **Bones inside the mesh.** Joint heads and tails stay inside the mesh
  volume at the joint they drive; a joint floating outside the silhouette
  deforms the surface around a pivot the character does not have.
- **Natural pre-bend in limbs.** Elbows and knees get a slight bend in
  their natural direction (knees a touch forward, elbows a touch back).
  A perfectly straight limb gives the IK solver no hint which way the
  pole points, and the generated rig can resolve the pole to the wrong
  side. This is the single most-skipped placement rule and the cause of
  most "my knee bends backwards" failures.
- **Heel bone on the ground contact.** The heel bone (`heel.02.L/R` in
  the stock meta-rig) sits at the heel's ground-contact point; foot roll
  in the generated rig is measured from it. A floating heel bone makes
  every foot roll pivot in the air.
- **Face and fingers only if the character needs them.** Include the
  face meta-rig bones and full finger chains when the hub character
  record calls for facial/finger control; a prop-grade character ships
  the simpler meta-rig. Scope is decided from the character record, not
  in the Blender session.
- **Place one side, symmetrize.** Place the `.L` side by hand, then use
  Edit Mode symmetrize for `.R`. Never hand-place both sides: asymmetric
  hand placement is unmeasurable drift between two supposed mirrors.
- **Suffix discipline.** Side suffixes are exactly `.L` / `.R`. Rigify's
  symmetry and generation logic keys off them.

Placement check (all must pass before §4 and Generate): meta-rig bone
set complete against the stock Human meta-rig for the chosen scope ·
every joint inside its mesh region · elbows/knees pre-bent in the
natural direction · heel bones at ground contact · one side symmetrized,
not mirrored by hand · no bone renamed outside the meta-rig's naming
contract.

### 3. Pose-check the placed meta-rig

- In Pose Mode, flex each placed joint a few degrees and confirm the
  mesh region it will drive is the region it sits in (a shoulder joint
  placed in the neck shows up here, cheaply, instead of after Generate).
- Return the meta-rig to its exact rest pose before continuing. The
  joint table (Determinism) is recorded from rest, never from a posed
  state.

### 4. THE BONE-ROLL GATE

Bone roll is the rotation of a bone around its own long (local Y) axis.
It decides which local axis a joint bends around. Rigify inherits the
meta-rig's rolls into the generated rig's deform bones, so a wrong roll
placed here is baked into every pose the rig ever makes.

**The discipline:** every bone's roll is aligned so that bending and
twisting happen around the bone's natural local axes — a limb bone's
local X/Z axes square to the plane the joint actually hinges in, and a
twist rotates around the bone's own length, not around some diagonal.

**The check (per limb chain, and spot-checked on spine/neck/head):**

1. Edit Mode: select the armature, turn on **Armature → Viewport
   Display → Axes** so every bone's local axes are drawn. Read the axes
   against the joint's hinge plane. A hinge joint whose local axes sit
   diagonal to its bend plane fails on sight.
2. Pose Mode rotation probe: select the bone, press **R**, then press
   the axis key **twice** (e.g. `R`, `X`, `X`) — the second press
   switches the rotation to the bone's *local* axis. Drag and watch:
   rotation must be a clean twist/bend around that local axis. If the
   bone orbits, wobbles, or bends in a plane the joint doesn't have,
   its roll is wrong.
3. Fix rolls in Edit Mode on the meta-rig (Bone Roll operations:
   recalculate roll for a selected chain, or set roll numerically for a
   single bone), then re-run steps 1–2. Rolls are fixed at the meta-rig
   stage so Generate inherits the fix; patching rolls on generated
   deform bones is a last resort and is recorded as such.

**What a failed roll looks like downstream** (why this is a gate, not a
preference): forearm twists collapse into candy-wrapper deformation ·
elbows and knees bend around a diagonal and shear the mesh · IK poles
sit off-plane and limbs corkscrew when the pole is dragged · mirrored
poses stop mirroring, because the two sides' rolls disagree.

**Gate rule:** no Generate until every limb chain passes the axes
reading and the local-rotation probe. The audit result (chains checked,
failures found, fixes applied) is recorded in the task's report; "rolls
looked fine" without the probe is not a pass.

### 5. Generate, then customize

- Run Generate (`bpy.ops.pose.rigify_generate()`) from the meta-rig.
  Any error stops the build — read it, fix the meta-rig, regenerate.
  Never hand-patch a half-generated rig.
- The generated rig has three bone families: **controls** (what the
  animator touches), **DEF-** deform bones (what the mesh binds to), and
  mechanism bones (never touched by hand). Weight painting binds to
  DEF- bones only; animation keys controls only.
- Customization happens on the generated rig's control layer: control
  shapes, bone-group colors, property defaults (§7), and any added
  props/attachments. Keep the meta-rig beside the generated rig in the
  file — regenerating after a placement fix must stay possible.
- Rigify tip worth its own rule: **regenerate freely.** Because the
  meta-rig is scripted data, regenerating after a fix is cheap and
  safe. A rig that its author is afraid to regenerate is a rig whose
  real definition lives in unrecorded manual edits — a doctrine
  violation (§Doctrine 2), fixed by moving those edits into the script.

### 6. Weight painting

Bind the mesh to the generated rig's DEF- bones (Armature modifier,
vertex groups per DEF- bone). Auto-weight (parent with automatic
weights) is a *starting point only*; every production rig gets a manual
audit pass.

**Settings and features that actually matter:**

- **Auto Normalize: ON** while painting. It keeps each vertex's total
  influence at 1.0 by redistributing as you paint, so adding weight to
  one bone removes it proportionally from the others. Painting without
  it produces over-weighted vertices that bulge and under-weighted ones
  that lag.
- **Lock groups you are not painting.** Lock (padlock) the vertex
  groups that must not change; with Auto Normalize on, redistribution
  then flows only among unlocked groups. Locking is how a finished
  region stays finished.
- **Falloff discipline.** The brush falloff curve is the joint's
  softness contract: a smooth, wide falloff across hinge joints
  (elbow/knee/shoulder), tighter across near-rigid spans. Use the
  Blur/Smear tools to even out transitions instead of repainting, and
  the Gradient tool for even ramps along a limb.
- **Clean and limit.** Run weight Clean (remove influences below a
  small threshold) to kill stray specks of weight — one vertex at 0.01
  on a distant bone is a spike in an extreme pose. Run Limit Total to
  cap influences per vertex at the hub/export budget (4 unless the
  character record says otherwise).
- **Symmetry painting.** Paint one side with X symmetry for symmetric
  characters, matching the symmetrize rule in placement (§2).

**Coverage census (pass/fail, run on the finished bind):**

- Every vertex of every skinned mesh has total weight ≈ 1.0
  (normalized). **Zero unweighted vertices** — an unweighted vertex does
  not follow the rig at all and tears the surface the first time its
  neighbors move.
- **No orphan DEF- bones:** every DEF- bone either carries weighted
  vertices or is on a recorded exception list (a bone that exists for
  export structure, not deformation). An unlisted empty bone means a
  region was never painted.
- No vertex exceeds the influence cap after Limit Total.
- No vertex group exists for a bone that is not a DEF- bone.

### 7. IK vs FK conventions

Rigify limbs are switchable IK/FK systems; the conventions below are
the estate defaults on the generated rig:

- **Legs default to IK.** Feet stay planted; the body moves over them.
  IK is the default for any weight-bearing or ground-contact chain.
- **Arms default to FK for gestural animation, IK when the hand must
  plant** (leaning on a surface, holding a fixed prop, pushing). Set
  the default per character in the script, not per session.
- **Pole targets are mandatory on IK chains.** Every IK limb has its
  pole control placed in the natural bend direction established in §2
  (knees forward, elbows back/down). A chain without a placed pole is
  an unfinished chain — its bend plane is whatever the solver guesses.
- **Pole placement is also a pre-posing authoring step (Night
  School Plan 16, P3-3, widening Plan 01 T-03; landed
  2026-11-30).** In any IK-assisted authoring pass, place each
  chain's pole deliberately — legs AND arms — BEFORE posing
  that chain; a pole left at its default is an unposed limb
  waiting to flip. This governs authoring scenes, not the
  fleet skeleton (the fleet stays FK — the seam Plan 01 T-03
  already draws). Provenance: the D-1088 repair recorded this
  amendment against Plan 01's TECHNIQUE in the programme
  `runs/` tree, which no longer exists on either machine;
  re-landed here from Plan 16's surviving PASS3-REBUILD text
  (§P3-3). See `night-school-20261105/
  ADOPTION-CLOSURE-20261130.md`.
- **Snapping discipline.** Switching IK↔FK mid-animation goes through
  Rigify's snap operators (snap FK to IK / IK to FK) so the pose does
  not pop. Hand-eyeballing the other chain into place is a defect:
  it guarantees a visible pop on the switch frame. Keys go on both the
  switch property and the snapped pose, on the same frame.
- **Stretch stays off unless the character record calls for it.**
  Stretchy limbs are a style decision recorded in the hub character
  record, not a default toggled in a session.

### 8. The rig gate: half validation, half adversarial

A rig is finished when it passes both halves. Every case is posed by
script, rendered to a still (connector `render-frame` on primo), and
the stills are kept as gate evidence.

**Validation half (the rig does what it should):**

- Neutral/rest pose renders clean from front, side, and back.
- Range-of-motion sweep: each joint through its anatomical range in
  steps (shoulder flexion/abduction/rotation, elbow, wrist, spine
  bend/twist, neck, knee, ankle, jaw/fingers if present) — deformation
  stays smooth, volume is kept, no candy-wrapper at combined
  bend+twist.
- Weight census (§6) passes in full.
- Connector `blend-census` on the saved file: armature bone counts,
  shape keys, and actions read as the build script says they should.

**Adversarial half (try to break it):**

- Extreme twist: forearm and upper arm at maximum twist in both
  directions; shoulder overhead *plus* twist; spine at maximum bend
  *plus* maximum twist, together.
- Extreme flex: elbow and knee at full closure; deep crouch with feet
  planted (IK poles under load); head at combined extremes.
- Pole abuse: drag each IK pole across its chain's plane and confirm
  the limb follows without flipping or corkscrewing (a flip here is a
  §4 roll/placement failure surfacing late — send it back to §4, do not
  patch it in weights).
- Asymmetry attack: mirror every passed pose; the mirrored pose must
  deform identically. Asymmetric failure indicts placement symmetrize,
  rolls, or symmetry painting — in that order.
- Zero-and-spike hunt: pose with every control at its limit
  simultaneously, then inspect the known tear sites (armpit, groin,
  elbow/knee creases, neck) for spikes from stray weights the census
  thresholds let through.

Failures route back to the stage that owns them (placement → §2, roll →
§4, weights → §6). A failure patched at a later stage than its owner is
recorded as debt in the task report.

## Retopology bench (named configuration)

Retopology is not a session habit; it is a declared bench. A shell
built over a sculpt runs under a recorded bench configuration, and
the output carries the record that produced it, so the result can
be re-run or audited. The estate record is `lumen.retopo-bench` v1
(loader/validator in lumen-factory's `retopo` module; the checked-in
face bench is `assets/retopo-bench-face.v1.json` in that crate, and
the bench run is its `blender/retopo_bench.py`).

**Configuration fields (all recorded, none improvised in-session):**

- **Projection target** — the sculpt object the shell projects
  onto, named once; the Shrinkwrap modifier's target is that name.
- **Snap mode** — face snapping on a face bench. Snap is toggled
  off only while repositioning duplicates, never as the bench.
- **Modifier stack, in order** — Mirror (axis, clipping on, merge
  distance recorded) → Subdivision (Simple on a face bench; levels
  recorded) → Shrinkwrap (nearest-surfacepoint; offset recorded).
  Any other order is not this bench.
- **Relax pass** — iterations and blend factor recorded; the pass
  is a slide-relax over the shell that skips exclusion-zone
  vertices entirely.

**Exclusion-zone discipline.** Fragile zones are named
vertex-region definitions in the record, not areas the operator
remembers to avoid: nose and mouth on the face, the armpit on the
body, and mesh boundaries (vertices on boundary edges) everywhere.
A box zone carries its selection box in sculpt space; the boundary
zone selects boundary-edge vertices. A face bench with an empty
exclusion list is invalid — the loader refuses it — and a zone
naming a region the fixture in front of you does not have is a
typed refusal, not a silent no-op zone.

**The bench gates (pass/fail, quantified):**

- **Re-run gate:** the same sculpt retopologised under the
  recorded bench reproduces the shell's census on a re-run —
  vertex/face counts, boundary parity at the joins (the two parts'
  seam loops carry equal vertex counts before welding), and the
  shell geometry hash. Byte-identical export beats census-identical;
  claim only what the run measured.
- **Damage gate:** the same fixture run with the exclusion zones
  removed must show the documented damage, quantified — the
  nose/mouth-zone vertices' displacement and their distance from
  the sculpt surface, in metres, against the bench run's zero (or
  near-zero) values. "The nose looked worse" is not the gate.
- The census sidecar written beside the shell embeds the full
  bench record and its SHA-256; a shell without its sidecar is an
  unaudited shell.

## Estate wiring

- **Hub first.** A rig built here is an intermediate. The character's
  canonical definition — bone hierarchy, proportions, control scope, style
  decisions (stretch, IK defaults, influence budget) — lives in the hub
  records (lumen / Torogao). Export/conversion to the hub runs through
  the pipeline's named converters; a rig feature with no hub
  representation is escalated before it is built on.
- **The Blender connector today** (`custom.blender`,
  `~/workspace/custom-connectors/custom.blender/CONNECTOR.md`) provides
  exactly: `version` probe, `glb-census`, `blend-census` (objects,
  armature bone counts, shape keys, actions, materials, images), and
  `render-frame`. It **reads and renders; it does not edit, save, or
  convert.** Those are this skill's honest verification limits: census
  and render evidence come from the connector; rig *construction* runs
  as task-local bpy scripts on primo under the connector's rules
  (stock Blender Python API, script auto-execution kept off for
  untrusted files, primo paths absolute), and a task script graduates
  into the connector only after it proves out repeatedly — the
  connector's own rule.
- **GPU pinning.** Any Blender invocation that touches the GPU on primo
  (rendering included) runs with
  `VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/nvidia_icd.json` in the
  environment, so Vulkan enumerates only the NVIDIA device and never
  the Intel iGPU.
- **Candidate connector tools (FUTURE — these do not exist yet).** This
  skill's gates imply three tools worth graduating into the Blender
  connector once their task-local scripts have proven out:
  `validate_rig_axes` (the §4 roll audit as a headless check),
  `census_weight_coverage` (the §6 census as a headless check), and
  `apply_metarig` (scripted meta-rig placement from a joint table +
  Generate). Until they exist, do not cite them as available; run the
  underlying task-local scripts and say so.

## Source-target annex — Blender ⇄ Source (BST, flexes) — added 2026-11-30

When the export target is Source (an SFM-ready MDL set), the rig
and its face work obey a second discipline on top of the Rigify
route above. Codified from the PteJack/SFM study programme
(`~/workspace/ptejack-sfm-tutorials-20261129/`, extractions
A-2/A-13/A-36/A-39; Bloch: SFW mechanism, provenance tagged per
item). Terminology is the register's Source crosswalk
(`~/workspace/engine-terminology-20261103/TERMINOLOGY.md`): in
Source sentences the per-vertex deformation is a **flex**,
authored here as a shape key, and estate-neutral text calls it a
morph target.

**Interchange.** Blender Source Tools (BST, the BleST lineage)
exports SMD/DMX + VTA; studiomdl compiles the QC into the MDL
set. Import of foreign models into Blender for this route is
A-2's census (FBX, XNA Lara, MMD, MDL/SMD/DMX, OBJ, DAE, PSK —
per-format settings are config, recorded in the extraction, not
re-derived per job).

**Flex authoring discipline (A-13, A-36 §§37–47).**

- **Basis before everything.** Apply all mesh-manipulating
  modifiers (Mirror included) *before* the Basis key exists —
  after keys exist they error; the Armature modifier is exempt.
  Pose discipline first: armature in Pose Mode → Clear
  Transforms (All), so Basis captures the model's natural rest.
- **Decide bone vs flex by motion shape:** rotation → bone;
  short straight-line travel → flex/shape key.
- **Underscore is a demotion.** A `_` in a key name makes it a
  corrective (no flex control of its own). Estate face channels
  destined for Source export carry no underscores.
- **Object topology is decided before keys.** SMD/VTA export
  produces one VTA per model — flexes split across objects may
  drop at compile; same-named keys on joined objects merge into
  one key moving both parts. DMX export lifts the one-object
  rule (no duplicated shape names across objects; **≤128 flexes
  per DMX-compiled model**; rename unique or join down to fit).
- **Authoring loop per key:** Object Mode → select key → Edit
  Mode at value 1 with "apply shape in edit mode" → model
  (proportional editing, Connected; pivot choice — Individual
  Origins vs Median Point — is a deformation decision) → test
  at intermediate slider values → clear all active shapes
  before starting the next key, or keys contaminate each other.
- **Combinations are baked, not assumed:** New Shape from Mix
  bakes the current combination into a new key (blink/wink
  class). Keys are additive; over-blending distorts (watch
  teeth). The negative-flip procedure (Min −1 → slider −1 →
  New Shape from Mix → restore) captures a shape's negative.
- **Mirroring is evidence, not a promise:** Mirror Shape Key
  (fallback: Mirror by Topology) reports the mirrored vertex
  count — partial transfers are judged by playing them; a
  tri-mesh worked example failed 259/2,772 vertices and was
  unusable. Quad meshes mirror materially better.
- **Stereo/split controls are a controller-file act**
  (Advanced route, per object): BleST generates the DMX
  controller text; stereo conversion flips the `stereo` bool;
  **DMX Stereo Balance is set once per object — sharpness
  97–98.5% in the author's practice (default 90%)**, centre by
  axis or weight-painted vertex group for asymmetric models.
  Name flexes as Valve does so they land in SFM's predefined
  control groups (cross-ref: the animate-a-character SFM annex
  and A-39's declaration file).
- **Eyes are a QC act, not a texture act** (A-36 §§38–41, C3
  programme): Valve eyes = dynamic irises over a texture, one
  uniquely named material per eyeball, coordinates measured
  from the mesh (3D cursor at each eye's centre) into QC_Eyes
  output; `$body` becomes `$model` to carry `eyeball` +
  flexcontroller declarations.

**Armature/weight discipline for studiomdl (A-36).** Bone and
flex names are authoring acts with a downstream surface: SFM
groups controls by exact name against
`sfm_defaultanimationgroups.txt` — name bones/flexes to the
file's conventions (HWM reference names in A-35) or declare the
new names (A-39), or the controls land in Unknown and are
effectively un-animatable. Weight work follows §6 of this skill
unchanged; the Source-specific failure is a *naming* failure,
not a weights failure.

**Honest state.** This annex codifies studied technique. The
flex round-trip replication (programme PLAN test 3 — author a
flex here, export via BST, verify it moves in SFM with its
mechanism named, hero-review rule 10) is **NOT RUN**: it is
gated on the Owner's Steam corpus (SFM install) and the
Crowbar programme's §9.4 entry criteria. Until that gate runs,
flex work shipped through this annex is proven at the Blender
side only, and the brief must say so.

## Determinism and version rules

- **Scripted over manual, wherever the step allows.** Meta-rig
  creation, joint placement (from the joint table), symmetrize,
  Generate, snapping setup, property defaults, bind, census, gate
  poses, and renders are bpy script steps. Manual work is exploratory
  only; anything discovered manually is transcribed into the script and
  the rig is rebuilt from it before the gate run.
- **The joint table is a file.** Meta-rig joint positions (bone name →
  head/tail coordinates, plus roll values after §4) live in a versioned
  data file in the task directory (JSON or the project's data format),
  never only inside a `.blend`. Rebuilding from the table on a clean
  file must reproduce the rig; a rebuild that differs is a determinism
  failure and stops the line.
- **Version expectations are verified, never invented.** Current lanes
  run the **official Blender 5.3.0** build (the fleet rig batches and
  panel-completion cure ran on it throughout) — the older "5.2.3 LTS"
  expectation in this skill is superseded, corrected 2026-12-01. Still
  run the connector `version` probe at the start of any rigging session
  and record the actual version in the task report. Rigify behavior
  (meta-rig bone sets, property names, operator names) is
  version-sensitive; when the probed version differs from 5.3.0,
  re-verify the operator names in this skill against that Blender
  before running them, and record the discrepancy.
- **Two-build trap.** Primo carries two Blender builds: the PATH/Arch
  build and the pinned official build. The Arch build segfaults during
  depsgraph evaluation of any active IK pose-bone constraint, so any
  IK-carrying file dies on a plain headless open under it and opens
  cleanly under the official build. Rule: use the OFFICIAL build for
  anything with IK (and for rigging-class work generally); never unmute
  IK constraints while on the Arch build.
- **Bounded, headless runs.** Rig build scripts run headless with an
  explicit timeout and captured output; a non-zero exit or a Python
  traceback fails the run even if a `.blend` was written.

## Review checklist

- [ ] Route named: parametric (fleet/spec characters) or Rigify
      legacy/special-case, with the reason if Rigify was chosen for a
      character the parametric route covers.
- [ ] Parametric route: build from the hash-verified foundry spec;
      A10.2 census PASS with both planted controls TRIPPED (zero-weight
      plant detected blend-side; GLB joint count agrees — L-160);
      A10.1 battery PASS 5/5 rotation-from-rest + weight leak PASS;
      L-157 tells run as census checks (0 zero-weight verts, hand/finger
      mass present).
- [ ] Any weight transfer: vertex groups pre-created before Data
      Transfer and coverage verified by count (L-157.1); per-joint mass
      compared against the source (L-157.2); region-scoped cure applied
      where rest poses diverge.
- [ ] Rigify enabled by script; Blender version probed on primo and
      recorded (official 5.3.0 expected; official build used for any
      IK-carrying file).
- [ ] Meta-rig first (Rigify route): stock meta-rig used; no hand-built production rig.
- [ ] Placement check passed in full (joints on pivots, inside mesh,
      natural pre-bend, heel at ground contact, one side symmetrized,
      `.L`/`.R` suffixes exact).
- [ ] **Bone-roll gate passed:** axes read in Edit Mode with Viewport
      Display axes on; local-rotation probe (`R` + axis twice) clean on
      every limb chain; failures fixed at the meta-rig and re-probed;
      audit recorded.
- [ ] Generate ran clean from the meta-rig; no hand-patched
      half-generation; meta-rig retained for regeneration.
- [ ] Weights: Auto Normalize on during painting; finished regions
      locked; Clean + Limit Total run at the character's influence
      budget.
- [ ] Weight census passed: zero unweighted vertices, no unlisted
      orphan DEF- bones, no over-cap vertices, no non-DEF groups.
- [ ] IK/FK: legs IK by default; pole targets placed on every IK chain;
      switches done via snap operators only; stretch per character
      record.
- [ ] Rig gate evidence kept: validation sweep renders + adversarial
      renders (extreme twist/flex, pole abuse, mirrored poses) all
      inspected; failures routed to their owning stage.
- [ ] Retopology (when in scope) ran under a recorded bench
      (`lumen.retopo-bench`): modifier order, snap mode, and relax
      exclusion zones as recorded; re-run census reproduced; the
      no-exclusions damage case quantified, not eyeballed; census
      sidecar with the bench hash kept beside the shell.
- [ ] Joint table file + build script rebuild the rig deterministically;
      rebuild diff checked.
- [ ] Hub wiring respected: character decisions recorded in the hub
      record; no Blender-only rig features shipped silently.
- [ ] GPU runs pinned with the NVIDIA Vulkan ICD; connector limits
      stated honestly (census/render only — no connector edit tools,
      and the three candidate tools are future, not present).
