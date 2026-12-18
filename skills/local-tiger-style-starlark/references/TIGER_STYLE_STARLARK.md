<!-- TIGER_STYLE_STARLARK.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Starlark

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0
**Primary target:** Bazel-dialect Starlark (.bzl/BUILD), per the Starlark
language specification and Bazel's documented restrictions
**Line-width review target:** 100 columns, subject to buildifier
**Ordinary function review threshold:** 70 physical source lines
**Platform emphasis:** Arch Linux; hermetic, reproducible evaluation

Starlark is the deterministic configuration language — a deliberately
restricted Python dialect — driving Bazel's BUILD and .bzl files and
embedded elsewhere. There is one language specification and several
host dialects; Bazel's is the strictest and the one this house writes
(§2). Where a rule is spec behavior, a Bazel restriction, or this
guide's policy, the text says which — Starlark bugs are
disproportionately dialect confusions. Plain Markdown; no remote
assets or scripts required. Detail files are listed at the end.

## 1. The Tiger Style Contract

An independent adaptation of TigerBeetle's Tiger Style and the supplied
Tiger Style for Lua, version 1.0; not an official TigerBeetle standard.
Hierarchy: (1) correctness, invariants, resource bounds, and authority
boundaries; (2) predictable resource use, optimizing measured costs;
(3) code easy to read, review, test, and maintain.

Evaluation is already deterministic, side effects (almost) absent, and
the language small. Remaining failures are *contracts*: an unbounded
macro input blowing analysis memory, an int total meeting the 32-bit
ceiling, a helper mutating its caller's list, a load-graph cycle. A
reviewer should identify a module's dialect, bounds, failure behavior,
and load dependencies without reverse-engineering conventions.

**MUST** marks a safety requirement of this guide. **SHOULD** marks a
default changeable with a documented reason. Language facts and project
policy are deliberately separate. The 70-line and 100-column figures are
review aids; never damage formatter output to satisfy a metric.

Contract order for every function: **signature (docstring-typed) →
validate (fail fast) → bounded compute → return a fresh value**.

## 2. Dialect: Spec vs Bazel

Starlark is a deterministic, terminating-by-design subset of Python's
surface syntax with its own semantics: no recursion (implementations
reject recursive calls), no `while`, no exceptions or `try` —
`fail(msg)` terminates evaluation with an error — no `class`, no
`import`; code reuse is `load()`. Values freeze: after a module
finishes loading, its globals and everything reachable from them
cannot be mutated; function locals are never frozen, and parameters
arrive frozen if they came from another module. Dict iteration order
is insertion order, guaranteed — a determinism feature, not an
implementation detail. Duplicate keys in a dict literal are an error.
Strings support indexing/slicing/length but are *not* iterable.
`load()` appears only at a file's top level, with a literal label
string; a module's public surface is its non-underscore globals.

| Aspect | Starlark spec | Bazel dialect |
| --- | --- | --- |
| Integers | Arbitrary precision | 32-bit signed; overflow errors |
| Floats | Present | Absent |
| Sets | Present (a `set` type) | Absent; depset is the Bazel-layer answer |
| Recursion | Forbidden | Forbidden |
| Errors | `fail()` only (no exceptions) | Same |
| `class` / `import` | Absent (use `struct` / `load`) | Absent |
| Chained comparisons, implicit string concat | Not supported | Not supported |
| BUILD files specifically | — | No function definitions; no `*args`/`**kwargs` |

Write to the Bazel column unless a file is provably spec-only (an
embedded-Starlark tool that documents its dialect), and mark such
files in the module docstring, because the next reader will assume
Bazel. Spec-only features — floats and sets above all — are treated as
not existing.

Python differences that bite: strings are not iterable (index/slice;
character work is usually a smell); formatting is `%`, tuple-style —
no f-strings, `.format` is not dialect vocabulary; integer division is
`//`; duplicate dict-literal keys error (a bug-catcher in generated
tables); `sorted`/`reversed` exist, comprehensions have no walrus or
nested-function tricks, functions are first-class, chained comparisons
are written out in full; truthiness matches
Python except §4's `None` discipline; no `global` mutation — globals
freeze post-load and reassigning one is not a feature.

## 3. Layout, Scope, and Lifetime

File order: module docstring (job, dialect, public surface); `load()`s
(top level, grouped by source); constants (limits first); private
helpers; public functions; macros; rules last — alphabetical within a
group where dependencies allow. A `.bzl` defines, it does not execute:
top-level statements beyond constants/definitions are a finding,
because load time is every consumer's time. BUILD files are data with
light logic (package, loads, targets); heavy logic belongs in a .bzl.

