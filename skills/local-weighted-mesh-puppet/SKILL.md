---
name: local-weighted-mesh-puppet
description: >-
  Author animation in the weighted-mesh 2D skeletal puppet grammar — the
  Spine-class portrait/dialogue puppet: every body piece a separate weighted
  mesh on one atlas page, expression as pre-drawn face part-sets swapped over
  a shared base, the idle as one strict commensurate cycle of small rotations
  distributed across the body chain plus per-bone breathing scale, blinks
  baked as eye-bone scale pulses into the long idle only, and reactions as
  named animations over the same body cycle — on the estate route with
  grammar-timed face transitions, not a t=0 swap (see §5).
  Reference implementation measured from Elven Watcher's Elf_Queen (Spine
  4.1, 122 bones). Use when building or animating a 2D puppet character for
  dialogue/portrait scenes in SFW or NSFW workflows, and when mapping this
  grammar onto torogao's puppet route, torogao-motion-clip/2, and
  torogao-facecurves/1. Trigger keywords: weighted-mesh puppet, Spine-class
  puppet, portrait puppet, dialogue puppet, part-set face, baked blink,
  attachment swap.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated

  origin_lane: ntranch-study
  category: animation-motion
  content_label: sfw
---

# Weighted-Mesh Puppet — one skeleton, part-set faces, a shared body cycle

The construction grammar of the Spine-class 2D puppet: a character
built as a weighted-mesh skeleton (not a stack of flat sprites),
whose face is a wardrobe of pre-drawn part-sets, whose idle is a
single strict cycle every channel locks to, and whose reactions
are that same cycle wearing a different face. This skill owns the
medium's *construction* — how the puppet is built and how its
clips are put together. The loop's measured cadence signature is
`local-tweened-puppet-loops` (N-3); performance layering for flat
sprites is `local-sprite-acting`. Neither owns this construction.

Value tags used throughout: **[EW]** = measured on the Elven
Watcher reference implementation (canon pin, §0). **[estate]** =
estate doctrine or default, not measured there.

## 0. Lane and provenance

- `origin_lane = ntranch-study` · `content_label = sfw`. The
  mechanisms are lane-neutral fundamentals, codified **once** in
  the shared animation tooling for both SFW and NSFW workflows
  (the NS10 loop-grammar precedent). No NSFW worked examples in
  this skill; worked examples stay in-lane.
- **Canon pin (evidence of record):** the Elven Watcher teardown,
  2026-11-29, primo `~/.local/share/pax/elven-watcher-teardown-20261129/`:
  `elfqueen-dump.txt` (full skeleton/animation dump, 1,124 lines),
  `elfqueen-detail.txt` (keyframe-level timelines the tables below
  are read from), `Elf_Queen.atlas.txt` (atlas page + region
  census). The skeleton was parsed with the game's own shipped
  `spine-csharp.dll` under mono — the same code the game loads it
  with, so the numbers are the game's, not an extractor's guess.
  Source: *Elven Watcher Demo v0.2* (Sand Traveler), Unity
  2021.3.23f1 Mono build; heroine model `Elf_Queen`, Spine 4.1.21
  binary skeleton.
- Clean-room: measured grammar and method only. No Spine asset,
  file, or code ships in any estate artefact (D-1397); the native
  mapping is [references/native-mapping.md](references/native-mapping.md).
- **Built status (2026-11-29):** this grammar is no longer
  paper-only on the native side — weighted skinning and part-set
  collections were built in `torogao-rig` and proven against §8
  (Lanes A+B, branch `pax/weighted-mesh-puppet-20261129`, tip
  `7947c33`; no push/merge — landing is an Owner ruling). See §6
  and the mapping doc for the built shape and what remains
  paper-only.

## 1. The medium, as censused [EW]

| Fact | Value |
|---|---|
| Bones / slots / skin entries | 122 / 91 / 88 (one skin) |
| IK constraints / transform constraints | 12 / 20 |
| Animations | 7 — 2 idles + 5 reactions |
| Atlas | one page, 4096×4096, premultiplied alpha |
| Skeleton bounds / rate | 3519×2192 units, 30 fps |
| Face part-sets | 6 (`face01`–`face06`) over a shared `face` base |

