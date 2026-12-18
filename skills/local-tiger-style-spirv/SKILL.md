---
name: local-tiger-style-spirv
description: >
  Write or review SPIR-V build pipelines in the Owner's Tiger Style: safety-first
  standard treating SPIR-V as the estate's frozen shader interchange artefact
  between authoring languages and consumers. Use when writing, regenerating,
  refactoring, reviewing, or debugging shader build steps, .spv artefacts, or
  shader provenance records - especially the deterministic, hashed shader
  builds the scene-spec pipeline (D-1397) freezes. Toolchain pairing:
  glslangValidator / glslc as front ends, spirv-val as the hard validation
  gate, spirv-opt with a named ordered pass list, spirv-cross for
  cross-compilation and reflection, spirv-dis / spirv-as for inspection.
  Covers provenance manifests (source hash, compiler + version, flags, target
  env), capability/extension declaration, reflection-verified interfaces,
  pinned bounded optimization, byte-identical rebuilds, and half-adversarial
  module tests. Trigger keywords: SPIR-V, spirv, spirv-val, spirv-opt,
  spirv-cross, spirv-dis, glslangValidator, glslc, target env.
license: Apache-2.0
compatibility: >
  Requires the Khronos SPIR-V toolchain (glslang, shaderc, SPIRV-Tools, SPIRV-Cross). Verified on primo 2026-11-26: Vulkan SDK 1.4.363.0 packages (glslang 16.6.0, shaderc 2026.4, SPIRV-Tools v2026.4, SPIRV-Cross 1.4.363.0) on PATH at /usr/bin. spirv-reflect is NOT installed on primo; reflection runs through SPIRV-Cross until that changes. Usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: spirv
    lsp: none (binary interchange format; authoring languages carry their own)
    formatter: none (never hand-format a binary; spirv-dis output is read-only)
    linter: spirv-val
    dap: not-configured
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style SPIR-V

> **Cross-pointer:** Vulkan ray-query effects/bakes and Vulkan Video decode are housed in `local-tiger-style-vulkan` (landed 2026-12-01); this skill covers the SPIR-V interchange/build side only.

## Purpose

Apply the Owner's Tiger Style standard to SPIR-V: not a language you author,
but the frozen artefact every estate shader passes through. Priority
order, always: **Safety > Performance > Developer Experience.** The
full guide lives in
[references/TIGER_STYLE_SPIRV.md](references/TIGER_STYLE_SPIRV.md);
this file is the operational core. When the two disagree, the full
guide wins. Authoring rules live in the source-language skills
(local-tiger-style-glsl, local-tiger-style-slang,
local-tiger-style-wgsl); consumption rules live in
local-tiger-style-vulkan. This skill governs the boundary: how a
compiled module is produced, proven, frozen, and handed over.

## Estate Ground Truth (verified on primo, 2026-11-26)

- One pinned toolchain, from the Vulkan SDK 1.4.363.0 Arch packages
  (spirv-tools, spirv-headers, glslang, shaderc, vulkan-tools, all
  `1.4.363.0-1`), on PATH at `/usr/bin`:
  - `glslangValidator` / `glslang`: glslang **16.6.0** (GLSL 4.60,
    ESSL 3.20).
  - `glslc`: shaderc **2026.4** (libshaderc 1.4.363.0).
  - `spirv-val`, `spirv-opt`, `spirv-as`, `spirv-dis`, `spirv-link`:
    SPIRV-Tools **v2026.4**.
  - `spirv-cross`: SPIRV-Cross, Vulkan SDK **1.4.363.0**.
- `spirv-reflect` is **not installed** on primo. Reflection is done
  with SPIRV-Cross (`spirv-cross --reflect` or its API) until a lane
  installs and verifies spirv-reflect; do not write build steps that
  call it.
- Versions not listed here are unverified. Never record a version a
  command did not print.

## Workflow

1. Declare the compile matrix before compiling anything: source
   modules × stages × target environments (e.g. `vulkan1.3`,
   `spirv1.6`) × consumers (Vulkan direct, SPIRV-Cross to
   HLSL/MSL/GLSL). The matrix is a finite, enumerated list in the
   build record — never "all targets".
2. Compile each cell with the pinned front end for its source
   language (`glslangValidator` or `glslc` for GLSL, `slangc` for
   Slang), with every flag written out in the build script. No flag
   is inherited from the environment silently.
3. Record provenance beside every `.spv`: source path + source
   SHA-256, compiler name + exact version string, full flag list,
   target environment, SPIR-V version of the module.
4. Gate on `spirv-val` against the declared target environment.
   A module that does not validate does not ship, freeze, or get
   optimized further. Zero errors, zero new warnings.
