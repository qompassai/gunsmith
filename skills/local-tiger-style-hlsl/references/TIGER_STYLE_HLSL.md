# Tiger Style HLSL — full guide

Scope basis: **HLSL and ShaderLab authoring for Unity URP**,
compiled by the estate's pinned **Unity Editor 6000.6.6f1** (the
build target, per `local-tiger-style-unity`). Editor 7000.0.0a10
exists on primo as a 7.0 alpha and is never a target. Where a
section rests on a different surface (Diver's tooling tree,
DirectX Shader Compiler), the section says so.

This guide holds the full reasoning. `../SKILL.md` is the
operational core, and when the two disagree, this guide wins.
Driving the Editor and CLI — builds, batchmode runs, censuses,
run records — belongs to `local-tiger-style-unity` and is
referenced, never restated. Facial mechanisms belong to
`FACIAL-RIGGING.md` (cross-referenced by the Unity sibling); a
toon face shader's *expression inputs* follow the estate
Fac_ channel naming (terminology register row 19), while its
HLSL follows this guide.

## Evidence legend

The order below carries meaning (strongest evidence first), so it
is not alphabetical. The marks are inherited from
`local-tiger-style-unity` unchanged.

- **R**: verified by run on primo. The command is named at the
  point of use, with its date.
- **S**: statically verified by reading an installed or checked-in
  file. The file is named at each use, with its date.
