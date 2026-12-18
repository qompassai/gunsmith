---
name: local-blender-authoring-loop
description: "Drive one character artefact through the estate's Blender pipeline end to end: intake census of the mesh, the producing lane's correction applied by hash, measured joints and deterministic capsule-field weights, a rotation-from-rest battery on a trustworthy harness, studio QA renders (Cycles CPU / F3D routes), export census, and a bounded iteration loop that STOPS at the identity/eye gate — the loop never self-approves. Use when taking a TRELLIS or sculpted character mesh to a gated, rigged candidate in Blender, or when running the Prima-proven authoring loop on a new character artefact."
metadata:
  category: scene-3d
  content_label: sfw
---

# Blender Authoring Loop — one agent-driven flow from mesh to gated candidate

Wire the estate's separately-commissioned stages — TRELLIS mesh, the
head-pose correction of record, the scripted-rig discipline
(`local-blender-rigify`), the face-plausibility gate — into ONE loop that
drives Blender headlessly end to end, iterates against its own renders
under deterministic gates, and **stops at the identity/eye gate**. The
loop never self-approves; the Owner's eye is the final verdict.

Proven by the Prima bust proof run, 2026-12-16 (lane of record: hatch
`~/workspace/blender-authoring-loop-20261216/`, RECORD + RUNBOOK there;
driver scripts in its `driver/`).

## The loop

1. **Intake census decides scope.** Hash-verify the input GLB against its
   producing lane's record; census counts/layout; test what the artefact
   actually is (the proof artefact was a bust on a base slab — no limbs —
   so the skeleton was the axial chain, not a humanoid). Never rig anatomy
   the artefact doesn't have.
2. **Correction by the record, gated by hash.** Apply the producing lane's
   correction transform verbatim (script copied, hash-checked); the
   derived position + index sha256 must equal the lane's record exactly.
3. **Measured joints, deterministic weights.** Bone positions from
   per-band mesh centroids anchored to the correction's landmarks.
   Weights: segment-proximity capsule field (inverse-square), an absolute
   floor (raw < 2.0 → 0 — kills far-field smear the relative cutoff alone
   leaves on wide bases), 1%-of-max relative cutoff, top-4, renormalised.
   Census gate: zero zero-weight verts, mass on every bone.
4. **Reproduce the gate instrument before trusting it.** Any face/pose
   gate borrowed from another lane must first reproduce that lane's
   recorded value on the UNMODIFIED artefact (the ray-grid face gate:
   12.93° vs 13.1° of record) — spatial windows are not material-tracked
   under weighted transforms, so an unvalidated instrument convicts the
   wrong thing.
5. **Build in Blender from the arrays, not the importer.** The glTF
   importer drops unreferenced positions and remaps vertices; external
   weights then misalign silently. Construct the mesh from the GLB
   buffers (foreach_set) so vertex order == accessor order. Assign
   weights by quantised scalar levels (VertexGroup.add takes a scalar;
   1024 levels). Roll-align each bone by measured grid search and report
   deviation against the geometric floor for its direction, not against 0.
6. **Battery with a trustworthy harness.** Rotation-from-rest poses read
   back on the evaluated mesh (rigid-fit residual on the top-weight
   sample; cross-talk on the others). Set poses absolutely; **reset via
   `matrix_basis = Identity`** — resetting via `pb.matrix =
   bone.matrix_local` in a loop plants compensating bases in child bones
   (the setter reads stale parent matrices) and manufactures false
   convictions. When a battery number looks wrong, best-fit the actual
   rotation from the evaluated sample before believing either side
   (diag_pose pattern).
7. **Render and read.** QA frames in the studio of record (clay,
   Cycles CPU); face-plausibility checklist on crops at viewing size and
   ≥6× (untextured artefact: the clay pass is the only pass — say so);
   export census on the skinned GLB (joint names, row sums == 1, zero
   zero-weight rows — the neutral_bone trap).
8. **VRM is a measured attempt, not a promise.** Two stacked gaps, both
   named in the proof record: the VRM add-on 4.2.2 manifest caps Blender
   ≤ 5.2.0 (estate Blender is 5.3.0; a seat-local copy with the cap
   relaxed enables and registers — proven), and VRM 1.0 requires 15
   humanoid bones including arms and legs, which a bust does not have
   (the estate writer torogao-vrm enforces the same completeness and
   additionally needs a governed permission profile). Never fake limb
   bones into empty space to satisfy an exporter.
9. **Bounded iteration, kept evidence.** ≤ 3 rounds; a round runs only on
   a named conviction with a named knob. Every round's frames, battery,
   rolls, weights stay in the lane home; superseded measurements are
   struck through in the record with their corrections.

## Retopology sub-loop — plan, region build, independent critic (QuadLoom fold-in)

When the intake artefact's topology cannot deform — sculpt, scan, or
generated meshes whose edge flow ignores anatomy — retopology runs as a
sub-loop inside step 1–2 above, before any rigging. It is folded in here
rather than standing alone because its output is exactly this loop's
intake problem (a mesh the capsule-field weights and bend battery can
trust), its bench is the same Blender, and its gate shape (plan, bounded
rounds, independent review, stop at a human verdict) is this loop's own.

