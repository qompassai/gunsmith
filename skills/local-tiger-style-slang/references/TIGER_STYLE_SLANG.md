<!-- TIGER_STYLE_SLANG.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Slang

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0
**Validation pin:** Slang 2026.18.3, SPIR-V first
**Review targets:** 100 columns, ~70 lines/function
**Platform emphasis:** Arch Linux; one source, many GPU targets

Slang (shader-slang) is an HLSL-family language compiling one source
to SPIR-V, GLSL, HLSL, Metal, WGSL, CUDA, and CPU targets. Independent
adaptation of TigerBeetle's Tiger Style and Tiger Style for Lua v1.0,
not an official TigerBeetle standard. **MUST** = safety requirement;
**SHOULD** = default changeable with a documented reason. Line/column
targets are review aids: never damage formatter output for a metric.
Language facts and project policy are kept separate.

**Name warning:** two unrelated tools are called Slang. This guide is
the *shader* language (`slangc`, `slangd`, `.slang`). It is not
MikePopoloski's SystemVerilog compiler — which is what Diver's
`linters/slang.lua` wires, for `systemverilog` — and Arch's `slang`
package is the S-Lang library, which MUST NOT be installed "for Slang
support". Verify sources mention SPIR-V/HLSL/`slangc` before applying them.

**Toolchain note:** validated against that pin, but a
2026-12-01 probe found no such tree, `slangc`/`slangd`, or Vulkan SDK
copy on primo (light probe; deeper tree not excluded). Locate or
install a pinned release tree before invoking it — not on PATH by
default. Record slangc version and full flags in every build record.

## 1. The Contract

A shader runs massively parallel, no exceptions, no debugger the
author controls; correctness is per target, by a compiler the host
runs. Lean on what can be checked: verified capability declarations,
kernel-enforced bounds, a compile matrix actually run. Per entry
point: **host-validated parameters → capability check (compile time)
→ bounds check (per thread) → bounded computation → writes only to
declared resources**. A reviewer must identify target set, entry
points, resources, index invariants, and determinism story without
reverse-engineering hidden conventions.

## 2. Language Assumptions

Slang extends HLSL: valid HLSL is broadly valid Slang. Additions leaned
on: modules/`import`, interfaces with associated types, generics,
autodiff, capabilities. Verify HLSL habits against the Slang guide at
each generalization (parameter blocks, generics over resources).

- Entry points use `[shader("compute")]`-style attributes. slangc can
  deduce entry and stage for SPIR-V, Metal, CUDA, and OptiX; for
  other targets (HLSL especially) pass `-entry` and `-stage`
  explicitly.
- Matrix layout follows HLSL semantics (column-major) by default;
  `-matrix-layout-row-major` changes it. Emitted GLSL declares its
  layouts explicitly (`layout(row_major)` qualifiers) — review the
  emission, do not assume your mental default is the target's. A
  matrix crossing the host boundary names its convention.
- Toolchain pairing: slangd for LSP, clang-format for formatting, no
  linter (the compile matrix is the lint gate), no DAP (debugging is
  host-side vendor capture), no SCIP. A missing tool is a missing
  gate, not a passed one; a version-mismatched slangc is a different
  gate. Exact Diver wiring is in the detail file.

## 3. Modules and the Header Contract

One module per `.slang` file, laid out top to bottom: module doc
comment, `import`s, constants, parameter structs, resource
declarations, internal helpers, public functions, entry points last.
Shared code is an imported module (`public`/`internal`, namespacing),
not textual inclusion. Interfaces and conforming types forming one
contract live in one module. Libraries are `snake_case.slang`;
entry-point files may carry the shader's name. `public` is the
deliberate export; the rest is module-internal in review even where
the language is lenient. Resources are file scope, never in bodies.

The module header has a schema: targets/profiles, entry points/
stages, resource inventory (required, or optional-with-named-default),
host preconditions the shader cannot check (sizes ≥ count, descriptors
bound, zero-initialized padding), postconditions (which resource holds
what, in what space/units; regions fully written vs untouched),
determinism line (§9), groupshared/barrier facts, `discard` use. Host
implementers review against this header, not a separate wiki.

## 4. Capabilities as Contracts

No `assert` the GPU will honor: checks live at compile time
(capabilities, types, array sizes — prefer encoding invariants here),
at kernel entry (bounds guards, §5), and in the host contract (§3).
Capabilities are shaders' effect system: named atoms — target
(`spirv`), version (`spirv_1_0`, `sm_6_3`), stage (`compute`),
extension/feature — required via `[require(...)]`. The compiler
computes transitive requirements and rejects uncovered declarations
(**E36104**) or targets that cannot supply them (**E36107**); both
observed on the validation toolchain (controls in detail file).