Every body piece is its own weighted mesh region on the single
atlas page: body, torso pieces, arm segments, **seven right-hand
variants**, hair in six pieces, cloth in five, ears, neck — plus
the portrait's chair backdrop and a baked soft-shadow blob in the
same skeleton (no dynamic shadow). Parts move relative to each
other because they are skinned, not because layers translate.

## 2. Puppet construction grammar

1. **Mesh per piece.** Any part that must move independently —
   hair locks, cloth panels, hand variants, torso segments — is
   a separate weighted mesh with its own bones. If a part is
   baked into a neighbour's mesh, no later clip can move it;
   piece granularity at build time is the animation vocabulary
   forever. [EW shape; estate rule]
2. **One atlas page, named regions.** All pieces live on a
   single page; region names are the part names (`arm_01_L`,
   `cloth_03`, `hair01`…). The atlas is the part census: if it
   isn't a region, it isn't a part. [EW]
3. **Expression = part-sets over a shared base.** The face is
   not morphed and not one flattened texture per expression.
   Each expression is a *set* of pre-drawn feature meshes —
   eyebrow, eyelash, mouth, nose — over a shared face base, and
   an expression change is an attachment swap of the whole set.
   Sets carry per-expression extras as extra parts: [EW]

   | Set | Distinguishing parts |
   |---|---|
   | face01 | the setup-pose default set |
   | face02 | + blush piece |
   | face03 | separate eyeball / eyes pieces (directed eyes) |
   | face04 | + tear-streak piece |
   | face05 | two eye variants (eyes01 / eyes02) + eyeball |
   | face06 | + tear piece (cry) |

4. **Face rides one carrier bone.** The whole face assembly is
   transform-constrained to a single `face_center` bone; the
   eyes sit under `eyeL_center` / `eyeR_center` bones. Head
   motion, eye motion, and expression are three separate
   mechanisms on three separate bone groups — a clip can drive
   any one without touching the others. [EW]
5. **Variant parts are pre-authored, not generated.** Hand
   poses, tear pieces, blush — if a reaction needs a part, the
   part exists in the bind pose and the clip only swaps it in.
   Nothing is drawn at runtime. [EW shape; estate rule]
6. **Extraction hand-off and the Cubism crosswalk.** When a
   puppet is commissioned from an extraction, the part census
   above is the receiving shape, and the extraction must be
   read against it field by field: Cubism parameter ids +
   ranges → the native parameter surface; exp3 values →
   expression part-set definitions; physics3 raw → secondary-
   motion parameters; parts/drawables → candidate part
   inventory. Every part in the census also records its
   **bone-local pivot/origin** — a part whose pivot is not
   recorded cannot be re-posed by a later lane, only admired.
   The analogy is named as analogy (estate
   terminology discipline): an ArtMesh is *like* a weighted
   mesh region, a Cubism Part is *like* a swap group — the
   mechanisms are cousins, not synonyms. Two fields the
   census does **not** carry are blockers, named at intake,
   never improvised: **geometry and draw order** (fathom gap
   G3 — the moc3 importer route is licence-gated and separate).
   Every part also arrives with, or is authored with, its
   hidden-surface completion: the drawing continues under its
   neighbours with margin, so no background shows through at
   parameter extremes — checked by the extremes sweep in §8.

## 2A. Assembly from separated parts — positioning, draw order, corrections (added 2026-12-07)

When a puppet is assembled from **separated part images plus
one assembled reference** (the character as drawn whole),
three mechanisms apply. All three were adapted clean-room
from a mechanism-level review of GenielabsOpenSource/
spine-animation-ai (PolyForm Noncommercial 1.0 — no code,
text, or assets taken; register:
`~/workspace/spine-animation-ai-review-20261207/ADAPTATION-REGISTER.md`).
They are **proposers and evidence instruments**: nothing they
emit is admitted without the §8 gates.

