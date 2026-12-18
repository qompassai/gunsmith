---
name: local-mesh-trial-repair-qa
description: "Give an STL or 3MF file a fail-closed repairability verdict before any print or use decision: a full defect census (degenerate/duplicate faces, boundary edges, holes, non-manifold edges and vertices, winding conflicts, inside-out shells, stored-normal mismatches, self-intersections) plus a four-way verdict — ok / repairable / partly_repairable / needs_manual_review — derived from an in-memory trial repair that never touches the original. A gated repair step writes a new binary STL only for ok/repairable verdicts and refuses to overwrite its input. Stdlib-only Python, fully local. Use when an STL/3MF surfaces in an intake, a download, or a print side path and someone must decide whether it is sound, fixable, or manual-review material. NOT for rigged game assets or .blend bodies — those stay with the Blender checker-report/1 and A10.1/A10.2 route."
metadata:
  content_label: sfw
---

# Mesh Trial-Repair QA — STL/3MF intake verdicts

## Purpose

One job: decide what an STL/3MF file *is* before anyone prints it,
converts it, or builds on it — with counted evidence, not a vibe. Print
formats arrive with no provenance and no scene structure; the defects
that matter (a holed shell, a fin welded onto an edge, an inside-out
body) are all *valid files* that slicers and converters accept silently.

The discipline is MeshMend's (Keith-CY/meshmend-mcp, MIT — see
`references/UPSTREAM.md`), ported 2026-11-27 per the estate's MCP
Registry mesh review: **trial-repair the mesh in memory, census the
copy again, and let the verdict be whatever the repaired copy actually
achieves.** The server itself is not adopted; this skill is the estate
implementation (stdlib-only Python, `scripts/meshcheck.py`), in the
checker-report/1 spirit: fixed-format reports, byte-stable for the same
artifact, no timestamps, no absolute paths.

## Scope — where this verdict plugs in, and where it does not

- **This skill decides print-format intake only**: loose `.stl` /
  `.3mf` files surfacing in game-intake sweeps, Strobe trial drops,
  downloads, or 3D-print side paths. Its verdict gates a print/use
  decision and the gated repair write below.
- **Rigged game assets are NOT this skill's.** FBX/GLB/OBJ models with
  armatures, shape keys, or UVs stay with the Blender headless route
  (strobe-asset-intake step 3) and the canonical-base gates A10.1
  (bend battery) / A10.2 (export census). A trial-repair verdict on a
  rigged asset would say nothing about the things that make it shippable.
- **`.blend` bodies are NOT this skill's.** Manifold / min-wall /
  overhang QA for `.blend` artifacts belongs to the Blender connector's
  checker-report/1 doctrine, in mm, byte-stable. MeshMend's ground was
  exactly the formats that checker never sees.
