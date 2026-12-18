# Slang Reference Module, Toolchain Record, and Sources

Detail for `TIGER_STYLE_SLANG.md`: the worked reference kernel and its
validation record, the capability-atom vocabulary, toolchain pairing and
provenance, a suggested repository layout, and sources. Open when you
need the example, the exact atoms, or provenance — not for the rules,
which live in the main guide.

## Reference module

One compute entry point making the load-bearing rules visible: a
parameter struct as host contract, an in-kernel bounds guard,
order-independent elementwise body, no atomics, and a capability
declaration scoping the file to exactly the target its build compiles.

```slang
// Bounded element-wise transform: out[i] = clamp(in[i] * scale, lo, hi).
// The element count arrives as data and is checked in the kernel
// itself: threads past the end of the buffer are a defined no-op,
// never an out-of-bounds write. No atomics: output element i depends
// only on input element i, so the result is launch-order independent.

struct TransformParams
{
    uint elementCount;
    float scale;
    float rangeMin;
    float rangeMax;
};

ConstantBuffer<TransformParams> gParams;
StructuredBuffer<float> gInput;
RWStructuredBuffer<float> gOutput;

[require(spirv_1_0, compute)]
[shader("compute")]
[numthreads(64, 1, 1)]
void boundedScale(uint3 dispatchThreadId : SV_DispatchThreadID)
{
    uint index = dispatchThreadId.x;
    if (index >= gParams.elementCount)
    {
        return;
    }
    float value = gInput[index] * gParams.scale;
    gOutput[index] = clamp(value, gParams.rangeMin, gParams.rangeMax);
}
```

### Validation record (Slang 2026.18.3, original validation environment)

- `slangc bounded_scale.slang -entry boundedScale -target spirv`
  exits 0 and produces a SPIR-V module.
- Negative control: `[require(spirv, compute)]` (unversioned) is
  rejected with **E36104** — the true requirement is `spirv_1_0`.
- Negative control: the file as printed, compiled for `glsl` or
  `hlsl`, is rejected with **E36107** — correct for a SPIR-V-scoped
  contract; the compile matrix is built from the *declared* target
  set, not habit.
- Control: with the `[require]` line removed, all three targets
  compile — the declaration, not the body, scopes the file.
- Body-typo control (undefined identifier) is rejected with **E30015**.
- Formatting: Allman braces, one attribute per line;
  `clang-format --style=LLVM` (clang 23, present on primo at
  validation) restyles it to attached braces, joined attribute lines.

Compiler behaviors attributed to E36104, E36107, and E30015 were
observed on that toolchain during validation, not read from
documentation.

## Capability-atom vocabulary

- **Targets:** `c`, `cpp`, `cuda`, `glsl`, `hlsl`, `llvm`, `metal`,
  `slangvm`, `spirv`, `wgsl`, plus versioned/feature atoms such as
  `spirv_1_0`, `sm_6_3`, `glsl_460`.
- **Stages:** `vertex`, `fragment` (alias `pixel`), `compute`,
  `dispatch`, `geometry`, `hull`, `domain`, mesh/task (`mesh`,
  `amplification`, `task`), and ray tracing (`raygen`, `anyhit`,
  `closesthit`, `miss`, `callable`, `intersection`).

## Toolchain pairing (Diver)

- **LSP:** slangd (`lsp/slangd_ls.lua`, `cmd = { 'slangd' }`,
  filetypes `hlsl`, `shaderslang`), inlay hints for deduced types and
  parameter names, formatting delegated to clang-format
  (`clangFormatStyle: file`, LLVM fallback) per the config's
  `init_options`.
- **Formatting:** Diver also binds clang_format for `hlsl`.
- **Linting:** none catalogued in Diver for Slang shaders.
- **Debugging (DAP):** not configured; shader debugging is host-side
  vendor capture tools, defended by compile-time contracts and
  CPU-target test runs.
- **Indexing (SCIP):** not configured.

## Toolchain provenance

Original validation environment: Slang **2026.18.3** release tree at
`~/workspace/tools/slang-2026.18.3/` on primo (`bin/slangc`,
`bin/slangd`, `bin/slangi`), with a second copy, **2025.17.2**, in the
Vulkan SDK tree at `~/.local/share/vulkan/x86_64/bin/`; neither on the
default PATH. `glslc` (shaderc 2026.4) was installed system-wide, a
useful independent check on emitted GLSL (Diver catalogues it for
`glsl`), not a Slang tool.

**Correction, 2026-12-01 (A-TS3 drift D1):** that primo presence no
longer holds. The probe found no `slang*` entry under
`~/workspace/tools/`, no `slang-2026.18.3/` tree, no
`slangc`/`slangd` on PATH, and no Vulkan SDK bin glob matched. Caveat:
the probe was light-read (`find / -maxdepth 4`); a deeper tree cannot
be excluded. See
`~/workspace/skill-library-audit-20261201/buildout/A-TS3.md`.
Until re-verified, locate or install a pinned release tree before
invoking the toolchain; do not assume the paths above exist.

Example invocation shape (adjust the tree to the one actually present):

```sh
<slang-tree>/bin/slangc -v
<slang-tree>/bin/slangc bounded_scale.slang \
    -entry boundedScale -target spirv -o bounded_scale.spv
```

Recipes are checks, not installation scripts; release trees are
reviewed before use like any other toolchain.

## Suggested repository layout

Guide at `docs/TIGER_STYLE_SLANG.md`; shader modules under `shaders/`
(libraries) and `shaders/entry/` (entry points), or the project's
existing convention; compile-matrix script under `tools/` with the
slangc version pinned in it; host mirror structs beside the host code
that owns them; negative-test shaders under `tests/negative/` named
for the diagnostic they must produce. Emitted artifacts go to a build
directory, never into `shaders/`. Tool configuration
(`.clang-format`, matrix definition) is under version control;
downloaded release trees and build caches are not.

## Sources

Reviewed 2026-10-17; use documentation matching your pinned version.
The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the
document structure and engineering priorities, adapted not
mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

- **[S1]** [Slang user guide](https://shader-slang.org/slang/user-guide/) —
  compiling with slangc (targets, profiles, `-entry`/`-stage`
  deduction), interfaces and generics, capabilities, autodiff.
- **[S2]** [Slang capability atoms reference](https://docs.shader-slang.org/en/latest/external/slang/docs/user-guide/a3-02-reference-capability-atoms.html) —
  target/stage/version atom vocabulary.
- **[S3]** [Slang WGSL target notes](https://docs.shader-slang.org/en/latest/external/slang/docs/user-guide/a2-03-wgsl-target-specific.html) —
  per-target feature and semantic-mapping limits.
- **[S4]** [shader-slang/slang releases](https://github.com/shader-slang/slang) —
  the release trees this guide pins.

Numeric limits, naming choices, the function-size threshold, and the
reference kernel are this guide's policy, not language mandates.
