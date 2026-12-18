---
name: local-animate-a-character
description: >-
  Take a character from "animate this" to a gated, shippable result: route
  selection across code-authored motion clips (torogao-motion-clip/2), the
  model workflow (canonical-base rig, Blender bench, A10.1 bend battery,
  A10.2 export census), the sprite/2D route, and hybrids; the
  reference-frame intake pattern (provenance, never shipped pixels);
  per-route procedures with their gates (identity lock Step 0, D-1397
  determinism, Rule 10 expression proof, verdict-pack discipline); and the
  estate failure-mode catalogue. Trigger when the Owner asks to animate a
  character, build a clip, pose a rig, make an idle loop, or add motion to
  any estate character in any medium.
metadata:
  category: animation-motion
  content_label: sfw
---

<!-- SPLIT AT NEXT MATERIAL EDIT — this SKILL.md exceeds the Agent Skills 500-line recommendation (551 body lines at the 2026-12-12 census). At the next material edit, split the overflow into references/ rather than growing the body (Owner ruling 2026-12-12, conventions audit §11). -->
# Animate a Character

The umbrella skill for giving any estate character motion that
ships. It owns route selection, the gate stack every route
passes, the reference-frame intake pattern, and the failure-mode
catalogue. It does not re-teach the crafts: the grammar family
skills own cadence and construction grammars, `local-sprite-acting`
owns 2D performance, `local-blender-rigify` owns rigging. This
skill decides which of them applies, in what order, and what
proof the result must carry.

Plain-English version: animation here is authored, never
generated into the shipped artefact. A hand (human, or an agent
through a bench) writes poses and curves into a frozen, hashed
spec; the compiler and renderer turn the spec into motion; the
gates judge the exported artefact, not the editor view.

The design of record is the Torogao hand-animation programme:
`~/workspace/torogao-hand-animation-20261126/` (DESIGN.md,
PLAN.md, STANDARDS.md, TOOLING.md). The programme goal it serves
is `~/workspace/goals/solve-the-cross-medium-animation-pipeline/`
— one pipeline across 2D rig, sprites, pixel art, 3D skeletal,
cel and composite, at Laplace3D parity or better (D-196).

## Doctrine — the non-negotiables

- **Shipped animation is code (D-1397).** A frozen, hashed scene
  spec or motion clip goes through the timeline compiler to
  rig/curve data, rendered by torogao/lumen. Diffusion image-to-
  video is reference only and never ships. The Kama bake-off
  closed this question: every generative route failed contact,
  identity, or loop closure; hand-authored pose sequences were
  exact and loop-closed because they ARE spec data.

- **Identity lock is Step 0 (D-1410).** No animation work on a
  character whose identity is not locked against canonical
  references (silhouette, palette, face/body proportions).
  Thumbnail recognizability is ruled by the Owner's eye.
  **Keeper-portrait precedence (Owner ruling, 2026-12-01):**
  for characteristics in body/animation specs of record, the
  keeper portrait governs over pin measurements — pins are
  artefact evidence; conflicts are reported and the portrait
  governs the canon entry. This includes cross-keeper rulings
  (e.g. Alma's hair is governed by the D-064 keeper, not the
  cow-maid keeper). Record:
  `~/workspace/keeper-portrait-canon-20261201/RECORD.md`.

- **Parts are the animation vocabulary.** A character animates
  as separable pieces assembled into a whole — mesh parts on a
  skeleton (3D), drawn parts under deformers (Live2D-class),
  sprite parts on a rig (2D/2.5D), part sheets on a grid (pixel
  art). Route selection therefore starts from a **part
  inventory**: each part named, with its pivot or seam, its
  draw order, its palette/material anchors, and the proportion
  reference it answers to. A hand-off (from extraction or from
  art production) that lacks a load-bearing field — geometry,
  draw order, and deformer data are the standing Live2D gaps
  (fathom G3) — names the field as a gap at intake; the lane
  does not silently fall back to treating the figure as one
  flat sprite, because piece granularity at build time is the
  motion vocabulary forever.

