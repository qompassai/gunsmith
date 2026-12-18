# Routes in full — procedures and route-specific gates

Companion to SKILL.md. The gate stack in SKILL.md applies to
every route in order; this file carries each route's procedure
end to end and the gates that are specific to it. Design
citations are to `~/workspace/torogao-hand-animation-20261126/`
(DESIGN.md, PLAN.md, STANDARDS.md, TOOLING.md).

## Route A — Code-authored motion clips

The artefact is a `torogao-motion-clip/2` document written
directly as data: header (rig identity by hierarchy hash,
rational rate, integer frame range, loop range), channels in
glTF terms (joint TRS, morph-target weights under Fac_ names,
named scalar parameters), keys with integer frames, explicit
Hermite tangents, key types (keyframe, breakdown, moving hold,
extreme), pose citations as provenance, an append-only op log,
and the freeze block (DESIGN.md §2).

### Procedure

1. **Intake and lock.** Confirm identity lock (Step 0) and
   register every reference through the intake pattern. Name
   the target rig by its hierarchy hash — a clip authored
   against the wrong hierarchy is waste, not a draft.

2. **SHOULD statement.** Poses, beats, expression, loop
   behaviour, cadence (ones/twos/threes as key placement).

3. **Block from poses.** Place key poses first (pose-to-pose is
   the classical method and the format's shape): extremes, then
   breakdowns, then moving holds where a passage must breathe.
   Cite pose records as provenance; every key still carries its
   full value — the frozen clip is self-contained.

4. **Curves.** Step for holds and blocking passes, Linear where
   the grammar wants it, Cubic-Hermite for shaped motion.
   Rotations evaluate by slerp (Linear) or normalised cubic on
   quaternion components (Cubic), per glTF Appendix C, in the
   one compiler implementation every consumer shares.

5. **Freeze.** Resolve every automatic tangent to explicit
   values; bake every easing preset to keys plus tangents at
   the stated density and tolerance, preset name in provenance;
   canonicalise; hash.

6. **Compile and render** through the timeline compiler to
   rig/curve data; render the take.

7. **Gate.** Twin criterion; loop-closure comparison if the
   clip loops; verdict pack on the bake-off rubric.

### Route-specific gates

- **Golden discipline (H0/H1).** The compiler is gated by the
  format's golden documents: freeze hashes reproduce from
  source; a deliberately malformed document (float frame,
  unresolved auto tangent, undeclared shader uniform) refuses
  with a typed error. A clip that only evaluates in one tool
  has not been compiled — it has been previewed.

- **Production batches (the Kama pattern).** A batch is a set of
  clips authored against one character's admitted anchors, each
  clip citing its anchor hashes as provenance. Batch verdicts
  are per clip; one keeper does not carry its siblings.

## Route B — The model workflow (canonical rig + Blender bench)

The rig is the canonical-base programme's: one bone hierarchy,
per-character parameter derivation, Prima pilot first. The
bench is Blender 5.3 (official build) plus the adopted minimal
stack (TOOLING.md DECISION): core pose library and NLA, Copy
Global Transform, AnimAll, Commotion, and the one estate
extension (the H2 converter wearing the Torogao bench panel,
including its thin NLA layer front). No paid add-ons; Animation
Layers is NOT ADOPTED (Owner ruling 2026-11-27).

### Procedure

1. **Rig readiness.** The character's derived rig passes the
   A10.1 bend battery (below). Rigging itself is
   `local-blender-rigify`'s and the canonical-base programme's
   work; this route consumes a batteried rig.

2. **Pose against reference.** Intake frames and pose records
   are the statement of intent; posing happens in Pose Mode on
   the linked canonical armature with library overrides. IK is
   a posing aid only: the converter reads evaluated bone
   transforms, so what freezes is FK keys — and the rig that
   was batteried is the rig whose evaluated poses are keyed.

3. **Author the action.** Dope Sheet for timing, Graph Editor
   for spacing, NLA for layered passes (flattened later by
   evaluation, strip layout recorded in provenance), motion
   paths for arc checks, pose ghosting for neighbour checks.
   Keying sets key exactly the rig's declared channels.

4. **Convert (H2 named converter).** Action to clip: F-Curve
   Bézier handles to Hermite tangents exactly (the two are the
   same curve family; control points are key ± tangent·Δt/3);
   shape-key Value curves to morph-target weight channels under
   Fac_ names; key types carried; NLA flattened by evaluation.
   The converter walks slotted-action channelbags — the legacy
   `action.fcurves` API is gone in Blender 5.x and any tool
   using it is dead on this bench.

5. **Freeze** as in Route A, step 5.

6. **Export and census (A10.2).** glTF is the interchange of
   record: channels to animation channels/samplers, integer
   frames to seconds at the declared rate, CUBICSPLINE in the
   3× tangent layout. Census the GLB: bones against the source
   armature, clip presence/duration/frame count as authored,
   spot render from the GLB itself.

7. **Gate.** Twin criterion on renders; verdict pack.

### The bend battery (A10.1) — the rig's gate, run per character

- Poses: elbow 110°, knee 100°, shoulder overhead, hip, spine —
  the canonical-base BRIEF Amendment A10 set.
- **Measurement convention (Owner ruling, 2026-11-30):** the gate
  reads **rotation-from-rest** — for elbow/knee, the skeletal
  rest-included minus posed-included angle against the applied
  angle ±2°; hip/shoulder/spine skeletal reads are rest-vs-posed
  deltas by construction. The absolute (anatomical) skeletal read
  (180° − posed included) is recorded in every battery record as
  a **diagnostic only, never a verdict input** — a rest bend
  carried into the anatomical figure both masked real rotation
  shortfalls (Fleet-A template: ~7° elbow / ~12° knee) and
  fabricated one (Prima's elbow). The instrument of record
  (`measure_battery.py`) emits the from-rest read and computes
  the verdict itself; ledger L-101.
- **Application axis (Owner ruling, 2026-11-30, axis
  amendment):** the elbow/knee rotation is applied about the
  joint's **measured flexion axis** — the segment-plane normal
  from rest joint positions on the battery's own triples, sign
  probed by closure at 10° — never bone local X. On the
  estate's exports local X sits 40–88° off the true axis: a
  local-X rotation spends its travel off-axis (Rodrigues
  prediction of the shortfall matched measurement to 0.000°
  on ten rigs plus a planted-axis control) and folds the
  shins **forward**; about the measured axis every rig
  achieves the applied angle exactly. A bend battery that
  applies local X measures its own application, not the rig.
  The corrected instrument emits `flexion_axis`,
  `flexion_sign`, `axis_tilt_localX_deg` per joint; ledger
  L-102, record `~/workspace/a10-axis-20261130/RECORD.md`.
- Each pose is rendered at judging size AND measured; a leak or
  out-of-tolerance deformation is a FAIL, recorded with its
  numbers.
- The battery re-runs per derived rig. A template's pass does
  not transfer to a girl derived from it.
- Animation authored on a rig that has not passed is
  construction-class until it does.

### Round-trip gate (H2)

- Action → clip → action reproduces the evaluated poses at
  every frame within the Tier 2 band.
- Clip → action → clip is byte-identical after canonicalisation.
- Pose assets ride the same converter both ways: a pose asset
  is a one-frame action; a pose record is a one-frame clip.

### Engine exports (H4) — each with its loss report

- **glTF:** loses key types, easing provenance, the op log, and
  shader modules; layering flattens to separate animations.
  Nothing else real is lost — tangents were resolved at freeze.

- **Unity:** generic-rig clips convert exactly in the
  unweighted case. Weighted tangents have no spec equivalent
  and export unweighted (named in the report). Humanoid
  delivery is a retarget into muscle space, not a conversion.
  Anim. Compression must be Off or the import alters the
  curves; the exporter emits the import settings beside the
  clip and the report flags any project that overrides them.

- **Unreal:** sequences are baked per-frame poses; the exporter
  samples at the sequence rate. Tangents as editable data do
  not survive; montages export as a section recipe at most.

- **Godot:** two views, and the report states which was chosen
  — fidelity (transforms baked at frame rate into transform
  tracks) or editability (transform tracks at authored keys,
  curve shape approximate, since transform tracks carry no
  per-key tangents; exact shape survives only on scalar
  channels mapped to Bezier tracks, three tracks per vec3).

- **Bevy:** glTF in, AnimationGraph (clip, blend, add nodes
  with weights and masks) authored in RON from the clip set.
  Bevy has no tangent editing and no retargeting; the loss is
  the target's property, stated for the record.

- **FBX** is a transport, never a target: produced only through
  Blender's exporter from the clip→action view, baked at step
  1.0, simplify 0, leaf bones off, NLA strips off — and the
  report records that FBX carried samples, not curves. Any
  consumer who can take glTF takes glTF.

### Retargeting (H5)

- The chain-mapping artefact (source chains → target chains
  plus the retarget pose both rigs are put into) is versioned
  with the converter. Retargeting is an evaluation-time
  transform that produces a NEW clip against the target rig,
  which is then frozen and censused like any other clip.
- BVH enters here only: per-frame Euler samples become keys at
  the source cadence; an optional Hermite fit is op-logged with
  its tolerance. BVH is never an export — it cannot carry
  tangents, weights, or face channels, and its joint names are
  unstandardised, which is exactly why the mapping is explicit.
- Gate: the retargeted clip passes A10.2 and a verdict pack
  scored on contact and loop closure — the two places
  retargets die. The unmapped-joint refusal is demonstrated in
  the open, not just coded.

### MMD intake — pmx-import/1 + vmd-import/1 (landed 2026-12-04, Lane R8)

- **Models:** `pmx_census` / `pmx_convert` (lumen-factory) take a
  PMX to a census record or a GLB on the torogao basis (LH→RH:
  negate Z, quaternion x/y negated, scale profile data 0.08);
  `gltf_ingest` lowers the GLB to a `torogao-mmd-ingest/1`
  record and torogao's `mmd-ingest-check` validates it. Mapping
  is the committed profile `mmd-profile/1.ron` — data, never
  code. Zero-silent-drop law: anything unmapped is ledgered by
  name in the record (unmapped bones/morphs, IK bones, joint
  limits/springs, collision, unclaimed rigids).
- **Motion:** `vmd_convert <in.vmd> <out.json>` (lumen-factory)
  emits a registry-shaped `torogao-motion-clip/1`: 30→60 Hz
  retime, frame map `take = source * 2`, per-channel bezier
  bake (position eased lerp, rotation slerp, morph linear),
  source SHA-256 in provenance. Torogao's `vmd-clip-check`
  validates the clip against the profile before any consumer
  loads it. IK on/off toggles and camera/light/shadow tracks
  are provenance/ledger material, never silently dropped;
  unmapped bones/morphs are ledgered by name (unknown SJIS
  names as hex, never lossy-decoded).
- **Branches:** `pax/mmd-importer-land-20261204` in both lumen
  (99ee0e2) and torogao (71390514), unpushed. Gates of record:
  successor-corpus census 138/138, ingest round-trip 29/29,
  fixture clip cross-repo PASS, planted corrupt-PMX control
  refused by name, GLB twin-run byte-identical. Record:
  `~/workspace/full-incorporation-20261204/LANE-R8-MMD-IMPORTER.md`.
- **Licence fence (Bloch):** MMD corpora are RE material —
  census and knowledge only. No corpus asset ever enters a
  landed tree; repo fixtures are estate-authored synthetics.
  The gate corpus holds no VMD files, so VMD is gated against
  an estate-authored spec-vector fixture; real-world VMD
  coverage is a named open gap, not a silent assumption.

### Shader animation (H6)

- Modules are named WGSL sources with a stage contract (a
  closed hook list: skinning assist, morph assist, post-skin
  displacement, composed in that fixed order) and a uniform
  contract (a closed input list: the integer tick, the clip's
  scalar parameters, joint matrices and morph weights where the
  hook requires them, per-character constants from the rig
  definition). A module reading outside its contract does not
  compile into a frozen clip.
- Toolchain: Naga validates WGSL and emits SPIR-V at freeze
  time, pinned by version in the freeze record; WGSL source,
  SPIR-V, and both hashes ship. A toolchain bump that changes
  the SPIR-V hash is a re-freeze event, not silent drift. Mesa
  targets consume the same SPIR-V; there is no Mesa-specific
  shader source.
- Gates: (a) spec side exact — hashes reproduce across freeze
  runs and machines; (b) same-target twin renders byte-identical
  under the twin criterion with the noise floor measured per
  take; (c) the cross-vendor frame band measured and recorded
  (NVIDIA, Mesa RADV/NVK where a leg exists, lavapipe always)
  before any shader take ships, and a take exceeding its band
  on re-measurement fails; (d) the Tier 1 boundary proven by
  construction test — a corpus run with modules active produces
  a Tier 1 chain identical to the same run with them disabled.
- VAT bakes derive from frozen clips under the same rule set:
  clip hash in the bake manifest, quantization recorded as the
  loss, re-bake on edit.

## Route C — Sprite / 2D

The character lives in drawn or pixel form. D-1397 still
governs what ships in a game: motion is authored into the
scene spec or the sprite asset set deterministically; the
grammar skills own the constructions.

### Procedure

1. **Lock and anchors.** Identity lock via
   `local-character-art-production`; the admitted sheets are
   the authority the animation must keep recognisable at
   delivery size.

2. **Choose the grammar by construction.** Held cel, drawn pose
   cadence, held composition, image chain, seamless micro-loop,
   pixel micro-loop, puppet loop, weighted-mesh puppet, full
   cadence — the family
   skills in SKILL.md's index. The choice is a gate decision:
   each grammar carries its own measures (hold runs, seam MAE,
   period, repeat counts), and the piece is scored against the
   grammar it claims.

3. **Performance pass.** `local-sprite-acting`: primary,
   secondary, and ambient layers running at once; anticipation
   into overshoot; follow-through on hair, cloth, held items;
   blinks and look targets. A sprite that only translates is a
   sliding cutout, whatever its art.

4. **Author.** Strips and sheets under `local-tiger-style-aseprite`
   discipline (headless batch exports, named deterministic
   converters); companion idle strips under
   `local-companion-idle-animation` (a strip passes only if
   posture AND expression visibly change). Puppet work keys the
   2D rig's cycles; drawn work substitutes drawings on the
   cadence the grammar states.

5. **Freeze and gate.** The asset set plus its timing data
   (exposure table, cycle phases) is the frozen artefact;
   double-render byte-identical where the pipeline renders;
   seam and period measures per the grammar; verdict pack at
   delivery size.

### Route-specific gates

- **Delivery-size recognizability.** The character reads as
  herself at the size she ships, not at authoring zoom.
- **Grammar measures as recorded numbers**, per the family
  skill — never "it loops fine" as an impression.
- **No generated frames in the shipped set.** Generated stills
  may stand as reference beside the bench (intake rules apply);
  the shipped frames are authored or deterministically derived
  from admitted art, and the record says which.

## Route D — Hybrid chains

A hybrid is a named chain of route artefacts with a loss report
at every joint. The chain is written in the brief before work
starts; an unnamed chain discovered mid-work is a stop-and-name
event, not a shortcut.

### The proven chains

- **Drawn sheet → pose records → clips (the Seahawk meeting
  point, H3).** Krita layer groups (one pose per named group)
  export through Krita's bundled Export Layers script; Aseprite's
  stock CLI does the same for pixel sheets (`--split-layers`
  plus its JSON manifest). An estate sheet-manifest script
  hashes each exported pose so provenance resolves to a hashed
  artefact. Posing happens on the rig (human, or a Seahawk-driven
  agent session through the same Blender bench — op-logged
  either way). Gate: the pose set applied and rendered at
  judging size, scored on the rubric's identity and contact
  items; flip verified on an asymmetric pose against the
  symmetry table; every pose record's provenance resolves to an
  existing sheet layer or a named session.

- **Sprite → 3D character → Route B.** `local-lumen-sprite-to-3d`:
  the 2D art stays the design authority (identity lock), the
  character is built on the canonical rigged base, exported
  through thin per-engine adapters. From the first batteried
  rig onward it is Route B work; the sprite remains the
  identity reference of record.

- **Reference frames → any route (intake).** The Umbra pattern
  (SKILL.md): frames registered as provenance, posed against,
  never shipped. Works in front of A, B, or C.

- **Keyed clips + shader profile (B + H6).** Curves drive a
  shader parameter as easily as a joint: a clip's scalar
  channels are the composition point between keyed intent and
  procedural secondary motion. The take's freeze block records
  the profile revision it rendered against.

- **Reference video → timing study → authored clips.**
  `local-animation-grammar-atlas` measures the reference
  (motion series, cycle, camera class, face-state beats); the
  authored clip is then gated against the atlas battery. The
  reference's pixels and motion data never enter the artefact —
  its grammar does, as a SHOULD statement with numbers.

---

## Route E — SFM session (Source Filmmaker host) — added 2026-11-30

The destination route for a Source-format cast: the character
is performed by hand inside Source Filmmaker — pose-to-pose
keying in the graph editor over an animation set — and SFM's
image-sequence render is the artefact of record. This is the
"human-animated" core of the PteJack/SFM study programme
(`~/workspace/ptejack-sfm-tutorials-20261129/`, MAPPING.md M-1;
Bloch: SFW mechanism — SFM hosting of adult scenes is the
consuming NTRanch lane's business and is never written into
this skill). SFM output reads as human-animated because it is:
every channel is hand-keyed spline work, with no generative
step anywhere in the chain.

**Status: named destination, entry-gated — not a selectable
bench today.** Entry criteria (Crowbar adaptation plan §9.4,
all required): (1) the C1 studiomdl-under-Wine spike passed;
(2) the compile rung shipped with its productised round-trip
gate green; (3) one estate character travels the reverse seam
(GLB/rig → QC/SMD sources → rung compile → a complete MDL set
whose output census matches its declared structure); (4) that
set loads in SFM and the character poses with flexes moving
(manual leg, hero-review rule 10 discipline). **None is met
yet:** the spike is gated on the Owner's Steam corpus (SFM/SDK
install — the Owner's act), and the decompile side of the rung
exists on local fathom branches, unlanded. Until entry, do not
promise an SFM deliverable; the technique below is in force
for study, grammar measurement (atlas §15), and the day the
gate opens.

### The authoring model (from the extraction records)

- **Shot / clip / animation set.** A session is shots; each
  shot holds clips; each model in a shot is an animation set
  whose bones and flexes are its channels. Performance is
  authored per channel, per shot.
- **Channel time is the real budget (A-23).** SFM's default
  clip length is 60 s. Extending a clip past it does nothing
  unless each animation set's channel (the
  animSetEditorChannel) is lengthened to match — the
  author's own diagnosis for actors freezing or disappearing
  past the 60-second mark is exactly this mismatch. Before
  diagnosing a "model won't move" symptom further, verify the
  correct shot is selected; a wrong-shot selection mimics it.
  (A-23's step-by-step is video-carried; its transcription is
  a named Wave 2 remainder — the mechanism above is what the
  guide's text layer establishes.)
- **Control groups are an authoring prerequisite (A-39).**
  SFM files a model's bones/flexes into Animation Set Editor
  groups by exact name against
  `sfm_defaultanimationgroups.txt`; anything unmatched falls
  into **Unknown** and is effectively un-animatable. Naming
  is therefore part of rigging for this route (HWM reference
  names: A-35, banked reference), and new names are declared
  in that file — one declaration serves every model using the
  name, in file order.
- **Shot-level maps (A-34, record-level).** Multiple maps can
  serve one session at shot level — staging is per shot, not
  per session. (A-34's body text is fetch-blocked; the record
  stands at census level.)
- **Compiled-in motion.** Sequence animations can also be
  authored in Blender and compiled into the model (C1's
  Pt10/Pt12: sequence authoring + the basic QC) — the route's
  hybrid seam with Route B craft. C1's extraction is a named
  Wave 2 remainder (YouTube 429 hard stop, 2026-11-30);
  census-level only until resumption.

### Route-specific gates (on entry)

- The gate stack in SKILL.md applies unchanged (identity lock
  first — an SFM cast member is an estate character with an
  admitted rig, travelled through the reverse seam, never a
  workshop download substituted for her).
- Flexes move, mechanism named, judged-size stills
  (hero-review rule 10) — the §9.4 criterion-4 leg is this
  gate's first run.
- Output finishing: the image sequence is the master; encode
  via `local-img2video-pipeline`'s annex (ffmpeg finishing +
  media-QA gate), never a GUI encoder.

### Reference banking (M-5 — lookup-only, no build)

Banked in the programme tree's `extractions/`, pointed to
from here, used as lookup reference only: **A-12** (SFM
console CVarList, ~2,915 commands — index of coverage in the
record), **A-15** (SFM Python reference — the session API
surface; the estate's D-1397 code-as-animation doctrine has
its direct analogue here, and any future scripted-session
work starts from this record, not from memory), **A-14**
(particle systems lookup across ~40 Source titles, index
form), **A-38** (animated material state / de-materialize
automation). No automation is built on these until an SFM
production actually needs scripted sessions (MAPPING.md M-5).

---

## Study-derived technique (added 2026-11-27, NSFW/animation tutorial synthesis)

Three bodies of studied technique bind Routes A/B/D; they were
previously carried only in study records, not in this skill.

**A6 side-by-side panel (verdict packs at motion rungs).** From
canonical-base Amendment A6, proven in the ZZZ scene test
(`~/workspace/zzz-scene-test-20261124/GRAMMAR-REPORT.md`): every
verdict pack at a motion-judging rung presents an unmodified
reference model beside the build — same scene, lighting, camera,
pose/expression, at judging size (ZZZ Yanagi primary; Evelyn where
the panel lacks the feature). At motion rungs the reference
animates through the same action; Laplace3D demo material is the
motion reference of record. An item the panel cannot support is
named item-by-item, never substituted silently.

**Census the morph panel before choreography (per model).** The
ZZZ scene test's banked lesson: panel gaps are per-model facts —
Yanagi has no tongue route at all (no morph, no bone); Evelyn's
tongue is bones-only and protrusion needs a root push along the
chain axis; Evelyn has no brow set and no eye-direction morphs;
blush is painted on both, never morphed. A route that choreographs
a feature the rig does not carry fails late and expensively.
Census first (Step 0 / A10.2 discipline), choreograph second.
(One scene-test item stands invalidated in its own record — the
eye-roll component never existed; the 上 key is a brow mover.
Read the record, not the headline.)

**Anime-nyan tutorial techniques — estate dispositions.** The 14
screened Blender/Houdini adult-animation tutorials (determinations
of record, `~/workspace/anime-nyan-determinations-20261126/`;
extraction records on primo) teach: two-body sex-loop authoring
with contact constraints and cyclic closure; anatomy animation via
shape keys (vertex morph targets, D-655 terms) with drivers;
NLA retiming of authored loops; cloth-sim breast physics; FLIP
fluid effects (Houdini → Blender); MMD/XPS garment attachment;
porn-lighting and colour grading. Dispositions: contact-constraint
loop authoring, shape-key anatomy channels, and NLA retiming are
ADOPTED SHAPE for Routes A/B (they are how authored loops are
built and retimed here). Cloth-sim physics and FLIP fluids are
STUDY/REFERENCE ONLY — shipped secondary motion in this estate is
authored (springs / keyed follow-through under D-1397), never a
simulation bake; a sim may inform a SHOULD statement, never the
artefact.

**Amendment (Owner commission 2026-12-04, Full Incorporation
programme Lane R3 — the P9 disposition review answered):** a
bounded sim-bake route now exists alongside the disposition above.
A Blender cloth / Mantaflow FLIP simulation may be baked at
authoring time and sampled onto a rig ONLY through the
sim-to-freeze pipeline (`tools/sim-to-freeze/` on torogao branch
`pax/sim-to-freeze-20261204`): pinned class presets, twin-run
byte-identical bake, freeze into `torogao-motion-clip/2`, admission
by freeze hash, replay by the clip evaluator alone (replay never
re-simulates). What ships is the frozen clip, never the solver and
never a cache. The authored-springs route remains the default for
secondary motion; the sim route is for motion whose mechanism is
the simulation itself (distributed cloth deformation, fluid
coupling), per the P9 comparison in
`~/workspace/full-incorporation-20261204/LANE-R3-SIM-TO-FREEZE.md`.
The 2026-11-27 disposition text above stands for everything
outside this pipeline: no ad-hoc bakes, no sim output entering an
artefact by any other path.

---

## Verified route state (recorded 2026-11-29, coordinator census + build night)

Pure record-keeping of verified facts; no gate or standard is
changed by this section. Full table: goal notes
`~/workspace/goals/solve-the-cross-medium-animation-pipeline/agent_notes/2026-11-29/`.

- **Route A** is proven offline (~100 frozen clips, 10 characters;
  MoonDeep tranche-1 28 clips, Owner admissions 27/28) but the /2
  validator+compiler is NOT on torogao main — it lives on branch
  `pax/motion-clip2-validator-20261129` (commit `d00f9b5`); the
  H0/H1/H2 hand-animation branch (`30dd0f0`) is local-only. Merges
  need Owner rulings. Known sampler defect L-45: Blender proof
  binders flatten Hermite final segments; the Rust evaluator is
  clean.
- **Sloane Kama batch-2 clips are frozen** (2026-11-29): II Doggy
  S3 `b6b2c539…`, XIII Andromache S3 `7715ead5…`, VI Compass
  S2→S3 `3e24c63b…`; loop closure max 0.0; negative control
  tripped. The blocker was document shape (pre-H0 draft format),
  cured losslessly — a freeze blocker is not evidence about rig
  status (ledger L-84). Record:
  `~/workspace/kama-batch2-sloane-anim-20261127/FREEZE-RECORD.md`.
- **HV proof-scene clips pass the real validator only after a
  format pass** (2026-11-29): 4 conformance deltas; freezes
  prima-body `94f6680c…`, lux-body `831b3289…`; evaluation
  equivalence exact (max |Δ| = 0). Facecurves/1 has a library
  reader only — no strict validator, no freeze, no CLI. Record:
  `~/workspace/hv-proof-scene-20261129/FORMAT-PASS.md`.
- **A10.1 has run on the canonical base (Prima) for the first
  time** (2026-11-29): originally 4/5 PASS, leak 0.0%, elbow FAIL
  under the Fleet-A rest-carry convention (skeletal 113.87° vs
  110±2) while rotation-from-rest reads 108.76° (in band).
  **Convention RULED by the Owner 2026-11-30: rotation-from-rest
  gates; the anatomical read is diagnostic only.** Prima's record
  was re-issued under the ruling (Rule 13): still 4/5 — the elbow
  now PASSes and the **knee FAILs** (from-rest 87.74° vs 100±2;
  its anatomical PASS was carried by her 11.64° knee rest bend).
  The same re-derivation flips the Fleet-A template rigs' elbow
  and knee (from-rest ≈102.5–103.0° / ≈87.8–88.7°): Lana's and
  Sloane's records are re-issued FAIL (3/5); the seven MoonDeep
  verdicts are computed in the execution record and their record
  re-issue is the named follow-on. Prima's knee sign law is
  inverted (−100° X folds the shin forward) and spine −X arches
  back; ledger L-37, L-101. Records:
  `~/workspace/prima-canonical-base-20261124/A10.1-PRIMA-CANONICAL.md`;
  execution: `~/workspace/a10-convention-20261130/RECORD.md`.
  **Axis amendment (Owner ruling 2026-11-30, same morning):**
  the from-rest shortfalls were then proven to be the local-X
  application's geometry, not the rigs — re-derived battery
  rotating about the measured flexion axis re-issues **all ten
  rigs 5/5 PASS** (Prima, Lana, Sloane re-issued in their
  records; the seven's §4 re-issue remains the named follow-on,
  now with PASS numbers). The "inverted sign law" above is the
  local-X application's fold direction; about the flexion axis
  the shin folds backward. Ledger L-102; execution:
  `~/workspace/a10-axis-20261130/RECORD.md`.
- **Route C seamless micro-loop has its first estate exemplar**
  (2026-11-29): Séraphine profile sprite, 72 f @ 25 fps,
  deterministic regional shifts of admitted art only; seam MAE
  1.835, local period 3 f, twin render byte-identical. Record:
  `~/workspace/route-c-grammar-exemplar-20261129/`. All other
  Route C grammars remain paper-only. Companion idle strips are
  proven in production but their README deployment has never run
  (Owner-verdict gate), and their generated-halves construction
  sits in unresolved tension with this file's "no generated
  frames" gate — classification is an Owner ruling, pending.
- **Sprite → 3D (Route D chain):** the lumen factory is P0–P6
  complete (2026-10-18) and Séraphine sprite→GLB is proven; the
  Route B leg (battery + clip on a factory rig) has never run.
  Lumen is the estate SFW engine and torogao's SFW sibling
  (Owner ruling 2026-11-29); the shared animation core is the
  bridge between them under Bloch law.
- **Delivery (H4) is the pipeline's last-mile gap:** no engine
  exporter exists; the torogao trial viewer (on main) is the one
  proven playback surface; zero game builds have ever played a
  pipeline clip. H3 (pose library) not started; H5 paper only;
  H6 partial at the H0 validator (Naga never invoked); VAT paper
  only.
- **Two-body:** G1 constraints are intra-model only and the
  softbody substrate is single-carrier; no runtime two-body
  artefact exists. A Blender-route (HV-pattern) authoring proof
  is the achievable bounded form; the Laplace3D bar is not
  reached by a construction-class contact hold.

---

## Voice/SFX attachment rung (landed 2026-12-04, programme lane R13)

A frozen motion clip gains its voice/SFX track as frozen spec
content through the `torogao-audio-attach` crate (torogao tree,
branch `pax/audio-attachment-r13`): a hand-authored
`torogao-audio-attach-spec/1` names the clip, an optional rendered
video of it, and tracks (role `voice`|`sfx`, source asset,
frame offset, gain, `trim`|`tile` fit). `attach` produces a
bundle — the clip copied in, each track prepared sample-exactly
at 48 kHz (exact silence before its offset, cut/tiled at the
clip's exact sample length), an in-process integer mix
(byte-identical on twin runs), an attached MP4 when a render is
supplied, and the manifest `torogao-audio-attachment/1` binding
clip SHA-256 ↔ per-track source/prepared SHA-256 ↔ frame/sample
timing, with the tolerance stated in the manifest. `verify` is
fail-closed and mechanical: hashes recomputed (a mismatch is
refused by name, e.g. `audio-hash-mismatch track=<id>`),
pre-offset samples must be exact zeros, the mix must be
non-silent and exactly the clip's length, and an attached video
must carry an audio stream whose start/duration agree with the
clip within tolerance. A silent mix is refused at attach time —
the silent-loop defect cannot be re-created through this rung.

Reuse, never parallel stacks: voice assets are torori voice-lock
WAVs and the manifest cites the voice record (identity, lock
state, freeze hash — Sloane's is `anchored`, not ear-admitted;
the citation carries the state, it does not upgrade it); SFX
assets are WAV renders of `torogao-audio-recipe/1` recipes via
the torogao-cli `audio-render` tool (`sfx/` index of record);
stage labels use the vocalization S0→S4 vocabulary
(`torogao-vocalization-20261127`); finished bundles still pass
the media-QA gate before delivery. Files only — nothing is
played (audio-silence rule). Gate demonstration of record:
Sloane `sloane/kama/VI-compass-S2S3` (motion-clip/2, 61 frames
@ 24 fps; its render's stock AAC track measured −91 dB, i.e.
digital silence) attached with her anchored voice line +
room-bed + cue-chime at frame 12 → verify PASS on every check,
attached audio −19.2 dB mean, twin-run mix/manifest hashes
identical, planted hash corruption refused by name. One honest
media-QA finding stands: `truncation` FAIL on the attached MP4
because a loop attachment is cut mid-sound at the loop boundary
by construction — a boundary-fade option is the named follow-on,
not yet built. Lane record:
`~/workspace/full-incorporation-20261204/LANE-R13-VOICE-SFX-RUNG.md`.