**Positioning (proposer).** Match each part against the
assembled reference with a feature matcher (SIFT-class
keypoints, Lowe ratio test, RANSAC **similarity** transform —
translation + uniform scale + rotation; a full homography
over-fits stylised art). A placement is accepted as a
*proposal* only with its evidence attached: inlier count and
score, recorded per part. Parts too small or feature-poor
for matching fall back to alpha-masked template matching
over a **bounded scale range derived from the accepted
parts' median scale** (±20%) — never an open scale search.
A part that matches nowhere is a named failure, not a guess.
Control of record (2026-12-07, the source repo's own
sombrero example, parts cropped from its atlas): feature
matching placed 5/10 parts at a consistent ~0.32 scale with
plausible rotations; the upstream template fallback then
produced unbounded (`Infinity`) scores and corner placements
on the other 5 — the fallback's estate form therefore
**bounds its score and refuses by name on no-match**, and a
proposed layout is frozen only after the composite check
(assembled proposals vs the reference, read at judged size).

**Draw order (evidence, tooled).** Where parts overlap, the
reference itself testifies: sample the overlap, and the part
whose colour is closer to the reference pixel is on top.
Estate form — `puppet_draw_order_derive` (torogao registry,
over `torogao-part-assembly`'s occlusion module): pairwise
evidence is resolved as a directed graph and topologically
sorted; **cyclic evidence is refused `DRAW_ORDER_CYCLE`**,
and pairs the evidence cannot decide are returned as
`unresolved_pairs` with `evidence_complete: false` — an
order is never emitted as fully evidenced when it is not.
The derived order is a *witness* beside the authored order
(§2's manifest discipline and the Cubism skill's two-witness
gate), not a replacement for authoring it.

**Corrections (adjustment records).** A correction round is
recorded as an **adjustment record**: per part, the original
offset, the applied delta (dx, dy, drot), and the final
offset, plus the round's draw order. This is the editor
command-stack standard in data form — original is the
command's precondition, delta is the command payload, final
is its asserted postcondition — so rounds compose, revert
(negate the delta), and audit. Zero-delta entries are kept:
presence in the record is the evidence the part was
reviewed, not skipped. Estate extension over the reviewed
format: rotation is carried through (`original_offset.rot` /
`final_offset.rot`), so a rotation delta is verifiable
rather than recorded-and-dropped. Validate before applying:
`puppet_adjustment_validate` returns the verdict as data
(`FINAL_X_MISMATCH`, `FINAL_ROT_MISMATCH`,
`ROT_UNVERIFIABLE`, `DRAW_ORDER_NOT_PERMUTATION`, …). A
record that does not reconcile is not applied.

**Presets (proposers for clips).** Parameterised preset
shapes — idle / walk / run / wave / jump / attack as
duration + per-bone-class amplitude/phase tables under one
easing discipline — may *propose* a clip's first draft on
the Spine-data route. They are subordinate to this skill's
measured grammar: §3's distributed-cycle idle is the
authority the preset draft is then corrected against, and
every proposed clip passes the same freeze gates as any
other (§9). A preset is a starting pose set, never a
finished clip.

## 3. Idle construction — one strict cycle, distributed motion

The reference carries two idles — `Normal` (10 s) and
`Normal_Loop` (8 s) — and both are **the same 2 s cycle,
repeated**. Every channel locks to that one period
(commensurate, the opposite pole from N-3's layered
incommensurate cycles). The cycle's content [EW]:

- **Bob from distributed rotation, not translation.** The
  visible up-and-down is small rotations summed across the body
  chain: upper-body bone 0° → **−2.5°** → 0° per cycle, the bone
  below it 0° → **+2.05°** → 0°, phase-opposed. Translations are
  tiny (≤3.5 units on a 3519-wide skeleton — ~0.1% of width) and
  are seasoning, not the bob. **Never** bob a puppet by moving
  the root or scaling the whole sprite.
- **Breathing is per-bone scale.** A two-bone torso chain
  carries scaleY squash on the same 2 s period, phase-offset:
  first bone 1.000 → **0.938** at cycle midpoint; second bone
  offset by ~⅓ s, swelling to **1.030** then squashing to
  **0.922**. A deeper secondary squash rides the same cycle
  (one downstream bone to **0.724**), and the mouth bone pulses
  gently (scale ~0.9). Breathing is a *chain*, each link offset
  — a single global breath scale is the flat-sprite version of
  this and reads as one.
- **Head sway is its own bone.** `face_center` translates on
  the cycle (peak ≈153 units ≈ 4.4% of skeleton width, mostly
  horizontal) — the head drifts against the body instead of
  riding it rigidly.
- **Estate defaults [estate]** (idle length corrected
  2026-12-01, audit U7): the estate idle default is the
  **measured band, not 2 s** — admitted MoonDeep idle loops
  are **72f = 3.0 s**, inside the measured Kotama idle band
  **2.67–3.33 s** (`kotama-re-20261201/INTERACTION-ANIMATION.md`
  §2; `moondeep-kotama-battle-20261201/EMULATION-RESTAGE-RECORD.md`
  §1). The 2 s cycle above remains the [EW] reference's
  measured construction, not an estate prescription.
  Body-chain rotation amplitudes in the 2–2.5° band;
  breathing squash in the 6–8% band; everything keyed at
  cycle start/midpoint with matched end values, so loop
  closure is an integer comparison (animate-a-character
  doctrine), not a hope.

## 4. Blink doctrine — baked, and only in the long idle

- A blink is a **keyframed scale pulse on the eye bones**: [EW]
  scaleX 1.000 → 0.950 → **0.002** → 1.000 across ~0.3 s
  (keys at 0, +0.07, +0.17, +0.30 s) — the eye meshes squash
  shut; there is no closed-eye drawing and no timer.
- Blinks are baked at **fixed, irregular times in the long idle
  only**: the 10 s `Normal` carries two (≈4.5 s, ≈7.9 s);
  the 8 s `Normal_Loop` carries **none**. This is a named
  negative finding, and it is doctrine: **short loops don't
  blink; long-form idles carry the blinks.**
- The long idle also carries the *events*: the reference's 10 s
  idle embeds one one-off gesture (a `face_center` excursion,
  t≈4.2–8.6 s) between blink beats. Rule: a loop is pure cycle;
  a long idle is cycle + sparse baked events (blinks, a look, a
  gesture), each one authored, none procedural. [EW + estate]
- Contrast, so the doctrines don't blur: flat sprites blink by
  timer (`local-sprite-acting`); N-3 puppets layer a blink cycle
  at an incommensurate rate. The baked pulse belongs to this
  medium's commensurate-cycle construction.

## 5. Reaction construction — same cycle, different face

**Reference description [EW]** (the source puppet, kept as
reference): each reaction is a dedicated named animation
(five, 4 s each — Angry, Cry, Happy, Sad, Smile) that swaps
the face part-set **at t=0** via attachment timeline (the
default set explicitly nulled where the setup pose wears
it), runs the same body cycle underneath unchanged, and
adds only reaction-specific extras (a hand-variant swap;
eye shaping — in Angry, the eye bones scale through a
squint range over the first ~2 s).

**Estate prescription — superseded for the MoonDeep/plate
route (2026-12-01, audit U7).** The t=0 swap is **not** how
estate reactions are built on the MoonDeep/plate route.
There, expression changes are **grammar-timed transitions**
measured from the Kotama Spine grammar
(`kotama-re-20261201/INTERACTION-ANIMATION.md` §2): the
performed face-weight spans are **settle 32f / peak 16f /
settle-after 24f**, with the emphasis carried as a **pulse**
inside the transition (blush register stepping up inside a
0.4–0.6 s window and back), not a plateau. The gate is
**G-EMU-T** (transition spans, measured last-exit →
first-arrival per L-169): the timed clips measure
31.2–31.4f / 15.7f / 23.6f against bands 28–36 / 13–19 /
20–28, and **flat/instant behaviour FAILs all three
bands** — the interim-baseline clips measure 11.8f
(`moondeep-kotama-battle-20261201/EMULATION-RESTAGE-RECORD.md`
§§1–3). What survives from the reference construction,
unchanged: the reaction is a dedicated named animation,
the body cycle runs underneath it (the admitted loops are
the 72f band of §3), and reaction-specific extras are the
only additions. Scope, stated honestly: this prescription
governs the MoonDeep/plate route where it was measured and
gated; the [EW] t=0 description above remains the accurate
description of the source puppet's own construction.
- **Selection is by name from game code.** The dialogue system
  asks for an animation by its name string; the puppet carries
  no reaction logic. Name reactions by their dialogue intent,
  keep the name list a closed set, and treat a missing name as
  a content bug, not a fallback case. [EW shape; estate rule]
- Expression verdicts on this medium follow Rule 10 with the
  mechanism named as it actually is: the moving mechanism is
  *part-set swap + eye-bone scale*, cited from the clip's
  attachment/scale channels — never described as morphs.

## 6. Native mapping (summary)

Full mechanism-by-mechanism mapping:
[references/native-mapping.md](references/native-mapping.md).
The shape of it:

- **Built status (2026-11-29):** the weighted-mesh puppet build
  (Lanes A+B) landed on torogao branch
  `pax/weighted-mesh-puppet-20261129` (tip `7947c33`). No push,
  no merge — landing remains an Owner ruling. The mapping doc's
  rows 2, 4, and 5 and its gap note A were updated the same day
  to the built reality; this summary matches them.
- **Puppet runtime:** torogao's 2D puppet route (`torogao-rig`,
  INP models, 2-axis parameters evaluated per frame) now carries
  a bone solver surface — bones are ordinary nodes in the
  existing tree, FK is node-tree absolute-transform
  accumulation, and two-bone IK is the G1 constraint pass — plus
  weighted skinning (the `ai.qompass.torogao.skinning` v1
  extension; bind pose captured at `Evaluator::new`; skinned
  vertices are `Σ w·(abs·inv_bind)·(v+deform)`, post-constraint)
  and part-set collections over swap groups (the
  `ai.qompass.torogao.part-sets` v1 extension; completeness
  enforced at import; claimed groups driven by the collection).
  Parameter-driven deformation remains the route for unskinned
  parts.