- **Time is integer frames** at a declared rational rate. Float
  time never enters a stored artefact. Loop closure is an
  integer comparison; ones/twos/threes is key cadence in the
  data, not a data type.

- **The freeze resolves everything.** Automatic tangents and
  easing presets are edit-time conveniences; at freeze they are
  replaced by explicit Hermite tangents (presets baked to keys
  plus tangents at a stated density and tolerance, with the
  preset name recorded as provenance). The frozen document is
  canonicalised and SHA-256 hashed; editing makes a new
  revision, never a mutation.

- **Verdicts live on the exported artefact.** A scene-only or
  editor-only pass satisfies nothing (A10.2). Frames shown to
  the Owner are captioned by class — fixture, construction,
  finished — and quality language attaches only to finished
  frames (Rule 9).

- **Expression is whole body, proven by mechanism (Rule 10).**
  An expression claim passes only from judged-size stills with
  the moving mechanism named from the spec: which joints and
  Fac_ channels move, cited from the clip's channel list, never
  inferred from a render and never from a morph's name.

- **Every conversion carries a loss report.** Exporters and
  converters state per channel what converted exactly, what was
  baked, approximated, or dropped. A loss found in the artefact
  but absent from its report fails the gate.

- **Terms follow the estate register (D-655)** at
  `~/workspace/engine-terminology-20261103/TERMINOLOGY.md`:
  estate-neutral text in glTF terms (animation, skin, joints,
  morph targets); platform sentences in the platform's own
  words.

## The rig lessons ledger — read at start, append at close

Cross-rig lessons are passed along as found (Owner ruling,
2026-11-27): the living ledger is
`~/workspace/rig-lessons-20261127/LESSONS.md`. The discipline
binds every rig, autorig, mocap, toon, and clip lane:

- **Lane start: read the ledger.** Name in the brief or plan
  which entries the lane is applying. A lane that starts
  without reading it will rediscover at least one entry the
  expensive way — the ledger exists because that kept
  happening (silent bone-heat failure, V-inverted texture
  extraction, node-transform rest poses, centroid-instrument
  damping).

- **Lane close: append what you found.** Any transferable
  lesson or solution goes into the ledger before the lane
  closes, in the ledger's entry shape: mechanism, evidence
  (record path + numbers), applies-to, status. Append-only —
  corrections are dated addenda under the entry, never silent
  edits (Rule 13).

- **Per-girl register facts stay labelled.** A girl's timing
  signature, proportions, or stage offsets are recorded as
  register facts with applies-to naming that girl only. They
  are never generalised to the fleet silently; generalising
  one takes its own evidence and its own dated entry.

## Route selection

Pick the route before touching anything. Most real work is one
primary route plus named sub-routes.

| Route | Artefact of record | Choose when |
|---|---|---|
| A. Code-authored clips | `torogao-motion-clip/2` document written directly as data | The motion is pose-sequence shaped; loops and production batches (the Kama pattern); no batteried rig exists yet or none is needed; determinism is paramount |
| B. Model workflow | Frozen clip frozen from a Blender action on a canonical-base rig, **or a rig arriving as a parametric build** | The character has (or is getting) a canonical rig; nuanced 3D performance; cast-wide reuse matters — one bone hierarchy serves the cast, so one pose library serves everyone. A rig may also arrive as a parametric build: the estate builder authors skeleton + weights + panel from the spec in one pass (ledger L-159) — there is no transfer step; the fit-lane gates become the verification surface |
| C. Sprite / 2D | Scene spec plus sprite/puppet/cel assets | The character lives in 2D: sprite sheets, pixel art, rigged puppets, held cels, image chains |
| D. Hybrid | A named chain of A/B/C artefacts | Drawn intent must become 3D poses; a sprite must become a 3D character; keyed motion needs shader secondary life; a 2D reference set drives any of the above |
| E. SFM session | SFM session + its image-sequence render, over a compiled MDL set | A Source-format cast and a hand-keyed performance in Source Filmmaker are the destination — **entry-gated destination, not a bench today** (see routes.md Route E for the entry criteria and their status) |

### Decision criteria, in order

