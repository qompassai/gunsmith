<!--
===============================================================================
TIGER_STYLE_OPENGL.md
Tiger Style for OpenGL / OpenGL ES — reference for the
tiger-style-opengl skill
===============================================================================

A safety-first OpenGL host-code standard, written as Markdown. This file
is the full reference; SKILL.md is the operational core. When the two
disagree, this document wins.

Priority:
    1. Safety
    2. Performance
    3. Developer Experience

This document is an independent OpenGL adaptation of TigerBeetle's
Tiger Style engineering philosophy. It is not an official TigerBeetle
document.

Primary sources: the OpenGL 4.6 Core Profile specification and the
OpenGL ES 3.2 specification (Khronos Group). GLSL source rules live in
the companion GLSL guide; host-language rules live in the C and C++
guides. This guide governs the GL API seam between them.

Rendering layers used by this file:
    - CommonMark/GFM Markdown
    - Raw HTML
-->

# Tiger Style for OpenGL

**Safety > performance > developer experience.**

A practical coding standard for OpenGL 3.3/4.x core profile and
OpenGL ES 3.x host code on Linux, with emphasis on explicit context
contracts, wired error channels, state-machine discipline, and honest
determinism limits. This is an independent interpretation of
[TigerBeetle's Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md),
not an official TigerBeetle or Khronos document.

| Policy | Baseline |
| --- | --- |
| Spec | OpenGL 4.6 Core Profile; OpenGL ES 3.2 (Khronos) |
| Version floor for new code | GL 3.3 core / GLES 3.0, named per project |
| Error channel | `KHR_debug` debug context + callback (dev); `glGetError` only as fallback |
| Frame tooling (primo, verified 2026-11-26) | apitrace + qapitrace; renderdoccmd 1.47 + qrenderdoc |
| Host LSP / formatter / linter / DAP | clangd / clang-format / clang-tidy / lldb-dap (per C/C++ guides) |
| Shader LSP / compile gate | glsl_analyzer / glslangValidator (per GLSL guide) |
| Primo GL stack (verified 2026-11-26) | NVIDIA 620.73.04, EGL 1.5, GL core 4.6.0 / GLSL 4.60 (headless `eglinfo`) |
| Function size | Review ordinary functions above 70 physical lines (per C/C++ guides) |
| Primary platform | Arch Linux (primo); GLES targets per project contract |
| Document reviewed | 2026-11-26 |

## Contents

- [1. Engineering contract](#1-engineering-contract)
- [2. Scope: when GL, when not](#2-scope-when-gl-when-not)
- [3. Context creation as contract](#3-context-creation-as-contract)
- [4. The error channel: KHR_debug](#4-the-error-channel-khr_debug)
- [5. State-machine discipline](#5-state-machine-discipline)
- [6. Object ownership: VAO, VBO, texture, FBO, program](#6-object-ownership-vao-vbo-texture-fbo-program)
- [7. Bounded work and frame budgets](#7-bounded-work-and-frame-budgets)
- [8. Extensions and loaders](#8-extensions-and-loaders)
- [9. Determinism and driver variance](#9-determinism-and-driver-variance)
- [10. Studied-game GL reading (static-only RE)](#10-studied-game-gl-reading-static-only-re)
- [11. Performance](#11-performance)
- [12. Tests and review gates](#12-tests-and-review-gates)
- [13. Reference skeleton](#13-reference-skeleton)
- [14. Neovim integration](#14-neovim-integration)
- [15. Review card and validation](#15-review-card-and-validation)

## 1. Engineering contract

Correctness comes before speed. Speed comes before convenience when
the tradeoff is real. Measure that tradeoff; do not use the priority
order to justify speculative complexity.

Every GL program must identify:

1. The context contract: API (GL or ES), version floor, profile,
   flags, sharing set, surface format (§3).
2. Accepted inputs (geometry, textures, uniforms) and rejected
   inputs, with the check that rejects them.
3. Maximum work per frame: draw calls, state changes, upload bytes —
   named budgets, not vibes (§7).
4. The owner of every GL object and the teardown order (§6).
5. The state each render pass sets and restores (§5).
6. Failure behaviour: what happens on context-creation failure,
   shader link failure, extension absence, and out-of-memory, and
   how each is surfaced (§4).
7. The determinism class of its output (§9) and the evidence
   supporting any result it feeds: debug-callback-clean logs, budget
   checks, captures.

OpenGL's design works against all seven by default: state is global,
errors are silent unless polled, object lifetime is manual, and the
driver is a compiler and rasterizer the author does not control.
Treat making each item explicit as the job, not as overhead.

Use this rule for exceptions: name the rule, explain the need, bound
the resulting risk, and record a test or review condition. An
exception belongs near the affected code. Blanket waivers are
difficult to maintain.

## 2. Scope: when GL, when not

GL is the right tool in this estate for:

- **Legacy and interop paths** — code that must talk to an existing
  GL context, a GL-based library, or a GL texture/buffer shared with
  another component.
- **Studied-game GL reading** — observing a studied game's GL state,
  shaders, and frame captures under the static-only RE rules (§10).
- **Emulation-adjacent rendering** — front-ends and compatibility
  layers whose source material is itself GL-era.
- **Quick tooling viewports** — inspectors, census viewers, and
  one-off visual tools where a full Vulkan/wgpu stack costs more
  than the tool is worth, and whose output is not a pipeline gate.

**When NOT to choose GL:**

- New estate rendering — characters, scenes, the animation pipeline —
  belongs in the Vulkan guide (API discipline) and the WGSL guide
  (Bevy/wgpu shaders), with GLSL/SPIR-V per their guides where those
  are the chosen shader routes. GL's driver variance (§9) and global
  state make it the wrong foundation for deterministic output.
- New shader authoring is never "GLSL because the host is GL by
  habit": shader language choice follows the GLSL/SPIR-V guides.
- Anything whose frames must be gate-class evidence across machines:
  GL cannot promise that (§9); a pinned single-driver GL run is the
  narrow exception, and it must be recorded as pinned.
- Performance-critical compute: use the CUDA guide (primo GPU work)
  or the Vulkan guide's compute path, not GL compute shaders, unless
  interop with an existing GL context is the actual requirement.

Choosing GL anyway requires the reason written in the project's
contract: which of the four scope bullets applies.

## 3. Context creation as contract

The context is the program's first contract. Before the first GL
call, one named place in the code states:

- API and version floor (`GL 4.5 core`, `GLES 3.0`, …). The floor is
  chosen from what the code actually uses, not from what the dev
  machine happens to offer.
- Profile: **core**. New code never requests a compatibility
  profile. Forward-compatible flag set where the platform offers it,
  so removed functionality fails fast instead of lingering.
- Debug flag: requested in every dev build (§4). Release builds name
  whether they request it; the decision is recorded, not accidental.
- Context sharing set: which contexts share objects, and therefore
  which objects may cross. Unshared by default.
- Default framebuffer format actually required (colour, depth,
  stencil, samples) — requested explicitly, not accepted from the
  windowing system's default.

After creation, assert the contract held: query `GL_VERSION`,
`GL_CONTEXT_PROFILE_MASK`, and the debug flag; a mismatch is a
startup failure with the obtained values in the message. Silently
running on a lesser context converts a configuration error into a
hundred confusing rendering bugs downstream.

Context creation failure is a normal, handled outcome: report what
was requested, what the platform offered, and stop. Never fall back
to "any context at all" — a fallback ladder, if one exists, is a
list of named alternative contracts, each itself asserted.

Platform notes (primo, verified 2026-11-26): the NVIDIA proprietary
driver 620.73.04 serves GL core profile 4.6.0 / GLSL 4.60 over
EGL 1.5, confirmed headlessly with `eglinfo`. `glxinfo` is installed
but returns nothing in a display-less SSH session — GLX facts under
a live X/Wayland session are **unverified**; use `eglinfo` (surfaceless
platform) for headless verification and say which you used.

## 4. The error channel: KHR_debug

GL's default error model — a sticky flag you may poll if you
remember — is hidden behaviour and fails Tiger Style. The wired
channel is:

1. Request a debug context in dev (§3).
2. Register a callback with `glDebugMessageCallback` before the
   first resource is created. The callback logs severity, type,
   source, id, and message, tagged with the current pass name.
3. Enable synchronous output (`GL_DEBUG_OUTPUT_SYNCHRONOUS`) in dev
   so the message lands on the offending call, not a frame later.
4. Treat the channel as a gate: any message of severity above
   `GL_DEBUG_SEVERITY_NOTIFICATION` in a test run is a failure.
   Notification-severity messages are read and either fixed or
   individually waived with a comment naming the id and reason.
5. Use `glDebugMessageControl` only to silence specific, named ids
   already waived — never to mute a whole severity class.

```c
static void gl_debug_callback(GLenum source, GLenum type, GLuint id,
                              GLenum severity, GLsizei length,
                              const GLchar *message, const void *user) {
    (void)source; (void)length; (void)user;
    if (severity == GL_DEBUG_SEVERITY_NOTIFICATION) return; /* waived ids only reach here pre-filtered */
    log_error("gl: type=0x%x severity=0x%x id=%u pass=%s msg=%s",
              type, severity, id, current_pass_name(), message);
    assert(severity != GL_DEBUG_SEVERITY_HIGH); /* dev: stop at the call site */
}
```

Where `KHR_debug` is genuinely unavailable (a GLES target without
the extension), the fallback is a checked-call wrapper in dev builds
that calls `glGetError` after each GL call and logs the call site —
slower, complete, and named as the fallback in the contract. What is
never acceptable: a bare `glGetError()` whose return value is
discarded, or a drain loop at frame end that throws away which call
failed.

Shader compile and link failures ride the same channel: check
`GL_COMPILE_STATUS` / `GL_LINK_STATUS`, capture the info log into
the error report verbatim, and fail the pass's setup — the GLSL
guide owns the shader source; this guide owns never swallowing
its log.

## 5. State-machine discipline

GL state is global and sticky; every bind persists until changed.
The discipline that makes that reviewable:

- **Bind-to-modify is named.** Setup code modifies the object it has
  bound, and the binding pattern is visible in one place. Prefer
  direct state access (DSA — `glCreateBuffers`, `glNamedBufferData`,
  `glTextureParameteri`, …) where the contract's version floor
  guarantees it (GL 4.5+; on GLES, only via named extension): DSA
  removes most bind-to-modify for setup and with it a whole class of
  leaked-binding bugs. Mixing DSA and bind-to-modify in one module
  requires a comment saying where each is used and why.
- **Passes declare their state.** Each render pass lists, in a
  comment or a state struct, the enables, blend/depth/stencil state,
  bound program, and framebuffer it sets. On exit it restores what
  it changed — or the project documents the stronger invariant that
  the pass list is closed and every pass sets *all* state it depends
  on, in which case restore is replaced by complete specification.
  One of the two; drifting between them is the bug farm.
- **No leaked global state between passes.** Viewport, scissor,
  clear values, active texture unit, and array/element bindings are
  pass state like any other. The adversarial suite (§12) contains a
  deliberate-leak test precisely because this is GL's endemic
  failure.
- **Texture units are a budget.** The number of simultaneously bound
  units a pass uses is named and checked against the floor's
  guaranteed minimum, not the dev GPU's maximum.
- **Current-state queries are for asserts, not control flow.**
  `glGet*` round-trips stall pipelines; use them in dev asserts
  (verifying a restore actually happened) and at startup (§3),
  never per frame to decide what to do.

## 6. Object ownership: VAO, VBO, texture, FBO, program

Every GL object has exactly one named owner — a struct, a module, a
pass — recorded where the object is created.

- **VAOs own attribute state.** A VAO captures its enabled attributes
  and the element buffer binding; the vertex buffers it references
  are owned by the same owner or by a named geometry store the VAO's
  owner borrows from, with the borrow in the contract. Never delete a
  VBO that a live VAO still references.
- **Creation and deletion pair up.** Objects are deleted by their
  owner, in reverse creation order, at a named teardown point —
  never scattered `glDelete*` calls at error sites. Error paths
  unwind through the same teardown as success paths (the C guide's
  one-cleanup-path rule applies unchanged).
- **Nothing is deleted while bound elsewhere** without an explicit
  unbind first; deletion semantics (flag-for-delete on attached
  shaders, name recycling) are driver-visible behaviour a reviewer
  should not have to guess at.
- **Names are not pointers.** A stored `GLuint` is a claim about a
  context: it is valid only in its creating context and its share
  set (§3). Passing object names across contexts outside the share
  set is a contract violation the types should make awkward.
- **FBO completeness is checked once, at setup**, with
  `glCheckFramebufferStatus` and the result asserted — not per frame,
  and not assumed.

## 7. Bounded work and frame budgets

A frame is bounded work. The contract names, with units:

- `MAX_DRAW_CALLS_PER_FRAME` — counted in dev by the renderer's
  submit wrapper; exceeding it is a logged budget violation.
- `MAX_STATE_CHANGES_PER_FRAME` — binds, program switches, FBO
  switches; the number that actually predicts GL CPU cost.
- `MAX_TEXTURE_UPLOAD_BYTES_PER_FRAME` and
  `MAX_BUFFER_UPLOAD_BYTES_PER_FRAME` — streaming budgets; uploads
  beyond budget queue to the next frame by policy, not by stall.
- Object counts: `MAX_TEXTURES`, `MAX_PROGRAMS`, … per scene or
  program, so a leak shows up as a budget breach before it shows up
  as an out-of-memory kill.

Sizes at creation are bounded and carry units in their names
(`capacity_bytes`, `width_texels`). Growth is by named policy
(double-to-cap, fixed pool), never by per-frame `glBufferData`
reallocation.

**No per-frame allocation in the render loop** — host heap or GL
objects. Everything the frame needs exists before the loop starts
or comes from a pre-sized pool. This is the C/C++ guides' no-hidden-
allocation rule applied to the seam where violations are most
common (string-built shader variants, per-frame staging buffers,
per-frame VAOs for dynamic geometry — all pre-built or pooled).

## 8. Extensions and loaders

- Load entry points through the one loader the project pins (the
  loader choice is the project's, recorded in its contract); never
  mix two loaders or hand-resolve symbols ad hoc.
- Every extension the code calls is checked by name
  (`GL_KHR_debug`, `GL_EXT_*`, …) before first use, and the contract
  names the fallback for each: alternative path, reduced feature, or
  hard failure. "It was there on the dev box" is not a check.
- Core-promoted functionality is used via the floor's core entry
  points, not via the extension path, once the floor guarantees it —
  one code path, not two.
- Version and extension facts cited in comments or docs are verified
  against the running driver at startup (§3 queries) or marked
  unverified. On primo the verified facts are those in the policy
  table; anything about other vendors' drivers is unverified until
  measured there (see the Mesa guide for the open-source stack).

## 9. Determinism and driver variance

GL output is not portable-deterministic, for structural reasons:

- **GLSL compilation is per-driver.** The same source is compiled by
  each vendor's compiler with different optimization, precision, and
  contraction choices (the GLSL guide covers the source-level rules;
  no source discipline removes driver freedom entirely).
- **Rasterization and blending** edge rules, derivative precision,
  and floating-point behaviour differ across vendors and driver
  versions.
- **The same machine changes behaviour** when the driver updates —
  primo's stack moved to NVIDIA 620.73.04 by a system update, which
  is a rendering change whether or not anyone touched the code.

Consequences, as rules:

- GL renders are **evidence-class** for the animation pipeline:
  suitable for study, comparison, and review frames, never as the
  sole gate evidence for a verdict.
- A GL run becomes **gate-class only when pinned**: one named GPU,
  one named driver version, one named context contract, recorded
  with the artefact (the D-1397 frozen-spec pattern applied to the
  environment). An unpinned "it rendered fine" claim is unverified.
- Cross-driver visual differences are expected behaviour, not bugs,
  until a spec violation is shown — and the debug channel (§4) plus
  captures (§10 tooling) are how you show one.
- The Mesa guide covers the Linux driver stack (RADV/NVK/zink/iris,
  environment discipline) that decides which driver a given GL
  context actually lands on under Mesa; this guide's contracts are
  written to hold on either stack, with the stack named in the pin.

## 10. Studied-game GL reading (static-only RE)

Studying a game's rendering through GL is observation, not
extraction:

- **Static-only.** Read state, shaders, and captures; record
  measurements and grammar (draw structure, state patterns, shader
  structure). Never ship extracted assets, textures, shader source,
  or code from a studied game. Estate-original reimplementation from
  recorded observations is the only route from study to product.
- **Captures are evidence.** apitrace traces and RenderDoc captures
  (both verified present on primo: apitrace/qapitrace,
  renderdoccmd 1.47/qrenderdoc) are held reference material — Tier A
  handling: they stay in their held tree, are cited by hash and
  frame number, and never leave it.
- **The capture workflow itself is unverified until run**: tool
  presence on primo is verified (2026-11-26); a specific game's
  capture recipe is recorded as verified only after it has produced
  a trace that replays. Do not cite a capture that has not replayed.
- Frame inspection follows the estate visual-evaluation doctrine:
  expected-vs-seen statements at judging size; a capture frame is
  captioned with its class (fixture / construction / finished) like
  any other frame shown to the Owner.

## 11. Performance

Performance work in GL is mostly removing state churn:

- Sort or batch by program, then by material state, then by
  geometry — the state-change budget (§7) is the metric; a faster
  frame that doubles state changes is a regression in disguise.
- Prefer fewer, larger buffers and texture atlases/array textures
  over many small objects; object count is a budget (§7), not an
  aesthetic.
- Persistent-mapped buffers and explicit synchronization are
  advanced tools with contract-shaped risks (the caller owns the
  fence discipline); they enter a project by name, with the sync
  contract written down, never as a silent optimization.
- Measure with captures (apitrace/RenderDoc timings) and the budget
  counters before optimizing; driver behaviour differs enough that
  intuition from another vendor's stack is unverified here (§9).
- The priority order still governs: a state leak fixed at a small
  CPU cost beats a fast frame that corrupts the next pass.

## 12. Tests and review gates

The split is half validation, half adversarial — GL's failure modes
are quiet, so the adversarial half is where the value is.

Validation half:

1. **Contract test**: the created context matches the contract
   exactly (§3 asserts run in the test build).
2. **Debug-callback-clean run**: the reference scenes render with
   zero messages above notification severity (§4 gate).
3. **Budget compliance**: budget counters (§7) stay within named
   limits across the reference scenes.
4. **Restore verification**: dev asserts sample pass-exit state
   against pass-entry state for every pass that promises restore
   (§5).
5. **Extension matrix**: the code runs its named fallback on a
   context with each optional extension withheld (or the absence is
   simulated and the fallback path asserted).

Adversarial half — every case must be **caught**, by the callback,
an assert, or a contract check; a case that merely "doesn't crash"
fails:

6. **Deliberate state leak**: a test pass changes blend state and
   viewport without restoring; the harness must flag it.
7. **Use-after-delete**: draw with a VAO whose VBO was deleted
   through the owner; ownership checks must reject it before the
   draw.
8. **Wrong-profile request**: ask for a compatibility context
   against a core-only contract; startup must fail, not adapt.
9. **Missing extension**: withhold `KHR_debug` (or simulate its
   absence); the named `glGetError` fallback channel must engage.
10. **Oversize allocation**: request a texture/buffer beyond the
    named cap; the creation wrapper must refuse before the GL call.

Headless runs use surfaceless EGL (verified working on primo, §3) so
the suite runs in CI-shaped contexts without a display; a suite that
only runs on the dev desktop is a gap, recorded as such.

## 13. Reference skeleton

Context contract, error channel, one owned mesh, one pass that sets
and restores its state — the smallest shape that obeys this guide
(host language: C, per the C guide; loader and windowing are the
project's pinned choices and are shown as contract points, not
prescribed):

```c
/* Context contract (one named place):
 *   API: OpenGL core profile, floor 4.5 (DSA guaranteed).
 *   Debug context in dev; sharing: none; default FBO: RGBA8 + D24S8.
 *   Budgets: MAX_DRAW_CALLS_PER_FRAME 512, MAX_STATE_CHANGES_PER_FRAME 2048.
 *   Determinism: evidence-class unless pinned (guide §9).            */

struct gl_renderer {
    GLuint program;        /* owner: renderer; deleted at teardown */
    GLuint vao;            /* owner: renderer */
    GLuint vbo;            /* owner: renderer; referenced by vao */
    uint32_t draw_calls_this_frame;
    uint32_t state_changes_this_frame;
};

bool gl_renderer_init(struct gl_renderer *r) {
    /* Caller created the contracted context and made it current. */
    assert_context_contract();              /* §3: version/profile/debug */
    glEnable(GL_DEBUG_OUTPUT_SYNCHRONOUS);  /* §4 */
    glDebugMessageCallback(gl_debug_callback, NULL);
    /* ... compile/link program with info logs captured (§4),
       create vbo + vao via DSA, check FBO completeness if any (§6). */
    return true; /* false paths unwind through gl_renderer_teardown */
}

void gl_renderer_draw_pass(struct gl_renderer *r) {
    /* Pass state set here: program, vao, depth test on, blend off.
       Restored on exit: program 0, vao 0, depth test as found.     */
    r->draw_calls_this_frame += 1;
    assert(r->draw_calls_this_frame <= MAX_DRAW_CALLS_PER_FRAME); /* §7 */
    glUseProgram(r->program);
    glBindVertexArray(r->vao);
    glDrawElements(GL_TRIANGLES, INDEX_COUNT, GL_UNSIGNED_INT, NULL);
    glBindVertexArray(0);
    glUseProgram(0);
}
```

## 14. Neovim integration

- Host code (C/C++): clangd for LSP, clang-format for formatting,
  clang-tidy for static analysis, lldb-dap for DAP — exactly as the
  C and C++ guides specify. There is no GL-specific language server;
  GL API misuse is caught by the debug channel (§4) and review, not
  by the LSP, and this guide does not pretend otherwise.
- Shaders: glsl_analyzer and the glslangValidator compile gate, per
  the GLSL guide.
- Frame work: RenderDoc (`qrenderdoc`, `renderdoccmd`) and apitrace
  (`apitrace`, `qapitrace`) are external tools driven from the
  terminal; both verified on PATH on primo 2026-11-26.
- Headless verification: `eglinfo -B` (surfaceless EGL) reports the
  GL stack without a display; `glxinfo -B` needs a live X/Wayland
  session and returned nothing over display-less SSH — treat
  GLX-under-session facts as unverified until measured in session.

## 15. Review card and validation

Before calling GL code done:

- [ ] Context contract written and asserted (§3); wrong-profile and lesser-context requests fail at startup.
- [ ] Debug callback wired before first resource creation; test runs clean above notification severity (§4).
- [ ] Core profile only; legacy calls fenced and commented where RE/interop forces them (§2).
- [ ] Pass state declared and restored, or the closed-pass-list invariant written down (§5).
- [ ] One owner per object; reverse-order teardown; nothing deleted while bound (§6).
- [ ] Budgets named with units and enforced; zero per-frame allocation (§7).
- [ ] Extensions checked by name with named fallbacks (§8).
- [ ] Determinism class stated wherever output is cited; pins recorded (§9).
- [ ] Adversarial suite (§12 items 6–10) passes — every case caught, none merely survived.

Validation performed 2026-11-26 (primo, over SSH):

- `eglinfo -B`: EGL 1.5 (NVIDIA), OpenGL core profile 4.6.0 /
  GLSL 4.60, driver 620.73.04, on RTX A6000 (headless, surfaceless).
- `nvidia-smi`: RTX 4070 Laptop GPU and RTX A6000, both 620.73.04.
- `which apitrace renderdoccmd glslangValidator`: all on PATH;
  renderdoccmd reports v1.47; glslangValidator reports 16.6.0.
- `glxinfo -B`: installed, produced no output without a display —
  recorded as unverified for in-session GLX facts (§3, §14).
- Capture workflows (§10) verified for tool presence only; no
  specific game's capture recipe is claimed verified.
