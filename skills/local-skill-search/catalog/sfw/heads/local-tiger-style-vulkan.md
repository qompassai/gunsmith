---
name: "local-tiger-style-vulkan"
description: "Write or review Vulkan code in the Owner's Tiger Style: safety-first Vulkan 1.2/1.3 standard with explicit contracts, mandatory validation layers in dev, named synchronization, bounded submissions, and deterministic offscreen rendering — including the estate's landed 2026-12-01 Vulkan work: Vulkan Video H.264 decode and ray-query contact AO / AO bake in torogao-render3d. Use when writing, regenerating, refactoring, or reviewing Vulkan — especially Rust ash or C rendering code for torogao-render3d, lumen, Bevy/wgpu debugging where raw Vulkan surfaces, reproducible offline frame rendering, in-engine video decode, or ray-query effects/bakes. Toolchain pairing: host code follows the Rust (ash) or C Tiger Style guides (rust-analyzer/clangd via theodolite); Vulkan-side gates are vulkaninfo, VK_LAYER_KHRONOS_validation, glslangValidator and spirv-val. See references/TIGER_STYLE_VULKAN.md for the full guide."
content_label: sfw
---


# Tiger Style Vulkan

## Purpose

Apply the Owner's Tiger Style standard to Vulkan API work. Priority order,
always: **Safety > Performance > Developer Experience.** The full guide
lives in [references/TIGER_STYLE_VULKAN.md](references/TIGER_STYLE_VULKAN.md);
this file is the operational core. When the two disagree, the full
guide wins.

Vulkan gives the programmer every rope at once: explicit memory,
explicit synchronization, explicit lifetimes. Tiger Style's answer is
to make every one of those explicit choices a written contract —
nothing assumed, nothing implicit, nothing "usually fine".


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-vulkan/SKILL.md (~3219 est. tokens)
- references/TIGER_STYLE_VULKAN.md — 28207 bytes
- skill.yaml — 1138 bytes
