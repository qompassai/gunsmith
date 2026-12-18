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
origin_lane: extraction-creation-skills
content_label: sfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated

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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-cubism-inochi2d-authoring/SKILL.md (~5649 est. tokens)