5. Optimize only through a named, ordered pass list recorded in the
   build script (or a named spirv-opt preset the guide sanctions),
   then re-validate. Re-run reflection after optimization — passes
   may legally change the interface's decoration details.
6. Verify the interface by reflection (SPIRV-Cross), never by
   reading the source: entry points, descriptor sets/bindings,
   push-constant ranges, specialization constants. Diff the
   reflection against the consumer's expectation; a mismatch fails
   the build.
7. Hash the final `.spv` (SHA-256) and freeze it with its provenance
   manifest. Where a scene spec consumes the shader (D-1397), the
   spec records the hash, not the path alone.

## Operating Rules

- **A .spv is a build artefact, never a source.** Nobody edits,
  patches, or hand-assembles a shipped module. `spirv-dis` output is
  for reading; a fix goes into the source shader and recompiles
  through the whole pipeline. A hand-assembled module in a test
  corpus is labelled a fixture, never a deliverable.
- **Provenance is part of the artefact.** A `.spv` without its
  manifest (source hash, compiler + version, flags, target env) is
  an orphan: it cannot be reproduced, so it cannot be trusted, so
  it does not ship.
- **spirv-val clean is a hard gate, not a health check.** It runs on
  the unoptimized module AND again after every optimization step,
  always against the target environment the consumer will load it
  under (`--target-env` named explicitly).
- **No "optimize" as a vibe.** Optimization is a named, ordered list
  of passes (or one named preset: `--legalize-hlsl`, `-O`, `-Os`
  only where the guide's §6 conditions hold), pinned with the
  toolchain. Adding, removing, or reordering a pass is a deliberate
  change, reviewed like a source change, with re-validation and a
  new frozen hash.
- **Capabilities and extensions are declared per module.** The build
  record lists every capability beyond the target environment's core
  set and every `OpExtension` the module uses. A consumer must be
  able to answer "can my device run this?" from the record, without
  disassembling anything.
- **Reflection is the interface contract.** Descriptor layouts,
  entry-point names, and stage I/O are checked from the compiled
  module by reflection. What the source "obviously" declares is not
  evidence; front ends rename, merge, and strip.
- **Determinism is D-1397 applied to shaders.** Same source + same
  pinned toolchain + same flags → byte-identical `.spv`. A rebuild
  that differs is a defect to explain (toolchain drift, embedded
  paths, uninitialized front-end state), not a curiosity to ignore.
- **Toolchain upgrades are events, not drift.** Moving glslang,
  shaderc, SPIRV-Tools, or SPIRV-Cross means: full recompile of the
  matrix, full re-validation, reflection diff on every module, new
  frozen hashes, and the version change recorded in the build
  record. Track Khronos releases deliberately (the MCP-currency
  habit, D-646, applied to compilers); never let a package upgrade
  silently re-freeze the shader set.
- **Bounded work.** The matrix is enumerated, pass lists are finite
  and named, and build time per module is measured and recorded
  when the matrix grows. A build step that loops "until it looks
  right" does not exist.
- **Target env is chosen per consumer, once, in writing.** Vulkan
  1.3 consumers get SPIR-V 1.6 under `vulkan1.3`; a downlevel
  consumer gets its own matrix cell and its own artefact — never a
  silently down-converted shared module.
- **Cross-compiled output is a new artefact.** SPIRV-Cross output
  (HLSL/MSL/GLSL) carries its own provenance (source .spv hash +
  spirv-cross version + flags) and is re-checked by its own
  consumer-side gate (the HLSL/GLSL guides' compile gates). It is
  never assumed equivalent to the module it came from.
- **Failure is loud and early.** Any gate failure stops the pipeline
  cell, names the module, stage, and tool output, and leaves the
  last good frozen artefact untouched. No partial freezes.

## Output Contract

SPIR-V work you produce for the Owner must: ship every `.spv` with a
provenance manifest; pass `spirv-val` clean against its declared
target environment before and after optimization; name its
optimization passes as an ordered list; declare capabilities and
extensions in the build record; verify interfaces by reflection;
rebuild byte-identically from the recorded source + toolchain; and
pass the review checklist below.

## Review Checklist

- [ ] Compile matrix enumerated (sources × stages × target envs × consumers).
- [ ] Provenance manifest beside every .spv (source hash, compiler + version, flags, target env).
- [ ] spirv-val clean pre- and post-optimization, `--target-env` explicit.
- [ ] Optimization = named ordered pass list (or sanctioned preset); no bare `-O` drift.
- [ ] Capabilities/extensions beyond core declared per module.
- [ ] Interface verified by reflection and diffed against consumer expectation.
- [ ] SHA-256 recorded; frozen artefact rebuilds byte-identical.
- [ ] Toolchain versions in the record are versions commands printed.
- [ ] Adversarial fixtures (malformed / capability-violating modules) still rejected by spirv-val.
