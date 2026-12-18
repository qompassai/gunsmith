---
name: local-tiger-style-opengl
description: >
  Write or review OpenGL / OpenGL ES host code in the Owner's Tiger Style:
  safety-first standard for GL 3.3/4.x core profile and GLES 3.x: context
  creation as an explicit contract, core-profile-only new code, KHR_debug
  callbacks as the wired error channel, bind-to-modify discipline with named
  VAO/VBO ownership, per-frame draw-call and state-change budgets, no
  per-frame allocation in render loops. Use when writing, regenerating,
  refactoring, reviewing, or debugging OpenGL or GLES — especially
  legacy/interop paths, studied-game GL state reading under static-only RE
  rules, emulation-adjacent rendering, and tooling viewports where Vulkan/WGSL
  are overkill. Toolchain pairing: host code follows the C/C++ guides; GLSL
  sources follow the GLSL guide; frame debugging is RenderDoc and apitrace,
  both present on primo. Covers the when-NOT-to-choose-GL rule,
  driver-variance determinism limits, and half-adversarial test splits.
  Trigger keywords: opengl, gles, gl_core, khr_debug, bind-to-modify,
  apitrace, renderdoc.
license: Apache-2.0
compatibility: >
  Requires an OpenGL 3.3+ core-profile or GLES 3.x context and a host
  toolchain per the C/C++ guides. Verified on primo 2026-11-26:
  NVIDIA driver 620.73.04 (RTX 4070 Laptop GPU + RTX A6000), EGL 1.5,
  OpenGL core profile 4.6.0 / GLSL 4.60 via headless eglinfo,
  apitrace + qapitrace and renderdoccmd 1.47 on PATH; glxinfo is
  installed but returns nothing in a display-less SSH session, so
  X/Wayland-session GL facts are unverified. Usable by any coding
  agent that can read the guide and invoke the toolchain.
metadata:
    language: opengl
    lsp: clangd (host code, per C/C++ guides); glsl_analyzer (shaders, per GLSL guide)
    formatter: clang-format
    linter: clang-tidy (host code)
    dap: lldb-dap (host code); RenderDoc/apitrace for frames
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style OpenGL

## Purpose

Apply the Owner's Tiger Style standard to OpenGL / OpenGL ES host code.
Priority order, always: **Safety > Performance > Developer
Experience.** The full guide lives in
[references/TIGER_STYLE_OPENGL.md](references/TIGER_STYLE_OPENGL.md);
this file is the operational core. When the two disagree, the full
guide wins. OpenGL is a global state machine whose errors are silent by default. Tiger Style for GL is therefore mostly discipline around that machine:
name the context contract, wire the error channel before the first
draw, own every object, restore every state you touch, and budget the
frame. The shader language itself is governed by the GLSL guide; the
host languages by the C and C++ guides. This guide governs the seam.

## Workflow

1. Decide GL is the right tool (§"When NOT to choose GL" in the full
   guide). New estate rendering defaults to Vulkan/WGSL; GL is for
   legacy, interop, studied-game reading, and small tooling viewports.
2. Write the context contract before any GL call: API (GL or ES),
   version floor, core profile, forward-compatibility, debug flag,
   context-sharing set, surface/framebuffer format. Create exactly
   that context or fail loudly — never silently accept a lesser one.
3. Wire the error channel first: request a debug context in dev,
   register a `KHR_debug` callback that logs synchronously with
   severity, source, and the call site, and treat any callback message
   above notification severity as a test failure. `glGetError` polling
   is the fallback where `KHR_debug` is unavailable, never the plan.
4. Load function pointers through the platform loader the project
   already pins; check every extension the code uses by name before
   first use, with the fallback named in the contract.
5. Structure rendering as named passes. Each pass declares the state
   it sets and restores it on exit; objects (VAO, VBO, texture,
   framebuffer, program) have one named owner each.
6. Run the gates: debug-callback-clean run, budget check, the
   adversarial state-leak suite, then review against the checklist.

## Operating Rules

- **Context creation is a contract.** Version, profile, and flags are
  named constants in one place, asserted after creation
  (`GL_VERSION`, `GL_CONTEXT_PROFILE_MASK`, debug flag). A context
  that does not match the contract is a startup failure, not a
  degradation.
