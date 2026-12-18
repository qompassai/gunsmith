---
name: local-tiger-style-cmake
description: >
  Write or review CMake build definitions in the Owner's Tiger Style: safety-first CMake standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging CMake - especially C/C++ project builds, native dependency wiring, and cross-platform shipping. Toolchain pairing: neocmakelsp for LSP (diagnostics, completions, definitions), cmake-format for formatting, CMake's built-in debugger (cmake --debugger, 3.27+) for DAP script debugging. Covers target-based discipline with usage requirements as contracts, presets as the reproducible entry point, a pinned per-class dependency policy, install/export rules, and half-adversarial build testing. Trigger keywords: CMakeLists, target_link_libraries, FetchContent, CMakePresets, toolchain file, CTest, generator expression, file sets. See references/TIGER_STYLE_CMAKE.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires CMake 3.25 or newer (this guide's floor; current release 4.4) with neocmakelsp for LSP, cmake-format (cmakelang) for formatting, and CMake 3.27+ for the built-in DAP debugger. Built for Neovim with the Owner's diver config (lsp/neocmake_ls, formatters/cmake_format; DAP via the built-in cmake --debugger pipe adapter); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: cmake
    lsp: neocmakelsp
    formatter: cmake-format
    dap: cmake-debugger
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style CMake

## Purpose

Apply the Owner's Tiger Style standard to CMake build definitions. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_CMAKE.md](references/TIGER_STYLE_CMAKE.md); this
file is the operational core. When the two disagree, the full guide wins.

## Workflow

1. Declare the floor and policy range (`cmake_minimum_required(VERSION
   3.25...<max>)`), the generator, and the build types up front — in the
   presets, not in prose. Never assume a generator or a host platform;
   platform facts enter through toolchain files and presets only.
2. Lay the root listfile out top-to-bottom: minimum required, `project()`,
   options, dependencies, `add_subdirectory` targets, tests, install/export,
   packaging. One directory scope owns its targets end to end; shared logic
   lives in `cmake/` modules that open with `include_guard()`.
3. Validate configuration inputs at configure time with
   `message(FATAL_ERROR)` naming the offending value and the legal values.
   A successful configure must guarantee the generated graph is sound —
   never let a bad configuration survive to link time.
4. Bound everything: explicit source lists (no globbing), a `TIMEOUT` on
   every test and `execute_process`, job pools for parallel memory, and a
   hash or full-commit pin on every download.
5. Review against the checklist below before calling the build done;
   validate with the guide's recipes (fresh preset configure, full CTest,
   staged install, consumer `find_package` smoke, `cmake-format --check`).

## Operating Rules

- **Contracts first.** Every target answers: what it builds, what it needs
  (usage requirements, per visibility), what it publishes to consumers,
  which dependencies it resolved and at what versions, and what a failed
  configure leaves behind.
- **Target-based only.** All requirements attach with `target_*` commands.
  `include_directories`, `link_libraries`, `link_directories`, and
  `add_definitions` are banned, as is mutating `CMAKE_CXX_FLAGS` and its
  siblings — flags live on targets, or on one named `INTERFACE` warnings
  target.
- **Usage requirements are API contracts.** `PRIVATE` builds the target,
  `INTERFACE` serves consumers, `PUBLIC` is both — review each keyword
  like a public header. Consumers link only `Project::target` aliases.
- **Presets are the entry point.** Configure/build/test/workflow presets
  with committed names; no snowflake command lines. One preset, one build
  directory; the directory is disposable and its cache is never hand-edited.
- **Generator expressions stay small.** One condition per genex, a comment
  when the reason is not obvious, no configure-time reasoning about values
  that only exist per configuration.
- **Errors:** fail at the boundary with the variable named, its value, and
  the constraint. Check every `execute_process` and `try_compile` result at
  the call site. `find_package(... REQUIRED)` failing is the error handling.
- **Absence discipline:** test `DEFINED` separately from truthiness — an
  empty cache entry is defined and false; an unset one is neither. Options
  get docstrings; cache entries get explicit types and docstrings. Never
  `FORCE` an entry a user may set.
- **Dependencies by class:** system libraries via `find_package(CONFIG)`;
  owned source vendored under `third_party/`; FetchContent only as a
  fallback behind `OVERRIDE_FIND_PACKAGE`, pinned by `URL_HASH` or a full
  commit hash; package managers only through a toolchain file. Network at
  configure time is opt-in and announced; the offline configure is tested.
- **Names:** targets and functions carry the project prefix; options are
  `UPPER_SNAKE_CASE` with units (`..._TIMEOUT_SECONDS`); presets are
  lower-case-hyphen; tests mirror their target (`project.unit.case`).
- **Formatting:** one formatter — cmake-format (cmakelang, pinned version)
  with a committed `.cmake-format.yaml`; line width 100. One LSP —
  neocmakelsp. Never run two formatters or two servers against one file.
- **Functions:** prefer `function()` to `macro()`; parse arguments with
  `cmake_parse_arguments` and reject unknown keywords; outputs are named
  in the header comment and set via `PARENT_SCOPE`; ~70 lines maximum.
- **Resources:** generated files live in the build directory, declared as
  `OUTPUT`/`BYPRODUCTS` with real `DEPENDS` edges; parallel-build
  correctness comes from declared dependencies, never build order.
- **Security:** listfiles are code executing with the user's credentials.
  No secret enters the cache, a preset, or a generated file. No downloaded
  content is included or executed in the same configure without a hash
  check in between.
- **Determinism:** explicit sorted file lists; versions compared with
  `VERSION_*` operators; the project version lives in `project(VERSION)`
  and package version files are generated from it.
- **Comments explain why**, not what. Cache docstrings and function header
  contracts are documentation surfaces — write them for the reader.

## Output Contract

CMake you produce for the Owner must: configure from a clean build directory via
a committed preset on the declared floor CMake; define targets only with
`target_*` commands and namespaced aliases; carry typed, docstringed cache
entries; pin every download by hash or full commit; give every test a
timeout and labels; install through export sets with a generated package
config; format clean under the pinned cmake-format; and pass the review
checklist.

## Review Checklist

- [ ] Floor and policy range declared; every feature used exists at the floor.
- [ ] Configure/build/test run from named presets; no hand-passed `-D` flags needed.
- [ ] No directory-scope requirement commands and no `CMAKE_*_FLAGS` mutation anywhere.
- [ ] Usage-requirement visibility reviewed per target; consumers link `Project::` names only.
- [ ] Sources explicit; no `file(GLOB)`; generated files declared with real dependencies.
- [ ] Every dependency routed per class and version-pinned; offline configure path works or fails fast and named.
- [ ] Every test has `TIMEOUT` and `LABELS`; `include(CTest)` appears at the top level only.
- [ ] Staged install consumed successfully by a `find_package`-only smoke project.
- [ ] `cmake-format --check` clean; functions ≤ ~70 lines; lines ≤ 100 cols.
