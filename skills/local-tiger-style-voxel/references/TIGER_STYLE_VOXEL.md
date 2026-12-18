<!--
===============================================================================
TIGER_STYLE_VOXEL.md
Tiger Style for Voxel — reference for the tiger-style-voxel skill
===============================================================================

A safety-first voxel data and tooling standard, written as Markdown. This
file is the full reference; SKILL.md is the operational core. When the two
disagree, this document wins.

Priority:
    1. Safety
    2. Performance
    3. Developer Experience

This document is an independent voxel adaptation of TigerBeetle's Tiger
Style engineering philosophy. It is not an official TigerBeetle document.

Primary sources: the MagicaVoxel .vox format as documented by ephtracy
(the format's chunk layout is public and stable across the 0.99 line),
the Goxel source tree (GPL), and the estate's engine-terminology register
(~/workspace/engine-terminology-20261103/TERMINOLOGY.md).

Rendering layers used by this file:
    - CommonMark/GFM Markdown
    - Raw HTML
-->

# Tiger Style for Voxel

**Safety > performance > developer experience.**

A practical coding standard for voxel assets and runtime voxel data on
Arch Linux, with emphasis on deterministic conversion and meshing,
palette discipline, and Bevy integration in Rust. This is an independent
interpretation of
[TigerBeetle's Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md),
not an official TigerBeetle document.

| Policy | Baseline |
| --- | --- |
| Interchange format | MagicaVoxel `.vox` (chunked RIFF-style, format version 150/200) |
| Authoring tool of record (open) | Goxel 0.15.1 — `/usr/bin/goxel` on primo, verified 2026-11-26 |
| Format reference editor | MagicaVoxel (ephtracy) — freeware, closed source, Windows/macOS only; NOT installed on primo; Wine route unverified |
| Runtime code | Rust per `local-tiger-style-rust`; Bevy Mesh assets on the engine side |
| Voxel LSP / formatter / DAP | None catalogued in diver — validation is census + tests |
| Chunk edge (default) | `CHUNK_EDGE_VOXELS = 32` (project may re-pin; the constant, not the number, is the rule) |
| Palette size | `PALETTE_ENTRIES_MAX = 256`, indexed, entry 0 reserved |
| Primary platform | Arch Linux (primo) |
| Document reviewed | 2026-11-26 |

## Contents

- [1. Engineering contract](#1-engineering-contract)
- [2. Toolchain and build trust](#2-toolchain-and-build-trust)
- [3. The .vox format](#3-the-vox-format)
- [4. The asset intake contract](#4-the-asset-intake-contract)
- [5. Palette discipline](#5-palette-discipline)
- [6. Chunk storage](#6-chunk-storage)
- [7. Meshing: naive, face-culled, greedy](#7-meshing-naive-face-culled-greedy)
- [8. Determinism and hashing](#8-determinism-and-hashing)
- [9. Bounded work](#9-bounded-work)
- [10. SVO and octree notes](#10-svo-and-octree-notes)
- [11. Voxel characters and props](#11-voxel-characters-and-props)
- [12. Bevy and Rust integration](#12-bevy-and-rust-integration)
- [13. Performance](#13-performance)
- [14. Tests: validation and adversarial](#14-tests-validation-and-adversarial)
- [15. Review card and validation](#15-review-card-and-validation)

## 1. Engineering contract

Correctness comes before speed. Speed comes before convenience when the
tradeoff is real. Measure that tradeoff; do not use the priority order
to justify speculative complexity.

Every voxel asset or runtime structure must identify:

1. Accepted inputs (a `.vox` file within stated size/palette limits;
   a chunk edit at in-bounds coordinates) and rejected inputs
   (truncated chunks, palette indices out of range, grids over the
   declared maximum).
2. Maximum work: meshing time per chunk, vertices per chunk mesh,
   chunks rebuilt per frame, memory per chunk.
3. The owner of every buffer: who allocates the chunk store, who owns
   a produced Mesh asset, who frees both.
4. The determinism claim: which converter/mesher version produced the
   output, and the hash that proves a re-run reproduces it.
5. Failure behavior: a rejected asset fails intake with a named
   reason; a failed mesh build leaves the previous mesh in place,
   never a hole in the world.
6. The evidence: census output (§14) and the adversarial set, recorded
   with the asset or the mesher change.

Voxel data looks simple — a 3D array of bytes — and that is the trap.
Every ambiguity the format leaves open (axis order, colour-index
offset, pivot placement, scale) becomes a silent visual bug if each
tool in the chain guesses independently. The contract exists so each
ambiguity is decided exactly once, in exactly one place.

Use this rule for exceptions: name the rule, explain the need, bound
the resulting risk, and record a test or review condition. An exception
belongs near the affected asset or code. Blanket waivers are difficult
to maintain.

## 2. Toolchain and build trust

**Goxel** (Guillaume Chereau, GPL) is the estate's open authoring tool:
it reads and writes `.vox`, runs natively on Linux, and is installed on
primo (`goxel 0.15.1-1`, `/usr/bin/goxel`, verified 2026-11-26). Prefer
Goxel for estate-authored voxel assets so the authoring step itself is
reproducible on primo.

**MagicaVoxel** (ephtracy) defines the `.vox` format and remains its
reference editor. State its terms honestly: it is **freeware** — free
to download and use, closed source, not open source — with official
builds for Windows and macOS only. It is **not installed on primo**.
Primo does have Wine (`/usr/bin/wine`), but MagicaVoxel under Wine on
primo is **unverified**: nobody has run it there as of this writing.
Do not write a pipeline step that requires MagicaVoxel until that
verification exists; treat incoming `.vox` files from external artists
as data to be read by our own reader, not as a reason to need the
editor.

**The estate `.vox` reader is the trust boundary.** Third-party `.vox`
files are untrusted input: chunk sizes, counts, and indices inside the
file are claims, not facts, and the reader validates them before any
allocation (§14). The reader is Rust, written per
`local-tiger-style-rust`, and gated through the theodolite LSP bridge
like all estate Rust.

Pin tool versions in the validation record (§15): Goxel version for
authored assets, reader/mesher crate version for conversions. A `.vox`
file carries a format version (150 or 200); record which the reader
accepted — do not silently accept a future version's new chunk types.

There is no voxel LSP, formatter, or DAP catalogued in diver. That is
an honest gap, not an oversight to paper over: correctness evidence
comes from the census gate and the test split (§14), and Rust-side
code gets the full Rust toolchain pairing.

## 3. The .vox format

`.vox` is a chunked binary format in the RIFF family. A file opens
with the magic `VOX ` and a version number, followed by a `MAIN`
chunk whose children carry the model. Each chunk is a 4-byte ID, a
content size, a children size, then content and child chunks.

The chunks that matter for intake:

| Chunk | Contents | Intake relevance |
| --- | --- | --- |
| `MAIN` | Root; holds everything | Must be the single root |
| `SIZE` | Model dimensions (x, y, z) in voxels | The declared grid — checked against the asset contract |
| `XYZI` | Voxel records: (x, y, z, colour index), 4 bytes each | The voxel data; count × 4 must equal the chunk size |
| `RGBA` | 256 palette entries × 4 bytes (R, G, B, A) | Optional — absent means the default palette, which the reader must name explicitly, never assume silently |
| `PACK` | Model count (older files) | Multiple models per file: intake treats each as a separate asset |
| `nTRN` / `nGRP` / `nSHP` | Scene graph: transforms, groups, shapes (format 200) | Pivot/placement data lives here in newer files |
| `LAYR` | Layer attributes | Layer visibility/names; not geometry |
| `MATL` | Per-palette-entry material properties | Emission/metalness/roughness per index — part of the palette contract when present |
| `NOTE` | Palette colour names | The source of named palette entries (§5) when the artist provided them |

Rules the reader enforces:

- **Chunk sizes are validated before allocation.** An `XYZI` chunk
  claiming more records than the file holds is a typed error, not a
  panic and not a truncated read.
- **Unknown chunks are skipped by size, never parsed by hope.** A
  chunk ID the reader does not know is legal (the format is
  extensible); an inconsistent size is not.
- **The colour-index off-by-one is handled here and only here.** In
  `XYZI`, index 0 means empty; indices 1–255 select `RGBA` entries
  0–254. Every off-by-one bug in voxel tooling is this line. The
  reader converts to estate indices (0 = empty, 1–255 = palette
  entries) at the boundary; downstream code never sees raw `.vox`
  indices.
- **Coordinates are converted here and only here.** MagicaVoxel space
  is right-handed with Z up: X right, Y depth, Z up. §12 covers the
  Bevy conversion; it happens in the converter, not at each call site.
- **A model over the declared maximum grid** (`GRID_VOXELS_MAX`,
  a named project constant) **is rejected at intake**, however pretty
  it is. Memory is allocated from validated sizes only.

## 4. The asset intake contract

Every voxel asset — character, prop, tile, terrain sample — is
admitted only with all four declarations. Missing any one, the asset
is not admitted; the fix is a corrected asset, not a converter guess.

1. **Grid dimensions** (voxels, per axis). From `SIZE`, recorded in
   the asset's intake record. Non-power-of-two dimensions are legal
   data (MagicaVoxel grids rarely are powers of two) — storage may
   pad, the declaration may not lie about the true bounds.
2. **Palette.** Indexed, at most `PALETTE_ENTRIES_MAX = 256` entries,
   with **named entries** for every colour that carries meaning
   (skin, hair, uniform, emissive marker, transparent proxy — whatever
   the asset's semantics are). Unnamed entries are fine for pure
   shading steps; a colour the *code* branches on must have a name.
3. **Pivot / origin**, in voxel coordinates, stated against a named
   convention: feet-centre for characters, base-centre for props,
   corner for tiles — the convention name is part of the declaration.
   A pivot is where animation, placement, and scaling attach; a wrong
   pivot is the voxel equivalent of a wrong bind pose.
4. **Scale**: `VOXELS_PER_METRE` for the asset (or the project's one
   global value, referenced by name). A 32-voxel character at
   16 voxels/metre and the same grid at 32 voxels/metre are different
   assets in the world; the declaration is what keeps set dressing
   and characters in the same world scale.

The intake record also carries: source file hash, format version,
converter name and version (§8), and the census result (§14). Intake
is a gate, not a formality: it is the Step 0 lock for voxel assets,
the same discipline the estate applies to character identity.

## 5. Palette discipline

The palette is the asset's colour contract, shared by rendering,
meshing (§7's atlas), and any code that reads colour semantically.

- **Indices, not RGB.** Voxel data stores palette indices end to end.
  RGB exists in exactly two places: the palette table itself, and the
  renderer's material/atlas built from it. Code that finds itself
  holding a raw RGB triple from voxel data has leaked the boundary.
- **Entry 0 is reserved** (empty/air in voxel data). It is never a
  paintable colour.
- **Named entries are API.** When code needs "the emissive voxels" or
  "the water voxels", it looks up a palette *name* resolved at intake
  to an index — it never hardcodes index 173. Names come from the
  file's `NOTE` chunk when present, else from the intake record.
- **Remaps are versioned operations.** Changing which index a colour
  lives at, merging duplicates, or re-paletting an asset produces a
  new asset revision with the remap recorded (old index → new index,
  in full). A remap is a converter run with a name (`palette_remap_v2`),
  never an in-place edit and never a side effect of import.
- **Material properties ride the palette.** Where `MATL` data exists
  (emission, roughness, metalness per entry), it is part of the
  palette and versions with it. Two assets sharing indices but not
  materials do not share a palette.
- **Overflow is an error, not a wrap.** A 257th colour at authoring
  time fails in the tool or at intake — it never silently merges into
  a near neighbour. Near-colour merging, when wanted, is an explicit
  remap with the merge table recorded.

## 6. Chunk storage

Runtime worlds store voxels in chunks: fixed-edge cubes of the grid,
addressed by integer chunk coordinates. The defaults below are the
estate starting point; a project may re-pin the constants, but the
constants are always named, unit-carrying, and singular — one chunk
edge per world, not per system.

| Constant | Default | Meaning |
| --- | --- | --- |
| `CHUNK_EDGE_VOXELS` | 32 | Chunk edge length in voxels |
| `CHUNK_VOXELS` | 32 768 | `CHUNK_EDGE_VOXELS³`, derived, never restated by hand |
| `CHUNK_STORAGE_BYTES` | 32 KiB | Dense storage at 1 byte (one palette index) per voxel |
| `VOXELS_PER_METRE` | project-pinned | World scale; characters and terrain share it |

- **Dense by default.** One byte per voxel, dense array, index
  arithmetic checked (`checked_*` per tiger-style-rust). 32 KiB per
  chunk is cheap enough that sparse encodings must *prove* their
  savings (§10) before replacing it.
- **Index order is contract.** State the linearisation (e.g.
  `x + EDGE * (z + EDGE * y)`) in the type's documentation and never
  re-derive it at call sites; a single `idx(x, y, z)` function owns
  it, unit-tested against known coordinates.
- **Edits are local, consequences are not.** Setting one voxel can
  dirty up to 8 chunks (the voxel's chunk plus neighbours across a
  corner) for meshing, because face culling reads across borders
  (§7). The edit API returns the dirty set; callers do not guess it.
- **Empty chunks are stored as a flag, not an array.** An all-air
  chunk is one enum variant, meshes to nothing, and expands back to
  dense on first edit. This is a storage fact, not a sparse data
  structure (§10).
- **Border reads are explicit.** Meshing a chunk needs the one-voxel
  shell of its neighbours. The mesher takes a border provider (a
  closure or a snapshot with the shell copied in) — it never reaches
  into the live world store mid-mesh, which keeps meshing a pure
  function (§8) and off the world's lock.

## 7. Meshing: naive, face-culled, greedy

Meshing turns voxel data into mesh geometry (terminology register:
the *mesh* is the surface geometry; the grid is data, the chunk is
storage — neither is a mesh until this step). Three algorithms, in
increasing cleverness and decreasing generality:

| | Naive | Face-culled | Greedy |
| --- | --- | --- | --- |
| Faces emitted | 6 per voxel, including buried | Exposed faces only | Exposed faces, merged into maximal rectangles |
| Vertices (worst case) | 24 per voxel | 24 per exposed face quad set — bounded by surface, not volume | 4 per merged rectangle |
| Cost driver | Volume (N voxels) | Surface area | Surface area + merge pass |
| Build cost | Lowest code complexity; highest output | Low; the default | Highest complexity; rectangle merge + atlas UVs |
| Per-face data | Free (each face independent) | Free | **Constrained**: faces sharing a rectangle must share palette entry and orientation (§5 atlas contract) |
| Typical use | Tests, tools, tiny props | Default for chunks and props | Large flat surfaces: terrain, architecture |

Reference magnitudes (typical published figures for a 32³ chunk of
mixed terrain, **not** estate measurements — re-measure before quoting
in a budget): naive emits on the order of 100k+ quads for a full
chunk; face-culled drops buried faces, commonly 5–20× fewer; greedy
commonly lands another 3–10× below that on flat-heavy content and
barely helps on noisy, checkerboarded data. Greedy's win is content-
dependent; face-culled's is not. That asymmetry is why face-culled is
the default.

Rules:

- **The algorithm is part of the mesh's identity.** A mesh records
  which algorithm (and version) produced it. Swapping algorithms is a
  rebuild with a new hash (§8), not a silent optimisation.
- **Face-culled is the default.** Every chunk and prop meshes
  face-culled unless a recorded measurement justifies greedy for that
  content class.
- **The greedy atlas contract.** Greedy meshing builds UVs into a
  palette atlas: each merged rectangle samples its palette entry's
  atlas cell, tiled by rectangle size. Therefore: no per-face unique
  textures, no per-face decals, no face-specific art inside a greedy
  chunk. A surface needing unique art is authored as a prop mesh and
  placed — it does not enter the chunk.
- **Normals are axis constants.** Voxel faces have one of six axis
  normals; emit them from a table, never computed per face. Shading
  variation (ambient occlusion per vertex, if used) is a named,
  deterministic function of the neighbouring voxels — and is part of
  the mesher version, since it changes output bytes.
- **Physics meshes are separate products.** The collision mesh (or
  the voxel-direct collision query) is generated by its own named
  converter from the same data, with its own budget. Never collide
  against the render mesh by default, and never render the physics
  mesh to save a conversion.
- **Interior faces are a bug class.** A face between two solid voxels
  is wasted fill and a z-fighting source at chunk borders. The census
  for a mesher change includes an interior-face count of zero on the
  known-shape set (§14).

## 8. Determinism and hashing

Shipped animation is code (D-1397) and voxel meshes are no exception:
a mesh that cannot be reproduced cannot be gated.

- **Meshing is a pure function**: (voxel data, palette, algorithm,
  algorithm version, constants) → (vertex buffer, index buffer).
  Byte-identical output for identical inputs, including vertex order.
  Iterate voxels in the storage index order (§6); iterate faces in a
  fixed per-voxel order (e.g. −X, +X, −Y, +Y, −Z, +Z); never iterate a
  hash map.
- **Parallel meshing merges in fixed order.** Meshing several chunks
  on several threads is fine; each chunk's output depends only on its
  own inputs, and any combined buffer is assembled in chunk-coordinate
  order, not completion order.
- **Converters are named and hashed.** `vox_to_chunk`, `chunk_mesh_culled`,
  `chunk_mesh_greedy`, `palette_remap_*`: each conversion of record
  records input hash, output hash, converter name + version. The
  intake record (§4) and the mesh's provenance carry these.
- **Float discipline.** Meshing arithmetic is integer until the final
  vertex positions, which are computed as `index * voxel_size_metres`
  from a stated scale — the same computation everywhere, so two runs
  cannot drift by accumulation order. Any float tolerance in a test
  names its units and reason (per tiger-style-rust).
- **A determinism regression is a correctness bug**, triaged like a
  wrong render, not a nuisance: if the same chunk meshes differently
  twice, stop and find the unordered iteration or uninitialised read.

## 9. Bounded work

Voxel worlds invite unbounded work — a single edit can naively
trigger a whole-world remesh. Bounds are named constants, enforced
in code, and visible in profiling:

| Constant | Meaning |
| --- | --- |
| `CHUNK_REBUILDS_PER_FRAME_MAX` | Mesh rebuilds started per frame; the rest queue |
| `MESH_TIME_PER_CHUNK_MS_MAX` | Wall-clock budget for one chunk mesh; exceeding it is a bug report against the mesher or the data, not a longer budget granted silently |
| `CHUNK_MESH_VERTICES_MAX` | Vertex budget per chunk mesh; a mesh over budget fails the build gate |
| `DIRTY_CHUNKS_MAX` | Cap on the pending rebuild queue; overflow policy (coalesce by chunk, drop farthest) is stated, not improvised |
| `GRID_VOXELS_MAX` | Largest grid the reader will allocate (§3) |

- **Rebuilds queue; frames do not overrun.** The per-frame budget is
  spent in a stated priority order (nearest to camera first is the
  usual policy — name yours). A queued rebuild keeps the previous
  mesh visible until the new one is ready: no holes, no flicker.
- **Meshing happens off the render path**, on owned worker tasks with
  results published by generation token (per tiger-style-rust
  concurrency rules), so a stale mesh for an already-re-edited chunk
  cannot overwrite the newer one.
- **Memory is arithmetic, not observation.** World memory =
  loaded chunks × `CHUNK_STORAGE_BYTES` + mesh budgets; state the
  loaded-chunk cap (`LOADED_CHUNKS_MAX`) that keeps the total inside
  the project's memory budget.

## 10. SVO and octree notes

Sparse voxel octrees (SVOs) and plain octrees are tools with a narrow
estate remit. The honest accounting:

**Where they actually pay:**

- **Raycasting and physics queries over huge, mostly-empty volumes**
  — an octree skips empty space in O(depth) instead of O(distance).
  If the game raycasts against voxel terrain constantly, this is the
  win that matters.
- **LOD over distance** — an octree's levels are ready-made
  mip-levels of geometry; distant terrain meshes from coarse levels.
- **Genuinely sparse data** — volumes that are >95% one value
  (caverns in rock, structures in sky), where dense storage wastes
  real memory at world scale.

**Where they do not pay:**

- **Dense or small data.** A 32³ chunk is 32 KiB dense; an octree of
  noisy data stores pointers per node and can exceed the dense array
  while being slower to iterate. Characters and props are never
  octree data.
- **Meshing speed.** Meshing walks leaves; a dense array walk is
  cache-linear and simpler. Nobody's mesher got faster by adding a
  tree.
- **Editing.** Point edits in a tree rebalance and reallocate nodes;
  in a dense array they are one indexed write (§6).

Rule: default to dense chunks (§6). Introduce an octree only behind a
recorded measurement naming the query pattern it serves, as a
*derived index* over the chunk store (rebuilt from it, discardable),
not as the storage of record — so the determinism story (§8) stays
anchored to the chunks. An SVO as storage of record needs its own
guide amendment and its own adversarial set (degenerate trees,
depth caps — recursion over attacker-controlled depth is forbidden
per tiger-style-rust; iterative walks with `TREE_DEPTH_MAX`).

## 11. Voxel characters and props

Voxel characters and props sit alongside the estate's pixel work —
the pixel-staging and sprite pipelines (`local-pixel-staging`,
`local-pixel-art-micro-loops`) — and share their discipline: a small
grid, a deliberate palette, identity readable at thumbnail size.

- **One grid per part, pivots at the joints.** A voxel character is a
  set of `.vox` models (body, head, limbs as the rig needs) whose
  pivots (§4) sit at the articulation points. The rig is bones and
  transforms in the engine (terminology register: the model's *rig* /
  bone hierarchy); voxels supply the mesh geometry per part. Do not
  bake a pose into the grid to avoid rigging.
- **Scale locks the cast together.** All characters in a title share
  `VOXELS_PER_METRE` and a head-size convention, the voxel form of
  the estate's identity lock: a character readable beside another is
  a contract outcome, not an accident.
- **Palette is identity.** A character's named palette entries (§5)
  are their colour identity across outfits and scenes; costume
  variants are palette remaps or part swaps — versioned (§5), never
  silent recolours.
- **Props are placed meshes, not chunk edits**, when they need unique
  art, animation, or interaction (§7's atlas contract). Terrain and
  architecture live in chunks; the hero's sword does not.
- **Conversion to engine form is one-way and recorded.** `.vox` →
  chunk/part data → Mesh asset, each step a named converter (§8).
  Nobody edits the Mesh asset and back-propagates; the `.vox` (or the
  estate chunk data derived from it) is the source of record.

## 12. Bevy and Rust integration

Estate voxel runtime work lands in Rust/Bevy (Strobe's engine ruling;
lumen tooling likewise), so `local-tiger-style-rust` applies in full —
contracts, bounds, ownership, determinism — and this section adds only
the voxel-specific joints.

- **Axis conversion.** `.vox`/MagicaVoxel space: X right, Y depth,
  Z up, right-handed. Bevy space: X right, Y up, Z toward the viewer
  (forward is −Z), right-handed. The converter maps
  `(x, y, z)_vox → (x, z, y)_bevy` with the depth sign handled per the
  project's stated convention — in exactly one function,
  `vox_axes_to_bevy`, covered by a bounds test on an asymmetric known
  shape (a symmetric shape cannot catch a flip; §14). Every voxel
  pipeline bug that "looks mirrored" is this function or its absence.
- **The mesh is a Mesh asset.** Mesher output becomes a Bevy `Mesh`
  (positions, normals, UVs, indices) stored in `Assets<Mesh>`; chunk
  entities reference handles. Terminology per the register: discuss
  the *mesh geometry* when the surface is the topic, the *model
  asset's contents* when the whole imported unit is.
- **Materials from the palette.** One palette atlas texture per
  palette (§7) + one material per atlas; per-voxel colour never
  becomes per-voxel materials. Emissive palette entries (from `MATL`)
  map to the material's emissive via the atlas, not to lights.
- **Chunk entities are spawned/despawned under the loaded-chunk cap**
  (§9); mesh-build completions arrive as events with generation
  tokens so despawned chunks' late meshes are dropped, not leaked.
- **Headless gates.** Census and mesher tests run without a renderer:
  they assert on buffers and counts, not pixels. Screenshot gates
  (per the visual doctrine) apply to *look* changes, on finished
  assets, separately.

## 13. Performance

Budgets before benchmarks; measurements before optimisation claims.

- **Storage**: dense chunk 32 KiB (§6). A 16×16-chunk loaded region
  at one chunk height is 8 MiB of voxel data — arithmetic you can do
  before writing code; do it in the design note.
- **Meshing**: face-culled meshing of a 32³ chunk is a single linear
  pass plus border reads; treat `MESH_TIME_PER_CHUNK_MS_MAX` (§9) as
  the contract and profile against it on primo hardware before
  reaching for greedy or parallelism.
- **The greedy decision is measured per content class** (§7): flat
  architecture wins, noise does not. Record the measurement with the
  decision.
- **Vertex memory**: worst-case face-culled output for a checkerboard
  chunk is bounded by surface, and the bound is computable
  (`CHUNK_MESH_VERTICES_MAX` derives from it). If a real chunk exceeds
  the derived bound, the mesher — not the budget — is wrong.
- **Do not optimise the palette away.** Index→atlas lookup is one
  texture sample; proposals to bake RGB into vertices to "save" it
  break §5 and §7 and are rejected at review.

## 14. Tests: validation and adversarial

The estate split: half validation, half adversarial. Both halves are
required for a mesher, reader, or converter change, and for asset
intake tooling.

**Validation half — known shapes, exact expectations:**

- **Census match.** For each known-shape fixture (single voxel, solid
  cube, hollow cube, flat slab, staircase, the asymmetric axis-probe
  shape): voxel count, per-palette-entry counts, and bounds of the
  converted data equal the source `.vox` exactly.
- **Mesh counts.** The same fixtures mesh to hand-computed face and
  vertex counts under each algorithm (naive and face-culled at
  minimum): a solid 3³ cube is 54 culled faces; a single voxel is 6.
- **Round-trip.** `.vox` → estate data → `.vox` preserves voxels and
  palette exactly for fixtures without scene-graph data.
- **Determinism.** Every fixture meshes twice (and once more with
  thread count varied, if parallel) to byte-identical buffers.

**Adversarial half — inputs that try to break the contract:**

- **Palette overflow**: a file referencing index 255 with a short
  `RGBA` chunk; a 257-colour authoring export. Expect typed errors,
  never wraparound or silent merging.
- **Colour-index off-by-one probe**: a fixture whose first palette
  entry is a unique sentinel colour; if it renders as the second
  entry's colour, the reader's offset (§3) is wrong.
- **Non-power-of-two and degenerate grids**: 1×1×1, 255×255×255
  (over `GRID_VOXELS_MAX` → reject), 0-sized `SIZE` (reject), a grid
  of 31×17×5 that must store and mesh correctly despite the odd size.
- **Empty chunk / empty file**: all-air chunk meshes to zero
  triangles and round-trips; a `MAIN`-only file is a typed error,
  not a crash.
- **Pivot traps**: a character asset with pivot at a corner instead
  of feet-centre must fail intake review (the census records pivot;
  the test asserts the declared convention); a prop with pivot
  outside its own grid is rejected.
- **Truncation and lies**: `XYZI` chunk size not divisible by 4;
  chunk size exceeding remaining file bytes; voxel coordinates
  outside the `SIZE` bounds. All typed errors with offsets.
- **Border hostility**: meshing a chunk whose neighbour shell is
  missing must use the stated border policy (treat as air, or as
  solid — named in the mesher contract), never read uninitialised
  memory or panic.

## 15. Review card and validation

Before calling voxel work done:

- [ ] Asset contract complete: dimensions, palette (named entries),
      pivot + convention, voxels-per-metre
- [ ] Reader validations pass on the adversarial set; errors are typed
      and carry chunk ID + offset
- [ ] Census matches source on every known-shape fixture
- [ ] Mesher output byte-identical across runs; algorithm + version
      recorded on every produced mesh
- [ ] Interior-face count zero on fixtures; greedy output obeys the
      atlas contract
- [ ] Chunk constants named with units; frame rebuild budget and
      loaded-chunk cap enforced in code, not comments
- [ ] Axis conversion exists in exactly one place and the asymmetric
      probe shape passes
- [ ] Rust side passes the tiger-style-rust checklist and the
      theodolite gate

Validation performed 2026-11-26 (authoring-time, primo):

- `which goxel` on primo → `/usr/bin/goxel`; `pacman -Q goxel` →
  `goxel 0.15.1-1`. Goxel presence and version: **verified**.
- No `magicavoxel`/`MagicaVoxel` binary in `/usr/bin` or `~/.local/bin`
  on primo; MagicaVoxel on primo (incl. via Wine, which is present):
  **unverified / not installed** — recorded as such in §2.
- No voxel mesher or `.vox` reader exists in the estate tree yet;
  this guide is the standard that work will be written against, and
  its §14 fixtures are the first tests to implement.
