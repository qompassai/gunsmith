---
name: local-mocap-pipeline
description: >-
  End-to-end estate character pipeline from an admitted concept to a gated,
  mocap-animated GLB: concept confirmation gate, mesh intake and clean-up,
  binding to the 66-bone humanoid rig of record, Mixamo-class FBX retargeting
  with T-pose to A-pose compensation, weapon-hand mirroring, off-axis yaw
  re-zeroing, per-clip loop/death handling and size-scaled walk tuning, Verlet
  secondary-motion baking for cloth and tails, a socket-transform tuner
  pattern, and a deterministic GLB contract gate (required clips, bones,
  active rotation channels, clean action names) before any character ships.
  Use when taking a new character from concept or raw mesh to a rigged,
  retargeted, contract-gated GLB, or when a retargeted clip clips the torso,
  swings the wrong hand, faces off-axis, or collapses wrongly on death.
  Trigger keywords: mocap pipeline, retarget, Mixamo, 66-bone rig, GLB
  contract, cloth bake, weapon socket, T-pose A-pose compensation.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  category: animation-motion
  content_label: sfw
---

# Mocap Pipeline — concept to contract-gated, mocap-animated GLB

The estate's end-to-end chain for a character that arrives as a concept or a
raw mesh and must leave as a rigged, animated, gated GLB. This skill owns
the **chain and its retarget/contract discipline**. It does not re-teach the
stages other skills own: identity and art governance belong to
`local-character-art-production`, the Blender build loop to
`local-blender-authoring-loop`, rig construction to `local-blender-rigify`,
route selection and the shipping gate stack to
`local-animate-a-character`, and cloth/hair grooming to
`local-groom-cloth-first`. This skill sequences them and adds the two
things they do not carry: the retarget recipe and the GLB contract gate.

**Provenance.** Adapted clean-room from henney1000's
`3d-character-mocap-pipeline` (github.com/henney1000/3d-character-mocap-pipeline,
MIT, © 2026 henney1000; seat read 2026-12-16, LICENSE verified MIT from the
seat's own file). Every stage is re-expressed in estate terms and re-pointed
at estate benches; no upstream script, template, or text is carried.

## Doctrine bindings

- **Identity lock is Step 0.** No stage runs on a character whose identity
  is not locked against its keeper references (`local-animate-a-character`).
  The upstream pipeline's human confirmation gate before any 3D spend is
  the same instinct, kept here as a hard gate, not a courtesy pause.
- **Shipped animation is code (D-1397).** Retargeted and baked motion is
  frozen into the clip/spec record with its hash; the GLB is an export of
  that record, judged on the artefact (export census), never in the editor.
- **Estate Blender of record.** The upstream pipeline targets Blender 4.2;
  the estate build is 5.3 (official build, IK rule — see
  `local-blender-authoring-loop`). Every recipe below must be re-proven on
  5.3 on its first estate run and the result recorded; version drift is a
  named risk, never an assumption.
- **No silent substitution.** If a mesh source or a clip fails, stop, name
  the failure, and let the lane choose the next source. Never fall back to
  procedural primitive blockouts and present them as the character.

## The chain

### Stage 0 — Concept confirmation

- The concept is a clean A-pose (35–45°) full-body image: open hands
  slightly separated from the hips, feet shoulder-width, material
  separation readable (cloth vs leather vs metal), handheld and
  back-strapped weapons **absent** — props are separate GLBs attached to
  sockets later, never modelled into the body image.
- Multi-view work uses a four-view orthographic turnaround (front, back,
  left, right) on a plain background; single-view generators take the
  single front image, not a cropped panel sheet (panel crops halve the
  pixel density the reconstruction gets).
- The Owner confirms the concept before any mesh spend. Unconfirmed
  concept, no Stage 1.

### Stage 1 — Mesh intake and clean-up

- Meshes arrive only through estate intake routes (the sprite-to-3D and
  parametric routes in `local-animate-a-character` /
  `local-lumen-sprite-to-3d`, or an admitted existing mesh with its
  provenance record). This skill does not name a mesh-generation service:
  generation routes are intake's business, and any external or hosted
  generator is reference/intake material under the estate's no-spend,
  local-route-of-record rule.
- Clean-up in headless Blender: weld split vertices **before** any
  decimation (decimating an unwelded mesh shreds it), reduce toward the
  title's triangle budget (the upstream reference point is ~12k tris, one
  draw call, for a mobile-class target — a budget input, not a law), and
  keep PBR maps at the title's texture budget.
