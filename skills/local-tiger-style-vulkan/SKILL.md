---
name: "local-tiger-style-vulkan"
description: "Write or review Vulkan code in the Owner's Tiger Style: safety-first Vulkan 1.2/1.3 standard with explicit contracts, mandatory validation layers in dev, named synchronization, bounded submissions, and deterministic offscreen rendering — including the estate's landed 2026-12-01 Vulkan work: Vulkan Video H.264 decode and ray-query contact AO / AO bake in torogao-render3d. Use when writing, regenerating, refactoring, or reviewing Vulkan — especially Rust ash or C rendering code for torogao-render3d, lumen, Bevy/wgpu debugging where raw Vulkan surfaces, reproducible offline frame rendering, in-engine video decode, or ray-query effects/bakes. Toolchain pairing: host code follows the Rust (ash) or C Tiger Style guides (rust-analyzer/clangd via theodolite); Vulkan-side gates are vulkaninfo, VK_LAYER_KHRONOS_validation, glslangValidator and spirv-val. See references/TIGER_STYLE_VULKAN.md for the full guide."
metadata:
  content_label: sfw
---

# Tiger Style Vulkan

## Purpose

Apply the Owner's Tiger Style standard to Vulkan API work. Priority order,
always: **Safety > Performance > Developer Experience.** The full guide
lives in [references/TIGER_STYLE_VULKAN.md](references/TIGER_STYLE_VULKAN.md);
this file is the operational core. When the two disagree, the full
guide wins.

Vulkan gives the programmer every rope at once: explicit memory,
explicit synchronization, explicit lifetimes. Tiger Style's answer is
to make every one of those explicit choices a written contract —
nothing assumed, nothing implicit, nothing "usually fine".

## Workflow

1. Write the setup contract first: target API version (estate baseline
   Vulkan 1.2/1.3), required instance/device extensions and features by
   name, physical device selection rule, queue families needed. If a
   required item is absent, startup fails with a typed error naming it.
2. Bring the instance up with validation layers enabled in every dev
   build (`VK_LAYER_KHRONOS_validation` + a debug-utils messenger that
   routes layer output into the log as errors, not warnings to skim).
3. Structure the renderer around named owners: one owner per device
   object class, destruction in exact reverse creation order, device
   idle (bounded wait) before any teardown begins.
4. Record work in frames-in-flight slots (`FRAMES_IN_FLIGHT_MAX`, a
   named constant); every fence/semaphore belongs to a named slot.
5. For offline/animation rendering, render to offscreen targets, never
   the swapchain; read back, hash, and compare against the recorded
   twin criterion before calling a frame done.
6. Review against the checklist below.

## Operating Rules

- **Contracts first.** Every renderer answers: API version and required
  extensions/features, device selection rule, queue families, owner of
  every `VkInstance`/`VkDevice`/image/buffer/pipeline, max work per
  submission, failure behavior, cleanup order. Optional features are
  either promoted to required (named in the contract) or not used —
  never silently assumed because the dev machine has them.
- **Validation is the compiler.** Dev builds run with the Khronos
  validation layer and synchronization validation enabled. A validation
  message is a build failure: fix the call, do not suppress the message
  or filter the messenger. Release builds may drop layers only by an
  explicit build flag recorded in the build log.
- **Synchronization is spelled out.** Every pipeline barrier names its
  source and destination stage and access masks, the image layout
  transition, and the dependency it establishes — in a comment at the
  barrier site stating *which* write it makes visible to *which* read.
  "Insert a barrier and hope" is a defect. Prefer the narrowest correct
  barrier; a full `vkCmdPipelineBarrier` memory barrier with
  `ALL_COMMANDS`/`ALL_GRAPHICS` everywhere is a smell, not a solution.
  Vulkan 1.3 synchronization2 (`vkCmdPipelineBarrier2`) is the estate
  default where the device contract includes it.
- **No unbounded waits.** `vkWaitForFences`, `vkDeviceWaitIdle`,
  `vkQueueWaitIdle`, and swapchain acquire never take `UINT64_MAX` in
  production paths. Every wait carries a named deadline constant in
  nanoseconds (`FENCE_WAIT_TIMEOUT_NS`) and a typed error on timeout.
  Device-idle is for teardown and swapchain recreation only, never a
  per-frame synchronization strategy.