- **Clips:** `torogao-motion-clip/2` — joint/parameter channels,
  integer frames, Hermite tangents at freeze; attachment swaps
  become `step`-interpolated parameter channels driving the
  part-set collection selector; the 2 s cycle and baked blinks
  are ordinary keyed channels.
- **Face:** `torogao-facecurves/1` carries continuous face
  weights per frame; discrete part-set *selection* stays a
  stepped clip channel — the two are complementary, not rivals.
- **Spine itself: NOT ADOPTED.** The Spine runtime and editor
  are proprietary-licensed (Esoteric Software); the estate's
  formats are native and its shipped animation is code
  (D-1397). What transfers is the measured grammar, never the
  toolchain, the file formats, or the assets. Spine import
  remains NO TRANSFER by licence, permanently.

## 7. Discriminators — do / don't

- **Don't** confuse with `local-tweened-puppet-loops` (N-3):
  N-3 is the *loop cadence signature* of rigged puppets (tweened,
  layered incommensurate cycles, no measured period, ≤8 s). This
  skill is the *construction grammar*, and its reference idle is
  the opposite construction — one strict commensurate cycle.
  A portrait puppet built here may still be *measured* under
  N-3 when it loops; the two skills answer different questions.
- **Don't** confuse with `local-held-composition-2d` (W-7):
  there one drawing is never replaced and only small cycles
  move. Here the drawing is a skinned mesh of ~90 parts and the
  whole figure is the rig.