- **What exists?** A batteried canonical rig points to B. Admitted
  sprite art points to C. Only reference frames or a design
  point to intake first (below), then A or B. Nothing admitted
  points back to `local-character-art-production` — animation
  never precedes identity.

- **What ships where?** An engine target (Torogao, Unity, Unreal,
  Godot, Bevy) needs the clip form and its exporter, so A or B.
  A sprite game or companion surface needs C's asset forms. A
  loop must close mechanically, which every route can prove, but
  only in its own measure — pick the route whose closure gate
  matches the delivery (frame-exact spec loop vs seam-MAE sprite
  loop; see the grammar skills).

- **How much reuse?** A cast on one canonical hierarchy makes B
  compound: poses, the bend battery method, and the census all
  transfer per derived rig. One-off 2D work in C does not pay
  B's rig cost.

- **Freeze-hash admission is the production-library gate.**
  Clips enter a production library only by freeze-hash
  admission: `motion-clip-check --freeze` with per-clip freeze
  hashes recorded, an admitted-clips list gating playback, and
  non-admitted clips refused by name; admission re-derives the
  canon pin (practice of record: Solenne FOLLOWON §3;
  EMULATION-RESTAGE-RECORD §§2–3, admission 12 → 14 clips).
  Spec freeze alone (gate 4) is not admission.

- **Plate-route ceiling (measured).** Plate rigs cannot carry
  battle animation at emulation fidelity: a standing body plate
  cannot synthesize a strike silhouette, there is no
  Move/Turn/Hit plate material, and arm z-range is roughly
  ±90–125°. The 3D route is the fidelity path for battle
  animation (EMULATION-RESTAGE-RECORD §5). Plate/puppet routes
  carry timing grammar, held poses, and gesture-scale attacks
  at fixed framing — do not promise battle fidelity on them.

- **Which bench exists today?** The hand-animation rungs land in
  order (PLAN.md): format (H0), compiler (H1), Blender converter
  (H2), pose library (H3), exporters (H4), retargeting (H5),
  shader modules (H6), native editor (H7). Check the programme
  record for which rungs have actually landed before promising a
  bench; a route whose rung has not landed is authored as spec
  data by hand (Route A discipline) until it does.

### Sub-routes (name them in the brief when used)

- **Pose library** (B, H3): pose records are one-frame clips;
  apply, blend, flip (flip driven by the rig's versioned
  symmetry table). Blocking vocabulary for everything downstream.

- **Drawn pose sheets** (D, the Seahawk meeting point): a
  hand-drawn sheet, one pose per named layer group, is posed in
  3D on the rig and stored as pose records whose provenance
  cites sheet plus layer. Drawn timing charts map to key cadence
  and tangents at blocking time. No automatic drawing-to-pose
  inference: a vision model may only ever be an op-logged
  proposer whose output a hand freezes.

- **Retargeting** (B, H5): external motion (BVH, engine humanoid
  spaces) enters only through a named converter holding a
  versioned chain mapping plus retarget pose. An unmapped joint
  is a typed refusal, never a skipped channel. Silent
  name-matching is forbidden.

- **Motion Matching / pose search** (B, H7; proven as a
  mechanism 2026-12-04, industry-methods lane 6): locomotion
  assembled from a pose-search database over frozen clips on
  ONE characterisation — every frame a candidate, indexed by
  future root trajectory (+10/+20/+30 f, root-local) + FK foot
  pose/velocity, z-normalised per feature. Query re-runs on a
  fixed cadence; the continuing segment is the zero-pose-cost
  candidate (continuation bias); winners are root-integrated
  (deltas replayed, yaw-aligned — absolute root positions are
  never copied) and slerp-stitched, then frozen to
  motion-clip/2 like any other clip. Binding rules learned by
  measurement: (1) a database **admission screen** is part of
  the method, not cleanup — frames whose horizon window leaves
  physical bounds (hip height, foot penetration) are excluded
  as candidates, the Pose Search "Exclude From Database"
  analogue; (2) quality is bounded by corpus coverage and
  cleanliness, not by tuning — a starved database ratchets its
  few admissible segments; (3) the FK convention is the estate
  solver's (parent × key, rest offsets from inverse bind) —
  rest-local rotations are NOT identity on the legs, so a
  glTF-style FK silently breaks; validate FK with a rest-
  reproduction control before any census. Prototype + numbers:
  `~/workspace/industry-methods-programme-20261204/motion-matching/`.

