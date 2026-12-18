# Native mapping — weighted-mesh puppet grammar onto estate tooling

Companion to SKILL.md. Each Elven Watcher mechanism, its estate
expression, and its transfer status. Statuses: **FULL** (the
grammar transfers; values are re-authored in native units),
**ADAPTED** (the grammar transfers onto a different mechanism),
**PARTIAL** (part transfers, part does not — the gap is named),
**NO TRANSFER** (named, with the reason).

## Built 2026-11-29 — weighted-mesh puppet build

Dated note (2026-11-29): the weighted-mesh puppet build (Lanes A+B)
landed on torogao branch `pax/weighted-mesh-puppet-20261129`
(tip `7947c33`; Lane A tip `9ddd98e`). **No push, no merge —
landing remains an Owner ruling.** Rows 2, 4, and 5 and gap
note A below were updated on 2026-11-29 to the built reality;
earlier wording that described `torogao-rig` as having "no bone
solver and no attachment system" is superseded by this section
and those updates. Programme record:
`~/workspace/weighted-mesh-puppet-20261129/SPEC.md` and
`~/workspace/weighted-mesh-puppet-20261129/BUILD-LOG.md`.

Native targets, as they exist in the tree:

- **Puppet route — `torogao-rig`:** `load_inp(bytes) -> Puppet`
  over INP/.inx models; `model::Param { name, min: Vec2, max:
  Vec2, defaults: Vec2 }` (2-axis parameters); `eval::Evaluator`
  (`set_param`, `begin_frame`/`end_frame`); `render_frame`
  measurement-grade CPU rasterizer. The puppet is
  *parameter-deformed* and, since the 2026-11-29 build,
  also bone-weighted where a skinning declaration is present:
  bones are ordinary nodes in the existing tree, FK is the
  existing absolute-transform accumulation, two-bone IK is the
  existing G1 constraint pass, weighted skinning is the
  `ai.qompass.torogao.skinning` v1 extension, and part-set
  collections over swap groups are the
  `ai.qompass.torogao.part-sets` v1 extension (see rows 2, 4,
  and 5 and gap note A).
- **`torogao-motion-clip/2`:** `{format, name, rate:{num,den},
  range, loop, rig:<hierarchy hash>, freeze, op_log, channels}`;
  a channel is `{target:{kind:"joint"|"parameter", name,
  property:"rotation"|"translation"|"value"}, keys:[{frame,
  interp:"step"|"linear"|"cubic", value, in/out tangents}]}`.
  Integer frames; Hermite tangents at freeze.
- **`torogao-facecurves/1`:** `{format, fps, frame_count,
  provenance, channels:[{name, kind:"blendshape", values:
  [per-frame scalars]}]}` — continuous face weights, one scalar
  per frame per channel.

## Mechanism by mechanism

| # | Elven Watcher mechanism [EW] | Estate expression | Status |
|---|---|---|---|
| 1 | Mesh-per-piece construction; piece granularity = animation vocabulary | INP parts as the census units; a part that must move gets its own mesh + parameter bindings at model build | ADAPTED — granularity doctrine transfers verbatim; the deformation mechanism underneath differs (parameter deformers, not bone weights) |
| 2 | Bone-weighted skinning, 12 IK + 20 transform constraints | Built 2026-11-29: bones are ordinary nodes in the existing tree — there is no parallel skeleton type. FK = the existing absolute-transform accumulation over the node tree. Two-bone IK = the existing G1 constraint pass (`Constraint::Ik`, with `Constraint::Ride`), applied post-transform, so ride/IK move skinned vertices. Weighted skinning now exists as the skinning extension (`skin.rs`; `BoneWeight` / `PartSkin` / `SkinDecl`; `Puppet.skin`; EXT_SECT `ai.qompass.torogao.skinning` v1 import with typed TRG-EXT refusals). Bind pose is captured at `Evaluator::new` (rest evaluation at defaults, post-constraint, no physics); skinned world vertices are `Σ w·(abs·inv_bind)·(v+deform)`, computed post-constraint, with the part node's own transform not applied to skinned parts (verts are authored in model/bind space; the node still carries draw order, visibility, and drawable state). Global cycle rule enforced at import: a declared bone may not be any skinned part's node or a descendant of any skinned part. Gates: Lane A 137/137 tests (baseline 99 + 38 new), clippy/fmt clean; FK, 50/50 blend, and IK-drives-skin gates passed against hand-computed values | BUILT (mechanism) — formerly NO TRANSFER (mechanism); the built solver surface is node-tree FK + G1 two-bone IK, not Spine's full 12 IK + 20 transform-constraint set, whose broader constraint grammar remains re-authored where needed |
| 3 | One 4096² atlas page; region name = part name | One texture set per INP model; part names are the census keys in the trial viewer's channel census | ADAPTED — discipline transfers, page geometry is Spine's, not ours |
| 4 | Face part-sets (6) over a shared base; per-set extras (blush, tear, eyeball pieces) | Built 2026-11-29: all variant parts are pre-authored in the model, and a part-set is now a first-class built shape — `PartSet` / `PartSetCollection` (`Puppet.part_sets`; EXT_SECT `ai.qompass.torogao.part-sets` v1) over swap groups. A collection claims swap groups and its sets are complete configurations of those claimed groups: completeness is enforced at import (a partial set is refused), and claimed groups are driven by the collection, with swap groups' own `selected_member` semantics reused for the collection selector. Continuous features (eye openness, mouth) additionally ride facecurves/1 channels | BUILT — formerly PARTIAL; see gap note A (closed at the mechanism level 2026-11-29) |
| 5 | Attachment swap at a timeline point (reaction face at t=0) | Built 2026-11-29: the built mechanism is a stepped collection selector — a `torogao-motion-clip/2`-shaped parameter channel with `interp:"step"` at frame 0 drives the part-set collection's selector, and the swap is now a true visibility swap of pre-authored parts: the evaluator enforces exactly-one-visible per swap group, and selecting a group's declared empty member makes that part absent | BUILT — formerly ADAPTED; timing transfers exactly and the swap itself is now a true visibility swap, not a collapse/fade of a fixed part (gap note A) |
| 6 | Idle bob: ±2–2.5° rotations distributed across the body chain, 2 s commensurate cycle | Clip/2 parameter channels (puppet route) or joint rotation channels (GLB route), keyed at integer frames at the clip's declared rate; amplitudes re-authored per part-group | FULL (grammar) |
| 7 | Breathing: per-bone scaleY chain, phase-offset (0.938 / 1.030→0.922) | Parameter channels for the torso part-groups, phase offset expressed as key placement | FULL (grammar) |
| 8 | Head sway on a dedicated `face_center` bone (≈153 u ≈ 4.4% width) | A 2-axis parameter (`Param` is Vec2) on the head part-group; x/y sway is the parameter's two components | FULL (grammar) — the 2-axis parameter is a natural fit |
| 9 | Blink: baked scale pulse on eye bones (→0.002 in ~0.3 s), long idle only | Eye-openness parameter channel keyed as a pulse in the long-idle clip; or a facecurves/1 channel dipping to ~0 at the same frames | FULL (grammar + doctrine) |
| 10 | Reactions: 5 named 4 s animations, face swap at t=0, idle body cycle underneath, hand swap + eye shaping as extras | One clip/2 document per reaction, named by dialogue intent; the body-cycle channel block is shared with the idle (copied with provenance in the op log); extras are their own channels | FULL (construction) |
| 11 | Selection by animation name from game code | Host game selects clip documents by name; the name set is closed and content-owned | FULL |
| 12 | Spine .skel/.atlas formats; Spine runtime + editor | Nothing. Proprietary licence (Esoteric Software); estate formats are native; shipped animation is code (D-1397) | NO TRANSFER — named non-adoption |
| 13 | Float-second keyframes, Bézier curve data | Integer frames at a rational rate; Bézier→Hermite is an exact family conversion where a converter exists (Route B), but Spine data is never imported — values are re-authored and frozen | NO TRANSFER (as data) |