- **Don't** reach for `local-sprite-acting`'s transform tricks
  (whole-sprite bob, breath scale, blink timers): on a weighted
  mesh they read as a sliding cutout wearing a costume. This
  medium's life is distributed — many small channels, no single
  transform carrying the motion.
- **Don't** author a reaction as a face-only overlay on a frozen
  body: the body cycle runs underneath, always.

## 8. Gates

- **Construction census:** part/region census against the atlas
  (or native model census): every part the clips reference
  exists in the bind pose; face part-sets enumerated by name
  with their extras; counts recorded, not eyeballed. The census
  carries the **ordered draw-order/slot table** as a recorded
  artefact — draw order mentioned in a mapping doc is not draw
  order a builder can consume.
- **Parameter-extremes sweep:** the assembled puppet is rendered
  at each driving parameter's extremes (and at the corners of
  paired parameters, e.g. head X×Y) and read for gaps at seams —
  background showing between parts, a hidden surface ending
  short, a part sliding off its neighbour. A gap at an extreme
  is a construction defect in the part, cured in the part's
  drawing (completion/margin), never by narrowing the
  parameter range to hide it.
- **Loop closure:** the short loop's evaluated pose at loop end
  equals loop start (integer comparison on the frozen clip);
  body-cycle channels in every reaction are the idle's cycle,
  cited by channel comparison, not by resemblance.