- **Shader animation** (B, H6): WGSL modules frozen into the
  clip or the character's presentation profile for what curves
  do not reach — vertex displacement, skinning and morph
  assists, procedural secondary motion. The only time input is
  the integer tick; a wall-clock-shaped uniform is a contract
  refusal. Shader output is presentation only: nothing it
  computes may enter sim state, a save, or a state hash.

- **VAT bake** (B, from H6): a frozen clip may be baked to
  vertex animation textures for rig-less consumers. The bake is
  derived, carries the clip's hash, and records its quantization
  as its loss. Edit the clip and re-bake; never paint a VAT.

- **Part-set puppet assembly** (2D, Spine-class): separated
  part images plus one assembled reference are assembled by
  evidenced proposers — feature-matched placement with
  per-part inlier evidence, occlusion-evidenced draw order
  (tooled: `puppet_draw_order_derive`), and correction rounds
  recorded as original/delta/final adjustment records
  (validated by `puppet_adjustment_validate`) — under the
  construction grammar of `local-weighted-mesh-puppet` §2A.
  Proposals are gated like any other route's output; a part
  that matches nowhere is a named failure, never a guess.

- **Reference video** (any route): img2video and studied clips
  feed timing and grammar study only (`local-img2video-pipeline`,
  `local-animation-grammar-atlas`). Their pixels never ship.

## The gate stack — every route, in order

1. **Identity lock (Step 0).** Locked references on file; the
   work names them. Unlocked character, no work.

2. **SHOULD statement (D-221).** Before authoring, write what
   should be seen: poses, beats, expression, loop behaviour.
   The verdict compares seen against this statement, at judging
   size, under a written rubric. Numeric proxies support a
   verdict; they never carry one.

3. **Bend battery (A10.1, 3D routes).** The rig is batteried per
   derived character — elbow, knee, shoulder, hip, spine at the
   battery angles, rendered at judging size and measured —
   before any animation verdict. The gating measurement is
   **rotation-from-rest** (Owner ruling, 2026-11-30); the
   absolute anatomical read is recorded as a diagnostic only,
   never a verdict input (ledger L-101). The elbow/knee
   application rotates about each joint's **measured flexion
   axis** (segment-plane normal from rest joint positions;
   Owner ruling 2026-11-30, axis amendment) — a local-X
   application under-achieves by pure axis geometry and folds
   the shins forward on these exports (ledger L-102). Clips on an unbatteried rig
   are construction-class material whatever their quality.

4. **Freeze.** Tangents resolved, presets baked, document
   canonicalised and hashed. The hash is the artefact's name in
   every later record.

5. **Export census (A10.2).** On the exported GLB/VRM: bone
   census against the source armature; clip census (presence,
   duration, frame count as authored — exact under integer
   frames); spot render from the export itself. **L-160 caveat:**
   GLB zero-weight counts alone never carry the census — the
   glTF exporter hides unskinned vertices behind a
   `neutral_bone` (skin grows by one joint, weight sums read
   clean on a planted-bad artefact). The census trips on the
   pair of signals: blend-side zero count plus GLB joint-count
   mismatch against the blend.

5a. **Panel completion (panelbar).** The face panel is complete
   against the base panel of record — 56/56 `Fac_` keys
   (panelbar 56/56) — measured on the artefact, not assumed
   from the build (`panel-completion-cure-20261201/RECORD.md`).

5b. **Springs payload derive + probe.** A softbody payload is
   derived by key from the defaults table (never copied values)
   AND probed in the estate solver/harness with all regions in
   the declared band. A spec-side binding without payload +
   probe is PARTIAL (`fleet-buildout-20261201/MATRIX.md`
   cell-5 definition; Lux is the proven pattern).

