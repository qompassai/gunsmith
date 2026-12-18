<!--
===============================================================================
TIGER_STYLE_GLSL.md
Tiger Style for GLSL — reference for the local-tiger-style-glsl skill
===============================================================================

A safety-first GLSL coding standard, written as Markdown. This file is the
full reference; SKILL.md is the operational core. When the two disagree,
this document wins.

Priority:
    1. Safety
    2. Performance
    3. Developer Experience

This document is an independent GLSL adaptation of TigerBeetle's Tiger
Style engineering philosophy. It is not an official TigerBeetle document.

Primary sources: The OpenGL Shading Language Specification, Version 4.60
(Khronos), and The OpenGL ES Shading Language Specification, Version 3.20
(Khronos). Section references (§) below point at the GLSL 4.60 spec
unless marked ES.

Rendering layers used by this file:
    - CommonMark/GFM Markdown
    - Raw HTML
-->

# Tiger Style for GLSL

**Safety > performance > developer experience.**

A practical coding standard for GLSL shaders on Arch Linux, with emphasis
on explicit stage-interface contracts, layout and precision discipline,
bounded GPU work, and deterministic, reproducible shader builds. It
covers desktop GLSL core profile (330 / 450 / 460) and GLSL ES 3.0 / 3.1,
across the vertex, fragment, geometry, and compute stages. This is an
independent interpretation of
[TigerBeetle's Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md),
not an official TigerBeetle or Khronos document.

| Policy | Baseline |
| --- | --- |
| Spec | GLSL 4.60 core (desktop); GLSL ES 3.20 (ES 3.0/3.1 targets) |
| Compiler gates | `glslangValidator` 16.6.0, `glslc` (shaderc 2026.4) — verified on primo 2026-11-26 |
| SPIR-V validation | `spirv-val` on every shipped SPIR-V artifact |
| Language server | `glsl_analyzer` 1.7.1 via Diver `lsp/glslana_ls.lua` |
| Formatter | `clang-format` (project `.clang-format`; LLVM fallback) |
| DAP | None catalogued in Diver for GLSL — debugging is host-side |
| Function size | Review ordinary functions above 70 physical lines |
| Primary platform | Arch Linux (primo); portability claims require per-target compile + screenshot evidence |
| Document reviewed | 2026-11-26 |

## Contents

- [1. Engineering contract](#1-engineering-contract)
- [2. Toolchain and build trust](#2-toolchain-and-build-trust)
- [3. The contract header](#3-the-contract-header)
- [4. Structure and naming](#4-structure-and-naming)
- [5. Stage interfaces and blocks](#5-stage-interfaces-and-blocks)
- [6. Layout: std140 and std430](#6-layout-std140-and-std430)
- [7. Precision discipline](#7-precision-discipline)
- [8. Types and implicit conversions](#8-types-and-implicit-conversions)
- [9. Bounded GPU work](#9-bounded-gpu-work)
- [10. Derivatives and control flow](#10-derivatives-and-control-flow)
- [11. Determinism and driver variance](#11-determinism-and-driver-variance)
- [12. Extensions as contracts](#12-extensions-as-contracts)
- [13. Estate uses](#13-estate-uses)
- [14. Performance](#14-performance)
- [15. Tests and review gates](#15-tests-and-review-gates)
- [16. Complete reference shader](#16-complete-reference-shader)
- [17. Neovim integration](#17-neovim-integration)
- [18. Review card and validation](#18-review-card-and-validation)

## 1. Engineering contract

Correctness comes before speed. Speed comes before convenience when the
tradeoff is real. Measure that tradeoff; do not use the priority order
to justify speculative complexity.

GLSL's hazards are different from a CPU language's. The source is
recompiled by each vendor's driver compiler at load time (or shipped as
SPIR-V and still finished by the driver), layout rules silently pad,
precision qualifiers silently lose bits on ES targets, and the compiler
is permitted to contract a multiply and an add into one fused operation
with a different rounding. None of that is visible in the source. The
contract discipline in this guide exists to make each of those invisible
decisions explicit, named, and tested.

Every shader must identify:

1. Accepted inputs (vertex attributes, uniforms, textures and their
   formats, storage buffers) and rejected inputs (out-of-range values
   the shader clamps, bindings the host must not omit).
2. The stage interface: every `in`/`out` crossing a stage or API
   boundary, with its layout location and owner.
3. Maximum work per invocation: ALU estimate, texture samples,
   dependent-read chain length, loop bounds; for compute, workgroup
   size and dispatch bounds.
4. The targets it is validated for (desktop versions, ES versions,
   SPIR-V for Vulkan where applicable) and the extensions it requires.
5. The precision story per stage, and the determinism story where the
   output is compared, hashed, or composited across passes.
6. Failure behaviour: what the host does when compilation or linking
   fails (named fallback shader/material, logged error — never a
   silent black frame).
7. The evidence supporting the result: compile-matrix output,
   spirv-val output, tool versions, source hash, screenshot on target
   hardware for visual shaders.

Use this rule for exceptions: name the rule, explain the need, bound
the resulting risk, and record a test or review condition. An exception
belongs near the affected code. Blanket waivers are difficult to
maintain.

Prefer a direct implementation that a reviewer can reason about. Do
not reach for geometry shaders, transform feedback, or compute merely
because the target offers them; require them to make the result better
or the contract simpler.

## 2. Toolchain and build trust

Pin the compiler versions. glslang evolves; a shader that compiles
today may warn tomorrow, and a warning in a shader build is treated
like a warning anywhere else in the estate: zero new warnings is the
bar. Record the exact tool versions with every build (see §18).

House toolchain, verified present on primo 2026-11-26:

```bash
glslangValidator --version   # Glslang 16.6.0; GLSL 4.60, ESSL 3.20
glslc --version              # shaderc 2026.4 (SPIR-V Tools 1.4.363.x)
spirv-val --version          # SPIR-V validator, same SPIRV-Tools line
glsl_analyzer --version      # 1.7.1 (LSP; Diver lsp/glslana_ls.lua)
clang-format --version       # formatter of record
```

The compile gates:

```bash
# Desktop core profile, per stage (-S inferred from extension or forced)
glslangValidator -S frag toon.frag

# GLSL ES 3.1 target
glslangValidator -S frag --target-env opengl -e main toon_es.frag

# SPIR-V for Vulkan consumption, then validate the artifact
glslangValidator -V -S frag toon.frag -o toon.frag.spv
spirv-val toon.frag.spv

# shaderc route, where the project builds with glslc
glslc -fshader-stage=fragment -o toon.frag.spv toon.frag
spirv-val toon.frag.spv
```

Rules:

- **Compile in the build, not at first use.** A shader that only the
  running application compiles is a shader whose errors arrive in
  front of a user. Runtime compilation of project shaders is a
  development convenience; the shipped artifact set is the frozen,
  pre-compiled, pre-validated one.
- **Frozen, hashed builds (D-1397 applies to shaders).** A shipped
  shader build records: source hash (sha256), compiler name and
  version, full flag set, target set, and the SPIR-V artifact hashes.
  Rebuilding with a different compiler version is a new build, gated
  like a change, not a refresh.
- **Two compilers are two witnesses.** Where the project ships both
  OpenGL GLSL and Vulkan SPIR-V, run both glslangValidator and glslc
  over the shared sources when feasible; a construct only one accepts
  is a portability smell to be explained, not a convenience to keep.
- **Link is a gate too.** Per-stage compilation does not check the
  pipeline: interface matching across stages is verified by a link
  step (glslangValidator with all stages of the program, or the
  host's program-link in a headless test). Mismatched varyings that
  "usually work" are undefined behaviour with good luck.

## 3. The contract header

Every GLSL file opens with its contract. `#version` is the first line
of the file — the spec requires it before any non-comment token, and
house style puts it before everything, full stop.

```glsl
#version 460 core
#extension GL_ARB_separate_shader_objects : require

// toon.frag — torogao-render3d toon model, character pass.
// Stage: fragment. Desktop GLSL 460 core; SPIR-V via glslangValidator.
// Interface:
//   in:  location 0 vUv (geometry uv), 1 vNormalView, 2 vIdTexCoord
//   out: location 0 colour (RGBA8, linear)
// Blocks:
//   binding 0: ToonParams (std140, host-owned, per material)
//   binding 1: sampler2D rampTex   (per-ID ramp, R8)
//   binding 2: sampler2D lightmapTex (packed lightmap, RGBA8)
// Precision: desktop default highp throughout; ES port computes the
//   SDF term in highp (see TIGER_STYLE_GLSL.md §7).
// Derivatives: fwidth(vSdf) in uniform flow only (§10).
// Work: <= 3 texture samples, <= 1 dependent read, no loops.
```

Rules:

- One stage per file. File extensions name the stage (`.vert`,
  `.frag`, `.geom`, `.comp`; `.glsl` only for include units that are
  never compiled alone, and those say so in their first comment).
- The header names the *consumer*: the host program, engine pass, or
  pipeline that binds this shader. An orphan shader with no named
  consumer is deleted or adopted, not left in the tree.
- Shared code is assembled by the build from named include units
  (`#include` under `GL_ARB_shading_language_include`, or the build's
  own concatenation step, stated in the build record). Copy-pasted
  "common" headers that drift between files are the defect this rule
  exists to prevent.
- Specialization-style constants enter through named `#define`s the
  build supplies or `const` declarations with stated ranges — never
  through unrecorded command-line flags. The build record (§2) is
  where the values live.

## 4. Structure and naming

Lay the file out top-to-bottom:

1. Contract header (§3): `#version`, `#extension`s, header comment.
2. Precision defaults (ES) and compile-time constants, with units.
3. Block declarations (uniform, then storage), samplers, images.
4. Interface variables (`in`/`out`) in location order.
5. Helper functions, smallest scope first.
6. `main` last.

Naming:

- Blocks and structs: `UpperCamelCase` with a role suffix —
  `ToonParams`, `LightGrid`, `FaceParams`.
- Functions and locals: `lowerCamelCase` — `rampLookup`,
  `shadeFromSdf`.
- Constants: `UPPER_SNAKE` with units or domain in the name —
  `RAMP_STEPS`, `SDF_SOFTNESS_TEXEL`, `MAX_LIGHTS`.
- Coordinate spaces ride in variable names: `posWorld`, `posView`,
  `normalTangent`, `uvLightmap`. A vector whose space is not in its
  name (or its block's documented space) is a defect waiting for a
  second space to arrive.
- Stage interface names carry direction by declaration, not prefix
  archaeology: `in vec2 vUv;` is read at its declaration; do not
  invent `in_`, `out_`, `v_` dialects beyond the project's existing
  varying prefix convention, and keep that convention uniform per
  project.

Review ordinary functions above 70 physical lines. `main` in a
fragment shader that exceeds it is usually two passes pretending to
be one.

## 5. Stage interfaces and blocks

The stage interface is the contract the pipeline enforces worst and
the author must enforce best: GLSL links stages by matching
declarations, and several mismatches are silent (an unmatched `out`
is discarded; a mismatched block layout is undefined data).

Rules:

- **Explicit locations at every boundary.** Any variable the host
  sets by location (vertex attributes, fragment outputs, uniforms
  addressed by location) and any varying whose stages are compiled
  separately declares `layout(location = N)`. Compiler-assigned
  locations are for throwaway experiments, never for shipped code.
- **Interface blocks match field-for-field.** Where stages share an
  interface block, the block is declared from the same include unit
  in both stages — not retyped. Name, member order, types, and array
  sizes identical; the link gate (§2) verifies.
- **Flat where flat is meant.** Integer and ID varyings are declared
  `flat`; a smoothly interpolated ID is a bug that looks like art.
  Interpolation qualifiers (`smooth`, `flat`, `noperspective`) are
  part of the interface contract and appear in the header comment
  when they are load-bearing (per-ID ramps are the standing example:
  the ID must arrive un-interpolated).
- **Vertex outputs the fragment stage does not declare are waste**;
  fragment inputs the vertex stage does not write are undefined.
  Both are review findings, even when today's driver "works".
- **Geometry and tessellation stages** (where used) declare their
  primitive contracts in the header: input/output primitive types,
  `max_vertices`, and the per-vertex work bound. An unbounded
  amplification factor is unbounded GPU work (§9).

## 6. Layout: std140 and std430

Layout bugs do not crash; they render wrong colours with correct-looking
code. The rules below are the spec's (§7.6.2 / ES §12) made mechanical.

**std140 (uniform blocks):**

- Base alignment of `vec3`/`vec4` is 16 bytes; a `vec3` member is
  laid out — and padded — as if it were a `vec4`.
- Every array element's stride is rounded up to 16 bytes. An array of
  `float` costs 16 bytes per element, not 4.
- A struct's alignment is the maximum member alignment rounded up to
  16; structs in arrays stride by their padded size.
- A `mat3` occupies three 16-byte columns (48 bytes), not 36.

**std430 (storage blocks):** the same rules minus the 16-byte
rounding of array strides and struct alignment — which is precisely
why std140 and std430 versions of "the same" block are *different
layouts*. A block's layout qualifier is part of its identity; host
code names it.

House rules:

- Every uniform block declares `layout(std140, binding = N)`; every
  storage block `layout(std430, binding = N)`. A block without an
  explicit binding point depends on host introspection order — out
  of contract.
- Write the computed offsets as a comment on the block, and make the
  host-side struct match field-for-field (order, type, padding). The
  reviewer checks the comment against the spec rules, not against
  the author's memory of them.

```glsl
layout(std140, binding = 0) uniform ToonParams {
    vec4 skinTint;        // offset 0,  size 16
    vec4 shadowTint;      // offset 16, size 16
    float rampBias;       // offset 32
    float sdfThreshold;   // offset 36
    float sdfSoftness;    // offset 40 (texels)
    float idCount;        // offset 44 — count, passed as float by ABI
};                        // total 48 bytes (multiple of 16)
```

- Prefer `vec4` packing for groups of scalars that travel together;
  a trailing run of loose floats is where offset comments go stale.
- Dynamic indexing into uniform arrays is bounded by §9 like any
  other data-derived index; the bound is a named constant the host
  struct's array size matches.

## 7. Precision discipline

Desktop core GLSL defaults float precision to the implementation's
full range, which is why precision bugs emigrate to ES ports and
mobile drivers. The discipline is written for the strictest target
the shader declares.

- **ES: declare defaults explicitly.** Every ES stage sets
  `precision highp float;` (or a justified lower default) rather than
  inheriting the spec's stage defaults — the fragment stage has *no*
  default float precision in GLSL ES, and relying on a prefix someone
  else prepends is hidden behaviour.
- **Fragment `highp` is not guaranteed on ES.** Support is signalled
  by `GL_FRAGMENT_PRECISION_HIGH`. A shader that needs fragment
  `highp` (SDF evaluation, accumulation, anything whose error is
  visible as banding) declares that need in its header; the host
  checks the macro/support and the shader provides the named
  fallback (reduced effect, not garbage) where it is absent.
- **`mediump` is a range contract, not a hint.** ES `mediump` float
  guarantees only a 10-bit-exponent / 10-bit-mantissa class range
  (roughly ±2^14, ~3 decimal digits). Coordinates, accumulated
  values, and anything differenced (SDF gradients!) do not belong in
  `mediump` unless the error has been measured on the target and
  recorded. Colours and unit-interval factors usually do.
- **Per-variable qualifiers beat defaults** where a block mixes
  ranges: declare the field's qualifier in the block and say why in
  the offset comment.
- **`invariant` is a precision tool** (§11): where two passes must
  produce bit-identical positions or values, declare it and pay the
  optimization cost deliberately.
- Integer precision has the same shape: ES `mediump int` ranges are
  small; ID arithmetic and indexing on ES targets use `highp int`
  or the bound is proven to fit, in writing.

## 8. Types and implicit conversions

GLSL converts implicitly and silently: `int`→`float`, `uint`→`float`,
signed↔unsigned in several operator contexts, and scalar→vector in
constructors and assignments (§5.4.2 / §4.1.10). Every one of those is
a place where the code the reviewer reads is not the code the
compiler runs.

Rules:

- Write the conversion you mean: `float(count)`, `uint(index)`,
  `vec3(1.0)`. A shader that only compiles because of an implicit
  widening is defective even when today's result is correct — the
  next edit changes which conversion fires.
- Literals carry their type by construction: `1.0` is float, `1` is
  int, `1u` is uint. Mixed expressions get explicit casts at the
  boundary, not reliance on promotion order. There is no float
  suffix in GLSL; `1f` is an error, and code ported from HLSL/Cg
  carrying suffixes or `float3`-style type names is rewritten, not
  shimmed with macros.
- Vector constructors truncate silently: `vec3(vec4)` drops `w`,
  `vec2(vec3)` drops `z`. Where truncation is the intent, name it
  (`.xyz`, `.xy`) so the drop is visible at the read site.
- Boolean vectors and `bvec` results of comparisons are values, not
  control flow; converting a comparison chain into arithmetic on
  booleans-as-floats requires the conversion written out.
- Signed/unsigned mixing in one expression is a review finding on
  sight. IDs, indices, and counts pick one signedness per pipeline
  and convert at the boundary.

The negative-test set (§15) includes shaders that rely on each of
these; the project's review gate — not the compiler, which accepts
them — is what rejects them.

## 9. Bounded GPU work

A shader invocation cannot be interrupted, budgeted by the OS, or
killed cleanly. The bound is the author's, stated in advance.

- **Loops:** every loop's trip count is a compile-time constant, or
  derived from a uniform the shader clamps against a named maximum
  before the loop (`for (int i = 0; i < n; ++i)` with
  `n = min(uCount, MAX_COUNT)` written in the code, not the
  comment). Data-dependent early-outs are fine *inside* a bounded
  loop; they do not replace the bound. `while` loops over texture or
  buffer data carry the same named maximum plus a termination
  argument in a comment.
- **Dependent reads:** the header states the maximum
  texture-dependency chain per invocation (a sample whose coordinates
  come from a previous sample, recursively). Chains cost latency the
  ALU budget does not show; the estate default is ≤ 2 unless the
  shader's contract says otherwise with a measurement.
- **Compute:** `layout(local_size_x = …, …) in;` sizes are named
  constants with the total-invocations-per-workgroup product stated.
  Dispatch bounds arrive as uniforms/parameters with units
  (elements, texels, vertices) and every invocation checks its index
  against the count before any load or store — group-size rounding
  makes excess invocations the normal case, and an unchecked excess
  store is memory corruption with extra steps.
- **Recursion does not exist; neither do unbounded stacks.** GLSL
  has no recursion and no dynamic allocation; any algorithm sketch
  that needs them is reformulated iteratively with a named maximum
  depth before it is shader code.
- **Branching cost is stated, not assumed.** A divergent branch
  around texture work is a performance contract item (§14); a
  uniform branch is marked as such (`if (uMode == …)` where `uMode`
  is per-draw uniform) so the reviewer can price it.

## 10. Derivatives and control flow

Derivative intrinsics (`dFdx`, `dFdy`, `dFdxCoarse/Fine`, `fwidth`)
and implicit-LOD texture sampling are defined in the fragment stage
in terms of 2×2 pixel quads — and therefore only meaningful in
uniform control flow.

Rules:

- Every derivative use is listed in the contract header: intrinsic,
  operand, stage, and the control-flow story that keeps it uniform.
- Implicit-LOD sampling (`texture()`, `textureProj()`, …) inside
  divergent flow is undefined-value territory: restructure (hoist
  the sample, select after), or use an explicit form —
  `textureLod`, `textureGrad` — whose LOD/gradient does not depend
  on quad derivatives, and say which in the header.
- In compute shaders (ES 3.1 / desktop targets providing them via
  the relevant provisions), derivative and quad operations carry
  the workgroup-uniformity story explicitly; the default house
  position is: not used, unless the contract names them.
- `discard` is control flow with derivative consequences: samples
  after a conditional `discard` in the same invocation path are
  reviewed as divergent-flow samples, because on some paths they
  are.
- Interpolation of the value being differentiated (a varying read by
  `fwidth`) is the standard SDF anti-aliasing pattern and the
  standard trap: the varying must be `smooth`-interpolated and the
  SDF must be a function of the interpolated value, both stated in
  the header (see §16).

## 11. Determinism and driver variance

Two conforming drivers may produce different low bits for the same
shader. The sources of variance are known; the contract states which
ones the shader is exposed to and what it does about them.

- **Multiply-add contraction.** The spec permits a `a * b + c`
  expression to be evaluated as a fused multiply-add with a single
  rounding. Whether it is, is the driver's choice, and it can differ
  per expression. Where a value feeds a comparison, a hash, or a
  cross-pass match, restructure to make the rounding points explicit
  or accept and measure the variance.
- **`invariant`.** Where a vertex shader's `gl_Position` (or a
  varying) must be bit-identical across programs/passes — depth
  pre-pass vs colour pass is the standing case — declare the output
  `invariant`. Invariance is a constraint the author requests, with
  a real optimization cost; it appears exactly where the equality is
  required and nowhere as a habit.
- **ES precision ranges** (§7) are the largest variance source in
  the estate's target set: a `mediump` value is not "slightly less
  precise", it is a different number system with a smaller range.
- **The twin criterion applies to renders, not bits.** Estate rule
  (D-1397 as refined): shipped animation is judged byte-identical
  after stripping volatile metadata *or* within a measured GPU noise
  floor recorded per take. A shader change that moves renders by
  more than the recorded floor is a change of output, gated like
  one — "same source, new driver" is a rebuild event under §2, not
  an invisible refresh.
- **Frozen builds** (§2) are the control: source hash + compiler
  version + flags + target set. Determinism claims cite the build
  record, never the source file alone.

## 12. Extensions as contracts

An `#extension` directive is a requirement the shader places on its
host, in writing, at the top of the file.

- Placement: immediately after `#version`, before any other code
  (the spec's requirement), grouped, each with a one-line comment
  naming the feature it buys and the fallback if it is absent.
- Behaviour words are chosen deliberately: `: require` (hard fail —
  the shader's contract), `: enable` (same compile effect, softer
  intent), `: warn`, `: disable`. House default is `: require` for
  anything the code actually uses; a shader that compiles without
  its extension because nobody wrote the directive is relying on a
  driver's default-on behaviour — a defect.
- The host side is part of the contract: for each required extension
  the host checks support (GL extension string / ES extension list /
  SPIR-V capability on the Vulkan route) *before* creating the
  program, and the failure path is the named fallback of §1, not a
  compile error surfaced to a user.
- Core-promoted features are used in their core form at the target
  version that promotes them (e.g. separate shader objects at 410
  core), not via the extension spelling, when the declared target
  set allows it. The target set decides; the header records the
  decision.
- Vendor-prefixed extensions (`GL_NV_*`, `GL_AMD_*`, …) in shipped
  shaders require a named reason and a non-vendor path; they are
  the portability matrix's known holes, listed as such in §15's
  matrix record.

## 13. Estate uses

**torogao-render3d toon model (R8 engine parity).** The toon model is
the estate's flagship GLSL consumer: a painted face SDF, a per-ID
ramp, and a packed lightmap, under the canonical-base programme's
shader-data contract (Amendment A3: packed lightmap, per-ID ramp,
painted face SDF). Concretely, for this guide:

- The face SDF is sampled and thresholded in the fragment stage with
  `fwidth`-based softening (§10, §16); the SDF term is computed at
  the precision §7 requires — on ES targets that means `highp`, with
  the fallback named.
- The per-ID ramp indexes by an un-interpolated ID (§5 `flat` rule):
  material/region IDs arrive as data, never as smoothly varying
  values, and the ramp coordinate is computed from the ID by named
  arithmetic, not by a varying someone interpolated.
- The packed lightmap's channel packing is a data contract shared
  with the bake: the shader's header names the packing (which
  channel carries what) and the bake's record names the same packing
  in the same words. A packing change is a change to both artifacts
  in one commit.
- Terminology follows the estate register: in glTF-facing text the
  face channels are **morph targets** driven by the node's
  `weights`; the estate's **Fac_ channels** are the invariant names
  those targets carry. Shader uniforms that receive channel weights
  are named for the channel (`facBlink`, …), never for a platform's
  container word.

**lumen shaders.** Lumen's GLSL follows the same contracts; its
distinguishing obligation is that lumen output feeds deterministic
pipelines, so §11's build-record and noise-floor rules are load-
bearing there, not advisory.

**Studied-game shader RE — static-only.** Extracted or dumped shader
text from studied games is read, never executed: no compiling a
studied binary blob to "see what it does", no running the studied
program. Reading is static analysis — structure, interface, and
technique are the census yield; the text itself is Tier A reference
material and does not ship. Estate-original reimplementations are
written from the *reading notes*, under this guide, as new shaders
with their own contracts.

## 14. Performance

Budget per shader, stated in the header and measured on the target
driver:

- Fragment ALU and sample counts are contract numbers (§1), not
  vibes; a change that raises them amends the header in the same
  commit.
- Prefer explicit-LOD sampling in fullscreen passes (LOD is known:
  say it) over implicit derivatives the pass does not need.
- Uniform branches over per-fragment branches where the condition is
  genuinely uniform; the comment says why it is uniform.
- `precise`-style concerns do not exist in GLSL by that name; where
  contraction variance is a *performance* temptation (letting the
  driver fuse freely), §11 has already decided: determinism first
  where the output is gated, freedom elsewhere, stated either way.
- Measure with the vendor tooling of the target driver; a
  cross-driver performance claim cites both drivers' numbers or is
  withdrawn to the one measured.

## 15. Tests and review gates

Every shader change passes, in order:

1. **Compile matrix.** glslangValidator (and glslc where the project
   uses shaderc) across the declared target set: each desktop
   version, each ES version, each stage. Zero errors, zero new
   warnings. The matrix is a table in the build record — targets
   actually compiled, not targets intended.
2. **SPIR-V validation.** `spirv-val` clean on every SPIR-V artifact
   the build ships.
3. **Link gate.** Each program's stages compiled and linked together
   (glslangValidator multi-stage invocation or the host's headless
   link test); interface mismatches fail here, not at a user's
   first run.
4. **LSP clean.** glsl_analyzer reports no diagnostics on the file.
5. **Screenshot gate (visual shaders).** A render on target hardware
   compared against the expected frame under the estate's visual
   evaluation doctrine: written should-be-seen statement, judging-
   size crop, PASS/FAIL per item. Compilation cannot catch a shader
   that compiles and looks wrong.

**Half validation, half adversarial.** For every set of shaders that
must compile, the test set carries negative shaders that must *fail*,
one per rule that the compiler alone will not enforce for us:

- a block whose host struct offsets disagree with the std140 comment
  (caught by the layout test, not the compiler);
- a shader relying on an implicit int→float widening in a load-
  bearing expression (review-gate fixture);
- an implicit-LOD sample inside divergent flow;
- a loop whose bound is an unclamped uniform;
- a compute kernel missing its excess-invocation index check;
- a `: require` extension used but not declared in the header;
- an interpolated (non-`flat`) ID varying feeding a ramp lookup.

Each negative fixture names the rule it probes and the gate expected
to catch it. A fixture that starts passing its gate is a gate
regression, investigated like a failing test.

## 16. Complete reference shader

A fragment shader in the estate's toon style, kept deliberately small:
painted face SDF threshold with derivative softening, per-ID ramp
lookup, packed-lightmap term. Desktop 460 core target.

```glsl
#version 460 core
// toon_face.frag — torogao-render3d toon model, face pass.
// Stage: fragment. Desktop GLSL 460 core; SPIR-V via glslangValidator.
// Interface:
//   in:  location 0 vUv, location 1 vFaceId (flat)
//   out: location 0 fragColour (RGBA8, linear)
// Blocks:
//   binding 0: FaceParams (std140, host-owned, per character)
//   binding 1: sampler2D sdfTex    (painted face SDF, R8)
//   binding 2: sampler2D rampTex   (per-ID ramp, R8 x IDCOUNT)
//   binding 3: sampler2D lightTex  (packed lightmap; r = occlusion)
// Precision: desktop default highp. ES port: SDF term in highp (§7).
// Derivatives: fwidth(vSdfValue) — vSdfValue is smooth-interpolated
//   from a texture sample taken in uniform flow (§10).
// Work: 3 texture samples, 1 dependent read, no loops.

layout(std140, binding = 0) uniform FaceParams {
    vec4 skinTint;        // offset 0,  size 16
    vec4 shadowTint;      // offset 16, size 16
    float sdfThreshold;   // offset 32
    float rampRowCount;   // offset 36 — rows in rampTex
    float lightmapWeight; // offset 40
    float pad0;           // offset 44
};                        // total 48 bytes

layout(binding = 1) uniform sampler2D sdfTex;
layout(binding = 2) uniform sampler2D rampTex;
layout(binding = 3) uniform sampler2D lightTex;

layout(location = 0) in vec2 vUv;
layout(location = 1) flat in uint vFaceId;
layout(location = 0) out vec4 fragColour;

const float SDF_MIN_SOFTNESS = 1e-4;

void main() {
    // Uniform flow: all samples precede any data-dependent branch.
    float sdfValue = texture(sdfTex, vUv).r;
    float occlusion = texture(lightTex, vUv).r;

    // Derivative softening: one SDF texel of transition, floored so a
    // degenerate derivative cannot divide by zero downstream.
    float softness = max(fwidth(sdfValue), SDF_MIN_SOFTNESS);
    float lit = smoothstep(sdfThreshold - softness,
                           sdfThreshold + softness, sdfValue);

    // Per-ID ramp: the ID is data (flat), the row is named arithmetic.
    float row = (float(vFaceId) + 0.5) / rampRowCount;
    vec3 ramp = texture(rampTex, vec2(lit, row)).rgb;

    vec3 base = mix(shadowTint.rgb, skinTint.rgb, ramp.g);
    float light = mix(1.0, occlusion, lightmapWeight);
    fragColour = vec4(base * light, skinTint.a);
}
```

Note what the example demonstrates: the header carries the whole
contract; samples are hoisted into uniform flow before the
`smoothstep` (which is arithmetic, not a branch); the ID never passes
through an interpolator; the only division is by a host-supplied
count whose zero case is the host's contract breach, caught by the
host-side validation, not silently in the shader.

## 17. Neovim integration

- Language server: `glsl_analyzer` (1.7.1 on primo) via Diver
  `lsp/glslana_ls.lua`, attached to filetypes `comp`, `glsl`,
  `vert`, `frag`, `geom`, `tesc`, `tese`. Diagnostics and completion
  come from the analyzer; the compile gates of §2 remain the
  authority — an analyzer-clean shader still runs the matrix.
- Formatter: `clang-format` with the project's `.clang-format`. The
  analyzer is not the formatter of record.
- DAP: none catalogued in Diver for GLSL. Shader debugging is
  host-side and tool-specific (frame capture in the consuming
  application); no in-editor GPU debugging is promised by this
  guide, and any future wiring is recorded here when it lands.
- Filetype note: stage extensions (`.vert`, `.frag`, `.comp`) are
  the house convention (§3) and are what the LSP attaches to; a
  project that names everything `.glsl` sets the stage in the build
  record and accepts the weaker editor story knowingly.

## 18. Review card and validation

Before calling a shader done:

- [ ] Contract header present and accurate (targets, interface,
      blocks, precision, derivatives, work bound).
- [ ] `#version` first line; extensions declared, host check named.
- [ ] Explicit locations and bindings everywhere the host depends
      on them; interface blocks shared via include unit.
- [ ] std140/std430 offset comments verified against the spec rules;
      host struct matches field-for-field.
- [ ] Precision story per stage; ES fragment `highp` not assumed.
- [ ] No load-bearing implicit conversion; signedness consistent.
- [ ] Loops/dispatches bounded by named limits; dependent-read
      count in the header.
- [ ] Determinism story stated; `invariant` exactly where required.
- [ ] Compile matrix green; spirv-val clean; link gate passed.
- [ ] Negative fixtures for this shader's rules still fail their
      gates.
- [ ] Build record written: source sha256, compiler versions, flags,
      target set, artifact hashes.
- [ ] Screenshot gate passed on target hardware (visual shaders).

Validation performed for this guide (2026-11-26, primo):

- Toolchain presence and versions verified by direct probe:
  glslangValidator 16.6.0 (GLSL 4.60 / ESSL 3.20), glslc shaderc
  2026.4, spirv-val present on PATH, glsl_analyzer 1.7.1,
  clang-format present on PATH — all under `/usr/bin`.
- Diver pairing verified by static read: `lsp/glslana_ls.lua`
  present in both the Diver repo tree and the live
  `~/.config/nvim` config, wiring `glsl_analyzer` to the filetypes
  listed in §17.
- No estate shader has yet been gated under this guide; the §16
  reference shader is illustrative and is validated by the first
  project that adopts it, with the result recorded here.
