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
metadata:
    language: slang
    lsp: slangd
    formatter: clang-format
    dap: not-configured
    scip_indexer: not-configured
    content_label: sfw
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

## Workflow

1. Declare the target set before writing code: which targets (SPIR-V
   first in this house; then GLSL, HLSL, Metal, WGSL, CUDA as the
   project requires), which profiles/versions (e.g. `spirv_1_0`,
   `sm_6_3`, `glsl_460`), and which entry points with which stages.
   The capability declarations in the code must match this list.
2. Lay the module out top-to-bottom: `import`s, constants with units,
   parameter structs, resource declarations, helper functions, entry
   points last. One shader module per file; shared code lives in
   imported modules, never in copy-pasted headers of prose.
3. State the contract in code: `[require(...)]` capability sets on
   reusable functions, `[shader("...")]` stages and `[numthreads]`
   on entry points, explicit parameter structs. The compiler checks
   capabilities; use that — a capability the compiler has not verified
   is a comment.
4. Bound everything: dispatch dimensions are data at runtime, so every
   kernel checks indices against a count carried in its parameters;
   loops over data carry a named maximum; specialization constants
   have stated ranges.
5. Compile the full target matrix and review against the checklist
   before calling the shader done. A shader that compiles for SPIR-V
   only has been validated for SPIR-V only.

## Operating Rules

- **Contracts first.** Every module answers: target set and profiles,
  entry points and stages, resources bound (and by whom), index/count
  invariants, and which features need which capabilities.
- **Capabilities are the assertion system.** Declare `[require(...)]`
  on library functions that use non-core features; the compiler
  rejects an entry point whose declared capabilities do not cover its
  transitive uses (error E36104), and rejects a target outside the
  declared set (E36107). Never silence either by widening a
  declaration you have not re-verified per target.
- **Bounds before access.** Any index derived from dispatch IDs,
  instance IDs, or buffer data is compared against an explicit count
  before the load or store. Excess threads return early; there is no
  "the host always dispatches exactly" — group-size rounding makes
  excess threads the normal case.
- **Determinism is a design choice; state it.** Parallel float
  reductions and atomics make results order-dependent. Either the
  kernel is order-independent by construction (element i depends only
  on input i), or the nondeterminism is named, bounded, and accepted
  in the module header. Silent nondeterminism is a defect.
- **Names:** types `UpperCamelCase`, functions and parameters
  `lowerCamelCase`, entry points named for stage and job
  (`boundedScale`, `vertexMain`), resources prefixed consistently
  (`gParams`, `gInput`) per project convention. Units and spaces ride
  in names: `dispatchWidth`, `radiusTexel`, `exposureLinear`.
- **Formatting:** clang-format with the project's `.clang-format`
  (slangd's configured formatter in Diver; LLVM fallback style where
  no file exists). One formatter; do not hand-align what it owns.
- **No hidden target behavior.** `__target_switch` cases are
  exhaustive over the declared targets with the catch-all cases the
  capability rules require, and each arm is reviewed like a separate
  implementation. `#ifdef`-style divergence by macro is a last resort
  behind the same rule.
- **Resources:** buffers and textures are bound by the host; the
  shader's side of the contract is to declare exactly what it uses
  (types, access: read vs read-write, and array bounds where the
  language takes them) and never to write a resource declared read.
- **Autodiff is a boundary.** `IDifferentiable` types and
  `fwd_diff`/`bwd_diff` calls appear only where differentiation is
  the design, with primal/derivative pairs named as such.
- **Security:** shader source is code the host compiles — treat
  generated or user-supplied shader text as untrusted input (bound
  its size, compile it in the build, not at runtime from raw user
  text). External defines/specialization values are validated input.
- **Performance:** measure per target with vendor tools; no unmarked
  dynamic branching on uniform-known values, no uncoalesced patterns
  from "readability" refactors, derivative intrinsics only where
  defined (fragment stage, uniform flow).
- **Comments explain why**: the capability a function needs, the
  target quirk a switch arm exists for, the reason a bound is what
  it is — the host contract, not the line's paraphrase.

## Output Contract

Slang you produce for the Owner must: name its target set and profiles,
carry compiler-checked capability declarations for non-core features,
bounds-check every data-derived index before access, state its
determinism story in the module header, compile clean (zero errors,
zero new warnings) for every declared target with the pinned slangc,
be clang-format clean, and pass the review checklist below.

## Review Checklist

- [ ] Target set, profiles, entry points, and stages declared up front.
- [ ] `[require]` sets verified per target (no E36104/E36107 in the matrix build).
- [ ] Every dispatch/data-derived index bounds-checked before access.
- [ ] Loops bounded by named maxima; no data-dependent unbounded iteration.
- [ ] Determinism story stated; atomics/reductions justified or absent.
- [ ] `__target_switch` exhaustive over declared targets; arms reviewed.
- [ ] Resources declared with exact types/access; nothing written that is read-only.
- [ ] Derivative/wave intrinsics only where defined for the stage and flow.
- [ ] Autodiff confined to its boundary; pairs named primal/derivative.
- [ ] One formatter (clang-format); slangc version recorded with the build.