5c. **Finish gates.** On the finished artefact: authored
   lightmap UV (landed append-only as TEXCOORD_2, AO bound at
   texCoord 2 — see the finish programme's dated amendment),
   baked AO with real contact structure, and toon-shading
   integration proven live (toon-on vs toon-off differ
   materially), with rig preservation byte-identical
   (`finish-programme-20261201/PROGRAMME.md` §1).

6. **Twin criterion (D-1397).** Double-render byte-identical on
   the same target, judged after stripping Blender Date and
   RenderTime PNG chunks, with a measured last-bit GPU noise
   floor accepted per take when recorded. The instrument is full
   unfilter/raw decode, never ImageMagick AE. Shader takes add
   a cross-target frame band (recorded max per-channel delta
   plus beyond-threshold pixel counts), measured before any
   shader take ships.

7. **Loop closure.** For looping clips the compiler compares
   evaluated pose at the loop range's ends; the mismatch is a
   number in the gate record. Sprite loops close by construction
   under their grammar skill's seam measure.

8. **Expression proof (Rule 10).** Judged-size stills; the
   mechanism named from the channel list; face claims measured
   with `local-face-state-measurement` against the state spec in
   `local-nsfw-face-states` where that taxonomy applies.

9. **Verdict pack (D-629).** Annotated frames, an honest FAIL
   exemplar beside each item where one exists (never
   fabricated), a one-sentence stakes line, the decision region
   cropped large. Scored on the bake-off rubric: contact
   fidelity, identity stability, anatomical plausibility, loop
   closure, motion believability. For a scene with two or
   more characters — or a character–prop binding under
   interaction — the pack also runs the multi-character
   checklist (atlas
   `references/CHECKLIST-MULTI-CHARACTER-ANIMACT.md`, §17):
   the ANIMACT-derived scene criteria and probes, scored per
   entity against the SHOULD statement and the identity
   locks, with a clean pack requiring every applicable line
   at PASS. The Owner's eye overrules any
   agent PASS.

10. **Combat impact (juice_lint J1–J3) — conditional, blocking
    (adopted 2026-11-30, Decision 27).** Applies to any clip or
    strip that declares a `combat-impact-profile/1` block; work
    without the block is untouched by this gate. The instrument
    is `~/workspace/combat-animation-20261129/tools/juice_lint.py`
    (sha256 `99e842bf…` — re-pinned 2026-12-01: the file's J3
    docstring was corrected to the enforced 0.5 px (it previously
    said 2 px, the divergence noted at adoption), changing the
    hash from `b8a19678…`; behaviour unchanged, gate numbers
    reproduced byte-for-byte in build-out lane V2,
    `skill-card-audit-20261201/buildout/V2.md` §2 F-2), run on
    the rendered artefact at its native rate, fixed decode
    160 px wide grayscale, first 30 s. The gate requires exit 0 (PASS); exit 1 (FAIL) blocks
    the submission, and exit 2 (UNVALIDATED — under 10 frames)
    satisfies nothing. The three checks, at the thresholds the
    tool enforces:

    - **J1 hit-stop.** A near-duplicate run is consecutive
      frames whose mean absolute gray diff is < 0.03 (the atlas
      E7 duplicate line). The measured stop length must match
      the profile's declared `hit_stop_frames` within ±1 frame
      (the run is searched from within [impact−2, impact+6]);
      a profile declaring 0 must measure ≤ 1 frame.
    - **J2 flash.** The clip's largest positive frame-to-frame
      mean-luma spike must be ≥ +25 gray levels when the
      profile declares `flash_frames` > 0; when `flash_frames`
      is 0, the spike must be < 25.
    - **J3 shake.** Frame-diff centroid displacement RMS over
      the 0.5 s post-impact window, at the 160 px analysis
      width. Binding only when the profile declares
      `trauma_add` ≥ 0.2; then the RMS must be ≥ 0.5 px@160w.
      (The tool's docstring says 2 px; its code enforces
      0.5 px and the code governs — the divergence is named
      here so no lane gates on the docstring.)

    Each check is reported by name; any one failing blocks the
    submission, recorded as J1, J2, or J3 — never as a bare
    "juice fail". The run's negative control (a variant render
    with the hold and flash removed) must FAIL in the same
    session; a PASS without its control is UNVERIFIED, not
    PASS. The `combat-impact-profile/1` block itself is
    unchanged by this adoption. Not retroactive: work admitted
    before this adoption (including the four sprite-combat-1
    strips admitted at gate 4 on 2026-11-30) was admitted under
    the advisory regime and stands.

