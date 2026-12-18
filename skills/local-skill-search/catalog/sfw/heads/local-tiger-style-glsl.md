---
name: local-tiger-style-glsl
description: >
  Write or review GLSL shaders (desktop GLSL 330/450/460 core and GLSL ES
  3.0/3.1; all stages) in the Owner's Tiger Style: safety-first standard with
  explicit stage-interface contracts, std140/std430 layout discipline, and
  bounded GPU work. Use when writing, regenerating, refactoring, reviewing, or
  debugging GLSL — especially the torogao-render3d toon model (painted face
  SDF, per-ID ramp, packed lightmap), lumen shaders, and static-only reading
  of studied-game shaders. Toolchain pairing: glsl_analyzer for LSP,
  clang-format for formatting, glslangValidator and glslc as compile gates,
  spirv-val on the SPIR-V output; no DAP is catalogued for GLSL in Diver.
  Covers the contract header (#version + extensions + stage interface up
  front), precision discipline (mediump traps, contraction variance),
  derivative use named per shader, frozen hashed shader builds, and
  half-adversarial test splits (compile matrix, negative shaders). Trigger
  keywords: glsl, glslangValidator, glslc, spirv-val, std140, #version, toon
  ramp.
license: Apache-2.0
compatibility: >
  Requires the Khronos shader toolchain (verified on primo
  2026-11-26: glslangValidator 16.6.0, glslc from shaderc 2026.4,
  spirv-val, glsl_analyzer 1.7.1, clang-format — all under /usr/bin)
  and Neovim with the Owner's diver config (lsp/glslana_ls.lua); usable by
  any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: glsl
    lsp: glsl_analyzer
    formatter: clang-format
    dap: not-configured
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style GLSL

## Purpose

Apply the Owner's Tiger Style standard to GLSL shaders. Priority order,
always: **Safety > Performance > Developer Experience.** The full guide
lives in [references/TIGER_STYLE_GLSL.md](references/TIGER_STYLE_GLSL.md);
this file is the operational core, and the full guide wins on
disagreement. A GLSL shader's contract is unusually exposed: the same
source is recompiled by every driver's own compiler, with layout,
precision, and contraction rules that differ in the corners. These
rules keep that contract explicit.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-glsl/SKILL.md (~2347 est. tokens)
- references/TIGER_STYLE_GLSL.md — 35891 bytes
- skill.yaml — 1528 bytes