- **D**: stated in official documentation (Unity's manual /
  ScriptReference, Microsoft's HLSL documentation). Citations
  carried from the Unity sibling keep that sibling's marks.
- **A**: an attributed draft claim, kept with attribution. **A**
  is provenance, not evidence.
- **U**: UNVERIFIED. No source available to this leg settles it.
  A **U** claim never carries load in a pipeline without a probe
  first. Every **U** in this guide is gathered in the closing
  UNVERIFIED register with its reason.

**Execution status.** This leg ran no Editor compile: the compile
route, its bounds, and its log-judged discipline are already
established by the Unity sibling's verified runs (2026-11-02),
and primo good-neighbour rules make a duplicate heavy run poor
value. What this leg verified itself, on 2026-11-26, is the
Diver-side toolchain state (LSP / formatter / linter / DAP
wiring, read over SSH from the live tree) and one PATH probe.
Everything else is estate rule, Unity-sibling evidence, or **D**,
marked in place.

## The sibling split

Three guides touch a Unity shader; each owns one layer and only
one:

| Layer | Owner | Owns |
|---|---|---|
| Driving Unity | `local-tiger-style-unity` | CLI verbs, batchmode runs, builds, tests, censuses, run records, project rules (URP-only, scratch copies, shutdown-crash discipline). |
| C# | `tiger-style-csharp` (via the Unity sibling) | Editor scripts, `executeMethod` entry points, material/keyword setters written in C#. |
| Shader authoring | **this guide** | ShaderLab structure, HLSL bodies, Properties/CBUFFER contracts, precision, variants, Shader Graph's code boundary, studied-shader reading. |

Consequences that follow from the split:

- This guide never specifies an Editor invocation. When it says
  "compile the shader", it means the Unity sibling's batchmode /
  import route with its log, sentinel, and run record.
- A shader problem that is actually a project problem (missing
  URP package, wrong Editor version, project open in the GUI)
  routes to the Unity sibling's census, not to shader edits.
- Shader Graph *graph* authoring is GUI-only in the Unity
  sibling's census. This guide covers the graph's code surfaces
  only: its generated output (read-only) and its custom-function
  HLSL (full authoring rules).

## ShaderLab anatomy — the contract layers

A `.shader` file is three contracts stacked. Review reads them in
this order, because each layer constrains the next.

### Layer 1 — Properties (the public contract)

The Properties block is the shader's API. Materials, inspectors,
and C# setters bind to it by name; renaming a property orphans
every material that used the old name, silently. Rules:

- **One property, one role.** A property exists because a named
  line of HLSL consumes it or a named material behaviour needs
  it. Unused properties are deleted in the same review that finds
  them; "kept for later" is hidden behaviour.
- **Names state role and space.** `_BaseMap`, `_BaseColor`,
  `_RampThreshold`, `_SpecularColor`. Colour-space, texture
  channel packing, and mask layouts are stated in the comment on
  the property, because the block is what the next reader sees.
- **Range states intent.** `[Range(0,1)]` on a threshold says the
  meaningful interval is the unit interval. A bare `Float` where
  a range exists is an unstated contract.
- **Defaults state the rest look.** The default value of every
  property is the value at which the shader looks correct on an
  unconfigured material. A shader that only looks right after an
  artist fixes five values has its defaults wrong.
- **Attributes are part of the contract.** `[HDR]`, `[NoScaleOffset]`,
  `[Normal]`, `[Toggle]` / `[KeywordEnum]` change how the value
  is edited and bound; they are chosen deliberately and reviewed,
  never sprinkled. A `[KeywordEnum]` property is a variant
  declaration and is counted as one (see Variants).

### Layer 2 — SubShader and Pass structure

- **Tags name the pipeline.** The SubShader Tags block carries
  `RenderPipeline = UniversalPipeline`, an explicit `RenderType`,
  and an explicit `Queue`. A shader that omits the pipeline tag
  can be picked up by the wrong pipeline — a hidden default, and
  banned for the same reason the Unity sibling bans "last used
  configuration".
- **One pass, one job, one LightMode.** Passes exist because the
  pipeline calls them by tag: `UniversalForward` (the lit pass),
  `ShadowCaster`, `DepthOnly`, `DepthNormals`, `Meta`. Each pass
  declares its `LightMode`, its render state (`Cull`, `ZWrite`,
  `Blend`) explicitly where it differs from the pipeline's
  expectation, and its own `#pragma target`. A pass that does
  two jobs is split; a pass with no LightMode is either the
  pipeline's implicit forward pass (name it anyway) or dead.
- **Shared code lives in includes.** HLSL used by more than one
  pass lives in a `.hlsl` file with include guards
  (`#ifndef … / #define … / #endif`), included by name. The
  include list of a pass is its dependency list and is reviewed
  as one: URP library includes (`Core.hlsl`, `Lighting.hlsl`,
  `Shadows.hlsl` and kin) are named dependencies on the pinned
  URP version, not ambient magic.
- **Fallback is named.** `Fallback "Universal Render Pipeline/Lit"`
  (or the project's chosen degradation target) states the chain;
  `Fallback Off` states there is none, with the reason in a
  comment. No third option exists: an absent Fallback line is an
  unreviewed implicit chain to whatever Unity picks.
- **CustomEditor is named or absent deliberately.** A shader that
  needs a custom inspector declares it; one that does not, does
  not carry a stale class name from a copied template.

### Layer 3 — the HLSL body

- Entry points are named for stage and job (`ToonVertex`,
  `ToonFragment` or the project's established convention) and
  declared with their `#pragma vertex` / `#pragma fragment`
  lines adjacent to the pass's other pragmas, so a pass's whole
  compile contract reads in one screen.
- Interpolator (varying) structs are named for the pass and carry
  exactly the fields the fragment stage consumes. A field written
  by the vertex stage and never read is deleted; interpolator
  count is a real budget on mobile targets and is stated in the
  header when a pass is near the target's limit (the limit itself
  is a property of the declared `#pragma target`, **D**).
- Functions are small and single-purpose; lighting composition
  reads top-to-bottom as: inputs → normals → light loop →
  accumulation → fog/tonemap hand-off, matching the URP library's
  own shape so a reader can diff estate code against library code.

## The SRP Batcher contract

SRP Batcher compatibility is the estate's sharpest HLSL
contract, because breaking it is invisible in a still frame: the
shader renders correctly and the batching silently dies.

The contract, in full:

1. **Every per-material property is in
   `CBUFFER_START(UnityPerMaterial) … CBUFFER_END`**, with name
   and type matching its Properties entry exactly. Texture and
   sampler declarations stay outside the CBUFFER (they are not
   buffer data), paired with their properties by name.
2. **Nothing per-material lives outside a CBUFFER.** A loose
   `float _RimWidth;` beside the CBUFFER is a contract breach
   even when the value works.
3. **Per-object and per-frame data are the library's.** Object,
   view, and light data arrive through the URP ShaderLibrary's
   own buffers and macros (`unity_ObjectToWorld`,
   `GetMainLight()`, and kin). Redeclaring a built-in uniform is
   both a breach and a likely compile conflict.
4. **Layout is stable.** CBUFFER member order matches Properties
   order, and neither is reordered casually: order is part of the
   material data layout, and a reorder is reviewed like a rename.
5. **Compatibility is asserted, not assumed.** The gate is the
   batcher-compatibility census in Testing: a static check that
   Layers 1 and 2 of the contract agree, plus — where a live
   Editor route is available — the pipeline's own compatibility
   report. A shader whose compatibility rests on "it rendered
   fine" has not been gated.

Why this is Safety, not Performance pedantry: a silently
unbatchable shader in a scene with hundreds of material instances
is a frame-rate cliff that no profiler screenshot in a review
will catch. The contract is compile- and census-checked precisely
so the failure is loud at authoring time.

## Bounded GPU work

GPU work is bounded work with worse visibility: an unbounded loop
on a CPU is a hang you can break into; on a GPU it is a device
timeout, a driver reset, or a frame cliff on hardware you do not
own. The bounds:

| Bound | Rule |
|---|---|
| Lighting loops | Iterate the pipeline's count via the URP library (the per-object additional-lights count the library exposes), never a literal copied from a tutorial. The bound is the pipeline's, stated by the library version in use. |
| Shadow / PCF taps | Tap count is a named constant or a named keyword variant in the header. Raising taps is a budget change and bumps the header. |
| Texture samples per pass | Counted and recorded in the shader header (`SAMPLES <pass>: n`), including samples inside called library functions where the project counts them. A diff that changes the count changes the header in the same commit. |
| Loop maxima | Every `for` over data carries a compile-time or uniform-stated maximum. No `while` on fetched data; no loop exit that depends on a texture value. |
| Interpolators | Fields counted in the header when a pass approaches its target's interpolator budget. |
| Variants | The variant count a shader can generate is stated (product of its keyword sets) and kept small enough to name. A variant explosion is unbounded *compile* work and is treated as such. |

Dynamic branching discipline:

- **Uniform-driven branching is free and unmarked.** The
  condition is constant across the draw; every thread takes the
  same side.
- **Interpolant- or texture-driven branching is divergence.**
  It is either restructured (compute both sides and `lerp` where
  the sides are cheap — itself a named trade), or it carries a
  comment: the condition, the expected coherence, and why the
  divergence is accepted. An unmarked per-pixel branch in review
  is sent back, not debated.
- **Early-outs state their worst case.** A discard or early
  return that usually saves work still pays the full path on the
  tiles where any thread takes it; the comment names the worst
  case, not the average.

## Precision and determinism

### half vs float

The choice is per value class, stated once in the header for
non-trivial shaders:

- **half**: colours and albedo, UV coordinates within a single
  texture's range, normals *after* normalization where the
  target's precision is proven sufficient by the golden frames,
  short-range factors (0–1 weights, blend factors).
- **float**: world-space and view-space positions, anything
  accumulated across loop iterations (light accumulation near
  saturation thresholds), depth-derived values, and every value
  compared against a threshold that selects a band, step, or
  branch.
- **URP's `real` abstraction is the default spelling.** The URP
  ShaderLibrary defines its precision-abstracted types (`real`,
  `real3`, …) per target; estate code that calls library
  functions uses library types at the boundary and converts
  deliberately inside its own code. Raw `half`/`float` choices
  that differ from the library's at the same boundary need a
  comment.

### Toon ramps and banding

The estate's toon work makes precision a visual gate, not a
style preference:

- A ramp lookup is a threshold comparison wearing a texture.
  The coordinate that indexes the ramp is computed in float
  whenever the ramp's bands are wide relative to half's
  resolution near the coordinate's magnitude — the classic
  failure is band *crawl* on large, slowly-lit surfaces, where
  the coordinate quantizes visibly.
- Band edges are placed by the lighting value, so the lighting
  accumulation feeding the ramp follows the float rule above.
- A banding defect is cured by precision, by ramp resolution, or
  by an explicit named dither term. It is never cured by moving
  thresholds per test frame: that hides the defect on the gated
  frame and ships it on every other frame.
- Golden frames for toon shaders are judged at judging size
  under the estate's visual-evaluation doctrine (D-221): the
  expected-vs-seen statement names the band count and placement,
  and banding is a FAIL line, not a taste note.

### Compile determinism

- A shader's validation is scoped to the Editor/URP pair it was
  compiled under (pinned: Editor 6000.6.6f1 and that project's
  URP version, read from its package manifest). "It compiled" on
  another version is evidence about that version only — the
  compile-matrix rule in Testing.
- The Editor compiles on import; the log is the record. Compile
  errors, warnings, and variant-stripping notes are read from
  the batchmode log under the Unity sibling's discipline
  (sentinel + outputs, never exit code alone).
- Variant stripping is configuration, and configuration is
  contract: the project's stripping settings decide which
  declared variants survive to a build. A shader whose needed
  variant can be stripped by a default the author never read
  has a hidden behaviour; the header names the stripping
  assumption where it matters.

## Variants and keywords

- `#pragma shader_feature` for variants a material selects;
  `#pragma multi_compile` for variants the pipeline or scene
  selects. Choosing the wrong one either bloats every build or
  strips a needed variant; the choice is per keyword set and is
  reviewed.
- Every keyword is declared where it is used, listed in the
  header as a set, and reachable: a keyword no material, script,
  or pipeline state can set is deleted with its code paths.
- Keywords set from C# (global or material) are named in the
  header with the setting script's name — the C# side follows
  tiger-style-csharp, but the *existence* of the coupling is
  this guide's contract to record.
- Local keywords (`shader_feature_local` and kin) are preferred
  where the variant is purely material-local, to keep the global
  keyword namespace — a shared, finite resource — unspent.

## Shader Graph boundary

Shader Graph changes which artefact is source:

- **The `.shadergraph` is the source; the generated `.shader`
  is a build artefact.** It is read for diagnosis (what did the
  graph actually emit?) and never hand-edited. The gate is the
  regeneration diff in Testing: regenerate, and any byte
  difference from the checked-in generated file fails the review
  until explained by a graph change.
- **Custom Function nodes carry real HLSL.** Whether the node
  holds a snippet inline or references a `.hlsl` file, that HLSL
  follows this guide in full — contracts, bounds, precision.
  File-referencing nodes are preferred because the file is
  reviewable, diffable, and lintable outside the graph.
- **Graph properties are a Properties contract too.** A graph's
  exposed properties follow Layer 1's rules (names, ranges,
  defaults) even though no ShaderLab block is hand-written.
- **Escalation is honest.** When a look needs loops, branching,
  or lighting access the graph cannot express without a thicket
  of custom functions, the review says the shader wants to be
  hand-authored and routes it there, instead of accreting
  snippet islands inside a graph nobody can read whole.

## Studied-game shaders — static RE only

This section inherits the Unity sibling's RE boundary in full
(static RE only; nothing studied is executed; provenance at
birth; no Unity importer for Torogao, D-457) and states its
shader-specific form. The worked class is Live3D-class studied
Unity titles; the rules apply to any studied Unity game.

- **What is censused:** `.shader` / ShaderLab text where the
  build exposes it, property sets, pass and LightMode structure,
  keyword and variant censuses, texture-slot roles, and — where
  only compiled shaders survive — the compiled artefact's
  metadata (stage presence, property tables) as far as static
  reading reaches. Every census record carries the artefact's
  SHA-256.
- **What is never done:** no studied shader text is copied into
  an estate shader; no compiled blob is extracted to ship; no
  studied game is run to "see how the shader behaves" (dynamic
  behaviour of a studied shader is *unmeasured* until a lawful
  dynamic route exists, and is recorded as unmeasured, never
  reconstructed from feel — the Unity sibling's rule).
- **What transfers:** measured *shape* — a toon ramp's band
  count and softness, a specular model's structure, a rim term's
  falloff family, a censor/mosaic pass's placement in the pass
  order — re-authored in estate HLSL under this guide, with the
  study record cited in the new shader's header. Patterns are
  adopted; expressions of them are original.
- **Parity language is two-tier (D-470, via the Unity sibling):**
  structural parity from census now; behavioural parity only
  after a dynamic-evidence route runs. No study report claims a
  studied shader's *look* from its text alone.

## Toolchain pairing (verified state, primo 2026-11-26)

Every claim below was read from the live diver tree or probed on
primo on 2026-11-26 by this leg, unless marked otherwise.

- **Compiler: Unity itself.** HLSL for Unity has no standalone
  estate gate: the Editor's importer compiles ShaderLab/HLSL,
  and the terminal route is the Unity sibling's batchmode
  pattern against a scratch copy, judged by log sentinel and
  declared outputs. Editor basis: 6000.6.6f1 (**R**, Unity
  sibling, 2026-11-02).
- **LSP: configured but disabled — treat as none.** The diver
  tree carries `lsp/shader_ls.lua`: `cmd = { 'shader-ls',
  '--stdio' }`, filetypes `shaderlab` / `hlsl` / `cg`, root
  markers `Packages` / `ProjectSettings` / `.git`, and an
  `on_init` that disables the server's formatting provider
  (**S**, read 2026-11-26). But the tree's own language module,
  `lua/config/lang/shader.lua`, states in its header (verified
  2026-10-10): ShaderLab/HLSL are NOT claimed, and
  `lsp/shader_ls.lua` "exists but is disabled in-tree as
  outdated" (**S**). Consequence: no theodolite/LSP gate covers
  `.shader` or `.hlsl` files today; claiming one is inventing a
  pairing. If the config is ever re-enabled, this section is
  re-verified before its status changes.
- **Formatter: clang-format (hlsl filetype only).**
  `lua/formatters/init.lua` maps `hlsl` to `clang_format`
  (**S**, read 2026-11-26, line 258). No `shaderlab` entry
  exists in that catalog (same read): `.shader` files have no
  formatter, and their layout is kept by hand in the file's
  existing style, with embedded HLSL blocks following the
  clang-format-formatted `.hlsl` style.
- **Linter: Diver's native dxc module, wired for hlsl.**
  `lua/linters/init.lua` registers `dxc = 'linters.dxc'` and
  maps the `hlsl` filetype to it (**S**, read 2026-11-26, lines
  104 and 418–419). The module, `lua/linters/dxc.lua` (**S**):
  wraps Microsoft's DirectX Shader Compiler; defaults are
  profile `lib_6_8` and HLSL version 2021; a filename-suffix
  table maps `.frag.hlsl` → `ps_6_8`, `.vert.hlsl` → `vs_6_8`,
  `.comp.hlsl` → `cs_6_8`, and kin; environment overrides
  `NVIM_DXC_PROFILE` / `NVIM_DXC_ENTRY` / `NVIM_DXC_HLSL_VERSION`
  / `NVIM_DXC_SPIRV` / `NVIM_DXC_SPIRV_ENV` are supported.
  **Its model is standalone HLSL against DXC profiles** — it has
  no ShaderLab, no URP include tree, and no Unity macro layer.
  Use it as a syntax/profile probe for self-contained `.hlsl`
  (and as the estate's DXC route for non-Unity HLSL); it never
  substitutes for the Unity compile gate.
- **Binaries on PATH: neither found.** `command -v dxc shader-ls`
  in a plain non-interactive SSH shell on primo returned nothing
  (**R**, probe 2026-11-26). Plain SSH shells read no rc files
  (TOOLS.md), so this settles PATH-in-that-shell only; whether
  the dxc linter resolves its binary inside a live nvim session
  is **U** (register).
- **DAP: RenderDoc.** `lua/dap/init.lua` maps the `glsl` and
  `hlsl` filetypes to a `renderdoc` module (**S**, read
  2026-11-26). Shader debugging in this estate is frame-capture
  work on the Owner's route; RenderDoc's install state on primo
  was not probed (**U**).
- **Portable HLSL goes through Slang.** HLSL that must target
  beyond Unity is authored in Slang under
  `local-tiger-style-slang` (whose toolchain — slangc/slangd —
  is present on primo per that skill) and emitted to HLSL. The
  emitted HLSL is then reviewed under this guide when it lands
  in a Unity project. Two hand-maintained dialects of one shader
  is a banned shape.

## Gates and golden tests

Named, versioned gates in the estate's converter style. Each
pins Editor 6000.6.6f1 and the project's URP version; a bump of
either re-gates the set. Fixtures are scratch copies, per the
Unity sibling.

- **`hlsl-compile-gate@1`** — shader set → Editor log verdict.
  Route: the Unity sibling's batchmode import/compile on a
  scratch project carrying the shaders. Pass = sentinel present,
  zero shader compile errors, zero new warnings attributable to
  the set. Judged by the log, never the exit code.
- **`hlsl-batcher-census@1`** — shader → contract report, no
  Editor needed. Static: parse the Properties block and the
  `UnityPerMaterial` CBUFFER; assert name/type agreement,
  assert no per-material declaration outside a CBUFFER, assert
  Fallback and `#pragma target` presence per pass. The cheapest
  gate in the set; it runs first.
- **`hlsl-golden-frames@1`** — shader + fixture scene → judged
  frames. Route: the Unity sibling's batchmode capture pattern
  (GPU pinned, `Time.captureFramerate` set). Judged under D-221:
  expected-vs-seen statement per fixture, banding and band
  placement as named FAIL lines for toon fixtures.
- **`hlsl-graph-regen@1`** — `.shadergraph` → generated-file
  diff. Regenerate through the Editor route; the checked-in
  generated `.shader` must match byte-for-byte. Any difference
  is either an unrecorded graph change or a hand edit; both
  fail until explained.

### Golden test cases

Half validation, half adversarial. The set is *specified* here;
cases run under the gates above and are marked designed-not-run
wherever a report cites them until a run record exists.

Validation (alphabetical):

- `val-batcher-clean` — a well-formed URP toon shader passes
  `hlsl-batcher-census@1` with zero findings.
- `val-compile-clean` — the estate toon fixture set compiles
  under `hlsl-compile-gate@1` with zero errors and zero new
  warnings.
- `val-golden-toon-bands` — the toon fixture renders its golden
  frames with the named band count and placement, no banding
  FAIL line.
- `val-graph-regen-clean` — an untouched graph regenerates to a
  byte-identical generated file.
- `val-variant-reachable` — every declared keyword in the
  fixture set is settable by at least one fixture material or
  named script, and compiles in that configuration.

Adversarial (alphabetical):

- `adv-broken-cbuffer-missing` — a property declared in
  Properties but absent from `UnityPerMaterial` must FAIL
  `hlsl-batcher-census@1`.
- `adv-broken-cbuffer-type` — a property whose CBUFFER type
  disagrees with its Properties type (e.g. `float` vs a colour's
  `float4`) must FAIL the census.
- `adv-loose-uniform` — a per-material uniform declared outside
  any CBUFFER must FAIL the census even though the shader
  compiles and renders.
- `adv-half-ramp-banding` — a ramp fixture authored with the
  ramp coordinate in half at a magnitude chosen to quantize
  must be caught: the golden-frame check records a banding
  FAIL, and the fix (float coordinate) clears it.
- `adv-hand-edited-generated` — a generated `.shader` with one
  hand-edited line must FAIL `hlsl-graph-regen@1`.
- `adv-unbounded-loop` — a lighting loop over a literal count
  copied from a tutorial, or a loop with a texture-dependent
  exit, must fail review against the bounds table (review gate;
  no compiler will catch it, which is the point of naming it).
- `adv-orphan-variant` — a keyword no fixture material or script
  can set must fail `val-variant-reachable`'s adversarial twin:
  the census lists it and review deletes it or wires it.

## Tiger Style treatment

Safety > performance > developer experience, applied to shader
authoring. Rules are alphabetical by topic; each is an estate
rule unless it carries an evidence mark.

- **Bounded work.** Named loop bounds, named sample budgets,
  named variant counts (Bounded GPU work). An unbounded shader
  cost — in a loop, a pass, or a variant product — is a defect
  of the same class as an unbounded CPU loop.
- **Contracts are written twice and checked.** Properties and
  CBUFFER are one contract in two syntaxes; the census gate
  exists because humans drift. The same shape recurs: graph
  properties vs generated code, header budgets vs pass bodies.
- **Deterministic gates.** Compile and census gates are named,
  versioned, and judged by artefacts (logs, reports, frame
  hashes), never by "the Editor opened it fine".
- **Explicit over implicit, everywhere ShaderLab offers a
  default.** Pipeline tags, Queue, `#pragma target`, Fallback,
  render state: if the file does not say it, the review asks it.
- **No hidden behaviour.** No orphan variants, no unstated
  stripping assumptions, no global keywords without a named
  setter, no per-pixel branches without a divergence note, no
  properties without consumers.
- **Precision is correctness.** half/float choices are stated
  per value class; banding is a defect with named cures, never a
  threshold-nudging session.
- **Studied code is read, never taken.** The RE boundary above;
  a shader that contains a studied game's text is a provenance
  failure regardless of how well it renders.
- **Untrusted input.** A `.shader` from a package, an asset
  bundle, or a studied build is inspected before it is imported
  into any estate project (the Unity sibling's asset rule), and
  studied-game shaders are never imported at all.

## USE — agents

1. Is the task driving Unity (build, run, census a project)?
   → `local-tiger-style-unity`. This guide takes over only when
   shader text is being written, reviewed, or read.
2. Writing or editing shader text → Workflow in `SKILL.md`,
   gates in this guide: batcher census first (cheap, static),
   then the Editor compile gate, then golden frames where the
   shader has a judged look.
3. Reading a studied game's shaders → the RE section: census
   and hash, write the study record, re-author patterns; never
   copy text, never run the game.
4. Touching a Shader Graph → the graph is source; review its
   custom-function HLSL and run the regeneration gate; never
   edit generated output.
5. Reaching for an LSP verdict on a `.shader` file → there is
   none live in Diver today (Toolchain). The dxc linter probes
   standalone HLSL only. Say which gate actually ran in the
   report; an unrun gate is named as unrun.

## USE — the Owner

Plain version: Unity shaders in this estate are written as text,
checked by a static census that makes sure the material settings
and the GPU data block agree, compiled by the Editor in a
windowless run whose log is the verdict, and — for toon work —
judged on captured frames, because the failure that matters
(banding, a silently unbatched material) is one a successful
compile cannot see.

The one mechanism worth knowing: Unity's SRP Batcher groups
draws only when every per-material value sits in one named data
block (`UnityPerMaterial`). A shader can look perfect and still
miss the block with one stray value — which is why the cheapest
gate in this guide is a text census, and why it runs first.

## UNVERIFIED register

Alphabetical. Each item is marked **U** at its point of use; the
reason names the missing evidence.

- Diver dxc linter binary resolution inside a live nvim session —
  the module is wired for the hlsl filetype (**S**), but `dxc`
  was not on PATH in this leg's plain SSH probe (**R**,
  2026-11-26); whether the interactive session environment
  resolves it was not probed.
- RenderDoc install state on primo — Diver's DAP table maps
  hlsl to its `renderdoc` module (**S**); the binary's presence
  and version were not probed.
- shader-ls re-enablement — the config exists but is disabled
  in-tree as outdated (**S**); no run establishes whether the
  `shader-ls` binary exists anywhere on primo or whether the
  config would work if enabled. This guide claims no LSP until
  a probe settles both.
- URP version of any specific estate project — this guide pins
  the Editor (6000.6.6f1, via the Unity sibling) and reads each
  project's URP version from its own package manifest at gate
  time; no single URP version is asserted estate-wide.
- Golden test execution — the cases in this guide are specified,
  not run, by this leg (see Execution status). A report citing
  one as passed needs a run record from the gates above.