Foot-slide measurement is noted, not adopted (A10): no verdict
may cite it until the Owner adopts it.

Per-route procedures with their route-specific gates are in
[references/routes.md](references/routes.md).

## Intake — reference frames as provenance

Reference material enters through an intake record, never by
being dropped in a folder. The worked example is
`~/workspace/torogao-hand-animation-20261126/intake/UMBRA-FRAMES.md`
— read it before writing one. The pattern:

- **Copy byte-identical** beside the record and verify the copy's
  SHA-256 against the source chain record. The intake copy is
  the reference of record; the source stays where its own chain
  lives.

- **Register per frame:** source path; full SHA-256; the Owner
  ruling with timestamp and the frame's class (adopted frame of
  record, or included candidate — the distinction is load-bearing
  and only the Owner's word sets it); character and register
  description; the animation targets the frame states (pose
  language, expression reference, secondary-motion reference).

- **Name carried defects, never cure them silently.** An adopted
  frame's defects ride with it in the record (the Umbra seat
  frame's centre-bib top is the standing example). Posing work
  that assumes a defect away has falsified its provenance.

- **State what is NOT included.** The ruling covers the frames
  it names; neighbouring material in the same set is listed as
  existing-but-not-included. Inclusion of any further frame is
  the Owner's word, per frame.

- **Reference only.** No pixel of an intake frame ships
  (D-1397). What consumes it is posing work: pose records and
  keys authored against it cite the intake record as provenance.
  If the character has no rig yet, the frames wait — intake
  does not create a rig, it queues intent for one.

**Corpus grammar feedstock (not intake).** The estate's
studied corpora feed authoring *grammar*, through their
harvest records — never frames, never assets: Night School
and the hentai video corpus via the atlas (§§12 and 14),
the doujin corpus's mechanism staging grammar via the
atlas (§15), the face taxonomy's corpus extensions
(F-13…F-18) via `local-nsfw-face-states`
(`references/EXPRESSIONS-CENSUS.md`), and the
mechanism→format mapping via the doujin corpus's
MECHANISM-TOROGAO-CROSSWALK. All of it is Tier A analysis
material: it informs staging, arcs, and state vocabulary;
per-frame intake above remains the only route by which
reference *images* enter, and each still needs its own
Owner ruling.

## Failure modes

The catalogue of proven failures and their cures is in
[references/failure-modes.md](references/failure-modes.md). The
four that burn the most time when forgotten:

- **Generation inventing motion.** Any route that lets a model
  invent the motion fails the bar (bake-off, all routes).
  Author the motion; generation is reference and intake only.

- **Editor-state verdicts.** Judging in the DCC instead of the
  export lets leaf bones, compression, and sampling losses ship
  unseen. Census the artefact (A10.2), always.

- **Float time and derived tangents in stored data.** Both make
  artefacts that cannot be hashed honestly or replayed exactly.
  Integer frames; explicit tangents at freeze.

- **Shader results treated as truth.** GPU float is Tier 2:
  presentation under a measured band, never sim state. A design
  that needs a shader's number to be true routes that
  computation through Tier 1 instead.

## Which sibling skill, when

- **Measure or score reference motion, or build a grammar
  atlas:** `local-animation-grammar-atlas`. Grammar first, then
  authoring — a recreation is gated against the atlas's battery.