Rules: declarations as narrow as verified use allows — never widen
`[require]` until E36104 goes away; entry points declare their full
set; library functions declare their own needs so callers inherit
checked facts, not folklore; a capability bump is a contract change
reviewed like an API change, because it silently drops targets.

## 5. Bound Everything; Control Flow

The launch is data: dispatch is thread groups of `[numthreads]`
threads, and group rounding guarantees excess threads whenever the
count is not an exact multiple. Excess is the normal case.

- Element count rides in the parameter struct and is checked per
  thread; excess threads return before any access. "The host passes
  a sane count" is not a bound — where buffer size cannot be
  queried, the parameter count is the contract and the host side is
  reviewed against it.
- Loops over data carry a named maximum constant checked against the
  data count: clamp or early-out, never loop on a data value alone.
  A `while` on a buffer value is an unbounded loop in a costume.
  Recursion is forbidden — there is no call stack to bound.
- Static array sizes are in the type (`float xs[8]`), from named
  constants: compile-time truth, not a runtime hope.
- Specialization/macro values are named and enumerated in the build;
  a define outside the list fails build review.
- Writes happen only at checked indices; no append-style writes
  without a bounded counter contract. Append/consume buffers and
  atomic counters move the bound into the data: the counter maximum
  is a named constant in the parameters and overflow behavior (drop,
  clamp) is written beside it.

Early return for the out-of-bounds thread is the canonical guard.
Derivative intrinsics (`ddx`, texture `Sample` with implicit LOD) are
defined only in fragment stage under uniform control flow; sampling
inside data-dependent divergence is undefined on some targets —
hoist it or use explicit LOD (`SampleLevel`). `discard` affects
neighboring invocations' derivatives; its use is named in the header.

## 6. Errors and Absence

Shaders do not raise. Errors are compile-time rejection (primary),
host validation (check slangc exit status/diagnostics; ignoring a
failing slangc is no error handling), and defined in-kernel behavior
for data types cannot exclude. Warnings are triaged like errors.
A contract/code disagreement is fixed in one of them, never suppressed.
Bad runtime data yields bounded behavior (clamped, skipped), not
corruption of unrelated outputs; surfacing it is the host's job.

There is no null on a GPU. Model "no value" explicitly: a sentinel
in a documented range excluded from valid data by the §3 contract, a
validity mask/buffer, or an `Optional`-shaped struct where CPU
targets make it real. Forbidden is the silent version — unbound
resource, missing descriptor, forgotten parameter field — each is
undefined behavior wearing absence's clothes. Padding is data too:
unnamed padding bytes carry whatever the host left there, so
zero-init is a host rule the header states.

## 7. Numbers and Data Shapes

Numeric model is per-target: `float` is IEEE 754 binary32 (plus
`min16float` family); `double`, `int64_t`/`uint64_t` only where
supported; `int`/`uint` are 32-bit. Fast-math is target policy, not
source semantics; exact-float code says so and validates on the
strictest matrix target. Counts/indices are `uint` — compare before
subtracting (`count - index` underflow is the classic GPU bounds bug).
Units/spaces ride in names (`uv`/`ndc`/`texel`/`pixel` differ); radians
and linear color unless the name says degrees/sRGB. Magnitudes that
matter (epsilon) are named constants with reasons.

- Parameter structs (`ConstantBuffer<Params>`) are the host contract
  surface: one per entry-point family, field order/types per target
  packing rules, layout reviewed field-by-field against the host
  mirror — a silent mismatch corrupts everything downstream.
- Buffers are typed (`StructuredBuffer<T>`, `RWStructuredBuffer<T>`;
  `ByteAddressBuffer` only where byte-level access is the point);
  `T` is a named struct, not floats whose meaning lives in indexing
  arithmetic.
- Generics and interfaces carry reuse, instantiated per concrete
  type at compile time. Taking "any buffer of floats" by raw pointer
  arithmetic instead is a finding.

## 8. State, Functions, Lifetime, Memory

Mutable state is exactly `RW*` resources, groupshared memory, and
framebuffer outputs — visible in the signature. Read-only resources
are never written. Groupshared writes are separated from reads by the
required barrier (`GroupMemoryBarrierWithGroupSync` family), justified
in a comment (correctness and divergence surface). Global atomics
carry an ordering story or are a defect. No hidden state: behavior
differing by prior invocation is possible only through resources,
so resource writes are the review surface.

