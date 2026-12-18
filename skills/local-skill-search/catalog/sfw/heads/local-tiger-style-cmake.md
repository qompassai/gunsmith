---
name: local-tiger-style-cmake
description: >
  Write or review CMake build definitions in the Owner's Tiger Style: safety-first CMake standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging CMake - especially C/C++ project builds, native dependency wiring, and cross-platform shipping. Toolchain pairing: neocmakelsp for LSP (diagnostics, completions, definitions), cmake-format for formatting, CMake's built-in debugger (cmake --debugger, 3.27+) for DAP script debugging. Covers target-based discipline with usage requirements as contracts, presets as the reproducible entry point, a pinned per-class dependency policy, install/export rules, and half-adversarial build testing. Trigger keywords: CMakeLists, target_link_libraries, FetchContent, CMakePresets, toolchain file, CTest, generator expression, file sets. See references/TIGER_STYLE_CMAKE.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires CMake 3.25 or newer (this guide's floor; current release 4.4) with neocmakelsp for LSP, cmake-format (cmakelang) for formatting, and CMake 3.27+ for the built-in DAP debugger. Built for Neovim with the Owner's diver config (lsp/neocmake_ls, formatters/cmake_format; DAP via the built-in cmake --debugger pipe adapter); usable by any coding agent that can read the guide and invoke the toolchain.
content_label: sfw
metadata:
    language: cmake
    lsp: neocmakelsp
    formatter: cmake-format
    dap: cmake-debugger
    scip_indexer: not-configured
allowed-tools: Read Edit Bash
---


# Tiger Style CMake

## Purpose

Apply the Owner's Tiger Style standard to CMake build definitions. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_CMAKE.md](references/TIGER_STYLE_CMAKE.md); this
file is the operational core. When the two disagree, the full guide wins.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-tiger-style-cmake/SKILL.md (~1995 est. tokens)
- references/TIGER_STYLE_CMAKE.md — 81196 bytes
- skill.yaml — 1143 bytes