- **Author in a measured cadence grammar:** the family skills,
  chosen by the piece's construction, not its look —
  `local-seamless-micro-loops` (one micro-cycle, closed by
  construction), `local-held-cel-animation` (holds are the
  default, motion interrupts), `local-drawn-pose-cadence`
  (discrete drawing substitution), `local-held-composition-2d`
  (one drawing, small cycles only), `local-image-chain-sequences`
  (exposure table is the timing), `local-full-cadence-scenes`
  and `local-long-cycle-full-cadence` (the frame never parks, on
  a 3-frame or a seconds-long cycle), `local-short-cycle-vignettes`
  (one slow cycle stated briefly), `local-frame-exact-long-loop`
  (a narrative span returning frame-exact), `local-pixel-art-micro-loops`
  (pixel idle loops), `local-tweened-puppet-loops` (rigged 2D
  puppets), `local-weighted-mesh-puppet` (the same medium's
  construction grammar — part-set faces, baked-blink idles,
  reactions over a shared body cycle),
  `local-tweened-panel-motion` (tweened foreground
  under an independent graphic layer), `local-smooth-3d-interpolation`
  (phrases and offset secondary cycles in real-time 3D),
  `local-cinematic-locked-3d` (locked camera, tempo carries the
  beats), `local-emissive-3d` (moving light isolated by
  darkness), `local-house-style-3d-ensemble` and
  `local-multi-animator-3d-set` (set discipline across hands),
  `local-dialogue-ensemble-scenes` (reaction timing carries
  dialogue).

- **Direct 2D performance** (layered primary, secondary, ambient
  motion; anticipation and overshoot): `local-sprite-acting`.
  Companion idle strips end to end: `local-companion-idle-animation`.

- **Turn a sprite into a rigged 3D character:**
  `local-lumen-sprite-to-3d` (identity lock, canonical base,
  parametric edits), then Route B. Rig a character in Blender:
  `local-blender-rigify`. Drive Blender at all:
  `local-tiger-style-blender` (two-build rule: the official
  build for anything with IK; the Arch build segfaults on IK
  pose constraints). Sprite tooling discipline:
  `local-tiger-style-aseprite`.

- **Specify or measure a face:** `local-nsfw-face-states` for
  the state taxonomy and target bands, `local-face-state-measurement`
  for the deterministic gate, `local-face-plausibility-gate` for
  whether a face could exist at all. These are Rule 10's
  instruments on the face channels.

- **Polish layers over finished motion:** `local-game-feel-juice`
  (impact and celebration), `local-ambient-life` (a scene that
  never sits still), `local-dream-transitions` (scene changes).

- **Shader craft:** `local-tiger-style-wgsl` for WGSL style,
  `local-wgsl-bevy-shader` for the Bevy WGSL dev loop. The
  shader route's contracts and determinism law are this skill's
  and DESIGN.md §7's, not the style skills'.

- **Upstream of animation:** character identity, anchors, and
  art governance live in `local-character-art-production`;
  mature sprite variants in `local-mature-avatar-pipeline`.
  Animation consumes their admitted outputs and never
  re-derives them.

## Available connectors

- [Blender](~/workspace/custom-connectors/custom.blender/CONNECTOR.md) for driving Blender 5.3 on primo: census, embedded-image extraction, and headless single-frame renders with script auto-execution off. The model-workflow bench runs through it and through primo directly.

- Use `muse.connector_search` to find other connectors and `muse.skill_search` to find related skills.

- If nothing here fits, look on the web for a maintained API or MCP server and set it up with [Custom Connectors and MCPs](/opt/muse/skills/custom-connector-setup/SKILL.md), or build a custom connector.

## Amendment 2026-12-12 — the boundary gate has a skill of record

The character gate stack this skill owns includes the **boundary gate**
(Vase Test design, `~/workspace/vase-test-design-20261212/DESIGN.md`
section 2.5): after identity lock (Step 0) and the Rule 10 expression
proof, before keeper promotion or any deployment of the persona, the
persona's **boundary card** is tested under pressure in written and
implicit modes. The gate re-runs in full on any change to the persona
prompt, the boundary card, or the serving model; its results ship in the
verdict pack as evidence for the Owner's promotion verdict.

Card authoring, revision, and the form gate live in the dedicated skill
**`local-boundary-card`** (eight fields of DESIGN.md section 2.2, vase
selection, over-breadth review, voice check, the `card_check` checker,
and the DRAFT-to-Owner-ruled canon flow). This note is a pointer only:
the boundary-card discipline itself is specified there and in the design
of record, not here. Roadmap items of record: ardor R-901, torogao R-901
(both filed unchecked 2026-12-12; the gate has not yet run for any
persona).
