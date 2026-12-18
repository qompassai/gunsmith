# HEADHACK-METHOD — the seam method as evidenced in the recovered tutorial

**Status: method of record for separation, fitting, and weighting**
(the three steps SKILL.md §5 previously marked "awaiting
HEADHACK-METHOD.md"). Landed 2026-11-08 per D-1088 (Night School
adoption repair), from Night School Plan 28's gated distillation.

**Evidence base.** The recovered full tutorial, D-609 (archive item
`videoplayback_20250817_2121`, ~6,224 s; Anime Nyan, Blender 3.0.0;
Genesis 8 body + Dead by Daylight donor head), read by Night School
Plan 28 (2026-11-06): OBSERVATION.md (frames + transcript windows),
TECHNIQUE.md (claim-numbered comparison C-01…C-12 against estate
fleet practice), PASS3-REBUILD.md (both joins rebuilt and measured —
headhack_both.blend; flexion 45.0°, extension 30.0°, yaw 50.0°,
lateral 27.0°), PASS4-APPLICATION.md (gate: PASS; practice CONFIRMED
in core, amended in three particulars). Source tree:
`~/workspace/night-school-20261105/repo/results/plan-28-headhack-models/`
and `runs/plan-28/`. This document is the evidenced procedure for
the seam steps only; it is not a full transcript synthesis, and the
rest of SKILL.md keeps its own evidence labels.

## The source's procedure (theirs, step by step)

1. **Recipient prep.** Delete the body's head faces above a
   hand-chosen ring, in wireframe, point by point. The cut line is
   uneven as made and is evened by hand over the following steps —
   an uneven cut propagates into every later step.
2. **Donor prep (C-01).** The donor neck is left deliberately
   LONGER than the body cut (back higher than front), so each ring
   point has less distance to travel at correspondence. Interior
   stump geometry rides along inside the body (inert dead geometry
   at the seam).
3. **Correspondence (C-02, C-03).** By hand, per point: select a
   body ring point, shift-select the donor point, Snap Selection
   to Active; ~24–33 points, symmetric. Ring parity is repaired as
   needed by deleting points, F-fills, and knife midpoints. Each
   ring point is dragged the full radial mismatch (5.12 mm max on
   the Plan 28 pair) — the mismatch is absorbed as local stretch
   in the ring band. Donor proportions stay exact.
4. **Object join (C-04).** Ctrl+J, head first / body second (the
   active object — the body — gives name, materials, UVs).
   **Precondition: UV-map names must match before the join.** The
   tutorial shows the failure when they do not: textures gone
   until the maps are renamed and the join redone.
5. **Weld.** Merge by Distance on the coincident ring (33 verts
   merged on the tutorial pair, at the operator default distance).
   The seam is a weld in both the source method and estate
   practice; the methods differ in where correspondence comes
   from (step 3) and where the weight field comes from (step 8).
6. **Seating.** G/GY tucks plus proportional editing until the
   seam "looks semi-decent" by eye. Eye-only acceptance; a bad
   tuck survives as a shading seam.
7. **Colour seam (C-06).** Texture space, not geometry:
   Photoshop-recolour the *body* maps toward the donor, plus a
   painted vertex-colour mask at the neck for the shader blend.
   Hours per graft; the mask edge is a painted gradient — soft and
   forgiving. (Estate fleet construction removes this class by
   building head and body from one palette; for a foreign donor
   with its own texture, the estate has no equivalent step — a
   named gap, not a solved problem.)
8. **Weights — provenance (C-07).** The donor's own field,
   renamed: donor vertex groups renamed onto body bone names one
   at a time (`joint head 01` → `head`, jaw → `lower jaw`, neck →
   `neck-1-twk`), each rename pose-checked. The field was authored
   for a different skeleton's proportions; where donor and body
   blend zones disagree, the seam inherits the disagreement —
   which is why step 9 exists.
9. **Weights — seam repair (C-08).** Smooth ×3 on the neck group,
   then hand touch-ups at weight 0.1–0.2 with X-symmetry, copying
   the original body's painting by eye. The loop is: pose → find
   the crease ("cracking") → repaint → re-pose. This repair loop
   is the method's conscience; it catches real creases one pose
   at a time.
10. **Armature (C-09, C-10).** Manual fusion: Ctrl+J the two
    skeletons; reparent the donor head chain to the body `head`
    bone; delete the redundant donor bones. (The author's
    Fuse-Skeletons add-on is installed and listed in the tutorial
    but never operated on screen.) **Known failure class — stray
    bones:** the tutorial's own final bug is a leftover donor
    torso bone (`joint_torso_C_01`, plus clavicles) destroying
    neck deformation until deleted. Any fusion route, manual or
    add-on, needs the post-fusion stray-bone sweep SKILL.md step 3
    now names.
11. **Face / jaw / eyes (C-11).** Donor face bones ride the
    fusion; body face bones are repositioned into the donor head
    in armature Edit Mode. The distributed end state is the
    "Finished Blender File (with Fixed Face, jaw and eye bones)"
    — the fixed state, not the raw fusion, is the deliverable.
    This agrees with SKILL.md step 4: the face fix is separate
    named work after fusion.

## The priced correspondence choice (C-12)

Ring correspondence can be had two ways, and the choice is made
per graft, not by habit (measured by Plan 28 Pass 3 on the same
donor pair):

| | Global scale (estate default) | Snap-to-active (source) |
|---|---|---|
| Donor proportions | Resized (−8.6% XY / −8.9% here) — a quiet identity change | Exact |
| Ring mismatch absorbed as | Uniform size change; residual snap ≤ 0.45 mm | Local stretch in the ring band (5.12 mm max point travel) |
| Weld strain at flexion | Baseline (template field) | ~88× the estate's |
| Kink location | Distributed | Concentrated at/above the weld |
| Shading normal-step excursion | 8–11° | 36–39° |

Snap correspondence is the right call when the donor head's
identity *is* the product. On the identity/proportions failure
class, the source method wins plainly (C-12).

## What the estate does NOT adopt from the source

- Hand-painting seam weights by eye as a *primary* mechanism
  where a template field exists (non-reproducible, unmeasurable).
  The C-08 pose-check crease hunt IS adopted — as a named check
  inside the fix pass (SKILL.md step 4), estate-gated.
- Texture-recolour as a seam strategy for fleet work (the fleet's
  single-palette construction removes the problem instead of
  solving it per graft).
