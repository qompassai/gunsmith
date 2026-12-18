---
name: local-video-reference-performance-transfer
description: "Transfer a dance/performance from a reference video onto an estate character rig as a frozen torogao-motion-clip/2: BlazePose stage extraction + guarded leg patch, RTMW/DWPose donor for hands and face (MediaPipe is a measured zero on stylized footage), rig extension-to-parity with its census gates, cleanup/retarget, VRMC-discipline spring secondary motion for hair/cloth, the estate face-binding map (mocapface -> Fac_), epsilon-decimation for the 16 MiB envelope, twin-run freeze, the F_b-law Blender bake, a hoyo_toon presentation build, and the hand-finishing op set (torso/root instruments first). All scripts parameterized by a per-character config. Use when asked to mocap a video onto a character, close fidelity gaps in an existing transfer, hand-finish a frozen clip, or run this route for a new character. For code-authored (not extracted) animation see local-animate-a-character."
metadata:
  category: animation-motion
  content_label: sfw
---

# Video-Reference Performance Transfer

## Purpose

Take a performance that exists as video — typically a hand-authored
MMD dance — and land it on an estate rig as **frozen deterministic
curve data** (torogao-motion-clip/2), rendered in a toon
presentation, with every gap measured and named. Wrenna's dance
(2026-12-03) is the proving case and the worked example throughout;
its full record is `~/workspace/wrenna-dance-20261203/FIDELITY-RECORD.md`.

The governing law is the reference→freeze law: **the reference
proposes; the frozen clip is the shipped artefact.** Unobserved
spans are held and flagged, never silently invented; authored
reconstructions are logged as reconstructions.

## The bar, stated once

The reference is sparse hand-authored keys + physics + an authored
face track. Dense estimation has a ceiling that cleanup cannot
raise (estate research, `RESEARCH.md` in the proving case's
workdir). This route closes the *structural* gaps — fingers, face,
secondary motion, root/torso defects — and the finishing stage
changes the data's kind where it can. It does not reach parity with
a hand-authored original by itself; report the remaining gap
plainly, beat by beat, in the record. Parity is the code-authored
route's claim (Arm C pattern), not this one's.

## Route (stages, in order)

All scripts live in `scripts/` and take a per-character config
(`examples/char_wrenna.json` is the worked example: GLB + sha,
canonical rig, mocap pipeline paths, camera distances, secondary
class parameters, beat grid, subject height). No character-specific
path or bone name is hardcoded in a reusable script.

1. **Stage extraction** (`extract_v2.py` + the estate mocap
   pipeline): BlazePose world/image landmarks; guarded leg-pose
   recovery patch for occlusion spans (hip-guard ≤ 0.15 m);
   held spans flagged in the loss record.
2. **Donor pass for hands + face** (`donor_rtmw.py`): RTMW/DWPose
   whole-body ONNX (MMPose, Apache-2.0; models from HF `yzd-v/DWPose`).
   MediaPipe Hands/Face is a **measured zero on stylized footage**
   (L-264) — do not substitute it. Discipline: the ONNX is a SimCC
   export (input 384×288, split ratio 2.0); the person box (derive
   it from the stage landmarks, temporally smoothed) must be
   expanded to the model's aspect or every keypoint shifts
   systematically. Cross-validate against BlazePose on the frames
   where both exist and report the median residual. Outputs:
   133-keypoint series, finger flexion (projected in-plane —
   a named loss), face proxy params from 68 landmarks.
3. **Rig extension-to-parity** (`build_extended_rig.py`): census
   the character's skin joints against the canonical rig; graft
   the missing joints (parents = nearest skin ancestors, rest from
   IBMs) as a **new versioned rig artefact** with its hash recorded
   beside the original GLB's. Gates before animation: morph census
   **aggregated across all primitives** of each mesh (L-265 —
   per-primitive censuses falsely report deaths); bend probes on
   new joints; a morph is extended only where the performance
   needs it AND a donor signal exists (the proving case declined
   the per-side brow split on exactly that ground).
4. **Cleanup + retarget** (estate pipeline `cleanup`/`Retargeter`)
   onto the extended rig; hips translation from the image track.
