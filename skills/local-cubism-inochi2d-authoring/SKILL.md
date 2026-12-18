---
name: local-cubism-inochi2d-authoring
description: >-
  Author Live2D-class 2D puppets on the estate route — Inochi2D in
  production (INP format, Torogao INP native), Live2D/Cubism studied
  read-only: PSD/layer separation discipline (every part drawn complete
  under its overlaps, with margin), per-part mesh density, warp/rotation
  deformer hierarchy with named pivots, parameter design with keyforms
  at the extremes AND the corner combinations, clipping masks and glue,
  draw-order authoring, pendulum physics authoring (input/output
  parameter mapping), and exp3/motion + INP packaging QA, gated by a
  parameter-extremes sweep. Use when rigging a Live2D-style puppet,
  cutting a PSD for rigging, designing Cubism/Inochi2D parameters,
  deformers, physics, or draw order, or packaging a puppet for the
  Torogao/lumen puppet lane. Trigger keywords: Cubism authoring,
  Inochi2D rigging, Live2D puppet, ArtMesh, deformer hierarchy,
  keyforms, PSD separation, pendulum physics, draw order, clipping mask.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated

  origin_lane: extraction-creation-skills
  content_label: sfw
---

# Cubism / Inochi2D Authoring — parts, deformers, parameters, physics

The construction procedure for the Live2D-class puppet: a character
authored as **separable drawn parts**, each carried by a mesh, moved
by a **deformer hierarchy**, driven by **parameters** whose keyforms
are posed at the extremes and the corners, finished with **clipping
masks, draw order, and pendulum physics**, and packaged under QA.
This is the estate's parts-assembly doctrine (ADAPTATION-REPORT §1)
in its Live2D-class form: every piece that must move independently
is its own part, drawn **complete under its overlaps with margin**,
with a **named pivot**, a **draw order** among its neighbours, and a
gate at parameter extremes — because piece granularity at build time
is the animation vocabulary forever.

Value tags: **[spike]** = measured in the Inochi2D spike, 2026-11-03
(`~/workspace/inochi2d-spike-20261103/SPIKE.md`). **[bench]** =
exercised end-to-end by this skill's bench, 2026-12-06
(`~/workspace/extraction-creation-skills-20261206/c1-bench/`).
**[estate]** = estate doctrine or stance, not measured.

## 0. Lane, stance, provenance

- **Production route: Inochi2D.** Open end to end (BSD-2 format,
  reference implementation, editor, Rust runtime inox2d); INP is
  Torogao's native puppet format and lumen's 2D puppet lane
  [spike][estate]. **Live2D/Cubism is studied read-only** (phorge
  stance): its models are census/reconstruction subjects for fathom,
  never a production dependency — releasing on the Live2D SDK needs
  a Publication License Agreement; Inochi2D needs none [spike].
- **G3 is closed at census level** (commission C2, landed on
  fathom main `4bf0aa1` in the composed trio landing —
  `~/workspace/fathom-gap-batch-20261206/LANDING-TRIO.md`). The
  Cubism census now carries, beside parameters, parts, drawables,
  and exp3/motion3/physics3 as data, per-drawable moc3 geometry
  and draw order, so a creation hand-off built from a Cubism
  extraction arrives with an assemblable part set. One caveat
  stands: the 9-model / 113-check ground-truth corpus gate is
  HELD-UNTESTED — the corpus was genuinely unlocated, the
  extension landed by Owner ruling without that gate, and the
  gate remains an open verification that closes in one run if
  the corpus is recovered (MOC3-CORPUS-REBUILD.md, same
  workspace). Geometry still publishes only when the census's
  count identities reconcile; a file that fails validation
  records geometry / draw order as unknowns — name that at
  intake rather than improvising either field.