**Provenance.** Adapted clean-room from AidenZhao/QuadLoom
(github.com/AidenZhao/QuadLoom, MIT, © 2026 QuadLoom contributors; seat
read 2026-12-16, LICENSE verified MIT from the seat's own file). Method
only: no upstream tooling, CLI, or role text is carried, and its
no-auto-remesher law is restated below as an estate rule for this
sub-loop, not imported as a dependency.

1. **Plan before building.** From renders of the source mesh, write the
   edge-flow plan first: the defining loops of the key features (rings
   around eyes and mouth, loops around shoulders, elbows, knees and
   other joints, contours along muscle flow, rings around tube-like
   parts), where the poles go and why, a density level per region with
   its reason, and an ordered build-step list. Positions are described
   in words by landmarks, never as image coordinates — the builder
   locates each loop on its own renders. Any flow overlay drawn on a
   render is a reference for flow only, never a source of coordinates.
   Vertex counts per step are chosen to stay bridgeable (equal) and
   fillable (even; multiples of four keep options open). A
   mirror-symmetric subject is planned for one half and mirrored at the
   end.
2. **Build one region per round, one element per step.** A round builds
   exactly one region of the plan, in the plan's order, starting from
   that region's defining loops and growing outward — never two regions,
   never "the rest of the body". Each editing step places one element
   (one ring, contour, loop, or strip; one extrude of a few rows; one
   bridge; one fill) and the result is looked at before the next step.
   Coverage is the finish line of the whole sub-loop, not the target of
   a round. Autosave after every edit makes the build resumable and any
   round rollback-able.
3. **No auto-retopology in this sub-loop.** No automatic remesher, voxel
   or quad remesh, or shrinkwrapped remesh copy produces the shipped
   topology — not directly, and not through a scripting back door.
   Scripting is for inspection and small local fixes (a few vertices, an
   edge rotation), never for placing rings, bridges, caps, or regions.
   The source mesh itself is never edited.
4. **Independent critic plus a metric gate, every round.** The reviewer
   of a round is not its builder: a fresh reviewer (a separate agent
   pass, or the same agent re-reading the round's renders and build log
   as a distinct step, listing issues before deciding) judges the round
   against the plan, and a metric gate checked in code decides alongside
   it — a round is accepted only when **both** pass, and the gate cannot
   be argued away. Gate thresholds (upstream calibration, re-proven on
   first estate use): coverage ≥ 0.97, quad ratio ≥ 0.97, pole ratio
   ≤ 0.10, maximum relative surface deviation ≤ 0.015, zero non-manifold
   edges, open chains no worse than the source's own. Once coverage
   passes, the two-way shape match also gates: relative Chamfer
   ≤ 0.005, relative Hausdorff-95 ≤ 0.01, normal consistency ≥ 0.85 —
   with the worst local patches named by view and position, split into
   "the retopo leaves the surface" vs "form the retopo does not reach".
5. **Process is judged before geometry.** The critic reads the round's
   build log first: a step that placed a large patch, a uniform grid
   laid over a region ignoring the plan's loops, a round touching more
   than one region, or coverage-chasing ahead of the plan's order is a
   high-severity failure whose cure is rollback to the previous round's
   checkpoint and an element-by-element rebuild. A small, well-built
   region beats a large paved area, every time. Per-step size is capped
   in code (a step adding more than ~4% of the face budget, or a script
   step adding more than a couple of faces, is a recorded rule
   violation the critic sees).
6. **Deformation readiness is the point.** Loops land where the mesh
   must bend: concentric loops in deformation areas, poles few and in
   low-deformation spots, no spirals, zig-zags, folds, or density jumps.
   The critic names each shape-match patch well above the median as an
   issue with a concrete fix, and its verdict — score, issues sorted by
   severity, the one region to build next — becomes the next round's
   task. A verdict nobody reviewed is never written: if no review is
   possible, the round records a gate-only, not-passed verdict.
7. **Export closes the sub-loop in all exits** — accepted, rounds
   exhausted, or stopped early: the retopologised mesh plus a result
   record (rounds used, accepted or not, score, face count, coverage,
   shape-match and quad/pole numbers, the last round's renders) hands
   back to step 2 of the main loop. Mesh-level repair QA beyond this
   sub-loop's scope lives in `local-mesh-trial-repair-qa`.

## Hard rules

- Official Blender build only (`/opt/Blender/bin/blender` on primo) —
  the IK rule. Headless, bounded, output captured; a traceback fails the
  run even if a file was written.
- Render routing (2026-12-16 GPU wedges): QA/verdict frames come from
  the default routes — F3D (`local-f3d-verdict-render`) or Cycles on
  CPU, as step 7 does — never from a GPU by habit. Blender GPU
  rendering (Eevee, Cycles CUDA/OptiX) is a named exception in the
  lane brief ([BLOCK: GPU-RENDER-ROUTING]): brokered on the matching
  GPU class, one job per card, device pinned in-job per
  `local-frame-exact-capture`'s pinning section, and never on GPU0
  (the desktop 4070). Before any Blender job while a wedge is live,
  check the broker's wedged markers — Blender initialises its Vulkan
  backend at start-up, and on 2026-12-16 a Cycles-CPU job hung at
  start-up on the wedged driver. Evidence: hatch
  `~/workspace/gpu-wedge-cure-20261216/RECORD.md`.
- Heavy stages run brokered and detached on primo; scripts move
  hatch↔primo as base64 over the ssh wrapper, sha256-verified both sides.
- Identity lock (Step 0) is checked by comparison against the keeper
  portrait with named observations — and the loop STOPS there. Presenting
  the candidate is the deliverable; approving it is the Owner's.