- **Core profile only in new code.** No fixed-function pipeline, no
  immediate mode, no compatibility-profile-only entry points. Legacy
  calls appear only inside studied-game reading or interop shims, are
  fenced by comments naming why, and never leak into new passes.
- **Every failure surfaces.** Debug callback in dev builds, always.
  Shader compile/link status checked with the info log captured into
  the error message (the GLSL guide owns shader-source rules; this
  guide owns never swallowing the log). No bare `glGetError` drains
  that discard the result.
- **Bind-to-modify, named.** State changes go through small named
  wrappers or a state cache owned by the renderer — never scattered raw binds a reviewer cannot enumerate. A pass that binds must
  restore; "leave it bound, the next pass rebinds everything it
  needs" is acceptable only when that invariant is written down and
  the pass list is closed.
- **One owner per object.** VAOs own their attribute state; VBOs,
  textures, FBOs, and programs are created and deleted by one named
  owner, deleted in reverse creation order at teardown, and never
  deleted while bound elsewhere without an explicit unbind step.
  DSA (`glCreate*` / `glNamedBuffer*`) is preferred where the pinned
  version guarantees it (GL 4.5+ / GLES via extension) because it
  removes bind-to-modify for setup — but the choice is per-project
  and named, never mixed silently.
- **Bounded work, named budgets.** Per-frame draw calls, state
  changes, and uploads carry named limits with units
  (`MAX_DRAW_CALLS_PER_FRAME`, `MAX_TEXTURE_UPLOAD_BYTES_PER_FRAME`).
  Buffer and texture sizes are bounded at creation with the unit in
  the name (`_bytes`, `_texels`). No allocation — host or GL object —
  inside the render loop; everything the frame needs is created
  before the loop or drawn from a pre-sized pool.
- **No hidden behaviour.** No global state mutated by helper
  functions without the mutation in the name or the contract. No
  reliance on default framebuffer state, default texture parameters,
  or driver default enables; every enable the pass needs is set by
  the pass.
- **Determinism is limited — say so.** GLSL compilation, rasterizer
  rules, and precision differ across drivers and vendors. GL output
  is evidence-class for the animation pipeline, not gate-class,
  unless the run is pinned to one named driver + GPU and recorded as
  such. Byte-identical claims require that pin (see the Mesa guide
  for the Linux driver stack underneath).
- **Studied-game GL work is static-only.** Reading a studied game's
  GL state, shaders, or captures (apitrace/RenderDoc traces) follows
  the estate RE rules: observe and record, never ship extracted
  assets or code. Captures are reference evidence, Tier A handling.
- **Half-adversarial tests.** Half the suite is validation
  (callback-clean renders, budget compliance, contract-matching
  contexts); half is adversarial (deliberate state leaks between
  passes, use-after-delete, wrong-profile context requests, missing
  extensions) and every adversarial case must be *caught* — by the
  debug callback, an assert, or a contract check — not merely run.

## Output Contract

OpenGL code you produce for the Owner must: create exactly the contracted
context or fail at startup, run debug-callback-clean in dev, contain
no compatibility-profile calls outside fenced legacy/RE shims, name
an owner for every GL object, restore or contractually hand off every
state it sets, stay inside named per-frame budgets, allocate nothing
per frame, and state its determinism class (pinned-driver gate-class
or evidence-class) wherever its output is cited.

## Review Checklist

- [ ] Context contract written (API, version floor, core profile, debug flag) and asserted after creation.
- [ ] `KHR_debug` callback wired in dev; no swallowed info logs or discarded `glGetError` results.
- [ ] No compatibility-profile / fixed-function calls outside fenced, commented legacy or RE shims.
- [ ] Every GL object has one named owner; teardown order is reverse creation; nothing deleted while bound.
- [ ] Each pass declares the state it sets and restores it, or the closed-pass-list handoff invariant is written down.
- [ ] Draw-call / state-change / upload budgets named with units and checked; zero allocation in the render loop.
- [ ] Extensions checked by name before use, fallback named in the contract.
- [ ] Determinism class stated where output is cited; pinned driver + GPU recorded for any gate-class claim.
- [ ] Adversarial suite passes: state leaks, use-after-delete, and wrong-profile requests are all caught.