Functions are small, pure where possible, explicit about what they
touch: parameters in, value out. Resource access concentrates in
entry points and a thin layer under them, so the algorithmic core is
testable on CPU targets. Entry points orchestrate — unpack, guard,
call the core, write. Library functions needing non-core features
carry `[require]`; generics beat macro-parameterized code, with
interface bounds as tight as the algorithm allows. Past ~70 lines a
function is usually two pipeline stages pretending to be one.
Variables in divergent control flow have target-dependent lifetimes
and derivative behavior: declarations hug their use, and nothing is
declared in a branch and used after it without an explicit merge
value.

The host creates, sizes, and binds resources; the shader owns only
its use. The header records what must outlive the dispatch (all),
aliasing (none, unless named), required formats/footprints (host
substitution is a contract change), and pipeline-barrier requirements — reading what
another pass writes, without guaranteed ordering, is a lifetime bug
with no shader-side symptom. No allocation: memory is layout —
parameter packing, groupshared budgets (per-target limit stated;
fitting one target only fails the matrix, which is the point),
register pressure. Named-constant arrays keep stack usage compile-time.

## 9. Performance, Determinism, Concurrency

Measure per target with its tools (vendor profilers, compiler
stats). Source rules measurement keeps confirming: coalesced access along the fastest-varying dimension;
clamp/select over data-dependent branches where §5 permits; uniform
branches marked uniform (parameter-value branches are wave-uniform —
say so before an edit makes them per-thread); `[numthreads]` a
multiple of the supported wave family, recorded; hand-unrolling needs
per-target numbers.

Same source + same slangc version + same target/profile ⇒ same
artifact; that part is free. Result determinism is stated in the
header in one line: "order-independent", "deterministic per target,
may differ across targets (float contraction)", or "order-dependent
(atomics), accepted for X". Float contraction and transcendental
precision differ across targets; a host comparing results
byte-for-byte across targets makes a claim the header must support.
Atomics "for simplicity" in a reduction are rejected in favor of a
stated acceptance or a tree reduction.

An invocation touches only its own outputs unless the header says
otherwise. Cross-invocation communication uses named mechanisms:
groupshared + barriers within a group, atomics with a stated order
story for buffers, nothing across groups in one dispatch. Wave
intrinsics only where capability and convergence hold — deterministic
within a wave under uniform flow, undefined in divergent flow. CPU-target
execution serializes this model: a CPU pass proves the math, not
the synchronization, and is never reported as proving more.

## 10. Security and the Build

Shader source runs the compiler with the build's authority; shader
code runs with the GPU's authority over its resources. Outside text
(user content, downloads, generated strings) is untrusted: bounded,
compiled ahead of time where possible, never concatenated with trusted
source. Host defines/specialization constants are allowlisted by name
and range. A corrupted shader cannot escape its bindings on a
conforming stack but can hang a watchdog: bounded loops are the
shader-side mitigation, dispatch sizes the host's. Reflection sizes
driving host allocations are untrusted numbers.

Dependencies: pinned slangc tree (bugs/capability tables move between
releases), its standard library (never vendored separately), imported
modules (pinned, reviewed like code), and drivers outside build
control — hence a matrix spanning targets, not hopes. Forum snippets
are unreviewed code; binary-only `.spv` is not accepted first-party:
no source, no matrix, no contract.

Build: argv arrays, no shell interpolation of names/defines, full
flags visible in the script (not environment fragments), exit status
checked. Outputs (`.spv`, emitted `.glsl`/`.hlsl`) go to a stated
directory, never over sources — beside-inputs writing makes stale
artifacts indistinguishable from fresh. `-I` paths are trusted, in
stated order; a shadowed `import` changes the program. Installed
packages are replaced atomically (temp, rename). Cache key = content
hash + slangc version + target/profile, never filename alone.

## 11. Naming, Formatting, Comments

Types `UpperCamelCase`; interfaces named for the capability with the
stdlib's `I` prefix (`IDifferentiable`). Functions, methods,
parameters, locals `lowerCamelCase`; entry points `<job>` or
`<job><Stage>`, consistently per project. Resource globals take the
project prefix (`gParams`, `gInput`) so the binding surface is
greppable by one search. System-value semantics keep exact HLSL
names (`SV_DispatchThreadID`, `SV_Position`). Constants are
`SCREAMING_SNAKE_CASE` or typed `static const` lowerCamel — one
choice per repo, stated in its header.