`_`-prefixed names are private by convention and by loader (a `load()`
cannot import an underscore name). Function scope is lexical,
comprehension variables do not leak, and closures over mutable state
are not worth relying on (frozenness makes them snapshots anyway).
The scope rule with teeth is *load-time vs later*: a .bzl is evaluated
once, when the first consumer loads — heavyweight or order-sensitive
top-level computation makes every consumer pay and can make two
consumers disagree about when an error appears. Keep top level
declarative: constants and definitions.

Resources are loaded modules, exports, and declared targets/files. A
module lives for the whole evaluation (no unload); exports are frozen,
immortal-shared, published artifacts. Declared targets outlive their
phase, so names are forever: renaming a macro's generated target
breaks dependents until they migrate. Deprecate via docstring plus a
`print` warning period in non-critical paths — no annotation exists,
and silently changing a symbol's meaning is unforgivable.

## 4. Bounds, Errors, Absence, and Numbers

Evaluation is finite by design (no recursion, no `while`), but *size*
is unbounded unless the code bounds it: a comprehension over an input
list is linear in someone else's data. `len()` is cheap on every
collection — no unchecked iteration over input data in a public
function. Bounds live in named constants at module top, never literals
scattered through bodies:

| Resource | Policy | Exhaustion behavior |
| --- | --- | --- |
| Input list/dict sizes | Named constants (`MAX_ITEMS`), checked before iteration | `fail` with count and limit |
| Accumulated int totals | Named cap, checked during accumulation | `fail` at the crossing addition (Bazel ints error only at 2³¹ — far too late as policy) |
| Comprehension products | Bounded by the checked inputs' bounds | Worst case stated in the docstring |
| Generated target counts (macros) | Named cap checked before the creating loop | `fail` naming macro and count |
| String building | Loop concatenation is quadratic; accumulate lists and `join` | Review rejects `+=` over data-sized input |
| Load graph depth/size | Shallow DAG by design (§6) | Cycles are errors; depth is a review smell |

