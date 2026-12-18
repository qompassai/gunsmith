---
name: local-tiger-style-voxel
description: "Write or review voxel data and tooling in the Owner's Tiger Style: safety-first voxel standard with explicit asset contracts, palette discipline, deterministic meshing, and bounded chunk work. Use when writing, regenerating, refactoring, or reviewing voxel work — especially MagicaVoxel .vox interchange, Goxel authoring, chunk storage and meshing (naive, face-culled, greedy), SVO/octree structures, and Bevy voxel pipelines for games and lumen. Toolchain pairing: Goxel 0.15.1 (verified installed on primo) as the open authoring tool, MagicaVoxel as the format's reference editor (freeware, Windows/macOS; not installed on primo), meshing and runtime code in Rust per local-tiger-style-rust; no voxel LSP, formatter, or DAP is catalogued in diver. See references/TIGER_STYLE_VOXEL.md for the full guide."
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-voxel/SKILL.md (~1753 est. tokens)
- references/TIGER_STYLE_VOXEL.md — 30918 bytes
- skill.yaml — 1026 bytes
