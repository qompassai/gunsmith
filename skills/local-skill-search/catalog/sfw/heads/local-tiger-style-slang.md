---
name: local-tiger-style-slang
description: >
  Write or review Slang shader code (the shader-slang language, .slang) in
  the Owner's Tiger Style: safety-first standard with explicit capability
  contracts, bounded GPU work, and target-verified compilation. Use when
  writing, regenerating, refactoring, reviewing, or debugging Slang shaders,
  shader libraries and slangc build steps - especially code that must also
  ship as GLSL/SPIR-V, HLSL, Metal, or WGSL. Toolchain pairing: slangd for
  LSP, clang-format for formatting, slangc for compilation; no DAP is
  configured for Slang - shader debugging is host-side and tool-specific.
  Covers capability declarations ([require]) as compile-checked contracts,
  entry-point and stage discipline, bounds-checked buffer access, derivative
  and wave-op determinism, autodiff (IDifferentiable) boundaries,
  __target_switch hygiene, and half-adversarial test splits (compile-matrix
  plus negative shaders). Trigger keywords: slangc, slangd, capability,
  [require], IDifferentiable, target_switch, SV_DispatchThreadID, numthreads.
license: Apache-2.0
compatibility: >
  Requires a Slang release tree with slangc and slangd (house toolchain: Slang 2026.18.3) and clang-format for formatting. PRIMO PRESENCE — CORRECTED 2026-12-01 (A-TS3 drift D1): the release tree is NOT present on primo at the locations this skill previously named — the A-TS3 probe found no slang* entry under ~/workspace/tools/ (and no ~/workspace/tools/slang-2026.18.3/ tree), no slangc/slangd on PATH, and no Vulkan SDK bin glob matched. Caveat carried honestly: that probe was light-read only (find / -maxdepth 4), so a tree deeper than depth 4 or under another home cannot be excluded — but an agent following this skill's named locations on primo fails at step 1 today. Locate or install the release tree before invoking the toolchain; it is not on PATH by default. Built for Neovim with the Owner's diver config (lsp/slangd_ls); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: slang
    lsp: slangd
    formatter: clang-format
    dap: not-configured
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style Slang

## Purpose

Apply the Owner's Tiger Style standard to Slang shader code. Priority order,
always: **Safety > Performance > Developer Experience.** The full guide
lives in [references/TIGER_STYLE_SLANG.md](references/TIGER_STYLE_SLANG.md);
this file is the operational core, and the full guide wins on disagreement.
A shader's contract is unusual: it runs massively parallel, on a device
the author does not control, compiled by a toolchain the host chooses at
load time. The rules below keep that contract explicit.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-slang/SKILL.md (~2115 est. tokens)
- references/TIGER_STYLE_SLANG.md — 43519 bytes
- skill.yaml — 1407 bytes