- **Blink placement:** long idle contains ≥1 baked blink pulse
  (eye channel reaching ≤0.01 scale/weight inside ~0.3 s);
  short loop contains zero blink keys. Both are census checks
  on the frozen artefact.
- **Swap-at-zero (reference census only):** on the [EW]
  reference, each reaction's part-set channel steps at frame
  0 and nowhere else unless a second swap is authored and
  named. This is a census of the source, **not** an estate
  gate: on the MoonDeep/plate route the governing gate is
  **G-EMU-T** (§5) — performed transition spans inside the
  settle 28–36f / peak 13–19f / settle-after 20–28f bands,
  with flat/instant behaviour failing all three.
- **Freeze + twin criterion** (D-1397) and the umbrella gate
  stack in `local-animate-a-character` apply unchanged.

## 9. Freeze-hash admission — how a clip becomes performable (added 2026-12-01, audit U7)

Authoring a clip does not make it performable. The estate
admission workflow, as practised on the MoonDeep routes:

1. **Freeze with a hash.** Clips are frozen with
   `motion-clip-check --freeze` (torogao-format,
   motion-clip/2); each admitted clip's **per-clip freeze
   hash** is recorded in the admitting record beside its
   file hash (e.g. the Solenne × Sable follow-on clips,
   frozen at tier2-1e-6 with per-clip freeze hashes —
   `solenne-sable-scene-20261130/FOLLOWON-RECORD.md` §3).
   A freeze can refuse: the 128-byte op_log limit refused a
   first freeze until the op strings were shortened — the
   refusal is the control working (FOLLOWON §4 G2).
2. **ADMITTED_CLIPS gating.** The performer references only
   clips in its `ADMITTED_CLIPS` set; a **non-admitted clip
   is refused by name** — battle T1's G3 refusal battery
   trips on exactly this case, and G8 proves only admitted
   clips are ever referenced
   (`moondeep-kotama-battle-20261201/BUILD-T1-RECORD.md`
   G3/G8).
3. **CANON_PIN re-derivation on admission.** Admitting a
   clip re-derives the canon pin over the admitted set:
   the INT-III restage admitted two clips, the set went
   **12 → 14**, and the new CANON_PIN was re-derived
   in-tree and proven by the
   `canon_pin_matches_the_admitted_set` test
   (EMULATION-RESTAGE-RECORD, canon pin section). Never
   hand-edit a pin to match a set you changed — re-derive
   it and let the test convict a mismatch.
4. **Tamper control.** One mutated byte in a frozen clip's
   bytes refuses admission (G-I1's planted control,
   EMULATION-RESTAGE §3) — a freeze hash that cannot refuse
   a tampered clip is not a gate.