Preconditions are `fail()` checks at the top of the relying function;
the first violation stops evaluation — exactly what a build should do.
The message is contract: function-name prefix, bound, actual value, so
a failure deep in a load graph reads like a diagnosis. Postconditions
are `Returns:` statements plus, for macros/rules, created-target
shapes (generated names are callers' labels). Expensive checks belong
at API boundaries, not inside loops; placement is UX as much as cost.

`fail(msg)` is the only error channel: fail at the contract boundary,
and private validators take a `name` argument so messages carry caller
context (reference module). **Never encode errors as values** —
`None`, `-1`, `[]` are legitimate data; returning them for failure is
a silent-corruption machine aimed at downstream targets. Violable
contract, function fails, period. Macro `fail` stops loading, rule
`fail` fails analysis; messages are user-facing (no internal dumps, no
"error here"). No recovery by design — "recovering" evaluation builds
a graph nobody specified; fix input or bound, never sentinel plumbing.

`None` is the single absence value, distinct from `False`, `0`, `""`,
and `[]` — all falsy, only `None` meaning "not provided". Test absence
with `== None` / `!= None`, never bare truthiness when a
legitimately-empty value is meaningful (`if srcs:` where an empty list
is a valid intended input is a bug that reads as style). Defaults are
stated in the signature and repeated in the docstring's `Args:` line;
a `None` default means "compute/omit", never "empty". Boolean flags are
named for the true case (`fail_on_empty`, not `no_fail`). Mutable
defaults do not exist (defaults are evaluated once, frozen semantics
apply), but a default collection is still shared data: read-only, copy
before extending.

Write numbers to the dialect: any computation whose result can leave
[-2³¹, 2³¹) needs an explicit policy — a cap as above, or a documented
split representation — because overflow is a hard evaluation error,
not a wrap. `//` is floor division and the only integer division to
use; `/` belongs to float contexts Bazel code does not have
(buildifier's integer-division lint exists because this mistake is
common). Counts are `len()` results, nonnegative by construction;
compare them, never subtract into negative-land without a guard. Units
ride in names: `timeout_seconds`, `size_bytes`, `mem_mb`. Percentages
and ratios, having no float to live in, are integer basis points or
explicit numerator/denominator pairs, representation in the name
(`ratio_ppm`) or docstring.

## 5. Collections, Mutation, Functions, Control Flow

- **Lists:** ordered, mutable locally, the default sequence. Prefer
  comprehensions for transforms and a fresh list to mutating one
  received.
- **Dicts:** insertion-ordered, the record type alongside `struct`. A
  fixed-key dict representing one entity is usually a `struct` at the
  Bazel layer (§6) or a documented dict shape at the language layer;
  the docstring lists the keys either way.
- **Tuples:** immutable fixed-shape returns; a 4-tuple is a struct
  asking to happen.
- **Sets:** absent in Bazel's dialect — membership structures are
  dicts-with-`True`-values or sorted lists; the structural answer is
  the depset (§6). Membership over input-sized data uses a dict built
  once, not `in` over a list in a loop (quadratic).
- **Sorting** is explicit: `sorted()` with a `key` where order is not
  natural; build-facing output is sorted at the boundary (§6) even
  where insertion order would already be deterministic.

Module state is a one-way street: mutable while loading, frozen
forever after. Build constants at load time; configuration that
"changes" a global re-derives a value locally instead. Values from
another module are frozen — `append` on them is an evaluation error,
not a style issue; copy-then-modify (`result = []; result.extend(xs)`)
is the idiom. Values you return freeze for callers at the module
boundary; keeping a reference to a returned list and mutating it later
fails at the mutation, on the caller's time. Local mutation is fine
only on locally created objects; mutating a caller's unfrozen list
silently couples the two — **treat parameters as read-only, always**.

One function, one contract: `Args:`/`Returns:` docstring (buildifier
enforces shape; this guide requires substance). Functions take and
return values; macros (target-creating) are a distinct kind, named and
laid out so the signature shows the graph changes. No `*args`/`**kwargs`
sprawl in Bazel APIs (forbidden in BUILD); explicit keyword parameters
with defaults are the interface. Validators are private helpers taking
`name`, not duplicated per function. Past ~70 lines is usually a data
table pretending to be logic — move it to a constant.

Control flow vocabulary: `if`, `for`, comprehensions, early
`return`/`fail`. Happy path is the fall-through: validate-and-fail
guards first, then straight-line logic. Comprehensions compute values;
one with a side effect (calling a macro, mutating) is a defect.
Nested comprehensions past two levels become a named helper — the
language has no other way to name an inner computation, and unnamed
complexity in a config language is how builds become un-reviewable.

## 6. Determinism, Hermeticity, depsets and Providers

Evaluation has no time, randomness, environment, or filesystem access
(Bazel enforces the same at the repository-rule boundary, declared
exceptions aside); dicts iterate in insertion order, sorts are explicit
where output crosses into actions, formatting is locale-free. Insertion
order is *your* order: iterating an unordered source (glob, tool
output) imports its nondeterminism, so boundaries sort. Macros reading
`native` package state order-dependently say so in docstrings. Record
the buildifier version — formatter output is a repo's quiet contract.

A module's result depends only on its text and `load()` closure.
Loads are literal, top-level, minimal (unused = graph weight and a
lint finding); the graph is acyclic — a design "needing" a cycle is
two modules and a shared third; load-time computation stays trivial.
Repository rules declare environment/inputs, macros read only
arguments and loaded constants, and reaching outside the declared
world (an undeclared tool, §7) breaks hermeticity even if today passes.

depsets and providers are Bazel *API*, not language — the spec knows
neither. **depset**: an immutable, order-carrying set (default
traversal `postorder`) for transitive dependency accumulation. Never
iterate it to make decisions, never index it, convert with
`to_list()` only where an action's arguments require a list, and
union via the constructor (`depset(direct, transitive = [...])`), not
list concatenation of materializations; buildifier's
depset-iteration and depset-union lints enforce the common cases, the
rest is review. **Providers and struct**: `struct(**fields)` is the
language-level record; providers are the typed, declared version for
rule outputs. A rule returns declared providers; a macro passes
structs. Passing undeclared dict-shaped blobs between rules where a
provider exists discards the only schema checking the analysis phase
offers.

## 7. Host Layer, Dependencies, and Craft

Starlark executes at build time with the build user's authority, does
no file I/O, and spawns nothing: the filesystem/process surface is the
host layer (repository rules, genrules, declared actions), and a
malicious external `.bzl` is a supply-chain execution. Pin external
repos to version and hash, review `@external` loads as vendored code,
audit repository rules for what they execute, and never embed
environment values or credentials in `fail`/`print` output. Build
labels (`//pkg:name`, `@repo//...`) only from validated parts — label
assembly from unvalidated fragments is path traversal in costume, and
a crafted target name injects into every downstream consumer.
Generated files are content-addressed outputs, never paths from
unvalidated input. Declared actions use argv arrays (no shell
interpolation), checked exit statuses, and validated structs for
`ctx.actions.run`; an undeclared tool is a hermeticity break.
Evaluation is single-threaded per module; Bazel parallelizes across
packages, actions run unordered (declare output dependencies as
inputs), and shared frozen state is the same value for every observer.
Dependencies (`load()` sources, external repos) are code-execution
relationships: first-party .bzl libraries are owned and reviewed,
Skylib is the house utility default, the buildifier version is pinned
with the repo's tooling, and removing a public symbol is a breaking
change — deprecate per §3, do not delete.

Naming: `snake_case` functions/macros/variables/parameters/files,
`UPPER_SNAKE_CASE` module constants, `_prefixed` private; Bazel
rule/target conventions with library/binary/test suffixes; kind and
units in names (`srcs`, `deps_list`, `timeout_seconds`); never `data`
or `tmp`. No compiler rename exists — names are chosen as permanent.
buildifier owns formatting (4-space indent, load sorting, dict/list
layout, docstring lints); pin its version, absorb churn deliberately,
never hand-align against it, and respect `-type` (the wrong type
produces confident nonsense; mapping in the toolchain detail). Comments
explain constraints (why a bound, a copy, an iteration order;
dialect-dependent behavior at the site), never what the next line
does. Performance is build latency measured by Bazel `--profile` or
wall-clock eval smoke, and §4's bounds are the memory story: loading
and analysis hold every module and target in one process. Avoid
load-time work per consumer, `to_list()` off action boundaries,
quadratic shapes, and re-sorting per layer; share frozen constants
instead of recomputing per package; clarity beats micro-inlining; a
per-package macro worse than linear states its cost shape.

Full treatment: `host-layer-and-craft.md` (Detail Files).

## 8. Testing Gate and Review Checklist

Three levels, named in every report — static gates (buildifier
format-check + `-warnings all` lint, zero findings), evaluation smoke
(valid inputs succeed; each contract violation aborts with the
intended `fail` message; half the cases validate, half attack), and
build gates (`bazel build`/`query`, Skylib unittest) where Bazel is
the host. A format pass is not an evaluation pass is not a build pass.
Recipes, house tool coverage, and the full level definitions are in
the toolchain detail file.

- [ ] Dialect named; no spec-only features in Bazel-dialect code.
- [ ] No recursion, no `while`, no string iteration, no integer `/`.
- [ ] Public inputs size-checked against named constants before iteration.
- [ ] Accumulations that can leave the cap (or 32 bits) checked during accumulation.
- [ ] Parameters read-only; copies explicit where mutation follows.
- [ ] `fail()` messages carry helper prefix, bound, and actual value.
- [ ] No error encoded as a return value (`None`/empty/-1) anywhere.
- [ ] Docstrings have Args/Returns substance; module docstring states dialect and surface.
- [ ] Load graph top-level, minimal, acyclic; unused loads removed.
- [ ] depsets not iterated or `to_list()`-ed away from action boundaries.
- [ ] Action-bound output sorted at the boundary; insertion-order reliance deliberate.
- [ ] buildifier format and lint clean; eval smoke with negatives in the record.

## Detail Files

Same directory as this guide:

- `toolchain-testing-and-sources.md` — LSP/buildifier
  pairing and Diver invocation shapes, recorded Arch/primo tool
  versions and gate recipes, the three testing levels in full,
  anti-patterns table, suggested repository layout, and sources
  [T1]–[T4]. Open with `muse.read` when setting up or running gates,
  checking house tool coverage, laying out a repository, or tracing a
  rule to its source.
- `host-layer-and-craft.md` — security and supply chain,
  label safety, declared actions, concurrency/order, dependency
  pinning and Skylib, plus naming, buildifier formatting, comments,
  memory and performance in full. Open with `muse.read` when work
  touches external repos, labels, repository rules or actions, or
  craft detail beyond §7's summary is needed.
- `reference-module.md` — the validated bounded-helpers
  `.bzl` module (`_check_ints`, `bounded_concat`, `bounded_sum`) with
  its buildifier and starlark-rust validation record. Open with
  `muse.read` when writing or reviewing a bounded helper and a worked
  example beats the rule.