- **Bounded work.** Queue submissions per frame, command buffers per
  pool, descriptors per pool/set, push-constant bytes (estate cap:
  128 bytes unless the device contract raises it by name), and
  in-flight frames are all named constants with units. Descriptor pools
  are sized from those constants; pool exhaustion is a typed error,
  never a silent grow.
- **Lifetime ownership.** Every Vulkan object has exactly one owner
  struct that destroys it, in reverse order of creation, after a
  bounded device-idle. Swapchain-dependent objects (image views,
  framebuffers, pipelines bound to the render pass) are owned by the
  swapchain generation and destroyed/recreated with it. Handles are
  never copied into long-lived state without the owner travelling with
  them. In Rust/ash, wrap handle groups in structs with `Drop` that
  asserts teardown order; in C, one `destroy_*` function per owner,
  called from exactly one place.
- **Swapchain recreation is a state, not an error.**
  `VK_ERROR_OUT_OF_DATE_KHR` and `VK_SUBOPTIMAL_KHR` route to the
  recreation path: wait idle (bounded), destroy the swapchain
  generation, recreate at the new extent, rebuild dependent objects.
  A zero extent (minimized window) pauses rendering; it never creates
  a zero-size swapchain. Present-mode and format choices are named in
  the contract, not probed-and-prayed per frame.
- **Determinism for offline rendering.** Animation frames render
  offscreen at a fixed extent, fixed format, fixed sample count, one
  named physical device. Do not claim byte-identity across devices or
  drivers: floating-point evaluation order, rasterization tie-breaking,
  and texture filtering are implementation-defined. The estate compares
  reruns with the measured GPU noise-floor twin criterion (full
  unfiltered pixel decode, difference count against the recorded floor
  for that device+driver) — same device, same driver, same binary is
  the reproducible unit. Record device name + driver version in every
  render manifest.
- **Errors are typed.** Every `VkResult` is checked. `VK_SUCCESS` or a
  handled suboptimal/out-of-date are the only non-error paths; anything
  else becomes a typed error carrying the call site and the result
  code. Never ignore a result with a cast or a `let _ =`.
- **Host code follows its own guide.** Rust/ash code obeys Tiger Style
  Rust (assertions, bounded work, unsafe isolated at the ash boundary
  with local safety comments); C code obeys Tiger Style C. This guide
  governs the Vulkan layer on top of both.

## Landed estate Vulkan work (2026-12-01) — the family's standing practice

These tranches are built, gated, and landed; they are the worked
examples this skill's rules are read against. Records of record:
`~/workspace/vulkan-video-rt-review-20261201/REVIEW.md` (census +
verdicts), `~/workspace/vulkan-top3-20261201/B1-RECORD.md`,
`A1-RECORD.md`, and `B3-RECORD.md` (builds + gates).

- **Vulkan Video H.264 decode — ADAPT verdict (REVIEW §A1), built
  and gated (A1).** One decode consumer inside
  `crates/torogao-render3d`: `src/h264.rs` (API-agnostic Annex B /
  SPS / PPS / slice-header parsing; the unsupported subset is
  refused BY NAME — e.g. POC type 1, interlace/field/MBAFF, FMO,
  B/SP/SI slices, non-4:2:0, non-8-bit) and
  `src/backend/video.rs` (`VideoDecoder`: its own instance/device
  on a caller-named GPU; extensions video_queue /
  video_decode_queue / video_decode_h264 / synchronization2 /
  video_maintenance1; per-AU submit on the dedicated decode
  queue). Decoded frames stay GPU-resident as Vulkan images and
  feed the render graph directly — no ffmpeg process, no host
  copy-back in the consumer path. Gate evidence: bit-exact vs
  ffmpeg 9/9 frames on the RTX A6000, planted corrupt streams
  refused by name (0 frames decoded), package suite 95 passed.
  Decode output for a conformant bitstream is bit-exact by codec
  specification, so decode does not threaten frame-hash gates.
  Encode is NOT adopted: REVIEW §A2 rejects Vulkan encode as a
  replacement for the ffmpeg/NVENC output route, and hardware
  encoder bytes stay out of every gate-evidence path.