- Measure true scale from the decompressed mesh in Blender. Never measure
  height or width from a compressed GLB's quantised accessors; the numbers
  are integers in a normalised range, not metres.
- Set the scene frame rate **before** importing any animation (the
  upstream trap: importing at the default 24 fps silently retimes clips
  authored at 30 fps).

### Stage 2 — Bind to the humanoid rig

- Bind to the estate humanoid rig of record: a 66-bone humanoid skeleton
  (pelvis, spine, chest, neck, head; upper arm / forearm / hand and thigh /
  shin / foot chains per side, plus fingers and secondary bones per the
  rig's own record). Rig construction, weight discipline, and the bend
  battery belong to `local-blender-rigify` and
  `local-blender-authoring-loop` — this stage consumes their gated output.
- Custom bone names are mapped explicitly in the clip configuration.
  Silent name-matching is forbidden (the animate-a-character retarget
  rule): an unmapped joint is a typed refusal, never a skipped channel.

### Stage 3 — Retarget (the recipe this skill owns)

Source clips are FBX mocap exports in the Mixamo shape: no skin, fixed
30 fps, no keyframe reduction. Per-clip configuration is data: profile
(upright / graceful / hunched), a robed flag for long garments, the armed
hand, and per-clip flags for mirroring, looping, death, yaw re-zeroing,
yaw damping, and walk tuning. The five compensations, and why each exists:

1. **T-pose → A-pose compensation.** Source clips are authored on a
   T-pose skeleton; estate rigs rest in A-pose. Compute the per-bone
   compensation from the source arm direction to the target rest arm
   vector and pre-apply its inverse, or every clip's arms clip into the
   torso for the whole performance.
2. **Weapon-hand mirroring.** Compare the source clip's dominant swinging
   arm against the target rig's armed hand. If they disagree, mirror the
   clip (quaternion and root-displacement mirroring); if they agree, map
   directly. The failure this prevents is a character swinging an empty
   hand while the weapon hand hangs still. `auto` detection reads the
   rig's armed-hand side; a wrong read is fixed by naming the side, not
   by re-exporting the clip.
3. **Off-axis yaw re-zeroing.** Some source clips start angled. Subtract
   frame-0 pelvis yaw so the character faces forward on the clip's own
   terms; wide melee swings additionally get yaw damping so the facing
   does not wander through the swing.
4. **Loop closure vs one-shot endings.** Looping clips blend back to
   frame 0 over the final ~12% of the clip. Non-looping one-shots ease
   root displacement to zero over the final ~15% — **except** death
   clips, which keep their full floor collapse: a death that eases back
   upright is the classic retarget bug, and it is configured per clip,
   never inferred.
5. **Size-scaled walk tuning.** Walk cadence scales with character size
   by pendulum physics (period grows with the square root of leg length /
   height); stride, arm swing, torso lean, and bob scale down smoothly
   for taller or wider characters instead of playing a human-proportioned
   walk on a non-human frame.

Robed characters damp leg and upper-arm angles so hems and sleeves do not
tear at the armpit or hem line; the flag is per character, recorded in the
clip configuration.

### Stage 4 — Secondary-motion bake (Verlet)

- Capes, robes, tails, and other named jiggle bones get a Verlet
  secondary-motion bake in headless Blender: settle the simulation for
  several frames at the clip's first pose before recording, bake the
  simulated rotations to keyframes, and set quaternion rotation mode on
  every baked bone. Live simulation never ships; the bake is frozen data
  (D-1397) and is re-derived when the clip changes.
- This bake is the estate's authored secondary layer for mocap-sourced
  motion: captured curves carry no spring life of their own, so the layer
  is added deliberately here, with named bones and named parameters —
  never as an unrecorded viewport effect. Deeper cloth authoring lives in
  `local-groom-cloth-first`; this stage is the bake-into-clip step only.

### Stage 5 — Socket tuning (dual-usability pattern)

- A weapon or prop attaches to a socket bone (`hand_r` by default). First
  pass is measured: the rest-pose vector from the hand bone's head to the
  palm centre becomes the prop's local offset, so the grip stays locked
  through every clip.
- Fine tuning is dual-surface, per estate doctrine: a human drags and
  rotates the prop on the animated character by hand (gizmo, sliders,
  numeric fields, clip scrubbing), and the exact result — bone name,
  position, rotation in degrees and radians, quaternion, scale — is
  copyable as data straight into the character's record. A tuning that
  exists only as a viewport state is not done; a tuning that exists only
  as numbers nobody can adjust by hand is not done either.

### Stage 6 — GLB contract gate and visual QA

The contract gate is a cheap, deterministic validator run on the exported
GLB (or the whole character folder) before the character is admitted:

- **Required clips present**, by exact name (the title's set, e.g. Idle,
  Walk, Attack, Hit, Die), in strict mode a missing clip fails the gate.
- **Required bones present** (at minimum pelvis and both hands; the full
  66-bone census runs under the export census in
  `local-animate-a-character`).
- **Active rotation channels**: at least the configured minimum number of
  bones carry real rotation animation — a GLB whose clips exist but move
  nothing fails here, not at the Owner's eye.
- **Clean action names**: no armature or duplicate suffixes leaking into
  shipped action names.

Visual QA is a contact sheet from the game's camera angle at named beats
(idle, walk mid-stride, attack peak, death final frame), checked against
the retarget failure table below. The gate is necessary, not sufficient:
the sheet is read by eye, and frames are captioned by class (Rule 9).

## Retarget failure table

| Symptom on the sheet | Cause | Cure |
|---|---|---|
| Arms clip the torso in every clip | A-pose compensation missing or inverted | Recompute the T→A compensation (Stage 3.1) |
| Empty hand swings, weapon hand still | Mirroring decision wrong for this rig | Name the armed-hand side explicitly (Stage 3.2) |
| Character faces off-axis on some clips | Source clip started angled | Enable yaw re-zeroing for those clips (Stage 3.3) |
| Death clip pops back upright at the end | One-shot ending applied to a death clip | Set the death flag; preserve the collapse (Stage 3.4) |
| Loop visibly snaps at the wrap | No loop blend, or blend over the wrong span | Blend the final ~12% back to frame 0 (Stage 3.4) |
| Walk looks frantic or sluggish for the body | Cadence not scaled to size | Apply pendulum-scaled walk tuning (Stage 3.5) |
| Robe/hem tears at armpit or hem | Robed damping off | Set the robed flag for the character |
| Mesh arrives shredded or holed | Decimation ran before the weld | Weld split vertices first, then decimate (Stage 1) |
| All clips play at the wrong speed | Animation imported at the wrong scene fps | Set scene fps before import (Stage 1) |

## Named non-transfers

- The upstream runner scripts, its socket-tuner HTML template, and its
  validator implementation: mechanisms and contracts only; estate tooling
  re-implements them natively when a lane commissions that work.
- The upstream hosted and token-gated mesh-generation routes, and its
  third-party web mesh services: not adopted in any form. Estate mesh
  intake is the local route of record (see Stage 1); no account, token,
  or hosted quota is load-bearing anywhere in this chain.
- The upstream Blender 4.2 pin: superseded by the estate 5.3 build of
  record, with re-proof required (Doctrine bindings).
- BVH mocap: the source pipeline claims none, and neither does this
  skill. BVH enters only through the named converter route in
  `local-animate-a-character`.

## Adjacent estate skills

- `local-animate-a-character` — route selection and the shipping gate
  stack this chain feeds (identity lock, bend battery, export census,
  freeze, verdict pack).
- `local-blender-authoring-loop` — the Blender build loop that produces
  the rigged candidate Stages 1–2 consume.
- `local-blender-rigify` — rig construction and Rigify discipline.
- `local-groom-cloth-first` — cloth and hair authoring upstream of the
  Stage 4 bake.
- `local-scenario-animation-workflows` — the lead-plus-specialists
  animation workflow pattern, including video-to-motion capture as a
  motion source that feeds Stage 3 instead of FBX clips.
- `local-motion-design` — the timing and easing judgement applied when a
  retargeted clip is re-timed or blended into a title's motion identity.