- **Vocabulary crosswalk — analogy, not synonym** (estate
  terminology discipline; each platform's terms per its own docs):

  | Cubism (Editor) | Inochi2D (Creator / INP) | Torogao INP native |
  |---|---|---|
  | ArtMesh | Part with a mesh | Part node, mesh + texture slot |
  | Warp Deformer | grid-meshed Part / MeshGroup driven by Deform bindings | same, consumed as-is |
  | Rotation Deformer | a Node whose transform is parameter-bound; rotation is about the node's origin | same |
  | Parameter + Keyforms | Parameter (`param`) + binding value grid over `axis_points` | same; 2-axis params bilinear over the grid [spike] |
  | Glue | (no direct equivalent — overlap margin + shared deform is the Inochi2D shape) | same |
  | Clipping mask | Part `masks` (source node + `mask_threshold`); ClipToLower blend | same |
  | Draw order | node `zsort` / tree order | same |
  | Physics (pendulum groups) | `SimplePhysics` node → output parameter | same |
  | .exp3.json / .motion3.json | `animations` lanes over parameter uuids in-file | torogao-motion-clip/2 at the clip layer |

- **What this skill is not:** not the Spine-class weighted-mesh
  grammar (`local-weighted-mesh-puppet` — bone/skin construction,
  part-set faces; the crosswalk lives there in its §2.6), not loop
  cadence (`local-tweened-puppet-loops`), not performance over
  finished sprites (`local-sprite-acting`). This skill builds the
  rig those skills then move.

## 1. PSD / layer separation discipline

The PSD (or layered source) is the part inventory. Cut it as the
rig will need it, not as the illustration was painted:

1. **One layer per part that moves, swaps, or re-dresses
   independently.** Hair front / hair back / each side lock, face
   base, each eye white, each iris, brows, mouth, neck, torso,
   garment pieces. If it is baked into a neighbour's layer, no later
   step can move it. [estate]
2. **Every part is drawn COMPLETE under its overlaps, with
   margin.** The face is a whole head shape continuing up under
   the fringe; the neck continues down under the collar; an iris
   is drawn larger than the eye opening that will clip it. Margin
   is sized from the part's **maximum relative travel** against
   the part beneath it (sum of both parts' deform amplitudes at
   the seam) plus a safety band — the bench puppet carries 24
   units of margin against 12 of relative travel [bench]. A part
   cut at its visible edge is a gap waiting for an extreme pose.
3. **Layer names are part names**, stable from PSD through the
   model: Inochi2D Parts record their `psdLayerPath`, so PSD
   provenance is a format citizen [spike]. Rename at the PSD or
   never.
4. **No flattened merges before rigging.** A flattened whole is
   flat-sprite material (sprite-acting's domain), not a puppet;
   the separation prerequisite there is this step, done here.
5. Hidden-surface completion is checked, not hoped: the extremes
   sweep (§9) renders every seam at every extreme and reads for
   background showing through.

## 2. Per-part mesh density

Mesh the part for the deformation it must perform:

- **Rigid parts** (a part that only translates/rotates with its
  deformer): a quad is honest — 4 verts. Do not grid a part that
  never bends; density without a deform is dead weight.
- **Warp parts** (face, fringe, cloth, hair locks — anything a
  Deform binding bends): a grid, minimum 3×3, denser where the
  curvature is authored (fringe tips, cheek line). The grid is
  the warp deformer's resolution: a 2×2 "grid" can only shear.
  [bench: warp class enforced at ≥9 verts]
- **Density follows the keyform, not the silhouette.** Add rows
  where the deform gradient changes (where a lock bends, where
  the face turns), not uniformly. Vertex count of every Deform
  binding must equal its target mesh's vertex count — a mismatch
  is a structural defect, caught by census, never by eye.
- UVs span the part's own texture region; parts share an atlas
  page only when the target runtime packs one (INP carries one
  texture slot set per Part; the bench puppet uses per-part
  textures with two shared slots for the eye pairs [bench]).

## 3. Deformer hierarchy and pivot placement

- **Hierarchy is shallow and named:** Root → body chain and head
  chain; a **rotation node at the anatomical pivot** carries the
  head (in the bench: `HeadPivot` at the neck base, its children
  offset under `HeadGroup`) [bench]. In Inochi2D a node's rotation
  is about **its own origin** — the pivot is where you place the
  node, and the mesh `origin` is the part's recorded pivot. Both
  are recorded per part in the part manifest; a part whose pivot
  is not recorded cannot be re-posed by a later lane, only
  admired (weighted-mesh-puppet §2.6 states the same law).
- **Warp before rotation, local before global:** part-level Deform
  bindings (the warp) live on the parts; the rotation/translation
  bindings live on the pivot node above them. A head turn is then
  one pivot rotation + per-part deform parallax, never a
  whole-head texture slide.
- **One driver per motion.** Head motion, eye motion, and
  expression are separate mechanisms on separate nodes/params
  (the weighted-mesh face-carrier law, restated for this medium):
  a clip must be able to drive any one without touching the
  others.
- **Physics nodes hang under the node whose motion drives them**
  (§7) — placement is the input wiring.

## 4. Parameter design — extremes AND corners

A parameter is a contract: name, range, axis points, and a keyform
at **every** grid cell its bindings use.

1. **Ranges from the motion, not the tool default.** Head
  yaw/pitch ±30 (Cubism convention) or ±1 normalized — either is
  fine; mixing conventions inside one model is not. Scalar
  parameters (blink, mouth) are [0,1] with the action at 1.
2. **Keyforms at the extremes are the pose.** The centre keyform
  is the drawing; the extreme keyforms are where the drawing is
  *re-authored* — features drift toward the turn, the far side
  compresses, hair tips lead or lag. An extreme produced by
  scaling the centre is a slide, and reads as one.
3. **Corner combinations are authored, not interpolated.** For a
  2-axis parameter, the four corners (yaw×pitch) get their own
  posed keyforms. Runtimes interpolate *between* cells, so an
  un-authored corner is whatever bilinear composition invents —
  usually a diagonal pinch nobody drew. The bench gate measures
  this directly: a corner whose value equals the separable
  composition of its edge keyforms (deviation ≤ 1.0 at the centre
  vertex) **fails** as un-authored [bench]. In INP terms: every
  cell of every binding grid is `isSet`, corners included — an
  unset cell is a defect the census catches, not a default.
4. **Feature parameters ride the head parameters' logic:** eyes,
  mouth, and face deform under the same head parameter with
  *larger* amplitude than the face surface (features travel more
  than the surface they sit on — that difference is the parallax
  that sells the turn) [bench: features 0.20/0.14 vs face
  0.14/0.10 per degree].
5. **Blink is a deform, not a drawing swap**, on this route:
  eye-white and iris verts squash toward the eye centre under a
  [0,1] parameter (the spike's Midori proves the class on a
  production puppet [spike]; the bench authors it as vert squash
  to 0.92 of the centre distance [bench]). Closed-eye *drawings*
  belong to the part-set grammar, not here.
6. Parameter ids are a closed, named set (`Angle`, `EyeBlink`,
  `HairSway` in the bench). Torogao's ScalarParameter requirement
  is satisfied from census ranges on the Cubism side; on the
  Inochi2D side the INP `param` block *is* the surface — keep
  names stable, downstream clips address them by name/uuid.

## 5. Clipping masks and glue

- **Clipping:** a part that must be bounded by another's shape
  (iris by eye-white, a pattern by a garment) names its mask
  source explicitly: INP `masks: [{source, mode}]` with a
  `mask_threshold` on the clipped part. Draw the clipped part
  *oversize* (§1.2) and let the mask bound it — never draw it
  pre-clipped to the rest shape, or the first deform opens a
  rim gap. The bench gate probes both directions: iris visible
  inside the eye-white, iris alpha exactly 0 outside it [bench].
- **Glue (Cubism) / shared-deform (Inochi2D):** where two parts
  must stay joined across a seam while both deform (lip corners,
  hair-to-fringe), Cubism glues their edge verts; Inochi2D has no
  glue — the equivalent discipline is *matching deform values on
  the shared edge verts of both parts under the same parameter*,
  verified by the extremes sweep's seam probes. Name which shape
  a model uses; do not assume a Cubism glue survives translation.

## 6. Draw-order authoring

- Draw order is **authored data, not a by-product**: an ordered
  part table (back → front) recorded in the part manifest, and
  `zsort` values in the model that reproduce it. The bench gate
  checks the table mechanically (zsort monotonic along the
  manifest order) *and* by a rendered probe (at the hairline,
  HairFront's colour is what the composite shows over the Face)
  [bench]. One of the two alone is not evidence.
- Order by anatomy: back hair → neck/body → face base → features
  (eye whites, mouth) → irises above their whites → front hair →
  loose strands. A mask source must draw **before** the part it
  clips in evaluation order, whatever their visual order.
- G3 reminder: the Cubism census now carries draw order
  (closed at census level — §0). For an extracted model whose
  census validated, draw order arrives as extracted fact; only
  where validation failed and the field is recorded as unknown
  is it re-authored here, from the part anatomy — and then
  never presented as extracted fact.
- **Occlusion-evidence derivation (added 2026-12-07):** where
  an *assembled reference image* of the puppet exists, a
  second, measured witness is available beside the authored
  table and the rendered probe: pairwise occlusion evidence
  (in each overlap, the part whose colour matches the
  reference is on top), resolved as a topological sort by
  `puppet_draw_order_derive` (torogao registry, over
  `torogao-part-assembly`). Cyclic evidence refuses by name;
  indecisive pairs return as unresolved rather than silently
  ordered. Use it to *check* an authored order or to propose
  one where the field is unknown — the derivation is evidence
  with named gaps, never extracted fact. Mechanism adapted
  clean-room from the spine-animation-ai review (register in
  `~/workspace/spine-animation-ai-review-20261207/`); the
  Spine-class construction home is
  `local-weighted-mesh-puppet` §2A.

## 7. Physics authoring — pendulum input/output mapping

- A physics entry is a **mapping**: the motion of the node the
  physics node hangs under (input) → a pendulum/spring simulation
  → one named output parameter (output) → that parameter's Deform
  bindings on the parts it swings. All four links are authored
  and each is checkable: the bench gate resolves the output
  parameter uuid, requires it to be *consumed* by at least one
  binding, and requires model/map vocabulary and damping in
  range [bench].
- **INP shape** [spike][bench]: a `SimplePhysics` node with
  `param` = output parameter uuid, `model_type` (Pendulum /
  spring-pendulum class), `map_mode` (`AngleLength` — angle and
  length map to the output's axes), `length`, `frequency`,
  `angle_damping`, `length_damping`, `output_scale` (rad→deg
  57.29578 in the fixture dialect), under global `physics`
  (pixelsPerMeter, gravity). Midori carries 20 such nodes feeding
  ~20 `*:: Physics` parameters [spike].
- **Authoring numbers:** length and damping are tuned per part
  class — long locks swing slow and settle late, short strands
  fast. The output parameter's range must contain the mapped
  output at the driver's extreme swing; an output that saturates
  at the range edge reads as a hard stop, so size the range from
  the sim, not the other way round.
- **Proof shape:** physics is *time* behaviour — the spike's
  proof is two frames at one parameter value, 120 frames apart,
  differing by 20,732 px on Midori [spike]. A static render can
  never prove physics; the bench's own contribution is the
  wiring census plus a reference-pendulum integration showing
  the authored constants are bounded, oscillatory, and settling
  [bench]. Runtime physics on a new puppet is proven the spike's
  way or not at all.

## 8. Packaging QA — exp3 / motion / INP

- **Inochi2D package:** one `.inx`/`.inp` — puppet JSON + TEX_SECT
  textures in a `TRNSRTS` container. QA: the file re-parses under
  an independent reader (the bench uses the spike's `census.py`:
  node/param counts must match the manifest), the build is
  **deterministic** (twin build byte-identical, sha256 recorded),
  and a one-byte tamper must change the hash / break the parse —
  a package whose integrity check cannot refuse is not packaged,
  it is merely written [bench].
- **Animations in-file:** INP `animations` lanes address
  parameters by uuid; every lane's keyframes must sit inside the
  parameter's range and the animation's length (bench census
  checks both) [bench]. Expression/motion clips proper are
  torogao-motion-clip/2 at the clip layer.
- **Cubism side (study data only):** `.exp3.json` expressions and
  `.motion3.json` motions are *data* the fathom census reads; a
  creation hand-off lists them as expression/motion *definitions
  to re-author natively*; the geometry and draw order they need
  come from the census, which carries both since G3 closed
  (§0) — subject to the corpus caveat recorded there. Never
  present a repackaged exp3 as an authored Inochi2D expression.
- **Known runtime debits, stated so packaging can route around
  them** [spike]: inox2d parses but **ignores Opacity bindings**
  (a puppet keying visibility through opacity will misrender),
  and skips parameters whose value is exactly (0,0). Both are
  vendored-fork fixes in the adoption plan; until they land, do
  not author opacity-keyed part visibility on this route — use
  part-set swaps (weighted-mesh grammar) or deform-driven
  equivalents. INP2 (Inochi2D 0.9's binary format) is not yet
  spoken by the Rust routes: author and ship INP1.

## 9. Gates

Run per puppet, mechanically, with a planted control per gate —
a clean result without its control in the same session is
UNVERIFIED, not PASS (estate verifier clause). The bench (§10)
is the worked instance of every gate below.

- **Construction census:** part inventory == manifest; every part
  has a recorded pivot (mesh origin == manifest), a valid texture
  slot, mesh density of its class (warp ≥ 3×3 grid, rigid ≥
  quad); every binding resolves to an existing node; every Deform
  binding's vertex count == its mesh's; animation lanes resolve
  and stay in range.
- **Keyform completeness:** every binding grid fully set over its
  axis points — extremes and corners, no unset cells.
- **Corner authorship:** for each 2-axis deform, corner values
  deviate from the separable composition of the edge keyforms
  (> 1.0 at the centre vertex, bench calibration) — corners were
  posed, not composed.
- **Parameter-extremes sweep (the assembly gate):** the assembled
  puppet rendered at every parameter extreme and corner pair;
  seam probes (hairline, neck, every authored seam) covered at
  every pose; motion diffs prove the bindings are alive (corner
  vs rest, blink, physics-output extremes each move real pixels).
  A gap at an extreme is cured in the part's drawing
  (completion/margin, §1.2), never by narrowing the range.
- **Draw order:** zsort table monotonic along the manifest's
  back→front order + rendered probes at named overlaps.
- **Clipping:** clipped part visible inside its source, alpha 0
  outside it — probed on the part's own layer, not the composite
  (the composite is covered by whatever lies beneath and cannot
  see clipping).
- **Physics wiring + regime:** output parameter resolves and is
  consumed; vocabulary/damping in range; reference integration
  of the authored constants is bounded, oscillatory, settling.
- **Packaging:** independent re-parse with matching counts;
  twin-build determinism; tamper refusal.

## 10. The bench

`~/workspace/extraction-creation-skills-20261206/c1-bench/` —
`author.py` builds an 11-part puppet (Body, HairBack, Neck, Face,
two eye whites, two mask-clipped irises, Mouth, HairFront,
physics-driven Strand) exactly per §§1–8: parts drawn complete
under overlaps, grid meshes on the warp parts, `HeadPivot`
rotation node at the neck base, `Angle` (vec2, authored corners),
`EyeBlink`, `HairSway` from a `SimplePhysics` pendulum, two
in-file animations, packaged as a deterministic INP1 `.inx`.
`render.py` is a bench evaluator (bilinear binding interpolation,
triangulated texture warp, zsort compositing, mask clipping) —
a gate instrument, not a runtime. `check.py` runs §9's gates
plus eight planted controls.

**Results (2026-12-06):** all seven gates PASS on the clean
puppet; all eight controls TRIPPED (incomplete-underlap face,
unset corner keyform, dangling binding, separable-composed
corners, swapped draw order, removed clipping mask, dangling
physics output, one-byte package tamper). Numbers in
`c1-bench/RESULTS.md`; renders in `c1-bench/renders/`
(rest, blink, sway pair, 3×3 extremes sheet).

**HELD-UNTESTED, named, never faked:** Inochi Creator GUI
authoring (the procedure above is editor-shaped but was executed
as data; a Creator round-trip of the bench puppet is an Owner/GUI
act); inox2d runtime rendering of the bench `.inx` (no cargo on
the bench VM; the format class's runtime proof is the spike's,
on primo); Cubism Editor anything (study-only stance); the
Owner's-eye read of the extremes sheet (the sheet is a
construction-class artefact; quality language waits for his eye).

## 11. Discriminators — do / don't

- **Don't** author a puppet from a Cubism census alone: the
  census gives parameters, part names, and — since G3 closed
  (§0) — geometry and draw order, but it is still census data,
  not an authored puppet. Census informs; §§1–6 author.
- **Don't** narrow a parameter range to hide a seam gap found by
  the sweep. The gap is in the drawing (§1.2); the range is the
  contract (§4.1).
- **Don't** key part visibility through opacity bindings on the
  inox2d route today (§8 debits). Swap part-sets or deform.
- **Don't** confuse with `local-weighted-mesh-puppet`: that
  grammar skins parts to *bones* and swaps face part-sets; this
  one deforms drawn parts with *parameters and deformers*. A
  character may need either; the construction records are not
  interchangeable, and its §2.6 crosswalk + §8 sweep are the
  shared border.
- **Don't** claim a physics setup works from a still. Time
  behaviour is proven in time (§7) or recorded HELD-UNTESTED.