- **Ray-query contact AO — ADAPT verdict (REVIEW §B1), built and
  gated (B1).** Ray QUERY only (`VK_KHR_ray_query` +
  acceleration_structure, `GLSL_EXT_ray_query` compute pass in
  `shaders/contact_ao.comp`); no ray-tracing pipeline anywhere.
  Capability-gated: extensions/features are enabled only when the
  device supports them, and enabling the effect on an unsupported
  device refuses BY NAME — never a silent drop to raster. The
  estimator is deterministic by construction (fixed f64-generated
  Fibonacci direction table shared by the CPU reference in
  `src/contactao.rs` and the GPU pass; twin renders hash-identical
  on one GPU; cross-GPU hashes are never compared, because
  traversal order is implementation-defined). Gates: planted
  control scene exact (grounded underside 1.0000, floating 0.0000,
  |gpu − cpu| 0.0000 at all 5 points), AO-off frame byte-identical
  to the pre-B1 baseline, 90 package tests passed at landing.
- **Ray-query AO bake — GAP-BUILD verdict (REVIEW §B3), built and
  gated (B3).** `src/aobake.rs` + the `render3d-ao-bake` binary in
  torogao-render3d: the same ray-query estimator bakes occlusion
  into textures consumed by the unchanged raster runtime; what is
  baked is occlusion, strength stays a live shade-time uniform.
  Fixed sample patterns (deterministic seeds); twin bakes hash
  identical; planted bake control exact (full-grid |gpu − cpu|
  max 0.0000 over 10,270 covered texels); two-way comparison vs
  Blender Cycles on a Smart-UV atlas agreed as estimators
  (median |Δ| 0.0000 over 45,430 covered texels; residual is the
  bake-edge class). Cycles remains HOST for full-quality
  reference stills — the bake does not replace it. Named limit,
  carried from the record: the estate GLBs carry no bakeable
  atlas UV (TEXCOORD_0 is an overlapping paint-space projection;
  the TEXCOORD_1 lightmap set is absent), so production
  per-derivation bakes need a lightmap UV set authored — a named
  follow-on, not a silent assumption. Package suite at landing:
  98 passed / 0 failed.
- **Phone/RT boundary (REVIEW §B6).** Runtime ray tracing is
  rejected as a baseline for the phone-shipping engines;
  ray-query effects are capability-gated optional only, with
  raster fallbacks — the B1 shape above is the permitted form.

## Output Contract

Vulkan code you produce for the Owner must: state its setup contract before
creating the instance, run validation-clean with synchronization
validation in dev, name every barrier's dependency in a comment, bound
every wait and submission, destroy everything in reverse creation
order from named owners, treat swapchain recreation as a handled
state, and record device + driver in any offline-render manifest.

## Review Checklist

- [ ] Setup contract written: API version, required extensions/features named, device selection rule.
- [ ] Validation layers on in dev; zero validation messages, synchronization validation included.
- [ ] Every barrier names src/dst stage + access and the write→read dependency it establishes.
- [ ] No `UINT64_MAX` waits; every wait has a named deadline and a timeout error path.
- [ ] Submissions, descriptors, push constants, in-flight frames bounded by named constants.
- [ ] Every object has one owner; teardown is reverse-order after a bounded device-idle.
- [ ] Swapchain recreation handles OUT_OF_DATE/SUBOPTIMAL and zero extent without error spam.
- [ ] Every `VkResult` checked; failures are typed errors with call site and code.
- [ ] Offline renders: offscreen target, fixed extent/format/device, manifest records device + driver.
- [ ] Frame comparisons use the noise-floor twin criterion, not a cross-device byte-identity claim.
- [ ] Negative test: a deliberately mis-synchronized variant trips the validation layers.
- [ ] Host code passes its own Tiger Style gate (Rust or C).
- [ ] Video work: decode follows the A1 shape (dedicated decode queue, GPU-resident frames, unsupported bitstream subset refused by name); no Vulkan/NVENC encoder bytes in any gate-evidence path.
- [ ] Ray work: ray_query only, capability-gated with a by-name refusal when enabled without support; determinism claimed per-device only, never cross-GPU.
- [ ] Bake work: fixed sample pattern, twin-bake hash equality, planted control exact, and a bakeable (lightmap) UV set actually present before a production bake is claimed.
