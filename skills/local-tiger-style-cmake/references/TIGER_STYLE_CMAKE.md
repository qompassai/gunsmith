<!-- TIGER_STYLE_CMAKE.md — Independent language adaptation; no active scripts. -->
# Tiger Style for CMake

> **Safety first. Performance second. Developer experience third.**

Version 1.0 · CMake 4.4 (4.4.4, Oct 2026) · **Floor 3.25** · 100 cols, ~70 lines/function (review aids) · Arch development; other platforms via toolchains, never host guesses.

Independent TigerBeetle/Lua-guide adaptation, not an official standard. **MUST** safety, **SHOULD** documented-reason default. Floor/limits/naming/reference are guide policy, not CMake mandates (`sources.md`).

## 1. Contract and floor

Configure is a contract: success guarantees sources exist, usage requirements declared by owning targets, dependencies resolved to named imported targets at recorded versions, graph complete — build tool never guesses. Listfiles reveal inputs, failure outcomes, maximum work, mutable state (cache only), owners, postconditions. Per boundary: **input → validation → bounded generation → build system → cleanup**; state whether failed configure leaves the build directory reusable/stale/to-delete — preset is the only supported way to find out.

Declare: floor/range, preset generator, build types, tested hosts. Project vs script mode (`cmake -P`: no targets/generator/cache) are distinct contracts (§9).

Floor 3.25 is a decision: every mandated feature exists there (file sets/`LINK_LIBRARIES_ONLY_TARGETS` 3.23; FetchContent override args/`COMPILE_WARNING_AS_ERROR` 3.24; workflow presets/schema 6 3.25) and it is Debian 12's CMake. Range form required: `cmake_minimum_required(VERSION 3.25...4.4)` — policies to max `NEW`, no drift. (4.0: minimum <3.5 is an error.) No legacy consumers → SHOULD raise floor (3.28 `$schema`, 3.31 `$comment`), recording the forcing feature; above-floor feature without floor raise = review failure. Debugger (3.27+)/LSP sit above floor without raising it. 4.4 additions (`cmake_diagnostic()`, `--presets-file`, `SOURCES` sets, `discover_tests()`) optional, named above-floor when used.

## 2. Layout

Root listfile order: `cmake_minimum_required`; `project(VERSION ...)` (version lives here only); options/typed cache; dependencies; `add_subdirectory` alphabetical; `include(CTest)` top only; install/export/packaging last.

Subdirectories own targets end to end. Shared logic: `cmake/*.cmake`, `include_guard(GLOBAL/DIRECTORY)` + contract header; one concern per module (find + define-targets = two). Configure writes only in build directory, no background processes, network only via declared dependencies.

## 3. Assertions, errors, absence

No assertion statement exists; assert by failing configure. `FATAL_ERROR`: violated precondition/invariant. `SEND_ERROR`: several independent problems in one pass, generation suppressed — never generate a known-wrong graph. Validate early: die at configure naming variable, actual value, legal values — not at link with a missing symbol. Trap: `if(VAR)` on undefined `VAR` is silently false; guard `DEFINED` first, then value. `cmake_language(DEFER)`/exit hooks don't substitute. Postconditions checkable: `SOURCES` exist, exports named, tests timed. Optional subdirectories: `OFF` still yields complete installable graph, else failure fails all.

`WARNING` deprecations/surprising-but-legal only; `STATUS` progress; `VERBOSE/DEBUG` behind `--log-level`. Check `execute_process`/`try_compile`/`try_run` results at call site. `find_package(REQUIRED)` failing *is* handling; optional: check `_FOUND` immediately, one feature variable.

False constants: `0 OFF NO FALSE N IGNORE NOTFOUND "" *-NOTFOUND`. Everything else (`0.0`, `00`, any word) is true. Definedness ≠ truthiness: empty cache entry is defined-and-false, unset is neither; "user provided this" tests `DEFINED`. Booleans via `option(<name> "<doc>" ON|OFF)`, docstring stating what `ON` costs; both states configure, or the combination is rejected naming both. Cache entries always typed + docstringed (`CACHE STRING/BOOL/PATH/FILEPATH` — type is the schema; `INTERNAL` implies `FORCE`, a smell outside generated state). Never `FORCE` user-settable entries; derived values go in normal variables/build directory. `$<BOOL:...>` carries truth into genexes. Defaults stated once at declaration; platform defaults computed in one named place (preset/toolchain), documented, `STATUS`-printed.

