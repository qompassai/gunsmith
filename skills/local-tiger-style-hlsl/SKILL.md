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
metadata:
    language: hlsl
    lsp: none live in Diver today (shader-ls config disabled in-tree as outdated)
    formatter: clang-format
    dap: RenderDoc
    scip_indexer: not-configured
    content_label: sfw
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

## Scope

- **In:** hand-authored `.shader` (ShaderLab + HLSLPROGRAM),
  `.hlsl` / `.cginc` include libraries, URP custom lighting and
  toon shaders, Shader Graph custom-function HLSL snippets, and
  static reading of studied-game shaders.
- **Out:** Editor/CLI driving (tiger-style-unity); Shader Graph
  graph authoring as a GUI act (GUI-only per the Unity census —
  the graph is the Owner's surface; its *generated code* and its
  custom-function HLSL are in scope here); Built-In Render
  Pipeline and surface shaders (migration debt, never new work —
  URP-only, Owner ruling 2026-10-19); non-Unity targets (use the
  GLSL/Slang/WGSL siblings).

## Workflow

1. Name the target before writing code: pipeline (URP), the
   project's pinned Editor/URP versions (read from the project,
   per tiger-style-unity), the `#pragma target` floor, and the
   passes the shader will carry.
2. Write the Properties block first — it is the public contract.
   Every property gets a role-stating name, a type, and a
   Range/default that states intent. A property with no consumer
   in HLSL is deleted, not kept "for later".
3. Mirror the contract into `CBUFFER_START(UnityPerMaterial)`:
   every per-material property appears there with matching name
   and type, in the same order. Drift between the two is a defect.
4. Write passes one job each, each with a named `LightMode` tag
   and an explicit `#pragma target`. Shared HLSL lives in `.hlsl`
   includes with include guards, never copy-pasted between passes.
5. Compile through the Editor batchmode route (tiger-style-unity)
   and judge by the log: zero errors, zero new warnings, SRP
   Batcher compatibility asserted. Review against the checklist
   before calling the shader done.

## Operating Rules

Subsections are alphabetical.

### Bounded GPU work

- Every loop carries a named bound. Lighting loops iterate the
  pipeline's own count (the URP additional-lights count from the
  library helpers), never a hand-copied constant; shadow and
  sampling loops state their tap count in the shader header.
- The header of every non-trivial shader names its per-pass
  texture-sample budget (`SAMPLES <pass>: n`). A change that
  raises a count bumps the header in the same edit.
- No unbounded iteration: no `while` on data, no loop whose exit
  depends on a texture fetch. Data-dependent early-outs are named
  in a comment with the worst case stated.
- No unmarked dynamic branching on interpolants. A per-pixel
  branch (condition from a varying or a texture value) is either
  restructured to a uniform-driven branch or carries a comment
  naming why the divergence is accepted.

### Contracts

- **Properties = public contract.** Names state role and space
  (`_BaseColor`, `_RampThreshold`); a Range states the meaningful
  interval, not the type's interval; a default states the intended
  look at rest. Renaming or re-typing a property breaks every
  material bound to it and is recorded as a breaking change.
- **SRP Batcher compatibility is a contract, not a hope.** All
  per-material data lives in `UnityPerMaterial`; nothing
  per-material is declared outside a CBUFFER; built-in per-object
  data stays in the library's own buffers and is never redeclared.
  A shader that breaks Batcher compatibility fails review even
  when it renders correctly.
- **`#pragma target` is declared in every pass.** Never inherit
  ShaderLab's silent default; the floor is chosen for the
  features the pass uses and stated in the header.
- **Fallbacks are named, never implicit.** Either `Fallback "…"`
  names the exact degradation target, or `Fallback Off` is written
  deliberately with the reason in a comment. A missing Fallback
  line is an unreviewed default.
- **Pass discipline.** One pass, one job, one `LightMode` tag
  (`UniversalForward`, `ShadowCaster`, `DepthOnly`, `DepthNormals`,
  `Meta` as applicable). SubShader Tags name
  `RenderPipeline = UniversalPipeline` and an explicit Queue /
  RenderType. A pass that cannot name its LightMode does not ship.

### Determinism and precision

- **half vs float is a stated choice, per value.** half for
  colours, UVs, and short-range data on mobile targets; float for
  positions, world-space vectors, and anything accumulated or
  compared against a threshold. URP's library spells this as its
  `real` abstraction — use the library's types where the library
  does, raw `half`/`float` only with a reason.
- **Toon ramps are precision-sensitive.** Ramp lookup coordinates
  and threshold comparisons are computed in float when banding is
  observable; a banding artefact is fixed by precision or by an
  explicit, named dither — never by nudging thresholds until one
  test frame looks clean.
- **Compile determinism rides the Unity route.** A shader is
  validated for the Editor/URP versions it was compiled under
  (pinned Editor 6000.6.6f1 per tiger-style-unity) and no others.
  Compile errors and warnings are read from the Editor log under
  that skill's log-judged discipline, never from an exit code.
- **No hidden shader state.** Keywords and variants are declared
  (`shader_feature` preferred where the variant is material-driven;
  `multi_compile` for pipeline/scene-selected variants), a variant
  no material can select is deleted, and global keywords set from
  C# are named in the header with their setter.

