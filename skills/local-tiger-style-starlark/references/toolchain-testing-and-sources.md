# Tiger Style Starlark — Toolchain, Testing, Anti-Patterns, Sources

Detail for `TIGER_STYLE_STARLARK.md`. Open when setting up or running
gates, checking house tool coverage, laying out a repository, or tracing
a rule to its source. Tool versions below are the recorded house state
when the guide was validated, not a claim about today's machine —
recheck before relying on them, and record the versions actually used
with any new validation result.

## Toolchain pairing

- **LSP:** two servers are catalogued in Diver: `bzl`
  (`lsp/bzl_ls.lua`, cmd `{ 'bzl', 'lsp', 'serve' }`, filetype `bzl`)
  and `starlark` (`lsp/starlark_ls.lua`, cmd `{ 'starlark', '--lsp' }`,
  filetypes `star`, `bzl`, `BUILD.bazel`). Either gives diagnostics;
  neither replaces buildifier as the format/lint gate. On the house
  primo, the `starlark` binary (starlark-rust 0.13.0) is installed and
  `bzl` is not — a coverage fact, not a preference.
- **Formatting and linting:** buildifier, one binary both roles
  (Diver's formatter entry runs it stdin-mode; its linter runs
  `-lint warn -mode check -warnings all -format json` with `-type`
  mapped from the file name: `build`, `workspace`, `bzl`, `module`,
  `default`).
- **Debugging (DAP):** not applicable — Starlark evaluation is not a
  debuggable process in Diver; diagnosis is `print`, `fail` messages,
  and `bazel query`/analysis output.
- **Indexing (SCIP):** not configured in Diver for Starlark.

A missing tool is a missing gate, not a passed one.

## Arch Linux house tooling (recorded)

Recorded from the machine at guide validation: `buildifier` **10.1.0**
at `/usr/bin/buildifier` (with buildozer alongside); `starlark`
(starlark-rust **0.13.0**) at `~/.cargo/bin/starlark` — on the login
PATH but absent from a bare non-interactive shell's PATH, so build
scripts invoke it via login shell or absolute path; bazelisk 1.29.0
for fetching pinned Bazels where a full Bazel run is the gate; the
`bzl` language server is *not* installed although Diver catalogues
it, so editor LSP coverage on that machine is starlark-rust's.
Bazel itself is per-project (bazelisk + `.bazelversion`), not a
system install.

```sh
buildifier -mode=check path/to/file.bzl
buildifier -lint warn -mode check -warnings all -format json -type bzl path/to/file.bzl
~/.cargo/bin/starlark file.star
```

The recipes are checks, not installation scripts; tool versions are
recorded with validation results.

## Testing: three levels

Starlark testing has three levels, and a report names the level:

- **Static gates** — buildifier format-check + `-warnings all`
  lint, zero findings. This catches shape, docstrings, and a real
  bug family (depset iteration, integer division, string iteration,
  reassignments — the lint catalog is curated from production
  breaks).
- **Evaluation smoke** — run the module's public functions under an
  implementation (starlark-rust) with valid inputs and with
  contract-violating inputs: the valid ones succeed; each violation
  must abort with the intended `fail` message. This is where the
  50/50 split lives: half the cases validate, half attack (overflow
  mid-accumulation, wrong element type, oversized input,
  aliasing/mutation attempts).
- **Build gates** — where Bazel is the host: `bazel build`/`query`
  over affected targets, and Skylib's `unittest` framework
  (analysistest/unittest) for rules and macros in real Bazel repos.

A format pass is not an evaluation pass is not a build pass; records
and change descriptions keep them separate. For the gate recipes,
exit statuses are checked and printed; tool invocations use argv
arrays with no shell interpolation of labels or paths.

## Anti-patterns

| Avoid | Prefer |
| --- | --- |
| Returning `None`/empty to signal an error | `fail()` with prefix, bound, and value. |
| Mutating a parameter or a loaded global | Copy-then-modify; frozen errors are the symptom. |
| Unchecked iteration over caller-sized input | Size check against a named constant first. |
| Accumulating ints "like Python" (arbitrary precision) | Bazel dialect is 32-bit; cap during accumulation. |
| Iterating or indexing a depset | depset stays opaque; `to_list()` only at action inputs. |
| Logic and function definitions in BUILD files | A `.bzl` library; BUILD stays declarative (and legal). |
| String `+=` accumulation in loops | List accumulation and `"".join(...)`. |
| Deep, tangled load graphs | Shallow DAG; shared helpers in one owned library. |

## Suggested repository layout

A minimal repository places this guide at
`docs/TIGER_STYLE_STARLARK.md`, libraries under the package that
owns them (`//tools/build_defs/...` or the project's convention)
rather than a global `//:defs.bzl` junk drawer, macros beside the
rules they wrap, eval-smoke `.star` cases under `tests/` named for
the function they exercise (pass and fail cases side by side), and
Bazel's own pins (`.bazelversion`, MODULE.bazel/WORKSPACE) at the
root under version control. Generated BUILD content, where a
generator exists, is marked generated and regenerated, never
hand-edited into divergence.

## Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the
document structure and engineering priorities. Its language-specific
rules are adapted, not mechanically renamed. Primary conceptual
source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language and tool references (reviewed 2026-10-17; use documentation
matching your pinned version):

- **[T1]** [Starlark language specification](https://github.com/bazelbuild/starlark/blob/master/spec.md) —
  value types, determinism guarantees, freezing, load semantics.
- **[T2]** [Bazel: Starlark language overview](https://bazel.build/rules/language) —
  the Bazel dialect's restrictions (32-bit ints, no floats, BUILD-file
  limits) and design rationale.
- **[T3]** [Bazel: .bzl style guide](https://bazel.build/rules/bzl-style) —
  naming, docstring, and layout conventions for Bazel-facing code.
- **[T4]** [buildtools (buildifier) lint warnings](https://github.com/bazel-contrib/buildtools/blob/main/WARNINGS.md) —
  the lint categories the static gate refers to by family.

The numeric limits, naming choices, function-size review threshold,
and reference module are this guide's policy choices, not claims that
the language documentation mandates them. Gate results quoted in
`reference-module.md` were produced on the house machine with the
versions named there.