## 4. Bounds and control flow

Bound ordered work: explicit sources/file sets (`file(GLOB)` banned; `CONFIGURE_DEPENDS` named exception, comment re-check cost); `TIMEOUT` every test/`execute_process`; pin every download; job pools bound memory; declared `OUTPUT`/`BYPRODUCTS`; nothing generated into source tree; supported configurations = preset list. Failed configure: fix input/wipe per recipe/re-run preset, never retry blindly.

`foreach(IN LISTS/ITEMS)` over index arithmetic. `while` gets counter + max-iteration failure; recursion a documented depth cap checked on entry. Return early, happy path flat; modules wrap body in function/`if` guard, not scattered `return()`. Functions over macros: a macro is caller-scope text substitution (its `return()`/variables/arguments are the caller's) — for command-like DSLs, never default. Simple conditions; named intermediate booleans (`_have_x`) over four-term expressions.

## 5. Numbers, collections, state, scope, functions

`math(EXPR)` is signed 64-bit: validate external magnitudes before arithmetic. Versions compare only via `VERSION_GREATER`/`VERSION_LESS`; `project(VERSION)` solely sources package version files. Unit-suffixed names (`BOUNDED_TEST_TIMEOUT_SECONDS`, `..._MAX_BYTES`) + unit in docstring. Correctness counts at configure time, not in genex arithmetic.

Lists are semicolon strings: `;` corrupts an element, empties vanish, `"${list}"` one argument, `${list}` zero-or-more — quote by default, expand deliberately. `list(APPEND/LENGTH/GET/FIND)`, bounds-check `GET` yourself, no `string(REPLACE ";" ...)` surgery, uniform documented element shape. JSON via `string(JSON ...)` error-checked, not regex; hand-written JSON behind one escaping owner. Properties are typed records (project ones `define_property` + docstring), not globals keyed by target. `separate_arguments` only genuine command-line strings, mode named, at entry.

State, four owners: normal variables (default), cache (public config surface; user input next configure; stale cache = commonest "works on my machine"), properties (globals = append-only registries, one owner), filesystem (build directory). Never mutate `CMAKE_*` in a subdirectory for parent/sibling: root-before-targets, preset, or toolchain; per-target = property. `PARENT_SCOPE` documented returns only. Never change options/cache after user could set them except via presets; normalize into a normal variable, print both.

Function scope sees caller variables; directory scope inherited at `add_subdirectory`; includes share scope — pass explicitly, directory = private. `block()/endblock()` (`SCOPE_FOR VARIABLES/POLICIES`) contains temporaries. `cmake_policy(PUSH/POP)` wraps local `SET`. Every module `include_guard()` (double execution is silent, order-dependent).

Functions project-prefixed (commands global/case-insensitive; variables case-sensitive). `cmake_parse_arguments(PARSE_ARGV)`; unparsed/missing-required = `FATAL_ERROR`. Header = contract (inputs, named `PARENT_SCOPE` outputs, side effects, failures); undocumented caller variables are defects. No unpassed ambient state. Validate `ARGC`/required before optional (`ARGN` `;`/empty shifts positions).

## 6. Lifetime, cost, performance, determinism

Build directory: preset-owned, disposable — delete whole, re-run preset; never edit `CMakeCache.txt`. Generated files in `CMAKE_CURRENT_BINARY_DIR`, declared `OUTPUT`/`BYPRODUCTS`, consumed via named deps; no `DEPENDS` on real inputs = stale artifacts (`DEPFILES` compiler-discovered). `file(WRITE/GENERATE)` small deterministic configure content only; temps promoted/deleted same run, `git status` clean after configure.

Configure cost: list-copying in loops is quadratic (mutate one scope, export once); bound regex input (`file(STRINGS LIMIT_*/REGEX)`); facts via `EXISTS`/`file(SIZE)`/file API, never parsing cache/generated files; project data in cache = ownerless retention → build-directory file (`INTERNAL` probes are CMake-owned, fine).

Measure first: `--profiling-output` google-trace; `-Wdev --debug-output`; `--trace-expand --trace-source=<file>` scoped, never whole-project in CI. Ninja via presets. Unity/PCH per-target opt-in with measured gain + semantic cost recorded, never defaults. ccache via `CMAKE_<LANG>_COMPILER_LAUNCHER` in preset/toolchain. Shared `FETCHCONTENT_BASE_DIR`: measured optimization, still disposable.

Same inputs → same graph → same artifacts: explicit sorted lists (filesystem order never enters), version + commit embedded not configure time (`SOURCE_DATE_EPOCH` if timestamp required), no absolute configure-machine paths in artifacts (`BUILD/INSTALL_INTERFACE`, prefix trimming, `BUILD_RPATH`), pinned downloads fetch same bytes or fail.

## 7. Dependencies and security

One route per class, recorded in the repository:

| Class | Route | Rule |
| --- | --- | --- |
| System/platform libs | `find_package(CONFIG)`, system/toolchain prefix | Never vendored/downloaded; explicit version, `REQUIRED` unless optional; module-mode `Find<pkg>` only absent a config package, named debt |
| Reviewed source to own | Vendored `third_party/<name>/` (+`VERSION`, license), `EXCLUDE_FROM_ALL` | Human updates, own commit |
| Ordinary libs | `find_package` first; FetchContent fallback, `OVERRIDE_FIND_PACKAGE` | System/vendored beats download; pin `URL`+`URL_HASH` or full-commit `GIT_TAG`; `STATUS`-announce fetches |
| vcpkg/Conan | Toolchain file only; README declares manager | Committed manifest; single wiring point; never two managers or manager+FetchContent for same lib |
| Build tools | `find_program` + version check, or FetchContent external project | `PATH` finds cached; CI fresh-build earns the record |

Configure-time network is opt-in per project. Offline (packaging/distro/air-gapped): `FETCHCONTENT_FULLY_DISCONNECTED` preset + pre-populated sources (`FETCHCONTENT_SOURCE_DIR_<name>`/mirror), tested. Every route names a version ("latest" isn't one); transitive finds obey same rules — self-downloading-unpinned dependencies get vendored-with-patches or replaced.

Configure runs arbitrary code with developer credentials: listfiles/modules/archives are code under review. Downloads declared in one place, `URL_HASH` SHA-256+ or full commit, never branch/floating tag for compiled code. CI: `CMAKE_FIND_USE_PACKAGE_REGISTRY`/`..._SYSTEM_...` deliberate (off in CI preset) against stray `~/.cmake/packages`; poisoned-`PATH` finds persist in cache — wipe, don't patch. Never include/execute same-configure fetched content without intervening hash check. Secrets never in cache/preset/generated file: environment at point of use, never stored/echoed/baked. Script mode is no sandbox; review scripts as executables.

## 8. Filesystem, processes, concurrency

Out-of-source only, asserted early (snippet: `reference-project.md`). Writes in `CMAKE_BINARY_DIR`; installs stage to scratch, never rehearse on `/usr`. `cmake_path()` not string prefixes (`/opt/app-evil` ∉ `/opt/app`); symlink policy stated, `REAL_PATH` before containment on external input. `file(REMOVE_RECURSE)`/`install(CODE)` deletions: variable validated inside build/staging, same scope, immediately before.

`execute_process` contract: argv, no shell string; named `WORKING_DIRECTORY`; `TIMEOUT`; `RESULT/OUTPUT/ERROR_VARIABLE` captured + checked immediately (message still has command line); bounded output (else `OUTPUT_FILE`). Distinguish exit code / signal / not-started. Custom commands: `VERBATIM`; `COMMAND_EXPAND_LISTS` only genuine splits. Shell operators = smuggled shell: multi-`COMMAND` pipelines or reviewed script (shell guides). Child env is ambient: 4.4+ `ENVIRONMENT_MODIFICATION`/`ENVIRONMENT`, at floor set/restore `ENV{}` narrowly; no rule depends on unlisted env — if it matters, preset/command line.

Configure serial; parallel correctness = declared `DEPENDS` edges (target link/`add_dependencies`/`OBJECT`/`INTERFACE` carrier), never build order or comments. Job pools bound memory: named root pools (`JOB_POOLS compile_heavy=8 link_serial=1`), per-target or `CMAKE_JOB_POOL_COMPILE/LINK`; link pool is the ceiling (model: `documentation-and-models.md`). External projects sharing prefixes need step dependencies or separate prefixes. `ctest -j`: `RESOURCE_LOCK` for exclusive resources; `FIXTURES_SETUP/CLEANUP/REQUIRED` for setup-once/cleanup-last. Tests reap grandchildren or locks outlive them.

## 9. CMake-specific engineering

**Usage requirements are contracts.** Visibility is an API decision: `PRIVATE` builds target, `INTERFACE` serves consumers, `PUBLIC` both. `PUBLIC` to silence an error publishes build details to every consumer; review like a public header. `BUILD_INTERFACE`/`INSTALL_INTERFACE` separate build/install paths. `INTERFACE` libraries (headers, warnings) are first-class. Banned: `include_directories/link_libraries/link_directories/add_definitions`.

**Genexes are a late-evaluated second language:** one condition each, comment non-obvious, nesting >2 → named configure variable or `INTERFACE` target. Untestable by `if()` (generation-time, per-configuration): correctness via smallness + multi-config test (§11). `$<CONFIG>`, never hard-coded `Debug`/`Release` compares. Quoting = expansion control. Indirection `${${name}}`: one documented table level max. `project()` sets version family/enables languages; normal in subprojects, never in modules or casually mid-tree.

**Toolchains:** one per target (`cmake/toolchains/<name>.cmake`) — `CMAKE_SYSTEM_NAME/PROCESSOR`, compilers (absolute/`find_program`), `CMAKE_FIND_ROOT_PATH`, mode quartet (`PROGRAM NEVER`; `LIBRARY/INCLUDE/PACKAGE ONLY`). Loaded before `project()`, possibly repeatedly: idempotent, variable-setting only. Target flags belong to targets/presets, not toolchain. User selects via preset `"toolchainFile"`, never host-property detection in a listfile.

**Warnings:** `COMPILE_WARNING_AS_ERROR` property, `CMAKE_COMPILE_WARNING_AS_ERROR` root/preset default (3.24+). Flags on one named `INTERFACE` target (`bounded_warnings`); sanitizers same pattern (options → interface target), never env vars.

**Install/export one design:** `install(TARGETS EXPORT <set>)` + header file sets; `install(EXPORT NAMESPACE <Project>::)`; `configure_package_config_file` + `write_basic_package_version_file` (explicit compatibility, `SameMajorVersion` default) from `project(VERSION)`. Build-only deps of exported targets via `$<BUILD_INTERFACE:...>` (export naming unexported target fails generation; consumer test catches it). `ALIAS` doesn't survive export — `EXPORT_NAME` matches installed name to in-tree alias. Relative `GNUInstallDirs` destinations; no baked absolute paths.

**Script mode:** small single-purpose tools; `-D` inputs `DEFINED`-checked, bounded file ops, formatted/reviewed, CTest-tested with adversarial inputs. Shared logic in a module both modes include, mode difference explicit. **Debugger:** 3.27+ `cmake --debugger` DAP over `--debugger-pipe` (nvim-dap pipe adapter; diver pattern); no pinnable adapter, polish trails VS Code, debugs configure never compiled code (lldb-dap). Tracing first; debugger for "why this value here".

## 10. Naming, formatting, tooling, comments

Targets prefixed + alias at definition (`bounded_core`/`bounded::core`); consumers link only `Project::target`. `LINK_LIBRARIES_ONLY_TARGETS` where tolerable. Options/cache prefix+UPPER_SNAKE+units. Functions lower_snake prefixed, commands lower case. Presets lower-hyphen meaningful. Tests mirror unit, labels lower single-word. Modules `PascalCase.cmake`, toolchains `cmake/toolchains/<triple>.cmake`.

Formatter **cmake-format** (cmakelang 0.6.13), pinned, committed `.cmake-format.yaml` (`line_width: 100`, explicit `tab_size`; YAML needs `cmakelang[yaml]`), `--check` in CI, `# cmake-format: off` smallest region only. Reformat + logic = two diffs. LSP one per buffer: **neocmakelsp** 0.11.0; cmake-language-server v0.1.11 (build-tree indexing, Python, infrequent) is the alternative — estate wires both in diver, formatting stays cmake-format (Arch recipes: `reference-project.md`). Arch: full updates, XDG user tooling, `CMakeUserPresets.json` uncommitted (machine paths there or nowhere), review AUR `PKGBUILD`s, no `sudo` package managers, review repo/deps before running build code.

Comments explain why, never restate commands; non-obvious option interactions get one comment at validation naming both. Cache docstrings are user docs (`cmake -L`/GUI/hover). Commented-out code deleted; disabled tests: `DISABLED` + issue + re-enable condition.

## 11. Testing

Code tests + build-itself tests; half validation, half adversarial. `include(CTest)` top only. Tests beside target: `TIMEOUT` budget, `LABELS` tier, fixture `WORKING_DIRECTORY`. Discovery helpers get `DISCOVERY_TIMEOUT` + timeout/label properties. Above floor: 4.4 `discover_tests()`, Ninja `test_prep/<name>` (`CMAKE_TEST_BUILD_DEPENDS`), same contract.

Validation: clean preset configure, fresh directory, no hand `-D`; build + full CTest at `-j` with locks, not only `-j1`; staged install + consumer smoke (`find_package` only, link `Project::target`, run — sole honest export test); `cmake-format --check`. Adversarial: stale-cache generator mismatch loud/wipe, never mixed; offline-unpopulated fails fast named, disconnected-populated clean; missing package fails at its `find_package` named; presets match `--list-presets` (drift = interface change); poisoned-cache compiler inert under fresh-directory recipe, asserted; multi-config genex artifacts differ as designed in two configs. Full cases: `testing-the-build.md`. CI runs floor + current CMake.

## 12. Checklist and anti-patterns

- [ ] Floor/range declared; all features exist at floor · presets own generator/build types
- [ ] `target_*` only; visibility reviewed; consumers link `Project::` only
- [ ] Explicit sources; generated files `OUTPUT`/`DEPENDS`-declared
- [ ] Cache typed/docstringed/prefixed; no `FORCE` on user entries; options work both states or combo rejected named
- [ ] Dependencies per class, pinned; offline path tested
- [ ] Tests `TIMEOUT`+`LABELS` beside targets; `include(CTest)` top only
- [ ] Export/file sets; config+version from `project(VERSION)`; consumer smoke passes
- [ ] Warnings-as-errors via one interface target; no `CMAKE_*_FLAGS` mutation
- [ ] Toolchains per-target/idempotent/preset-chosen; genexes small/commented/multi-config-tested
- [ ] Functions prefixed/parsed/header-contracted/≤~70 lines; `cmake-format --check` clean
- [ ] Exceptions name owner, reason, evidence, review date

Avoid → prefer: globbing → explicit lists · directory-scope commands → `target_*` · `CMAKE_CXX_FLAGS` mutation → target options · cache soup → typed entries · macros for logic → functions · `CMAKE_BUILD_TYPE` in listfile → presets · bare `-l` → imported targets · post-build copying → declared outputs · `GIT_TAG main` → hash pin · editing cache → delete directory.

**Final rule:** a reviewer identifies limits, invariants, target contracts, state owners, failure behavior, and external capabilities without reverse-engineering hidden conventions.

## Detail Files

- `reference-project.md` — complete `bounded` reference project, layout, Arch commands. `muse.read` when scaffolding/copying it.
- `testing-the-build.md` — full CTest wiring, validation/adversarial cases. `muse.read` when wiring/designing tests.
- `documentation-and-models.md` — doc media, resource models, renderer table. `muse.read` only for rich docs/models.
- `sources.md` — citations [C1]–[C9]. `muse.read` to verify version claims.
