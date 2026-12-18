# Tiger Style Starlark — Host Layer and Craft

Detail for `TIGER_STYLE_STARLARK.md`. Open when work touches external repositories, labels, repository rules or declared actions, dependency pinning, or when naming/formatting/documentation/performance detail beyond the main guide's summary is needed.

## Security, Labels, Processes, Concurrency, Dependencies

Starlark code executes at build time with the build user's authority —
a malicious `.bzl` in a fetched external repository is a supply-chain
execution. External dependencies are pinned and vendored deliberately;
`load()`s from `@external` repos are reviewed like vendored code (they
*are* vendored code); repository rules that fetch or generate are
audited for what they execute, not just what they fetch. `fail()`
messages and `print` output never embed environment values (paths are
fine; credentials never exist in a build graph and must never be
printed into one). Label strings are constructed from validated parts
— a crafted target name is an injection into every downstream
consumer — and generated files are content-addressed outputs, never
paths computed from unvalidated input.

Starlark itself does no file I/O and spawns nothing; the filesystem
and process surfaces belong to the host layer (Bazel repository rules,
genrules, declared actions, and the scripts around the build, which
carry this family's general filesystem discipline). Within Starlark
the analog is *label
safety*: every file reference is a label (`//pkg:name`, `@repo//...`)
built from validated parts, never string surgery on caller-supplied
paths — assembling labels from unvalidated fragments is path traversal
in a label costume. File names in `srcs`-style lists are data, checked
against the package's real contents by Bazel at analysis. For declared
actions and gate-tool invocations: argv arrays, no shell interpolation
of labels or paths, exit statuses checked; `ctx.actions.run` argument
lists are built from validated structs, never formatted shell strings
where an argv form exists. An action's declared inputs are its
complete world — an undeclared tool is a hermeticity break that
happens to also be a process bug.

Evaluation is single-threaded per module load; Bazel parallelizes
across packages above the language's line of sight. Do not depend on
order you do not control: sibling-package loading order, macros in
different packages observing shared frozen state (always the same
frozen value — that much is guaranteed), action execution order (fully
unordered; needing another action's output means declaring it as an
input). Skyframe-level parallelism rewards independent package loads;
a .bzl forcing serialization through a shared bottleneck (or an
accidental cycle) taxes the whole build graph — the closest thing
this language has to a concurrency bug class.

Dependencies are `load()` sources and external repositories — both
code-execution relationships, not data. Every external repo is pinned
to a version and a hash by the workspace/MODULE machinery (a floating
branch is an unreviewed code subscription); vendored or first-party
.bzl libraries are owned code with owners, reviewed under this guide;
Skylib (bazel-skylib) is the standard utility library and house
default — a second utility library doing what Skylib does is a review
conversation. The buildifier version is a toolchain dependency,
recorded with the repo's tooling pins. Removing a public symbol from a
shared .bzl breaks dependents in other workspaces: deprecate per
main-guide §3,
do not delete.

## Naming, Formatting, Documentation, Performance

`snake_case` for functions, macros, variables, parameters, and files;
module constants `UPPER_SNAKE_CASE`; private names `_prefixed`. Rule
and target names follow Bazel conventions (`snake_case`,
library/binary/test suffixes per ecosystem). Names carry kind where
type is invisible: `srcs`, `deps_list`, `timeout_seconds`. Never `data`
(of what?) or `tmp` (a lifetime claim frozen semantics make false).
Rename support is grep and the LSPs, no compiler rename — names are
chosen as if permanent; at module boundaries they are.

buildifier is the formatter, full stop: it owns indentation (4
spaces), load sorting (it will reorder loads; let it), dict/list
layout, and the docstring lint family main-guide §5 leans on. Repos pin the
buildifier version and absorb formatter churn deliberately.
Hand-alignment against buildifier output is reverted by the next run
and is therefore review noise. The `-type` distinction matters: the
same text is formatted and linted differently by `-type` (Diver's
per-filename mapping is in `toolchain-testing-and-sources.md`) —
formatting a BUILD file under bzl rules, or vice versa, produces
confident nonsense.

The module docstring is the module's README: job, dialect, public
surface. Function docstrings follow the buildifier-enforced shape
(`Args:`, `Returns:`) with main-guide §5's substance. Body comments explain
constraints: why a bound is its value, why a copy precedes mutation,
why an iteration order is load-bearing. Dialect-dependent behavior is
commented at the site ("Bazel ints are 32-bit; capped per main-guide §4"),
because the reader most likely to break it arrives from spec-Starlark
or Python with correct-but-different reflexes. A comment saying what
the next line does is deleted on sight; in a language this small, the
prose budget is spent on contracts.

Performance is build latency, measured with Bazel's `--profile` or
wall-clock around evaluation smoke tests, never by vibes. Memory is
evaluation memory: loading and analysis hold every loaded module's
values and declared target in one process, so main-guide §4's bounds
are the
memory story — an unchecked list in, times the packages loading the
file, is how a "small" helper makes analysis need gigabytes. Known
costs, in the order this house hits them: load-time work repeated per
consumer; `depset.to_list()` materializations (duplicating contents
per consumer — action boundaries only); quadratic shapes (`in` over a
list in a loop, string `+=`, `list + list` in loops, quadratic
comprehension intermediates over package-sized inputs — main-guide §4
violations
even when each value is small); re-sorting at every layer instead of
once at the boundary. Share immutable constants instead of
recomputing per package — frozen exports make sharing safe.
Function-call overhead is rarely the problem; clarity wins over
micro-inlining. A per-package macro worse than linear in its inputs
states its cost shape in the docstring — the author knows; the 200
consumers do not.