clang-format with the project's `.clang-format` is the one formatter;
the file MUST exist per repo (LLVM fallback differs between versions).
Attributes (`[require]`, `[shader]`, `[numthreads]`) sit on their own
lines in hand-maintained code — contract, not signature tail — but
where project config restyles them, the formatter wins, never
hand-fought.

Function comments state the capability need and any target quirk;
kernel comments explain bounds and spaces, not arithmetic. Where a
Slang feature replaces an HLSL idiom (generic for macro family,
interface for `#define`-selected implementation), say so for
HLSL-native reviewers. Comments naming targets carry the slangc
version or are deleted — "broken on Metal, fix someday" is the
classic shader-comment rot.

## 12. Language-Specific Engineering

- **Interfaces and generics** replace macro families and copy-variant
  files; an interface may carry associated types
  (`IDifferentiable`'s `Differential`), conformance is checked
  statically. Macro-version code in Slang pays HLSL's price without
  HLSL's excuse. `#ifdef` target forks are rejected; use
  `__target_switch` or separate modules per target.
- **`__target_switch`** is the sanctioned target-specific escape:
  cases are capability atoms, catch-alls are exhaustive (a target
  inheriting from another needs its own case or the inherited one),
  each arm reviewed like a separate implementation.
  `__target_intrinsic` maps onto a target intrinsic. Both are
  audited like `unsafe` blocks: few, small, reason commented.
- **Reflection** generating host binding code is welcome in serious
  pipelines; generated bindings are build artifacts under §10.

## 13. Autodiff Boundaries

Types conform to `IDifferentiable` (associated `Differential`),
functions are `[Differentiable]`, `fwd_diff`/`bwd_diff` produce
derivative calls, `DifferentialPair<T>` carries primal+derivative.
Differentiable code lives in named modules; each function documents
which parameter it differentiates w.r.t. (the type says *that*, not
*what varies*); pairs named (`x`, `dX`), never split silently;
non-differentiable ops inside (integer indexing, data-dependent flow
over the differentiated quantity) are commented — a step function's
derivative is a lie the compiler computes as zero. Measure autodiff
separately per target: cost is multiples of the primal.

## 14. Compile Matrix and Testing

The matrix is entry point × declared target/profile, compiled in the
build; any failing cell fails it. Profiles are part of every claim —
"compiles for HLSL" without `sm_6_3` vs `sm_5_1` is half a claim.
Emission targets (GLSL, HLSL, Metal, WGSL, CUDA, C++) get an
emitted-text skim (layout qualifiers, register-shaped absurdities,
`#version`/profile headers); SPIR-V a disassembly spot-check per
kernel family. `-emit-spirv-via-glsl`/pass-through (dxc, glslang) are
different programs for testing, never silently substituted.

Tests split into three honest kinds; a report names which kind each
result is, and no kind is reported as another:

- **Compile tests** — the matrix, exit 0, warnings triaged; plus
  negative shaders (undeclared capability, undefined identifier,
  out-of-stage intrinsic) that MUST fail with the expected
  diagnostic class. A matrix that has never seen a failure is not
  known to check anything.
- **Math tests** — the core on a CPU target (`cpp`/`llvm`) or in the
  host harness, against known pairs: identity, boundaries (count 0,
  count = group size ± 1), clamping edges.
- **Render/dispatch tests** — real-target runs compared to the CPU
  result within the §9 determinism tolerance. Only these prove
  target behavior.

Half validates known-good behavior; half attacks it (negative
compiles, boundary dispatches, hostile parameter values).

## 15. Review Checklist

- [ ] Target set, profiles, entry points, stages declared in header and build.
- [ ] Capability declarations cover every non-core feature; no E36104/E36107 in the matrix.
- [ ] Every dispatch/data-derived index bounds-checked in-kernel before access.
- [ ] Loops bounded by named constants or parameter counts, checked in-kernel.
- [ ] Determinism line written; atomics/reductions justified or absent.
- [ ] Resource inventory matches declarations; required vs optional explicit.
- [ ] Parameter-struct layout reviewed field-by-field against the host mirror.
- [ ] Derivative and wave intrinsics legal for stage and control flow.
- [ ] `__target_switch` arms exhaustive and individually reviewed.
- [ ] Autodiff confined to its boundary; primal/derivative names clear.
- [ ] slangc version and full flags in the build record; one formatter (clang-format).
- [ ] Exceptions name an owner, reason, evidence, and review date.

## Detail Files

- `REFERENCE_AND_TOOLCHAIN.md` (same directory) — reference kernel
  and validation controls, capability atoms, Diver toolchain pairing
  and provenance, repository layout, sources. Open with `muse.read`
  for the worked example, exact atoms, or references.