5. **Secondary motion** (`secondary.py`): VRMC_springBone-discipline
   analytic spring chains over every non-driven joint — carried
   (rigid-follow) pose precomputed from body FK, Verlet + spring +
   per-class deflection clamp + link-length projection; skirt
   chains get leg-capsule push-out. Class parameters (stiffness,
   damping, deflection cap, gravity fraction) live in the char
   config. Gate: penetration census, carried vs simulated
   (proving case: 1,439 → 32 joint-frames). Simulate over the
   FINISHED motion, bake, freeze — never ship a live sim.
   (Blender Bullet cannot reproduce PMX physics; do not attempt a
   physics re-sim shortcut.)
6. **Face binding** (`facebind.py`): the estate morph contract —
   a documented deterministic map from mocapface parameters to the
   Fac_ panel (common-mode blink → Eye_Close; differential → Wink
   ×(1−other); jaw → Mth_Open/Aa; smile → Mth_Smile + corners;
   brows → Ebr_Up/Down/Angry; cheekPuff unbound until a morph
   exists — a named loss). Porting a face track across characters
   is re-binding through this map, never re-authoring.
7. **Assembly + envelope** (`assemble_v2.py`): build the clip;
   finger + secondary rotation channels get ε-bounded key
   decimation (nlerp ε = 2e-5, the bake's own metric) to fit the
   format's 16 MiB cap; body + face stay dense. Freeze with
   motion-clip-check; **twin-run byte-identical or it isn't
   frozen**. Frozen-doc editing rules live in L-268 (thaw,
   key-field preservation, op_log seq/actor/session).
8. **Bake** (`bake_compute3.py`): clip → Blender keys under the
   F_b conjugation law (L-262); sparse-key nlerp sampling; FK
   validation against independent FK — **0.0 m or stop**.
9. **Presentation** (`bake_render2.py`): the hoyo_toon
   approximation — material classes by name (face/eye/hair/body),
   two-step ramp with warm shadow tint, **geometric head-bone
   face-shadow sweep** (painted SDF is backlog), no self-shadow,
   fresnel rim, hair = atlas texture + stepped gloss band. Albedo
   discipline per L-267 (walk Base Color AND Emission Color;
   the vc ramp texture is never albedo). Camera: full-body master
   + push-in on the close-up phrase, face target from the POSED
   head bone (origin + along-bone × 0.11), audience-side placement.
   Facing targets are verified on a rendered still, never trusted
   from axis algebra (L-269); a keyed camera action overrides
   manual camera poses at render.
10. **Hand-finishing** (`finish_v3.py`): the op set below, over
    the frozen v2, producing v3 + a per-beat/per-channel changelog.
    Re-freeze (twin-run), re-bake, re-render.
11. **Renders + gates**: Arm B (estate track, shippable) and,
    where the Owner directs, Arm A (reference audio as bit-exact
    stream copy, PRIVATE TRIAL — NOT FOR DISTRIBUTION; the
    commercial master's loudness is reported, never repaired).
    Media-QA full battery (local-media-qa-gate) on Arm B;
    OE-1b luma-step census; verdict pack — contact sheet
    (reference / v1 / v2 / v3 at the acceptance beats) + judged-size
    stills, all captioned **construction-class** (rule 9); the
    Owner's eye promotes.

## The finishing op set (finish_v3.py, in work order)

Measure first — the solve's weak channels are the **torso and the
root**, not the limbs (L-266). Instruments: torso-tilt series
(head−hips angle from vertical), root-baseline crater detector,
local-prominence spike detector, donor pelvis oscillation.

1. `spike-smooth` — prominence-detected torso spikes blended
   toward span-edge slerp arcs (a global threshold catches real
   choreography; prominence is the honest detector).
2. `translation-repair` — Hips translation craters (5-frame
   median, deviation > 0.05 m).
3. `torso-smooth` — quaternion moving average (11-frame ×2;
   Neck/Head 7×1) against frame-scale solve jitter.
4. `root-levelling` — Hips vertical floored at rolling
   91-frame p90 baseline − 0.18 m (genuine crouches preserved).
5. `span-reconstruction` — boundary-slerp replacement over a
   measured solve-failure span, **logged as RECONSTRUCTION**.
6. `de-lean` — constant pitch correction at Hips (measured:
   clip median tilt vs donor apparent tilt; cap 18°), legs
   counter-rotated (feet stay), Head partially countered (gaze).
7. `groove` — BPM-keyed bounce on the config's beat grid added
   to Hips-Y in the groove sections; amplitude measured from
   the donor pelvis track (px → m via subject height).
8. `anticipation` — counter-yaw dips (≤ 4.5°, 4 frames) before
   the spins, direction from measured yaw rate.
9. `head-author` — close-up span: head blended toward a
   constructed face-to-camera orientation (rest alignment,
   flipped per L-269's measured axis; correction capped 100°).
10. `blink-fix` — eye params re-derived from donor EAR with
    per-eye robust normalization (p90 base / p2 floor); ARKit
    thresholds saturate on stylized faces.

Work order follows the MMD motion-production doctrine:
frame → lower → upper → arms → face/camera last.

## Mirror control (run on every transfer)

Pick two independent asymmetric gestures in the reference; state
the side in the record; verify against the clip's FK (hand
heights / EAR differential). One match + one neighbourhood match
with a timing offset = no mirror + a local timing defect; a true
mirror flips both at all offsets. (Proving case: end-shrug matched
subject-left; the 14.5 s raised palm was time/side-scrambled ±0.5 s.)

## Worked example — Arm C, the same dance as code (AS BUILT 2026-12-03)

The code-authored sibling of this route (D-1397), commissioned
when the Owner's eye rejected v3 ("spasming… still looks like a
construction build", 2026-12-03 20:09 PT) and closed the
extraction route as a parity path. As built: key poses on the
measured phrase grid (152 BPM; beat frames round(4.89 +
11.841·i)), the chorus authored once as a reusable code-level
loop with variation layers (`groove_loop(variant)` + per-section
amplitude table), sections as pose-key choreography, the groove
as a parametric bounce in the Hips translation keys, face as
authored parameter keys on phrase beats (wink at the close-up
phrase head, smile under the whole song), fingers posed per pose
from rest-geometry flexion axes, camera last (push-in + close-up
window). The reference is reference only — no extracted data
enters its curves.

Two design-of-record claims corrected by the build (rule 13):
(1) there is **no Bézier in the format** — the interp enum is
Linear/Stepped only, so authored easing is realized by the
authoring script's adaptive sampler (tolerance 2e-4; L-282);
(2) "the mechanisms are exactly stages 7–11" held for
freeze/bake/presentation/QA, but the build also produced four
toolchain laws the extracted route never surfaced — clip
rotations are canonical LOCAL rotations (L = LocRest @ O);
`secondary.solve` assumes clip facing = rig rest facing (author
at Hips yaw 0, camera on the facing side); facebind takes FULL
MediaPipe parameter names (abbreviations bind as silent zeros);
and a rig-rest/GLB-bind inconsistency is per-joint and
value-independent (Hair_Front* must not be driven — L-279…L-281).

Outcome: frozen clip `dda0be04…` (twin-run byte-identical),
174 channels, FK validation 0.0 m, Arm B media-QA PASS, OE-1b
max luma step 3.94 (zero > 8) — the spasm defect class is absent
by construction (L-283). Presentation iterated WITH the motion:
warm stage + a radial contact shadow (the spec sun casts none;
without it the dancer floats). Acceptance class is **finished**
(Owner ruling, 2026-12-03): the Owner's eye on the delivered
pack is the gate. Full record:
`~/workspace/wrenna-dance-20261203/ARM-C-RECORD.md`; sources in
that tree's `armc/` (pose_lib / author_armc / run_armc /
bake_render_armc).

## Constraints

Audio as files only, never played (estate audio-silence rule).
No spend. GPU work only behind the sustained-idle gate, never
preempting a tenant (the proving case needed no GPU at all).
Reference/evidence trees are never cleanup candidates; the
previous version's clip and renders stay untouched as the
comparison of record.
