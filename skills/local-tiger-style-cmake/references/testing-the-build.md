# Tiger Style CMake — Testing the Build Itself

Detail file for `TIGER_STYLE_CMAKE.md`. Open when wiring CTest or designing validation/adversarial build tests. The main guide states the contract; this file holds the full case list.

## Testing

Contract (wiring, timeouts/labels, discovery) is in the main guide §11; this file holds the full validation/adversarial case list. Two levels — code tests via CTest and tests of the build itself — bounded, labelled, half validation, half adversarial. A test needing a built artifact lists it; fixtures and target dependencies are declared, never assumed from build order.

**Above the floor (CMake 4.4+).** CMake 4.4 adds `discover_tests()`
[C9]: CTest itself discovers tests at test time, running a
user-provided discovery command and generating test names, arguments,
and properties from regular-expression captures. Where the module
helpers discover one framework's tests at build or pre-test time,
`discover_tests()` is the generic, framework-neutral form of the same
idea. It exists only at 4.4 and later, so at this guide's 3.25 floor
it is an above-floor option — named as such wherever it is used, never
a floor requirement — and a project that adopts it holds the tests it
discovers to the same `TIMEOUT`/`LABELS` contract above. The per-test
preparation targets mentioned above are, at 4.4, the Ninja
`test_prep/<test-name>` targets (with `test_prep/all`), enabled by
`CMAKE_TEST_BUILD_DEPENDS` [C9].

**Testing the build itself — validation half.**

- Clean configure from each committed preset, on a fresh build directory,
  succeeds with no hand-passed `-D` flags.
- Build, then the full CTest suite, passes at `-j` with resource locks
  declared, not only at `-j1`.
- Staged install (`cmake --install build/<preset> --prefix <scratch>`)
  followed by a **consumer smoke project**: a separate tiny project that
  does nothing but `find_package` the staged install, link the exported
  `Project::target`, and run — the only honest test of install/export.
- `cmake-format --check` over all listfiles and modules.

**Testing the build itself — adversarial half.**

- **Stale cache:** configure a build directory with one generator, then
  run a preset naming another against the same directory. The outcome must
  be CMake's loud generator-mismatch error or the recipe's documented
  wipe — never a silently mixed graph. (The project's own discipline:
  one preset, one build directory, so this state is unreachable by the
  supported path — the test proves the failure is loud when reached by an
  unsupported one.)
- **Offline, unpopulated:** with networking unavailable and an empty
  FetchContent base directory, configure of a project using the FetchContent
  fallback fails fast with the dependency named — it does not hang, retry
  silently, or fall back to an unpinned source. The disconnected preset
  with populated sources configures cleanly in the same conditions.
- **Missing dependency:** with a required package hidden (prefix path
  scrubbed), configure fails at that `find_package`, naming the package —
  not later, at a target that needed it.
- **Preset drift:** the documented preset set (README/CI) is compared
  against `cmake --list-presets` output; a preset added or renamed
  without updating the docs fails the check. Presets are an interface
  and drift is an interface change.
- **Cache poisoning:** pre-seed a build directory's cache with a wrong
  compiler entry, then run the supported recipe; the recipe's fresh
  directory makes the poison inert, and the test asserts the build used
  the toolchain's compiler — demonstrating why the cache is never trusted
  across recipes.
- **Generator-expression honesty:** configure under a multi-config
  generator and build two configurations; a `$<CONFIG>`-dependent
  artifact differs as designed in both — the test that catches genexes
  reasoned about as if they were `if()`.

Property to hold across both halves: tests of the build run in CI on the
floor CMake as well as the current one. A build system that only works on
the maintainer's CMake version has a floor in name only.

---
