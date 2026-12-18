# Tiger Style for Odin — Tests, Packaging, and Editor Integration

Open when setting up test lanes, the full-strength flag set, sanitizers, packaging/signing,
or the ols/odinfmt editor configuration for `TIGER_STYLE_ODIN.md` §14.

Test contracts before implementation details. Include zero, one, limit minus one, exact
limit, limit plus one, signed/unsigned conversion, malformed enums, short buffers, overlapping
views where the API supports them, allocator exhaustion, and failure before commit.
Test repeated close/cancel, stale handles, thread races, delayed callbacks, and shutdown with
active work. Invalid-pointer tests require a suitable isolated harness; do not corrupt the
production test runner merely to generate arbitrary addresses.

Use the `core:testing` facilities the pinned release provides. Run
leak-sensitive suites with `-define:ODIN_TEST_FAIL_ON_BAD_MEMORY=true`
so leaks and bad frees fail the run, and set
`ODIN_TEST_ALWAYS_REPORT_MEMORY` where memory use must be reported
even on a clean run. Pin `ODIN_TEST_RANDOM_SEED` for reproducibility
instead of accepting the startup cycle-counter seed. In tests, wrap
leak checks in `testing.expect_leaks` and bound a test's runtime
with `testing.set_fail_timeout`. These are the `#config` defineables
and procedures documented in [core:testing](https://pkg.odin-lang.org/core/testing/).

| Lane | Evidence required before claiming product support |
| --- | --- |
| Linux amd64 | Debug/optimized tests, deployment libc, service installation and recovery |
| Linux ARM64 / Jetson | Native CPU tests plus actual target GPU/device/thermal tests |
| Windows amd64 | MSVC/SDK build, DLL/CRT compatibility, installer/service and update tests |
| macOS | Claimed CPU variants, frameworks, signing, package and UI tests |
| Android/iOS native component | Compiler/ABI/SDK proof plus physical-device integration and lifecycle |
| Browser Wasm | Actual browser/runtime imports, memory limits, host permissions and fallback |
| Cross-language boundary | Golden protocol vectors and C ABI layout/lifetime tests on every target |

Compiler checking, formatter checking, tests, sanitizer support, and runtime packaging are
separate gates. Use memory/race tools only on targets where the pinned stack supports them;
record exclusions rather than treating an unavailable tool as a pass. Test optimized builds
because optimization can expose assumptions hidden in a debug run.

"Full strength" is a named flag set, not a mood. The check/build
gate is `odin check` / `odin build` with `-vet`, `-strict-style`,
and `-warnings-as-errors`; the editor must agree, passing the same
flags through ols `checker_args` (the OLS README's Neovim example
passes `-strict-style` this way). Sanitizer lanes
`-sanitize:address` and `-sanitize:thread` run where the target
supports them (the Overview records the `-sanitize` switch through
`ODIN_SANITIZER_FLAGS`: `.Address`, `.Memory`, `.Thread`). A
per-file `#+vet` adjustment is an escape hatch, and it requires the
same exception record as every other waiver in §1 of the main guide: rule,
need, affected targets, owner, compensating check, and removal
condition. See [ols](https://github.com/DanielGavin/ols/) and the
[Odin Overview](https://odin-lang.org/docs/overview/).

For distributed artifacts, record compiler, target, flags, linked libraries, symbols,
licenses, and dependency/model inventory. Produce target-specific packages and OCI images.
Use appropriate platform signing/update mechanisms and retain a safe rollback path for the
application and its data schema. Do not require every developer to hold production keys.

In Diver, this document can live at `lua/config/lang/TIGER_STYLE_ODIN.md`; it is reference
material, not a Lua module. Pin an Odin language server compatible with the compiler:
the ecosystem server is `ols` (Odin Language Server), and it ships the
ecosystem formatter, `odinfmt` — the compiler itself has no fmt
subcommand. ols enables formatting by default and reads `odinfmt.json`;
its documented example configuration uses tabs (`tabs: true`,
`tabs_width: 4`) at `character_width: 80`, so this guide's four-space,
100-column house rule (the main guide's baseline table) must be written into
`odinfmt.json` explicitly rather than assumed. Ensure editor and terminal agree on
ODIN_ROOT, collection paths, build defines, and target.
Keep formatter ownership singular and reject stale asynchronous diagnostics.