### Shader Graph boundary

- **Generated code is read, never hand-edited.** A Shader Graph's
  generated `.shader` is evidence about the graph, the same class
  of artefact as a build output. A hand edit fails the
  regeneration-diff gate (full guide, Testing).
- **The graph is the source; custom-function HLSL is code.** HLSL
  inside a Custom Function node follows this guide in full and
  lives in a checked-in `.hlsl` file the node references where the
  graph allows, so it is reviewable outside the graph.
- **A graph that needs hand HLSL for its core look is a
  hand-authored shader waiting to be admitted.** Say so in the
  review instead of growing snippet islands.

### Studied-game shaders (RE boundary)

- **Static reading only; nothing studied is executed or
  imported.** Studied Unity games (Live3D class) are read and
  censused: ShaderLab/HLSL text, pass structure, property sets,
  keyword/variant censuses become study records with hashes. This
  inherits the Unity sibling's RE boundary in full.
- **Patterns transfer, code never does.** A studied toon ramp's
  *shape* (threshold count, band softness, specular treatment) is
  measured and re-authored; its source text is never copied into
  an estate shader, and compiled shader blobs are never
  extracted-and-shipped. Census → study → authored records; no
  importer (D-457).

### Toolchain pairing (honest state, primo 2026-11-26)

- **Compiler: Unity itself.** No standalone HLSL gate exists for
  Unity shaders; compilation happens in the Editor import /
  batchmode route of tiger-style-unity, judged by log + sentinel.
- **LSP: none live in Diver today.** `lsp/shader_ls.lua` configures
  `shader-ls --stdio` for the `shaderlab`, `hlsl`, and `cg`
  filetypes with Unity root markers (**S**), but
  `lua/config/lang/shader.lua` states ShaderLab/HLSL are not
  claimed and that config is disabled in-tree as outdated (**S**,
  header verified 2026-10-10). Neither `shader-ls` nor `dxc` was
  found on PATH in a plain SSH shell (**R**, probe 2026-11-26).
  The theodolite LSP gate does not cover `.shader` / `.hlsl`.
- **Formatter: clang-format** for the `hlsl` filetype
  (`lua/formatters/init.lua`, **S**). No ShaderLab formatter is
  catalogued; `.shader` files are kept by hand in the file's
  existing style, their HLSL blocks in clang-format style.
- **Linter: Diver's native dxc module**, registered for the
  `hlsl` filetype (`lua/linters/init.lua`, **S**); the module
  (`lua/linters/dxc.lua`, **S**) compiles with DirectX Shader
  Compiler, defaults to profile `lib_6_8` and HLSL 2021, maps
  filename suffixes to stage profiles, and accepts `NVIM_DXC_*`
  overrides. It checks *standalone* HLSL against DXC profiles — a
  syntax/profile probe, never a substitute for the Unity compile
  gate, since ShaderLab and URP includes are outside its model.
  The dxc binary's presence inside a live nvim session is **U**.
- **DAP: RenderDoc.** Diver's DAP table maps the `glsl` and
  `hlsl` filetypes to its `renderdoc` module (**S**). Frame
  debugging is a capture discipline on the Owner's route;
  RenderDoc's install state on primo is **U**.
- **Portable HLSL goes through Slang.** HLSL that must also ship
  outside Unity is written in Slang under tiger-style-slang and
  *generated* to HLSL, not hand-maintained in two dialects.

## Testing

Half validation, half adversarial, per estate doctrine; the full
case list is in the full guide. Validation: the shader compiles
clean under the pinned Editor/URP; the Batcher-compatibility
census passes; a toon fixture renders its golden frames; Shader
Graph regeneration reproduces the checked-in generated file
byte-for-byte. Adversarial: a property in Properties but missing
or mis-typed in `UnityPerMaterial` must fail review; a per-material
uniform outside any CBUFFER must fail; an unbounded loop or an
unnamed sample-budget raise must fail; a half-precision ramp
fixture that bands must be caught by the golden-frame check; a
hand-edited generated shader must fail the regeneration diff.

## Review checklist

Alphabetical:

- [ ] `#pragma target` declared in every pass; floor named in
      the header.
- [ ] Fallback chain named (`Fallback "…"`) or `Fallback Off`
      with its reason.
- [ ] Keywords/variants declared and reachable; no orphan
      variants; global keywords named with their C# setter.
- [ ] Loops bounded by named limits; lighting loops use the
      pipeline count, not a copied constant.
- [ ] Passes carry one job each with a named `LightMode`;
      SubShader Tags name URP and an explicit Queue/RenderType.
- [ ] Per-pass texture-sample budget named in the header and
      still true.
- [ ] Precision stated per value class; ramp coordinates and
      thresholds in float where banding is observable.
- [ ] Properties and `UnityPerMaterial` agree exactly — names,
      types, order; nothing per-material outside the CBUFFER.
- [ ] Shader Graph: generated code untouched (regeneration diff
      empty); custom-function HLSL checked in and reviewed.
- [ ] Studied-shader claims cite census records and hashes;
      no studied code copied into an estate shader.
- [ ] Unity compile gate run under tiger-style-unity's route
      and judged by its log; run record appended there.
