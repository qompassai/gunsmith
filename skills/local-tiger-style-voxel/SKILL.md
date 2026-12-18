---
name: local-tiger-style-voxel
description: "Write or review voxel data and tooling in the Owner's Tiger Style: safety-first voxel standard with explicit asset contracts, palette discipline, deterministic meshing, and bounded chunk work. Use when writing, regenerating, refactoring, or reviewing voxel work — especially MagicaVoxel .vox interchange, Goxel authoring, chunk storage and meshing (naive, face-culled, greedy), SVO/octree structures, and Bevy voxel pipelines for games and lumen. Toolchain pairing: Goxel 0.15.1 (verified installed on primo) as the open authoring tool, MagicaVoxel as the format's reference editor (freeware, Windows/macOS; not installed on primo), meshing and runtime code in Rust per local-tiger-style-rust; no voxel LSP, formatter, or DAP is catalogued in diver. See references/TIGER_STYLE_VOXEL.md for the full guide."
metadata:
  content_label: sfw
---

# Tiger Style Voxel

## Purpose

Apply the Owner's Tiger Style standard to voxel assets and runtime voxel data.
Priority order, always: **Safety > Performance > Developer Experience.**
The full guide lives in
[references/TIGER_STYLE_VOXEL.md](references/TIGER_STYLE_VOXEL.md); this
file is the operational core. When the two disagree, the full guide wins.

Voxel work here means two things with one discipline: authored assets
(characters, props, tiles) exchanged as `.vox`, and runtime voxel data
(chunks, grids, trees) the engine meshes, collides, and raycasts. Both
are data before they are pictures: contracts, bounds, and determinism
come first, meshing cleverness second.

## Workflow

1. Intake the asset against the asset contract (§4 of the guide):
   grid dimensions, palette, pivot/origin, voxels-per-metre. An asset
   missing any of the four is not admitted — send it back, do not
   guess the missing field.
2. Convert with a named, deterministic converter (e.g. `vox_to_chunk`,
   `chunk_to_mesh_greedy`). Same input bytes in → same output out,
   hashed. Never hand-edit converter output.
3. Mesh with the cheapest algorithm the budget allows: face-culled by
   default, greedy only where the atlas contract holds, naive only in
   tests and tools. Record which algorithm produced each mesh.
4. Run the census gate: voxel count, bounds, and palette usage of the
   converted data must match the source `.vox` exactly.
5. Run the adversarial set (palette overflow, empty chunk, non-power-
   of-two grid, pivot trap, colour-index off-by-one) before calling
   the asset or the mesher done.
6. Review against the checklist below.

## Operating Rules

- **Contracts first.** Every voxel asset declares: grid dimensions in
  voxels, an indexed palette of at most 256 entries with named entries
  for every colour that carries meaning, a pivot/origin in voxel
  coordinates, and a scale in voxels-per-metre. Every runtime structure
  declares: chunk edge length, storage layout, memory per chunk, and
  the mesh budget it must fit.
- **Palette discipline.** Colours are palette indices, never free RGB
  scattered through data. Index 0 is empty/air in XYZI data; the
  `.vox` colour-index off-by-one (XYZI index *i* reads RGBA entry
  *i − 1*) is handled in exactly one place — the `.vox` reader — and
  tested. Palette remaps are explicit, versioned operations that
  produce a new asset revision; nothing recolours silently.
- **Deterministic meshing.** A mesh is a pure function of voxel data +
  palette + algorithm + constants: same inputs, byte-identical vertex
  and index buffers, stable vertex order. No hash-map iteration order,
  no wall-clock, no thread-scheduling influence on output order. If
  parallelism is used, partial results merge in a fixed order.
- **Bounded work.** Chunk rebuilds are budgeted per frame
  (`CHUNK_REBUILDS_PER_FRAME_MAX`), meshing time per chunk is bounded
  (`MESH_TIME_PER_CHUNK_MS_MAX`), and memory per chunk is a stated
  constant, not a discovery. A rebuild that would exceed the frame
  budget queues for the next frame — it never overruns silently.
- **Named constants with units.** `CHUNK_EDGE_VOXELS`,
  `VOXELS_PER_METRE`, `PALETTE_ENTRIES_MAX` (= 256),
  `CHUNK_MESH_VERTICES_MAX`. No bare `32` or `16` in meshing code;
  chunk edge is a constant, not a convention.
- **The greedy atlas contract.** Greedy meshing merges faces; merged
  faces sample the palette atlas by index, so UVs encode palette
  position, not per-face artwork. Per-face unique textures are
  forbidden in greedy-meshed chunks — if a surface needs unique art,
  it is a prop mesh, not a chunk face.
- **Axis conversion is a named step.** `.vox` is Z-up (X right,
  Y depth, Z up); Bevy is Y-up, right-handed. The swap happens in the
  converter, once, named (`vox_axes_to_bevy`), and the census gate
  checks bounds on both sides so a flipped axis fails loudly.
- **Empty is a value, not an error.** An all-air chunk is legal data:
  it meshes to zero triangles, stores compactly, and must round-trip.
  Reject malformed data (truncated chunks, out-of-range indices);
  never reject merely empty data.
- **Errors vs assertions (per tiger-style-rust).** Bad `.vox` input →
  typed error naming the chunk and offset. A mesher invariant broken
  by data that already passed validation → `assert!`. No `unwrap()` on
  file data, palette lookups, or index arithmetic.
- **Terminology.** The output is the model's *mesh* / mesh geometry
  (engine-terminology register); a chunk is storage, a mesh is
  geometry, and the two words are never swapped. In Bevy text the
  result is a Mesh asset; the voxel grid is not a mesh until meshed.

## Toolchain Pairing

- **Authoring:** Goxel 0.15.1 — open source (GPL), installed on primo
  at `/usr/bin/goxel` (verified 2026-11-26). MagicaVoxel (ephtracy) is
  the `.vox` format's reference editor: freeware, closed source,
  Windows/macOS builds only, **not installed on primo**; primo has
  Wine, but MagicaVoxel-under-Wine on primo is **unverified** — do not
  plan work around it until someone runs it.
- **Runtime/meshing code:** Rust per `local-tiger-style-rust`
  (rust-analyzer, rustfmt, clippy, theodolite LSP bridge gate).
- **Voxel-specific LSP/formatter/DAP:** none catalogued in diver.
  Validation is the census gate + tests, not an editor diagnostic.
- **Interchange:** `.vox` is the only voxel interchange format.
  Engine-native chunk formats are internal and versioned separately.

## Review Checklist

- [ ] Asset contract complete: dimensions, palette, pivot, scale
- [ ] Converter named, deterministic, output hashed
- [ ] Census matches source: voxel count, bounds, palette usage
- [ ] Meshing algorithm recorded; output byte-stable across runs
- [ ] Chunk constants named with units; frame rebuild budget honoured
- [ ] Greedy meshes obey the atlas contract (no per-face unique art)
- [ ] Axis conversion in the converter only; bounds checked both sides
- [ ] Adversarial set passes: palette overflow, empty chunk,
      non-power-of-two grid, pivot trap, colour-index off-by-one
- [ ] Palette remaps, if any, are versioned asset revisions