## Gap note A — part-set swapping: gap CLOSED at the mechanism level (2026-11-29)

**Correction dated 2026-11-29 (Rule 13 — the earlier text is
corrected here, not silently rewritten away):** this note
originally stated that `torogao-rig` deforms a fixed part set —
a part not in the model could not be swapped in, and a part in
the model could not truly vanish, only be collapsed or faded by
its parameter bindings — and that the cost of the adaptation was
that "a collapsed part is a rendering cost a true attachment
swap does not pay." That cost claim and the collapse mechanism
are **superseded by the 2026-11-29 build**: the swap is a true
visibility swap now, so a collapsed part is no longer the
mechanism. The gap is **CLOSED at the mechanism level** by the
part-sets extension.

Spine's attachment system can make a mesh exist or not exist
per keyframe, and can exchange one drawn mesh for another
(seven hand variants; a tear piece that is simply *there* in
face06 and absent elsewhere). The built estate mechanism
(2026-11-29, Lane A) is: **pre-authored variants + part-set
collections over swap groups** — `PartSet` / `PartSetCollection`
(`Puppet.part_sets`, EXT_SECT `ai.qompass.torogao.part-sets` v1).
A collection claims swap groups; every set in the collection
must select every claimed group (completeness enforced at
import, partial sets refused); claimed groups are driven by
the collection, reusing swap groups' own `selected_member`
semantics for the stepped collection selector; the evaluator
enforces exactly-one-visible per group, and a set may select a
group's declared empty member so the part is genuinely absent.

What the built mechanism costs, stated plainly:

- **Model size grows with variants.** Every variant part is
  pre-authored and present in the model; there is no runtime
  drawing or generation of parts. This cost remains true.
- **Parts are pre-authored.** A reaction can only swap in a
  part that exists in the bind pose (SKILL.md §2.5 doctrine,
  unchanged).

What remains true beyond the mechanism: a first-class part-set
channel kind in the `torogao-motion-clip/2` format (as opposed
to driving the collection selector through a stepped parameter
channel in the /2 channel shape) remains an Owner format
decision — the proof clips are proof-harness documents in the
/2 channel shape, not /2 freezes, and the /2 toolchain is
unmerged. That is a format/toolchain remainder, not a
mechanism gap in `torogao-rig`.

## What did not transfer, collected

Updated 2026-11-29 for the build above; items 1 and 2 are no
longer in this list as originally written.

1. **IK / transform-constraint solving** — *superseded
   2026-11-29:* node-tree FK + the G1 two-bone IK constraint
   pass now evaluate at runtime and drive weighted skinning
   (row 2). Spine's broader transform-constraint grammar
   beyond the G1 pass remains re-authored where needed.
2. **True attachment exchange** — *superseded 2026-11-29:*
   built as pre-authored variants + part-set collections over
   swap groups, a true visibility swap with
   exactly-one-visible enforced by the evaluator; costs and
   remainders named (row 5, gap note A).
3. **Spine formats, runtime, and editor** — proprietary;
   named non-adoption (row 12).
4. **Float-second Bézier timeline data** — never imported;
   grammar re-authored in integer frames (row 13).
