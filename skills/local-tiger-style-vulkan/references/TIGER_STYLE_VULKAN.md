<!--
===============================================================================
TIGER_STYLE_VULKAN.md
Tiger Style for Vulkan — reference for the tiger-style-vulkan skill
===============================================================================

A safety-first Vulkan coding standard, written as Markdown. This file is
the full reference; SKILL.md is the operational core. When the two
disagree, this document wins.

Priority:
    1. Safety
    2. Performance
    3. Developer Experience

This document is an independent Vulkan adaptation of TigerBeetle's
Tiger Style engineering philosophy. It is not an official TigerBeetle
or Khronos document.

Primary source: the Vulkan Specification (Khronos). Section references
(§) below point at it unless another source is named.

Rendering layers used by this file:
    - CommonMark/GFM Markdown
    - Raw HTML
-->

# Tiger Style for Vulkan

**Safety > performance > developer experience.**

A practical coding standard for Vulkan 1.2/1.3 work on Arch Linux —
Rust via the `ash` crate first, C second — for the estate's own
renderers (torogao-render3d, lumen) and for the deterministic offline
rendering the animation pipeline depends on. This is an independent
interpretation of
[TigerBeetle's Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md),
not an official TigerBeetle or Khronos document.

Vulkan's design premise is that the application accepts responsibility
for everything the driver used to hide: memory, synchronization,
lifetimes, error surfaces. That is exactly the surface Tiger Style
exists to discipline. Every rule below converts an implicit Vulkan
obligation into a written, checkable contract.

| Policy | Baseline |
| --- | --- |
| API baseline | Vulkan 1.2 core; 1.3 features (dynamic rendering, synchronization2) only when named in the device contract |
| Primary binding | Rust `ash` (raw Vulkan, explicit loaders); host code under Tiger Style Rust |
| Secondary binding | C with the Vulkan headers; host code under Tiger Style C |
| Validation | `VK_LAYER_KHRONOS_validation` mandatory in dev, synchronization validation on, output treated as errors |
| Determinism unit | Same device + same driver + same binary, compared under the estate noise-floor twin criterion |
| Function size | Review ordinary functions above 70 physical lines (host-code rule) |
| Primary platform | Arch Linux (primo): NVIDIA proprietary 620.73.04 + Mesa 26.3.1 |
| Document reviewed | 2026-11-26 |

## Contents

- [1. Engineering contract](#1-engineering-contract)
- [2. Toolchain and build trust](#2-toolchain-and-build-trust)
- [3. Instance and device setup: the contract](#3-instance-and-device-setup-the-contract)
- [4. Validation layers and debug output](#4-validation-layers-and-debug-output)
- [5. Synchronization discipline](#5-synchronization-discipline)
- [6. Resource lifetime and ownership](#6-resource-lifetime-and-ownership)
- [7. Swapchain and presentation](#7-swapchain-and-presentation)
- [8. Bounded work](#8-bounded-work)
- [9. Memory](#9-memory)
- [10. Determinism and offline rendering](#10-determinism-and-offline-rendering)
- [11. Host-language patterns: ash and C](#11-host-language-patterns-ash-and-c)
- [12. Raw Vulkan under Bevy/wgpu](#12-raw-vulkan-under-bevywgpu)
- [13. Tests and review gates](#13-tests-and-review-gates)
- [14. Neovim integration](#14-neovim-integration)
- [15. Review card and validation](#15-review-card-and-validation)

## 1. Engineering contract

Correctness comes before speed. Speed comes before convenience when
the tradeoff is real. Measure that tradeoff; do not use the priority
order to justify speculative complexity.

Every Vulkan subsystem must identify, in writing, before the instance
is created:

1. The API version targeted and the exact instance extensions, device
   extensions, and device features required — by name.
2. The physical-device selection rule (which device, chosen by what
   criteria, in what preference order) and the queue families required.
3. The owner of every Vulkan object created, and the order in which
   they are destroyed.
4. The maximum work: submissions per frame, descriptors, push-constant
   bytes, in-flight frames, memory budget per allocation class.
5. The synchronization model: which resources are written and read by
   which stages, and where the barriers that order them live.
6. Failure behaviour: which `VkResult` values are handled states
   (out-of-date, suboptimal), which are typed errors, and what the
   application does on each.
7. The evidence supporting the result: validation-layer-clean runs,
   negative synchronization tests, and — for offline rendering — the
   twin-criterion comparison record.

Vulkan's type system is nearly no type system at all: opaque handles,
integer flags, and struct chains. Nothing in the API enforces the
items above. Treat them as explicit design obligations, discharged in
code structure (owners, constants, checked results), not in intentions.

Use this rule for exceptions: name the rule, explain the need, bound
the resulting risk, and record a test or review condition. An exception
belongs near the affected code. Blanket waivers are difficult to
maintain.

## 2. Toolchain and build trust

Pin what you validate against. Record, in the project's validation
record (§15): loader version, physical device name, driver version,
the `ash` version (Rust) or header version (C), and the validation
layer version. A "validation-clean" claim without those five numbers
is not a claim.

Verified on primo, 2026-11-26 (`vulkaninfo --summary`, layer and ICD
manifest directories, cargo registry cache):

| Item | Primo state (verified) |
| --- | --- |
| Loader / instance version | Vulkan 1.4.363 |
| Discrete GPU 1 | NVIDIA GeForce RTX 4070 Laptop GPU, proprietary driver 620.73.04, device API 1.4.357 |
| Discrete GPU 2 | NVIDIA RTX A6000 (eGPU), proprietary driver 620.73.04, device API 1.4.357 |
| Integrated GPU | Intel Graphics (RPL-P), Mesa 26.3.1 open-source driver, device API 1.4.363 |
| Software device | llvmpipe (LLVM 23.1.5) via Mesa — the headless/CI fallback device |
| Validation layer | `VkLayer_khronos_validation.json` present in `/usr/share/vulkan/explicit_layer.d` |
| Shader tools | `glslangValidator` and `spirv-val` on PATH (estate SPIR-V guide governs their use) |
| Rust binding | `ash` 0.38.0+1.3.281 present in primo's cargo registry cache |

Unverified at writing time — do not assert these until checked:

- `renderdoc` was not on PATH in the check shell; frame-capture
  debugging tooling is **unverified** on primo.
- `VULKAN_SDK` is unset in the check shell and system Vulkan headers
  under `/usr/include/vulkan` were not confirmed; C work must verify
  its header source before relying on it.
- The exact Khronos validation layer version (the manifest is present;
  its version field was not read).

The estate baseline targets Vulkan **1.2/1.3** even though primo's
devices report 1.4: the contract is written against the oldest API the
code is allowed to assume, and 1.3 features enter only by being named
in the device contract (§3). Newer loader/device support is headroom,
not permission.

## 3. Instance and device setup: the contract

Setup is a contract, executed in this order:

1. **Enumerate and check before creating.** Instance extensions and
   layers are enumerated and compared against the required list first.
   A missing required layer in a dev build is a startup error, not a
   fallback to running unvalidated.
2. **Create the instance** with the debug-utils messenger installed as
   early as the API allows (via `vkCreateInstance`'s `pNext` chain),
   so instance-creation messages are not lost.
3. **Select the physical device by rule.** The rule is written down:
   e.g. "first discrete GPU matching the required extensions and
   features; else the named fallback device; else startup error."
   Offline rendering pins one device by name in the render manifest
   (§10) — "whichever GPU enumerated first" is not a selection rule.
4. **Check features, don't assume them.** Every feature the code uses
   (synchronization2, dynamic rendering, timeline semaphores, …) is
   queried in the feature chain and either found or startup fails
   naming it. An extension present on the dev machine and absent in
   the contract is a latent porting bug.
5. **Create the logical device** with exactly the queue families the
   contract names (graphics, compute, transfer, present), and record
   which family index serves which role.

In ash, this maps to an explicit `Setup` struct built in stages
(enumerate → instance → device), each stage returning a typed error;
no global state, no lazy statics holding handles. In C, the same
stages as functions returning a status enum, with the partially-built
state owned by one struct whose teardown handles every prefix of
successful stages.

## 4. Validation layers and debug output

- Dev builds enable `VK_LAYER_KHRONOS_validation` unconditionally.
  Whether layers are on is decided by build type, never by a runtime
  environment variable a user can forget.
- Synchronization validation (`VK_LAYER_ENABLE_SYNCS`) is part of the
  dev configuration. Most Vulkan defects that survive code review are
  synchronization defects; the layer that catches them is not optional.
- The debug-utils messenger callback converts layer output into the
  application's error channel: validation **errors** fail the run;
  performance warnings are logged with the call site. The callback
  itself never allocates unboundedly, never panics, and never calls
  back into Vulkan — it runs on the driver's thread, inside the call.
- Object naming (`vkSetDebugUtilsObjectNameEXT`) is applied to every
  long-lived object at creation in dev builds. A validation message
  about `VkImage 0x3f2a…` is a message wasted; a message about
  `framebuffer:toon-pass/gen-3` is a diagnosis.
- Release builds may omit layers only through an explicit build flag,
  and the build log records that they were omitted. A release binary
  that silently also lacks layers in its "dev" configuration is a
  process defect, not a performance choice.

## 5. Synchronization discipline

Synchronization is where Vulkan programs are wrong while looking
right. The rules:

1. **Every barrier states its dependency.** At each
   `vkCmdPipelineBarrier` / `vkCmdPipelineBarrier2` site, a comment
   names the write being made visible and the read it is made visible
   to: producer stage/access, consumer stage/access, and the resource
   (or the layout transition) involved. If the comment cannot be
   written, the barrier is not understood, and the code is not done.
2. **Narrowest correct scope.** Barriers are per-resource (image
   barriers with the exact subresource range; buffer barriers with the
   exact range) wherever the dependency is per-resource. Global memory
   barriers and `ALL_COMMANDS` stage masks are reserved for genuine
   global dependencies and carry a comment saying why nothing narrower
   is correct.
3. **Layout transitions are synchronization.** An image layout
   transition without the correct stage/access pairing is a race with
   extra steps. Transitions ride the barrier that orders the work
   around them; they are never issued "to be safe" at random points.
4. **Execution dependencies vs memory dependencies are distinct.**
   A fence orders the host against the device; a semaphore orders
   queues; neither makes writes *visible* — that is what access masks
   in barriers (and the availability/visibility operations they imply)
   do. Code that "works because there's a fence" is racing.
5. **Frames in flight are the unit of reuse.** A resource written by
   frame *n* is not touched by the CPU or another frame slot until
   that slot's fence has been waited on (with a deadline, §8). Per-slot
   copies of per-frame resources (uniform buffers, descriptor sets)
   are the default; sharing across slots requires a named argument.
6. **The render-pass dependency is part of the contract.** External
   subpass dependencies are written explicitly for the first and last
   use of every attachment, even where an implicit dependency might
   cover the case — or dynamic rendering (1.3, when contracted) is
   used with its barriers spelled out per rule 1. "The driver figured
   it out" is not a synchronization model.
7. **No device-idle as synchronization.** `vkDeviceWaitIdle` and
   `vkQueueWaitIdle` appear only in teardown and swapchain recreation.
   A per-frame wait-idle is a correctness smell: it hides missing
   barriers behind a full pipeline drain, at full performance cost.

The adversarial half of the test split (§13) exists to prove these
rules are load-bearing: remove or narrow a barrier in a test variant
and the synchronization validation layer must complain.

## 6. Resource lifetime and ownership

- **One owner per object.** Each `Vk*` handle is created by exactly
  one owner struct and destroyed by that same struct. Ownership is by
  class and scope: instance-level (instance, messenger, surface),
  device-level (device, pools, pipelines, persistent buffers),
  swapchain-generation (swapchain, its image views, framebuffers,
  generation-bound pipelines), frame-slot (command buffers, per-frame
  uniforms and descriptor sets).
- **Reverse-order destruction.** Teardown destroys in the exact
  reverse of creation order, children before parents, after a bounded
  device-idle. In ash this is a hand-written `destroy` sequence per
  owner (ash handles are not RAII by themselves; wrapper structs with
  `Drop` are used where the estate's Rust guide permits, and `Drop`
  asserts the device is already idle rather than discovering it is
  not). In C, one `destroy_<owner>` function per owner, called from
  exactly one teardown path.
- **No use-after-free by construction.** Handles are not stored in two
  owners. A handle lent to another subsystem is lent as a borrow (Rust
  reference / C pointer-to-owner) with the owner's lifetime visible in
  the type or the name; raw handle values copied into long-lived state
  are a review finding.
- **Command pools are per-thread, per-slot.** A command pool is reset
  or freed only when its slot's fence has completed. Pools are never
  shared across threads; the pool's flags (`TRANSIENT` /
  `RESET_COMMAND_BUFFER`) follow from its documented use.
- **Descriptor sets outlive nothing.** A descriptor set is valid only
  while its pool and everything it references live. Freeing or
  resetting a pool invalidates its sets — the owner ordering must make
  that sequence impossible to get wrong, and updating a descriptor
  that a pending submission may still read is forbidden unless the
  update is provably after the slot fence.

## 7. Swapchain and presentation

Presentation is for interactive playback; the offline pipeline (§10)
never presents. Where a swapchain exists:

- **Format and present mode are contract choices.** The surface format
  (colour space + format pair) and present mode are selected by rule
  from the surface's advertised list, in a written preference order —
  not "take element 0". For animation playback, the present mode is
  chosen for pacing (FIFO is the only universally guaranteed mode;
  mailbox/immediate change tearing and latency and must be chosen
  deliberately, by name, with the tradeoff recorded).
- **Recreation is a handled state.** `vkAcquireNextImageKHR` and
  `vkQueuePresentKHR` results are matched exhaustively:
  `VK_ERROR_OUT_OF_DATE_KHR` → recreate before rendering again;
  `VK_SUBOPTIMAL_KHR` → finish the frame, then recreate. Neither is
  logged as an error. Recreation = bounded wait-idle → destroy the
  swapchain generation (§6) → recreate at the current extent →
  rebuild dependents.
- **Zero extent pauses.** A minimized window reports a 0×0 extent.
  The renderer pauses (no acquire, no zero-size swapchain, no spin
  loop) until a non-zero extent arrives.
- **Image count and in-flight frames agree.** Swapchain image count is
  requested as `FRAMES_IN_FLIGHT_MAX + 1` (clamped to the surface's
  min/max) so presentation never starves the render slots; acquire
  semaphores and fences are per-slot, never shared across slots.
- **Resize storms are bounded.** Recreation is debounced to at most
  one rebuild per presented frame; a drag-resize does not rebuild the
  generation per intermediate extent event.

## 8. Bounded work

Every quantity that can grow has a named constant with units, sized
before the object that enforces it is created:

| Quantity | Constant form | Notes |
| --- | --- | --- |
| Frames in flight | `FRAMES_IN_FLIGHT_MAX` (frames) | Drives slots, fences, per-frame resources |
| Fence/semaphore wait | `FENCE_WAIT_TIMEOUT_NS` (ns) | Never `UINT64_MAX` outside one-time init |
| Acquire timeout | `ACQUIRE_TIMEOUT_NS` (ns) | Timeout is a typed outcome, not a hang |
| Submissions per frame | `SUBMISSIONS_PER_FRAME_MAX` | Exceeding it is a bug, not a bigger batch |
| Command buffers per pool | sized from slots × passes | Pool created with the count, not grown |
| Descriptors per pool | sized from set layouts × slots | Pool exhaustion = typed error |
| Descriptor sets per frame | `DESCRIPTOR_SETS_PER_FRAME_MAX` | — |
| Push constants | `PUSH_CONSTANT_BYTES_MAX` (bytes) | Estate cap 128 B unless the device contract raises it by name (the spec guarantees only 128 B) |
| Staging uploads per frame | bytes + count caps | Upload batching is planned, not incidental |
| Swapchain recreations | 1 per presented frame | Debounce bound (§7) |

Waits deserve emphasis because Vulkan's defaults invite the failure:
`UINT64_MAX` timeouts turn a GPU hang into an application hang with no
diagnostics. Every wait in a production path has a deadline and a
timeout branch that produces a typed error containing the wait site
and the slot. The one tolerated exception is a bounded set of
initialization waits, each commented as such.

## 9. Memory

- Allocation goes through one allocator owner. Whether that is a
  hand-rolled block allocator or a library (e.g. Vulkan Memory
  Allocator on the C side, `gpu-allocator`/`vk-mem` on the Rust side —
  estate adoption status unverified; verify before relying on either)
  the rule is the same: the renderer never calls
  `vkAllocateMemory` ad hoc per resource.
- Every allocation records: owning resource, memory property
  requirements (device-local vs host-visible/coherent), and size.
  Host-visible uploads go through staging buffers owned by the upload
  system; a resource's memory is freed by its owner, in §6 order.
- Memory-type selection is by required properties, checked — never
  "type index 0". A device without a suitable type is a startup or
  creation error naming the properties sought.
- Budget: per-class memory budgets (geometry, textures, targets) are
  named constants; allocation failure against the budget is a typed
  error, distinct from driver out-of-memory, and the two are never
  conflated in logs.

## 10. Determinism and offline rendering

The animation pipeline's shipped frames are code (estate rule D-1397):
a frozen scene spec renders to frames that must be reproducible. What
Vulkan does and does not promise:

- **Reproducible unit = same device + same driver + same binary.**
  Within that unit, a fixed command stream rendering to a fixed
  offscreen target is expected to reproduce. Across devices or driver
  versions it is not: the spec leaves floating-point evaluation order,
  rasterization tie-breaking, derivative and filtering precision, and
  much else implementation-defined. Never write "byte-identical"
  without its unit.
- **Offscreen only.** Determinism work renders to offscreen colour
  attachments at a fixed extent, format, and sample count, then reads
  back through a staging buffer after a barrier + fence (deadline, §8).
  The swapchain adds presentation timing, format negotiation, and
  compositor behaviour — none of which belong in a reproducibility
  claim.
- **Pin the device.** The render manifest records physical device
  name, driver name and version, API version, renderer binary hash,
  and scene-spec hash. Device selection by enumeration order is
  forbidden for offline work (§3, rule 3).
- **Compare with the twin criterion, honestly.** The estate's image
  comparison strips container metadata noise, decodes fully
  (unfiltered pixel data — thumbnail-grade compare tools under-report
  differences), and counts differing pixels against the **measured GPU
  noise floor** for that device+driver: the floor is established by
  rendering the same spec twice and measuring the residual, and a
  candidate passes when its difference sits within the recorded floor,
  not at zero. Last-bit GPU noise is a measured property of the unit,
  not a defect to argue away and not a licence to accept drift: a
  difference above the floor is a real difference and is investigated.
- **Fixed everything else.** Fixed timestep/scene time in the spec,
  no wall-clock inputs, no unseeded randomness, single-queue
  submission for the deterministic path (multi-queue ordering is a
  synchronization surface the offline path does not need).

## 11. Host-language patterns: ash and C

**Rust / ash (primary).**

- ash is an unsafe boundary by construction. The estate's Rust rules
  apply unchanged: the raw ash calls live in one module per owner;
  safe wrapper types expose the contract; every unsafe block carries
  its safety comment (which handles are live, which fence proves the
  GPU is done, which owner destroys what). `#![forbid(unsafe_code)]`
  lifts only in that module, deliberately.
- `VkResult` maps to a typed error enum at the boundary
  (`VulkanError::from_result(call_site, result)`); inside the
  renderer, results are `Result<T, VulkanError>`, never bare
  `vk::Result` values awaiting a forgotten `?`.
- Entry loading is explicit: `Entry::load()` failure (no loader /
  no ICD) is a startup error with the loader path named. The loader
  is a runtime dependency of every Vulkan binary; its absence is an
  environment defect, reported as one.

**C (secondary).**

- One status enum for the whole renderer; every Vulkan call's result
  is assigned and checked — a `VK_CHECK` macro that returns the status
  is acceptable, a macro that aborts or prints-and-continues is not.
- Header version and loader version are recorded at startup
  (`vkEnumerateInstanceVersion`) and compared against the build's
  expectation; a mismatch is a startup error, not a surprise later.
- Struct initialization is total: `sType` set, `pNext = NULL` unless
  a chain is intended, no partially-filled create infos passed by
  optimism. Struct chains are built in named variables, never inline
  in a call.

**Both.** Debug names (§4) and the §1 contract are language-neutral;
a reviewer should be able to check either implementation against the
same contract text.

## 12. Raw Vulkan under Bevy/wgpu

Most estate rendering goes through Bevy/wgpu, which own their Vulkan
usage. Raw Vulkan surfaces in three places, each with its own rule:

- **Debugging a wgpu/Bevy rendering defect.** Establish which layer
  owns the bug before touching anything: reproduce under wgpu's own
  validation (its Vulkan backend passes through the same Khronos
  layers), capture `vulkaninfo` state, and identify whether the
  defect is in estate shader code (WGSL guide), estate wgpu usage,
  or the driver. Do not patch around a driver behaviour in raw Vulkan
  calls injected beside wgpu — wgpu owns the device; foreign calls on
  its queues void every assumption it makes.
- **Interop seams** (external memory/semaphore sharing with another
  process or API) are designed as contracts of their own: the shared
  object's ownership, the semaphore discipline, and the failure
  behaviour are written down before the first handle is exported.
- **Reading studied games' Vulkan usage** (captures, API dumps) is
  study work under the estate's static-only RE discipline: read the
  call stream to understand structure; do not lift assets, and do not
  treat a shipped game's shortcuts as house style.

## 13. Tests and review gates

The estate test split applies: half validation, half adversarial.

**Validation half** — the happy path, proven:

1. Setup contract test: renderer starts on each contracted device
   class (discrete NVIDIA, llvmpipe) with zero validation messages,
   synchronization validation included.
2. Golden-frame test: the §10 offline path renders a fixed spec;
   the result passes the twin criterion against the recorded frame
   for that device+driver.
3. Swapchain lifecycle test (interactive paths): create → resize →
   minimize (zero extent) → restore → destroy, with no validation
   output and no leaked generation objects.
4. Teardown test: full create/destroy cycle repeated; handle counts
   (via layer or allocator accounting) return to zero each cycle.

**Adversarial half** — the failure paths, proven to fail correctly:

1. **Mis-synchronization negative test:** a test-only variant with a
   named barrier removed/narrowed must produce a synchronization
   validation error. If it doesn't, the test harness — not the
   barrier — is broken, and the §5 rules are unverified for that path.
2. Missing required extension/feature: device selection must reject
   the device with the typed startup error, not crash or degrade.
3. Descriptor pool exhaustion and push-constant overflow: typed
   errors at the bound, never driver UB.
4. Fence timeout: a test that withholds GPU completion must surface
   the deadline error path within the named timeout.
5. Out-of-date storm: repeated forced recreation stays within the
   §7 debounce bound and leaks nothing.

No renderer is done while any validation-half test emits a validation
message, or any adversarial-half test fails to fail.

## 14. Neovim integration

- Host code: Rust files use the estate Rust pairing (rust-analyzer via
  the theodolite LSP bridge, per Tiger Style Rust); C files use the
  estate C pairing (clangd, per Tiger Style C). This guide adds no
  Vulkan-specific LSP: **no Vulkan API language server is catalogued
  in diver** — completion and diagnostics for Vulkan calls come from
  the host-language server and the headers/crate docs it indexes.
- Shader sources feeding Vulkan pipelines are GLSL/SPIR-V work: the
  estate GLSL and SPIR-V Tiger Style guides govern them, with
  `glslangValidator` + `spirv-val` as their gates (both verified on
  primo, §2).
- `vulkaninfo` output is the ground truth for device claims in code
  comments and contracts; paste its summary into the validation record
  rather than paraphrasing it.

## 15. Review card and validation

Before calling Vulkan work done:

- [ ] §1 contract written: API version, required extensions/features, device rule, owners, bounds, failure behaviour.
- [ ] Validation layers + synchronization validation on in dev; zero messages on the validation-half tests.
- [ ] Every barrier's dependency stated in a comment; no wait-idle outside teardown/recreation.
- [ ] No `UINT64_MAX` waits in production paths; deadlines named, timeout paths typed.
- [ ] Teardown is reverse-order from named owners; leak test returns handle counts to zero.
- [ ] Swapchain states (out-of-date, suboptimal, zero extent) handled without error logs.
- [ ] Offline renders carry a manifest: device, driver, API version, binary hash, spec hash; twin-criterion result recorded.
- [ ] Adversarial half passes: mis-sync trips the layers, bounds fail typed, timeouts fire.
- [ ] Host code passes its own Tiger Style gate (Rust or C).

Validation performed 2026-11-26 (environment facts only; this guide
ships no renderer code):

- primo `vulkaninfo --summary`: loader 1.4.363; RTX 4070 Laptop GPU
  and RTX A6000 on NVIDIA 620.73.04 (device API 1.4.357); Intel RPL-P
  iGPU on Mesa 26.3.1; llvmpipe present.
- `VkLayer_khronos_validation.json` confirmed present in
  `/usr/share/vulkan/explicit_layer.d`.
- `glslangValidator`, `spirv-val` confirmed on PATH; `renderdoc` not
  found on PATH (marked unverified, §2).
- `ash` 0.38.0+1.3.281 confirmed in primo's cargo registry cache.