- A verdict never upgrades a license ceiling. Provenance screening
  (strobe-asset-intake steps 1–2, game-intake's BASEDKICK rule) runs
  first and governs what may ship; this skill only states whether the
  geometry is sound.

## The verdict vocabulary (MeshMend's four, plus the fail-closed fifth)

| Verdict | Meaning |
|---|---|
| `ok` | Census is clean: zero defects in every class, watertight, self-intersections measured at zero. |
| `repairable` | Defects exist, and the in-memory trial repair resolves **all** of them — the re-censused copy is defect-free and watertight. |
| `partly_repairable` | The trial repair strictly reduces the defect total but does not clear it. The report shows both totals. |
| `needs_manual_review` | The trial repair fixes nothing (defect total unchanged): the defects are outside the conservative repair set — non-manifold geometry, self-intersections, uncappable holes. A human (or the Blender bench) decides. |
| `unreadable` | **Fail-closed.** Unparseable, truncated, unsupported format, or over limits. Always carries a typed `reason` (`truncated_or_corrupt_binary_stl`, `not_stl`, `not_3mf`, `unsupported_format`, `over_size_limit`, `over_triangle_limit`, …). Exit code 3. Never a pass, never a crash: a verdict line is always emitted. |

## The defect census

Counted mechanically over the welded mesh (exact-coordinate vertex
join — no tolerance welding), topology analysed over non-degenerate,
first-occurrence faces (degenerate and duplicate faces are counted in
their own classes and excluded from edge analysis):

- `degenerate_faces` — repeated vertex in a face, or zero area.
- `duplicate_faces` — extra copies of a face over the same vertex set,
  any winding.
- `boundary_edges` — edges used by exactly one face (the mesh is not
  watertight iff this is > 0).
- `holes` — boundary components forming closed cycles.
- `nonmanifold_edges` — edges used by more than two faces.
- `nonmanifold_vertices` — vertices whose link is not a single cycle
  (interior) or single path (boundary): pinched or fin-joined vertices.
- `winding_conflicts` — manifold edges both faces traverse in the same
  direction.
- `inside_out_shells` — shells (edge-connected components) whose signed
  volume is negative.
- `normal_mismatch_faces` — stored facet normals opposing the winding
  (STL only; zero stored normals are uninformative and not counted).
- `self_intersections` — intersecting face pairs (pairs sharing a
  welded vertex skipped; coplanar pairs not counted), grid broadphase +
  Möller narrowphase. Above 20k analysed faces the report states
  `not_measured` instead of a number, and such a mesh cannot verdict
  `ok` — an unmeasured class is never silently zero.

## The trial-repair rule

The repair is attempted **on an in-memory copy only**; the check step
opens the input read-only and never writes it. The operation set is
MeshMend's conservative set, no more:

1. Drop degenerate faces. 2. Drop duplicate faces. 3. Unify winding by
flip-parity BFS over manifold edges. 4. Flip inside-out shells outward
(per-shell signed volume). 5. Flat-hole capping: fan-triangulate a
closed boundary loop from its centroid **only** if the loop's span is
within the span cap (default 20 mm) and its shell has ≥ 4 faces — a
lone sheet is never capped into a fake solid.

The verdict derives from a **fresh census of the repaired copy**, not
from assuming the operations worked. This matters in practice: on a
real robot-link STL the trial capped both holes and closed the shell,
but the flat fans themselves intersected neighbouring geometry
(self-intersections 4 → 8 on the copy), so the honest verdict was
`partly_repairable` with both totals printed.

**Stated non-goals** (MeshMend's, carried over): no vertex welding
beyond exact-coordinate joins, no non-manifold splitting, no
self-intersection repair, no wall-thickness or overhang checks, no
print guarantee. A `repairable` verdict means the conservative set
clears the census — nothing more.

## The repair write (gated)

```sh
python3 <skill-dir>/scripts/meshcheck.py check FILE [--json]
python3 <skill-dir>/scripts/meshcheck.py repair FILE OUT [--cap-holes]
```

- The write happens **only** when the verdict is `ok` or `repairable`;
  anything else is refused with exit 4 and no file is created.
- `OUT` equal to the input path is refused (exit 4): **the original is
  never overwritten**, in any mode.
- Hole capping in the *write* is opt-in (`--cap-holes`): the check's
  trial repair always caps within the span cap so the verdict states
  full repairability, but a written repair never silently adds
  material. An uncapped write of a holed mesh keeps its triangle count
  and re-checks as `repairable`.
- Written output is binary STL in mm with normals recomputed from
  winding. 3MF inputs are checked, not written (convert via the
  repaired STL if a write is gated in).

Limits (MeshMend's): 30 MiB, 250k triangles — over either, the verdict
is `unreadable` with the limit as its reason.

## Emitting 3MF assemblies (mesh3mf-emit)

The companion direction to checking: **authoring** a real,
spec-conformant 3MF assembly from estate material. The emitter is
the second binary of the `tools/mesh3mf/` crate (shared
deterministic package core with the fixture generator),
commissioned 2026-11-27. Zero dependencies, std only; build on
primo like the generator:

```sh
cargo build --release        # pinned: nightly-2026-10-30
./target/release/mesh3mf-emit MANIFEST.json OUT.3mf
```

**Inputs.** (a) Source meshes in STL — binary or ASCII; the
emitter's reader mirrors `meshcheck.py`'s `parse_stl` behaviour
(the exact binary size identity, the ASCII facet state machine),
so anything the checker reads, the emitter reads with the same
values (binary f32s widened exactly to f64). (b) An assembly
manifest (JSON, strict: unknown keys and duplicate keys are
refused) naming meshes, objects, and build items:

```json
{
  "meshes":  [ {"name": "ankle", "file": "meshes/ankle.stl"} ],
  "objects": [ {"name": "ankle_obj", "mesh": "ankle"},
               {"name": "pair", "components": [
                 {"object": "ankle_obj"},
                 {"object": "ankle_obj",
                  "transform": [1,0,0, 0,1,0, 0,0,1, 500,0,0]} ]} ],
  "build":   [ {"object": "pair"} ]
}
```

Mesh `file` paths resolve relative to the manifest's directory.
An object holds exactly one of `mesh` / `components`. A
`transform` is the 3MF 12-number row-major 4×3 (row-vector
convention, translation in the last three elements); absent
means identity.

**Emission rules.** Object ids are assigned in manifest order
from 1. A mesh's geometry is emitted **once**, as one mesh
object; every instance is a `<component>` referencing it —
repeated instances never duplicate mesh data. Transforms ride on
the component/item elements per the core spec, never baked into
shared geometry — which is what makes negative-determinant
(mirror) instances spec-correct: the shared mesh keeps its
authored winding, the transform carries the mirror, and the
flattened census sees the inside-out shell the transform math
predicts. Output is byte-deterministic (STORE entries, own
CRC32, fixed 1980-01-01 timestamps, shortest-round-trip numbers —
a widened f32 coordinate prints as its exact decimal, so a
conforming reader recovers the stored f32 bit-for-bit).

**Fail-closed refusals** (typed code on stderr, exit 2, no output
file written): `not_stl` / `truncated_or_corrupt_binary_stl` /
`ascii_stl_malformed_facet` / `ascii_stl_no_facets` /
`ascii_stl_bad_number` (source unparseable, mirroring the
checker's reasons), `non_finite_coordinate` (NaN/infinite vertex —
the checker would carry it into a meaningless census; a 3MF
cannot represent it), `empty_mesh`, `dangling_mesh_reference`,
`dangling_object_reference`, `cyclic_component_graph`,
`component_nesting_too_deep` (beyond the checker's depth cap of
8 component edges), `empty_components`, `empty_build`,
`duplicate_name`, `bad_transform` (not exactly 12 numbers),
`over_triangle_limit` (a single mesh, or the flattened assembly,
beyond the checker's 250k — such a file could only ever verdict
`unreadable`), `manifest_schema` / `json_syntax` /
`json_duplicate_key`, `io_error`.

**Validation** (2026-11-27, `~/workspace/mesh3mf-emitter-20261127/`):
49/49 driver assertions against ground truth computed
independently of the emitter (checker STL reader + the driver's
own transform expansion + checker census): raw flattened face
lists bit-identical, full censuses and verdicts equal, checker
CLI in agreement. Positive controls: the holed cube emitted as a
component reports its exact defect (boundary_edges 4, holes 1)
through the component layer; a mirrored instance reproduces the
`p_mirror_transform` precedent (volume −1000 mm³, 1 inside-out
shell, repairable). Real-assembly demonstration: the Kimodo G1
`left_ankle_pitch_link.STL` (1,422 tris; its single-instance
census first reproduced the MeshMend informational run exactly)
emitted as a 3-instance, depth-2 assembly — flattened census
equals the scaled ground truth (4,266 tris, total 42,
partly_repairable). Determinism: double-run and cross-machine
(primo ↔ sandbox) sha256-identical. Regression after the crate
restructure: generator family 10/10, MeshMend family 19/19,
checker unmodified.

## Validation (planted-defect controls)

The port was validated 2026-11-27 on primo: 12 fixtures with
hand-derived ground truth (clean cube in binary/ASCII STL and 3MF,
holed cube, fin non-manifold, inside-out shell, degenerate face,
truncated binary, crossing triangles = exactly 1 self-intersection,
duplicate face, reversed-winding triangle = exactly 3 conflicts,
garbage file) plus repair-gating and originals-untouched controls —
**19/19 assertions passed**, originals byte-identical before/after.
Fixtures, expectations, and the driver are kept as evidence in
`~/workspace/meshmend-adapt-20261127/`; re-run them after any change
to the checker before trusting a verdict from it.

## Addendum 2026-11-27 — 3MF components: semantics ruling + coverage

**Semantics ruling (Pax, 2026-11-27):** for a 3MF with components,
the census runs over the **flattened world-space instantiation** —
build items expanded through the component graph with transforms
applied — and yields exactly one verdict. "Is this assembly
printable" admits one answer; per-object detail may be reported as
supplementary lines but never as competing verdicts. (The checker's
parser already flattens this way; the ruling ratifies and pins it.)

**Coverage:** component-object nesting is now validated, closing
the HELD-UNTESTED item from the port. The fixture family is
generated by a zero-dependency Rust crate in `tools/mesh3mf/`
(binary `mesh3mf-gen`, byte-deterministic output) and kept in
`tools/mesh3mf/fixtures/` with hand-derived ground truth in
`tools/mesh3mf/expectations.json`: flat assembly (two instanced
cubes, 2 shells, ok), nested assembly (depth 2, composed
translations, ok), defect-through-component (the holed cube's exact
ground truth arriving through the component layer, repairable),
mirror transform (determinant −1: volume −1000 mm³, 1 inside-out
shell, repairable — as predicted from the transform math), plus two
adversarial fixtures: a component **cycle** terminates fail-closed
in ~0.07 s (exit 3, reason `3mf_component_nesting_too_deep` — the
depth cap, not a hang), and a **dangling reference** fails closed
(reason `3mf_dangling_object_reference`). Validation 2026-11-27:
10/10 component assertions, and the original 19/19 family still
green against the unmodified checker. Record:
`~/workspace/mesh3mf-rust-20261127/RECORD.md`.

**Still HELD-UNTESTED:** the self-intersection `not_measured` path
above 20k faces, and the 30 MiB / 250k-triangle limit verdicts
(checker-side fixtures, separate work). ~~Emitting 3MF assemblies
from real estate assets is a separate, uncommissioned extra — this
addendum covers fixtures for the checker only.~~ **Struck
2026-11-27:** the Owner commissioned the emitter the same day
("please commission the emitter"); it is built and validated —
see the emitter section above and
`~/workspace/mesh3mf-emitter-20261127/RECORD.md`.
