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
content_label: sfw
metadata:
    language: opengl
    lsp: clangd (host code, per C/C++ guides); glsl_analyzer (shaders, per GLSL guide)
    formatter: clang-format
    linter: clang-tidy (host code)
    dap: lldb-dap (host code); RenderDoc/apitrace for frames
    scip_indexer: not-configured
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-opengl/SKILL.md (~2251 est. tokens)
- references/TIGER_STYLE_OPENGL.md — 26111 bytes
- skill.yaml — 1391 bytes
