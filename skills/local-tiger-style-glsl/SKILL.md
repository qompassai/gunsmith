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
metadata:
    language: glsl
    lsp: glsl_analyzer
    formatter: clang-format
    dap: not-configured
    scip_indexer: not-configured
    content_label: sfw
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

## Workflow

1. Declare the target set before writing code: desktop core profile
   (330 / 450 / 460) and/or GLSL ES (3.0 / 3.1), the stages in the
   pipeline, and the host API that will consume the shader (OpenGL,
   Vulkan via SPIR-V, WebGL-adjacent ES). The header must match.
2. Write the contract header first: `#version`, every `#extension`
   the shader needs, and a comment block naming the stage interface
   (ins, outs, blocks with layouts and bindings), the precision
   story, and every derivative use.
3. Lay the file out top-to-bottom: contract header, constants with
   units, block declarations, helper functions, `main` last. One
   stage per file; shared code lives in named include units the build
   assembles, never in copy-pasted prose headers.
4. Bound everything: loop bounds constant or clamped by a named
   uniform maximum, texture-dependency chains counted in the header,
   compute dispatch and workgroup sizes named with units.
5. Run the compile gates: `glslangValidator` (and `glslc` where the
   project builds with shaderc) across the full target matrix, then
   `spirv-val` on every SPIR-V artifact the build ships. Record the
   tool versions and the source hash with the build.
6. Review against the checklist below before calling the shader
   done. A shader that compiles for desktop 460 only has been
   validated for desktop 460 only — and a compiled shader has not
   been *seen*; the screenshot gate on target hardware is separate.

## Operating Rules

- **Contracts first.** Every shader answers: target set and versions,
  stage interface (every `in`/`out`, block, and binding point, with
  owner), accepted and rejected inputs, maximum per-invocation work,
  precision story, and failure behaviour (host falls back to a named
  safe shader, never a silent black frame).
- **The header is the contract.** `#version` is the first line.
  Extensions are declared immediately after it, each with a comment
  naming the feature it buys; an extension the host has not checked
  for is a defect, not a fallback.
- **Layout is explicit, always.** Uniform blocks declare
  `layout(std140)` or `layout(std430)` (storage) and explicit
  `binding` points; variables crossing stages or the API boundary
  declare `layout(location = ...)`. Never let the compiler assign a
  location or binding the host depends on. std140 rounds every array
  stride and struct to 16 bytes and aligns `vec3` as `vec4` — write
  the offsets in a comment; the host struct matches field-for-field.
- **Precision is declared, not inherited.** Desktop: state the
  default float precision story in the header even though core GLSL
  defaults are high. ES: set `precision` defaults per stage
  explicitly; never assume fragment `highp` exists (check
  `GL_FRAGMENT_PRECISION_HIGH`); a value that must survive on ES is
  computed in `highp` or the loss is measured and accepted in writing.
- **No implicit conversions relied on.** GLSL silently converts
  int→float, uint→float, and scalars into vectors in constructors and
  operators. Write the conversion you mean (`float(count)`,
  `vec3(1.0)`), and treat a shader that only compiles because of an
  implicit widening as a defect the negative tests should catch.
- **Derivatives are named.** Every use of `dFdx`/`dFdy`/`fwidth`,
  implicit-LOD sampling, or `textureGrad` is listed in the contract
  header with its stage and control-flow story. Implicit derivatives
  require uniform control flow; in divergent flow use an explicit
  LOD/gradient form or restructure. Derivative intrinsics outside
  the fragment stage are a contract change, not an edit.
- **Bounded GPU work.** Loop bounds are compile-time constants or a
  uniform clamped against a named maximum before the loop. No
  unbounded texture-dependency chains: the header states the maximum
  dependent reads per invocation. Compute shaders state workgroup
  size as constants and dispatch bounds with units; excess
  invocations return before any access.
- **Determinism is stated.** Float results vary across drivers:
  multiply-add contraction, `invariant` treatment, and ES `mediump`
  ranges all move low bits. A shader whose output is compared,
  hashed, or fed to a deterministic pipeline (D-1397 frozen builds)
  declares its story: `invariant` on outputs that must match across
  passes, contraction-sensitive expressions restructured or accepted
  with a measured noise floor. Silent cross-driver variance in a
  gated render is a defect.
- **Names and formatting:** blocks and structs `UpperCamelCase` with
  a role suffix (`ToonParams`, `FaceSdf`), functions and locals
  `lowerCamelCase`, constants `UPPER_SNAKE` with units in the name
  (`RAMP_STEPS`, `SDF_SOFTNESS_TEXEL`). Spaces ride in names:
  `posView`, `normalWorld`, `uvLightmap`. Format with clang-format
  under the project's `.clang-format` (LLVM fallback where none
  exists); one formatter, never hand-align what it owns.
- **Security:** shader source is code a driver compiles. Generated
  or studied-game shader text is untrusted input: read it statically,
  bound its size, never execute a studied binary to "see what the
  shader does" — RE reading is static-only. Runtime-compiled shader
  text from user data is out of contract entirely.
- **Performance:** measure on the target driver with vendor tools;
  no unmarked divergent branching around texture work, no dependent
  reads added by a "readability" refactor, uniform-branch where the
  branch is genuinely uniform and say so in a comment. **Comments
  explain why**: the extension a block needs, the driver quirk a
  precision qualifier exists for, the reason a bound is what it is —
  the contract, not the line's paraphrase.

## Output Contract

GLSL you produce for the Owner must: open with its contract header
(`#version`, extensions, stage interface, precision, derivative
uses), declare explicit layouts and binding points for every block
and cross-stage variable, bound every loop and dispatch by named
limits, compile clean (zero errors, zero new warnings) across its
declared target matrix with the pinned glslangValidator/glslc, pass
spirv-val on shipped SPIR-V, be clang-format clean, and pass the
review checklist below.

## Review Checklist

- [ ] Target set (desktop versions / ES versions) and stages declared; header matches.
- [ ] Every extension declared up front, with the host-side support check named.
- [ ] All blocks carry std140/std430 + explicit bindings; cross-stage/API variables carry explicit locations; host struct offsets verified against the comment.
- [ ] Precision story stated per stage; ES fragment `highp` not assumed.
- [ ] No implicit conversion is load-bearing (negative shader proves the gate notices).
- [ ] Derivative uses listed in the header; implicit-LOD sampling only in uniform flow.
- [ ] Loops and dispatches bounded by named constants/maxima; dependent-read count stated.
- [ ] Determinism story stated; `invariant` where cross-pass equality is required.
- [ ] Compile matrix green (glslangValidator/glslc) and spirv-val clean on shipped SPIR-V.
- [ ] Tool versions + source hash recorded with the build; screenshot on target hardware for visual shaders.
