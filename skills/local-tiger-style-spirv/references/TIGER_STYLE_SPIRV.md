<!--
===============================================================================
TIGER_STYLE_SPIRV.md
Tiger Style for SPIR-V — reference for the tiger-style-spirv skill
===============================================================================

A safety-first SPIR-V build-pipeline standard, written as Markdown. This
file is the full reference; SKILL.md is the operational core. When the
two disagree, this document wins.

Priority:
    1. Safety
    2. Performance
    3. Developer Experience

This document is an independent SPIR-V adaptation of TigerBeetle's
Tiger Style engineering philosophy. It is not an official TigerBeetle
document and not a Khronos document.

Primary sources: the SPIR-V Specification (Khronos, unified1) and the
SPIRV-Tools / SPIRV-Cross / glslang documentation for the pinned
toolchain. Section references (§) below point at this guide unless a
spec section is named explicitly.

Rendering layers used by this file:
    - CommonMark/GFM Markdown
    - Raw HTML
-->

# Tiger Style for SPIR-V

**Safety > performance > developer experience.**

A practical build-pipeline standard for SPIR-V on Arch Linux, with
emphasis on SPIR-V as the estate's frozen shader interchange format:
authored in GLSL, Slang, or WGSL; consumed by Vulkan directly or
cross-compiled by SPIRV-Cross to HLSL, MSL, or GLSL. This is an
independent interpretation of
[TigerBeetle's Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md),
not an official TigerBeetle or Khronos document.

SPIR-V is not authored by hand in this house. It is *produced*, and
everything in this guide follows from that: the discipline is the
discipline of build artefacts — provenance, validation, determinism,
freezing — applied to shader modules.

| Policy | Baseline |
| --- | --- |
| Format | SPIR-V 1.0–1.6 (Khronos SPIR-V Specification, unified1) |
| Role | Frozen interchange artefact between authoring languages and consumers |
| Front ends | `glslangValidator` 16.6.0, `glslc` (shaderc) 2026.4, `slangc` (per the Slang guide) |
| Validator | `spirv-val` (SPIRV-Tools v2026.4) — hard gate |
| Optimizer | `spirv-opt` (SPIRV-Tools v2026.4) — named pass lists only |
| Cross-compiler / reflection | `spirv-cross` (SPIRV-Cross, Vulkan SDK 1.4.363.0) |
| Inspection | `spirv-dis`, `spirv-as` (read-only in the pipeline; §12) |
| Toolchain pin | Vulkan SDK 1.4.363.0 Arch packages, verified on primo 2026-11-26 |
| Reflection (spirv-reflect) | NOT installed on primo — unverified, do not invoke (§8) |
| Primary platform | Arch Linux (primo); consumers per the compile matrix |
| Document reviewed | 2026-11-26 |

## Contents

- [1. Engineering contract](#1-engineering-contract)
- [2. Where SPIR-V sits](#2-where-spir-v-sits)
- [3. Toolchain and build trust](#3-toolchain-and-build-trust)
- [4. The module contract: provenance](#4-the-module-contract-provenance)
- [5. The validation gate](#5-the-validation-gate)
- [6. Optimization discipline](#6-optimization-discipline)
- [7. Capabilities and extensions](#7-capabilities-and-extensions)
- [8. Reflection: interfaces are checked, never assumed](#8-reflection-interfaces-are-checked-never-assumed)
- [9. Determinism and freezing (D-1397)](#9-determinism-and-freezing-d-1397)
- [10. The compile matrix: bounded work](#10-the-compile-matrix-bounded-work)
- [11. Cross-compilation consumers](#11-cross-compilation-consumers)
- [12. Disassembly and debugging](#12-disassembly-and-debugging)
- [13. Toolchain currency](#13-toolchain-currency)
- [14. Tests: half validation, half adversarial](#14-tests-half-validation-half-adversarial)
- [15. Complete reference build](#15-complete-reference-build)
- [16. Review card and validation](#16-review-card-and-validation)

## 1. Engineering contract

Correctness comes before speed. Speed comes before convenience when
the tradeoff is real. For an interchange format, "correctness" has a
specific shape: the module validates under the environment it will
run in, its interface is what the consumer was written against, and
anyone can reproduce it bit-for-bit from the record.

Every shipped module must identify:

1. Its source: path, language, and SHA-256 of the source file.
2. Its producer: compiler name, exact version string the binary
   printed, and the complete flag list.
3. Its target environment (e.g. `vulkan1.3`) and the SPIR-V version
   in its header.
4. Its capabilities and extensions beyond the environment's core set
   (§7).
5. Its interface, as reflection reports it (§8) — entry points,
   descriptor sets and bindings, push-constant ranges, specialization
   constants.
6. Its own SHA-256, recorded wherever the module is consumed (build
   record, asset manifest, scene spec).
7. The evidence: spirv-val output (clean), the optimization pass
   list, and the reflection diff result.

A module missing any of these is not "mostly documented". It is an
orphan artefact, and orphan artefacts do not ship.

Use this rule for exceptions: name the rule, explain the need, bound
the resulting risk, and record a test or review condition. An
exception belongs in the build record beside the module it covers.
Blanket waivers do not exist.

## 2. Where SPIR-V sits

```
 GLSL ──glslangValidator / glslc──┐
 Slang ──slangc───────────────────┼──► .spv ──spirv-val──► gate
 WGSL ──naga (per WGSL guide)─────┘        │
                                           ├─► Vulkan (direct consumption)
                                           ├─► spirv-opt (named passes) ─► re-validate
                                           └─► spirv-cross ─► HLSL / MSL / GLSL
```

Three consequences:

- **Authoring bugs and pipeline bugs are different bugs.** A wrong
  pixel with a validating, reflection-clean module is an authoring
  problem (source-language guides). A module that fails validation,
  drifts between rebuilds, or reflects an interface the consumer did
  not expect is a pipeline problem — this guide.
- **Each arrow is a trust boundary.** Nothing crosses an arrow on
  assumption: the front end's output is validated, the optimizer's
  output is re-validated and re-reflected, the cross-compiler's
  output is re-gated by its own language's rules (§11).
- **The .spv is the narrow waist.** Freezing at the waist — one
  hashed artefact per (source, stage, target env) — is what lets a
  scene spec (D-1397) name its shaders exactly, and lets three
  consumers share one proven module instead of three hopeful
  recompiles.

## 3. Toolchain and build trust

Pin the whole toolchain, not just the front end. A version bump in
spirv-opt changes output bytes as surely as a bump in glslang.

Verified on primo, 2026-11-26 (`which` + `--version` per tool;
Arch packages all `1.4.363.0-1`, binaries at `/usr/bin`):

| Tool | Verified version | Source of the number |
| --- | --- | --- |
| glslangValidator / glslang | 16.6.0 (GLSL 4.60, ESSL 3.20) | `glslangValidator --version` |
| glslc (shaderc) | 2026.4 (libshaderc 1.4.363.0) | `glslc --version` |
| spirv-val / spirv-opt / spirv-as / spirv-dis / spirv-link | SPIRV-Tools v2026.4 | `spirv-val --version` |
| spirv-cross | Vulkan SDK 1.4.363.0 | `spirv-cross --version` banner |
| spirv-reflect | **not installed** | `which spirv-reflect` — absent |

Rules:

- Record version strings as the tools print them. "Vulkan SDK
  1.4.363" is a package label; `SPIRV-Tools v2026.4` is what
  spirv-val printed. The manifest carries the printed string.
- The build must fail loudly if a tool is missing or its version
  does not match the pin. A build that silently falls back to
  whatever `spirv-val` is on PATH has no pin.
- There is no LSP, formatter, or DAP for SPIR-V itself, and that is
  correct, not a gap: nobody edits the binary. Source-side tooling
  belongs to the authoring languages' guides. `spirv-dis` output is
  the reading format (§12).

## 4. The module contract: provenance

Every `.spv` ships with a manifest. One manifest per module, stored
beside the artefact, in a form a script can diff. Minimum fields:

```yaml
module: toon_fragment.spv
source:
  path: shaders/toon.frag
  language: glsl
  sha256: <hash of the source file>
producer:
  tool: glslangValidator
  version: "Glslang Version: 11:16.6.0"   # as printed, trimmed per record convention
  flags: ["-V", "--target-env", "vulkan1.3", "-Os"]  # full list, in order
target_env: vulkan1.3
spirv_version: "1.6"
capabilities_beyond_core: []              # §7
extensions: []                            # §7
optimization:
  tool: spirv-opt
  passes: []                              # §6 — ordered; empty means none
sha256: <hash of the final .spv>
```

- The flags list is the *complete* list, in invocation order,
  including input/output paths normalized to the build root.
  "Compiled with glslang, default settings" is not a manifest.
- Optimization is part of provenance: the pass list lives here and
  in the build script (§6), and the two must agree.
- Manifests are generated by the build, never written by hand after
  the fact. A hand-written manifest describes the build someone
  remembers, not the build that ran.

## 5. The validation gate

`spirv-val` is the hard gate. It runs:

1. On the front end's raw output, before any optimization.
2. After optimization, on the exact bytes that will freeze.
3. Always with `--target-env` naming the consumer's environment.
   Validating "for SPIR-V 1.6" when the consumer loads under
   Vulkan 1.0 rules proves the wrong thing — the environment, not
   the version number alone, defines what is legal (which
   capabilities may be used, which operand rules apply).

```bash
spirv-val --target-env vulkan1.3 toon_fragment.spv
```

Gate conditions:

- Exit status zero and no diagnostics. A warning that "doesn't
  matter" gets fixed in the source or waived in the build record
  with a named reason (§1 exception rule); it does not get ignored
  by habit.
- A module that fails validation is not optimized "to see if it
  helps", not cross-compiled, and not frozen. The pipeline cell
  stops (§15).
- Validation is per matrix cell. A module validated for `vulkan1.3`
  says nothing about the same source compiled for `vulkan1.0`.

What spirv-val does *not* prove: that the interface matches the
consumer (§8), that the shader computes the right thing (authoring
guides + on-hardware evidence), or that the module will perform.
Validation is the floor, not the ceiling.

## 6. Optimization discipline

Optimization is a transformation of a proven artefact, so it is
specified like one:

- **Named, ordered pass lists.** The build script names each pass
  (`--eliminate-dead-const`, `--inline-entry-points-exhaustive`, …)
  in order. Order matters; passes interact. The list is finite,
  reviewed, and diffed like source.
- **Presets are names, not vibes.** `spirv-opt -O` and `-Os` are
  acceptable only when the build record names the preset *and* the
  SPIRV-Tools version whose preset definition applies — a preset is
  an abbreviation for a list that upstream can change between
  releases, which is exactly why the version pin (§3) is part of
  the contract. When a module's output is frozen into a scene spec,
  prefer the explicit list: the spec's hash should not depend on a
  preset definition nobody wrote down.
- **Legalization is its own named step.** `--legalize-hlsl` (for
  modules Slang or GLSL produced with HLSL-style semantics) is
  recorded as legalization, not lumped under "optimization", and
  the module is validated after it like any other transform.
- **Re-validate and re-reflect after optimizing.** Passes may strip
  decorations, renumber IDs, and alter name/debug info. The frozen
  artefact is the post-optimization bytes; all evidence (§1) is
  gathered on those bytes.
- **Measure.** When a pass list is proposed, the record shows what
  it bought: module size and, where it matters, on-hardware timing
  before/after. A pass that buys nothing measurable is removed —
  every pass is attack surface for miscompilation and drift.
- **Bounded.** The pass list has a stated length and the build
  measures per-module optimization time when the matrix grows
  (§10). There is no "run spirv-opt until convergence" step;
  spirv-opt runs the list once.

## 7. Capabilities and extensions

A SPIR-V module declares what it needs through `OpCapability` and
`OpExtension`. The pipeline's job is to make that declaration
legible to consumers before load time:

- The build record (§4) lists, per module, every capability beyond
  the target environment's core set and every extension named by
  `OpExtension`. `spirv-dis` or reflection output is the source of
  this list — it is extracted, never transcribed from what the
  source author *intended* to use.
- A new capability appearing in a module's list is a reviewable
  event: it changes the device set that can run the module. The
  diff shows up in the build record review, not at runtime on
  someone's hardware.
- Front-end flags that *request* capabilities (storage formats,
  16-bit types, subgroup features, ray features) are part of the
  flag list in the manifest, so the request and the resulting
  declaration can be checked against each other.
- Consumers fail closed: a host that cannot satisfy a module's
  declared capability set rejects the module at load with a named
  reason. "It probably still runs" is how capability drift ships.

## 8. Reflection: interfaces are checked, never assumed

The compiled module — not the source — is the authority on the
interface, because front ends rename entry points, merge variables,
strip unused bindings, and lay out blocks by rules the source only
hints at.

- Reflect every frozen module and diff the result against the
  consumer's expectation: entry-point names and stages, descriptor
  set/binding pairs and their types, push-constant block size,
  specialization constants and their default values, stage I/O
  locations where the consumer wires them manually.
- On primo, reflection runs through **SPIRV-Cross**:
  `spirv-cross module.spv --reflect` (JSON) or the SPIRV-Cross API
  from the host language. **spirv-reflect is not installed on
  primo** (verified 2026-11-26); build steps must not call it
  until a lane installs it, verifies its version, and updates this
  guide's §3 table. Writing a pipeline against an unverified tool
  is how builds pass on one machine and fail on another.
- A reflection mismatch fails the build cell. It is never resolved
  by editing the consumer to match whatever came out, without a
  human deciding which side is wrong — that decision is the review.
- Reflection runs again after optimization (§6) and after any
  toolchain change (§13). The interface is a property of the exact
  frozen bytes.

## 9. Determinism and freezing (D-1397)

The estate's shipped-animation rule — a frozen, hashed spec compiled
deterministically — applies to shaders unchanged:

- **Byte-identical rebuilds.** Same source hash + same pinned
  toolchain + same recorded flags ⇒ byte-identical `.spv`. This is
  a tested property (§14), not a hope: front ends embed no
  timestamps in module output, so a differing rebuild means
  something in the inputs differed. Find it; do not re-freeze over
  it silently.
- **Freeze with the hash.** Where a scene spec, asset manifest, or
  release record names a shader, it names the module's SHA-256.
  Loading code that can check the hash does check it.
- **Debug info is a build choice, recorded.** `-g` / `--debug-info`
  and name-section content change the bytes. Staging builds may
  carry debug info; frozen builds carry exactly what the manifest
  says they carry — the flag is in the list either way.
- **Paths do not leak.** Compile from the build root with relative
  paths so debug info and manifests do not embed machine-specific
  absolute paths; a hash that changes per machine is not a freeze.

## 10. The compile matrix: bounded work

The matrix is the unit of bounded work for the pipeline:

- Enumerated axes: source modules × stages × target environments ×
  consumers. Written down in the build record before the build
  runs. Adding a cell is a deliberate, visible change.
- Each cell is independent: compile → provenance → validate →
  (optimize → re-validate) → reflect → hash. A failing cell stops
  itself, not silently the whole matrix, and never partially
  freezes.
- Build time is measured per cell when the matrix changes size, and
  the total is recorded. A matrix whose build time nobody knows is
  a matrix that will grow until it hurts.
- No cell is produced "just in case". A target environment or
  consumer with no shipping consumer is removed from the matrix;
  it can be re-added by the same deliberate act that added it.

## 11. Cross-compilation consumers

SPIRV-Cross output (HLSL, MSL, GLSL) is a *new artefact* with its
own provenance: source `.spv` hash, spirv-cross version, and its
flag list (target shader model / MSL version / GLSL version are
flags, and they are recorded).

- The output is gated by its own language's rules: HLSL output goes
  through the HLSL guide's compile gate, GLSL output through the
  GLSL guide's. "spirv-cross exited zero" proves translation, not
  correctness.
- Version and flavour options (`--hlsl --shader-model 60`,
  `--msl-version`, `--version 460`) are matrix decisions (§10),
  pinned per consumer, never per-run improvisation.
- Reflection data used to generate host-side layout code comes from
  the same frozen module the cross-compiler consumed (§8) — never
  from a second compile that merely *should* match.
- Round-trip claims are banned unless tested: SPIRV-Cross output
  recompiled to SPIR-V is a different module, with its own manifest
  and hash. It is never presented as "the same shader".

## 12. Disassembly and debugging

- `spirv-dis` is the reading tool: for capability extraction (§7),
  for diffing two modules' structure, for confirming what a pass
  changed. Its output is evidence, attached to reviews when a
  module's internals are the question.
- `spirv-as` exists for assembling test fixtures (§14) and for
  nothing else in the pipeline. A shipped module that passed
  through a human-edited assembly step has left the provenance
  chain; there is no manifest honest enough to describe it.
- When a module misbehaves on hardware: validate (§5), reflect
  (§8), disassemble, and compare against the previous frozen
  module's disassembly before touching the source. Half of
  "shader bugs" at this layer are interface drift, and the
  disassembly diff shows it directly.
- Binary diffs of `.spv` files are near-useless (ID renumbering);
  diff disassembly or reflection JSON instead.

## 13. Toolchain currency

Compiler toolchains drift exactly like MCP servers do, and the
estate's currency rule (D-646) adapts directly:

- Track Khronos releases of glslang, shaderc, SPIRV-Tools, and
  SPIRV-Cross deliberately. An upgrade is a scheduled event with an
  owner, not a side effect of a system package update.
- The upgrade procedure is fixed: bump the pin (§3), recompile the
  full matrix, re-validate every cell, reflection-diff every
  module, investigate every byte change (expected ≠ explained is a
  stop), re-freeze with new hashes, and record the version change
  in the build record with the date.
- Until the procedure completes, the old pin remains the toolchain
  of record and builds keep using it. Two half-upgraded states is
  the failure mode this section exists to prevent.
- A toolchain that cannot be upgraded because a module's behaviour
  changes unexplainedly is a finding, reported with the module and
  the diff — not a silent permanent freeze.

## 14. Tests: half validation, half adversarial

The pipeline's own test corpus splits in half, per house rule.

**Validation half** — modules and builds that must succeed:

- Golden modules per (language, stage, target env) cell: known
  sources compiled by the pinned toolchain must validate clean,
  reflect the recorded interface, and hash to the recorded value.
- Rebuild determinism: a clean rebuild of the frozen set reproduces
  every hash byte-identically (§9).
- Optimization equivalence: the sanctioned pass lists keep golden
  modules valid and interface-stable (reflection diff empty).

**Adversarial half** — inputs the pipeline must reject or survive:

- Malformed modules: truncated binaries, bad magic, corrupt header
  version/generator fields — `spirv-val` must reject, never crash
  the build driver.
- Capability-violating modules: a module declaring a capability
  outside its target environment's rules must fail the §5 gate
  under that `--target-env` (and the corpus records that it
  *passes* under an environment that allows it — the gate is the
  environment, not the module's existence).
- Interface-drift fixtures: a module whose bindings were renumbered
  or whose entry point was renamed must fail the §8 reflection
  diff, not load successfully against a stale consumer.
- Assembled fixtures for these cases are built with `spirv-as` and
  labelled fixtures (§12); they live in the test tree, never in a
  shipping artefact path.
- Provenance attacks: a `.spv` whose manifest hash does not match
  its bytes must fail the freeze/load check. If nothing checks,
  that absence is the finding.

A pipeline change is done when both halves pass: the golden set
still freezes identically (or re-freezes by the §13 procedure), and
the adversarial set is still rejected.

## 15. Complete reference build

One matrix cell, end to end (GLSL fragment shader for a Vulkan 1.3
consumer; the build script form the estate uses — every step named,
every failure loud):

```bash
#!/usr/bin/env bash
set -euo pipefail

SRC="shaders/toon.frag"
SPV="build/shaders/toon_fragment.spv"
TARGET_ENV="vulkan1.3"

# Pin check: the toolchain of record, or stop.
glslangValidator --version | grep -q "16.6.0" \
    || { echo "glslang pin mismatch"; exit 1; }

mkdir -p "$(dirname "$SPV")"

# Compile (complete flag list; this exact list goes in the manifest).
glslangValidator -V --target-env "$TARGET_ENV" "$SRC" -o "$SPV"

# Gate 1: validate the raw module.
spirv-val --target-env "$TARGET_ENV" "$SPV"

# Optimize: named, ordered passes (here: none beyond the front
# end's own -Os equivalent is a legitimate recorded choice — the
# empty list is written down, not implied). With passes:
#   spirv-opt --eliminate-dead-const --inline-entry-points-exhaustive \
#       "$SPV" -o "$SPV.opt" && mv "$SPV.opt" "$SPV"
#   spirv-val --target-env "$TARGET_ENV" "$SPV"   # Gate 2: re-validate.

# Interface: reflection, diffed against the consumer's expectation.
spirv-cross "$SPV" --reflect > "$SPV.reflect.json"
# (build driver diffs $SPV.reflect.json against the recorded
#  expectation file; a mismatch exits nonzero here.)

# Freeze: hashes for the manifest.
sha256sum "$SRC" "$SPV"
```

## 16. Review card and validation

Before calling a module (or a pipeline change) done:

- [ ] Matrix cell enumerated; target env named.
- [ ] Manifest complete and build-generated (source hash, printed
      compiler version, full ordered flags, target env).
- [ ] spirv-val clean pre- and post-optimization under the
      declared `--target-env`.
- [ ] Optimization = named ordered pass list or named preset +
      pinned SPIRV-Tools version; measured benefit recorded.
- [ ] Capabilities/extensions beyond core extracted and recorded.
- [ ] Reflection diffed against consumer expectation; mismatch
      would fail the build.
- [ ] Frozen hash recorded at every consumption site; clean
      rebuild reproduces it byte-identically.
- [ ] Both test halves pass (§14).

Validation performed 2026-11-26 (toolchain verification on primo,
via `~/workspace/bin/primo-ssh`):

- `which`: glslangValidator, glslc, spirv-val, spirv-opt,
  spirv-cross, spirv-dis, glslang, spirv-as, spirv-link all at
  `/usr/bin`; spirv-reflect absent.
- `glslangValidator --version`: Glslang Version 11:16.6.0;
  ESSL 3.20; GLSL 4.60.
- `spirv-val --version` / `spirv-opt --version`: SPIRV-Tools
  v2026.4 (v2026.4.rc2-0-gef96ed763).
- `glslc --version`: shaderc 2026.4; libshaderc 1.4.363.0.
- `spirv-cross --version`: git commit banner, Vulkan SDK
  1.4.363.0, timestamp 2026-10-02.
- Packages (pacman): spirv-tools, spirv-headers, glslang, shaderc,
  vulkan-tools — all 1.4.363.0-1 (shaderc 2026.4-1).

Not yet performed (unverified, do not cite as done): a golden-module
freeze/rebuild cycle under this guide, and the §14 adversarial
corpus. Those land with the first pipeline that adopts the guide,
and this section is updated when they do.
