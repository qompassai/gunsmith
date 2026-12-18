---
name: local-tiger-style-wgsl
description: "Write or review WGSL shaders in the Owner's Tiger Style: safety-first shader standard with explicit contracts, backend portability (Vulkan/Metal/D3D12/GLES3), uniform alignment discipline, and Bevy integration. Use when writing, regenerating, refactoring, or reviewing WGSL — especially Bevy custom materials, visual effects, and shader portability work. See references/TIGER_STYLE_WGSL.md for the full guide."
content_label: sfw
---


# Tiger Style WGSL

## Purpose

Apply the Owner's Tiger Style standard to WGSL shaders. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_WGSL.md](references/TIGER_STYLE_WGSL.md); this file
is the operational core. When the two disagree, the full guide wins.

> **Cross-pointer:** Vulkan ray-query effects/bakes and Vulkan Video decode are housed in `local-tiger-style-vulkan` (landed 2026-12-01); this skill covers the WGSL authoring side only.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-wgsl/SKILL.md (~1075 est. tokens)
- references/TIGER_STYLE_WGSL.md — 17385 bytes
- skill.yaml — 627 bytes
