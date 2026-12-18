---
name: local-tiger-style-hlsl
description: >-
  Write or review HLSL and ShaderLab for Unity URP in the Owner's Tiger Style:
  safety-first shader authoring with the Properties block as the public
  contract, SRP Batcher compatibility as a compile-checked contract, bounded
  GPU work, and half/float precision discipline for toon ramps. Use when
  writing, regenerating, refactoring, reviewing, or debugging .shader / .hlsl
  / .cginc files, URP custom lighting or toon shaders, Shader Graph HLSL, or
  when reading studied Unity-game shaders (Live3D class) under static-only RE
  rules. This skill is shader authoring only: the Unity CLI and Editor
  batchmode belong to local-tiger-style-unity, which this skill
  cross-references and never duplicates. Toolchain pairing: HLSL compiles
  through Unity itself; clang-format for hlsl, but HLSL has no live LSP in
  Diver (shader-ls config disabled as outdated); RenderDoc is Diver's DAP
  module for the hlsl filetype. Trigger keywords: ShaderLab, HLSL, URP, SRP
  Batcher, UnityPerMaterial, CBUFFER, Shader Graph, toon ramp.
license: Apache-2.0
compatibility: >
  Requires Unity (Editor 6000.6.6f1 batchmode route per local-tiger-style-unity) for HLSL compilation, clang-format for the hlsl filetype, and Diver's native dxc linter where installed; no live HLSL LSP exists in Diver today (stated in the description), so no LSP is required.
content_label: sfw
metadata:
    language: hlsl
    lsp: none live in Diver today (shader-ls config disabled in-tree as outdated)
    formatter: clang-format
    dap: RenderDoc
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style HLSL

> **Sibling split:** `local-tiger-style-unity` drives the Unity CLI
> and Editor (builds, batchmode runs, censuses, project rules).
> **This skill authors shaders only.** Compile gates, run records,
> and scratch-copy discipline are inherited from that skill by
> reference; nothing here redefines them. C# belongs to
> `tiger-style-csharp` via the Unity skill. Shader-family siblings:
> `local-tiger-style-slang` (Slang), `local-tiger-style-glsl`,
> `local-tiger-style-wgsl` — a shader ported between families is
> reviewed under the target family's guide.
>
> **Terminology:** the estate register at
> `~/workspace/engine-terminology-20261103/TERMINOLOGY.md` (D-655) —
> Unity text says Shader and Material assets and blend shapes;
> crosswalks resolve there, never improvised here.

## Purpose

Apply the Owner's Tiger Style standard to HLSL and ShaderLab authoring
for Unity URP. Priority order, always: **Safety > Performance >
Developer Experience.** The full guide lives in
[references/TIGER_STYLE_HLSL.md](references/TIGER_STYLE_HLSL.md);
this file is the operational core, and the full guide wins on
disagreement.

A Unity shader's contract is three-layered: the ShaderLab
Properties block is what artists and materials see, the
`UnityPerMaterial` CBUFFER is what the SRP Batcher requires, and
the HLSL body is what the GPU runs. The rules below keep all three
layers explicit and in agreement. Evidence marks follow the Unity
sibling: **R** run-verified on primo, **S** static read of a named
file, **D** official documentation, **A** attributed draft claim,
**U** UNVERIFIED. Diver facts here were read on primo on
2026-11-26 and are marked at the point of use; the full guide's
register gathers every **U**.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-hlsl/SKILL.md (~3492 est. tokens)
- references/TIGER_STYLE_HLSL.md — 30536 bytes
- skill.yaml — 870 bytes
