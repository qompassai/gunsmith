<!-- TIGER_STYLE_JUST.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Just

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0 · **Primary target:** just 1.58 (backward-compatible
line; no 2.0 is planned) · **Line-width review target:** 100 columns,
subject to the language formatter · **Ordinary recipe review threshold:**
25 body lines before extraction to a script · **Platform emphasis:** Arch
Linux; recipes state their platform support explicitly.

Independent adaptation of TigerBeetle's Tiger Style and Tiger Style
for Lua v1.0; not an official TigerBeetle standard. **MUST** = safety
requirement; **SHOULD** = default changeable with documented reason.
Language facts vs project policy are separate — most of this guide is
the policy layer just leaves to the project. Detail files at the end.

## Contract

Hierarchy: (1) correctness, invariants, bounds, authority; (2)
predictable resources, measured costs; (3) readable, reviewable,
testable, maintainable.

A justfile is a repository's front door — run first by newcomer,
teammate at 3 a.m., or agent, with full shell authority and no types.
Front-load discipline: permitted inputs, destructive reach, maximum
work, failure behaviour stated and guard-enforced, because nothing
else will. Per public recipe: **parameters → guard → bounded work →
effect → cleanup/failure exit**, stating whether failure leaves the
tree unchanged, partially updated, or needing documented recovery.

## Language and toolchain

`just` (Casey Rodarmor) is a command runner, searching cwd and
ancestors for a justfile — explicitly **not** a build system (no
timestamp tracking, no `.PHONY`; recipes run when invoked). 1.58.0 was
current at review (2026-10-17). After 1.0 no 2.0; breaking changes are
opt-in per justfile (settings; `set unstable`/`--unstable`), so a
stated floor keeps working. Features are versioned — **modules (`mod`)
stable since 1.31**; newer attributes/settings are floor-checked
against the manual [T1].

Execution facts that drive the rules:

- **Each recipe line is a separate shell invocation** unless the recipe
  is a shebang recipe, whose whole body is one script. Variables,
  `cd`, and shell options do not carry between ordinary lines.
- **Recipes run in the justfile's directory** by default, not the
  invoker's, unless `[no-cd]` or settings say otherwise.
- **Variables evaluate when needed; backtick assignments execute shell
  at evaluation time** — including during `just --list` and
  `just --evaluate`.
- Dependencies run before (`recipe: dep`) or after (`&& dep`) the
  body, deduplicated: a recipe runs at most once per invocation even
  if several dependents name it.

Toolchain: **LSP** `just-lsp` (Diver `lsp/just_ls.lua`; 0.10.0 on the
development machine at review); **formatting** just's own (Diver
`formatters/just_fmt.lua`: `just --fmt --unstable --justfile -` over
stdin; `--unstable` is part of the current invocation); **DAP** n/a
(`--dry-run`/`--evaluate`/`--dump` inspect); **SCIP** not configured
in Diver. A missing tool is a missing gate, not a passed one.

## File layout

One justfile per root (modules excepted), top to bottom: (1) header —
project, floor, required env, dangerous recipes; (2) `set` block;
(3) variables — exported (justified), plain configuration, named
`UPPER_SNAKE_CASE` bounds; (4) default recipe (first = bare `just`):
listing or documented safe entry, never side-effecting/destructive;
(5) public recipes, `[group('...')]` when earned, workflow order;
(6) `[private]` helpers last. Indent consistently (4 spaces norm,
never mix tabs/spaces; formatter enforces); blank line between
recipes; doc comments directly above.

## Guards: the assertion system

Just has no assertions or types; the guard line is both. It is the
first thing a recipe does — first body line, or a guard recipe in the
dependency list (dependencies run first):

```just
# Deploy the docs build. Fails unless TARGET is a known environment.
deploy target='staging':
    @test '{{target}}' = 'staging' || test '{{target}}' = 'prod' || { echo 'deploy: target must be staging or prod' >&2; exit 1; }
    ./scripts/deploy.sh '{{target}}'
```

- Fail naming parameter + permitted set/range, stderr, nonzero,
  before side effects; validate *shape* (allowed set, numeric range,
  path existence/containment) — whatever is trusted later starts here.
- Shared guards: `_`-prefixed `[private]` recipes (`_guard-target`).
- Skippable guard = no guard: destructive recipes also `[confirm]` —
  guard checks value, human checks intent.

## Bound everything

Bounds are top-of-file variables, named with units, guard-checked:
`ITEM_COUNT_MAX := '1024'` (fan-out loops), `TOTAL_MAX := '1000000'`
(aggregates), `OUTPUT_BYTES_MAX := '65536'` (captured output),
`RETRY_COUNT_MAX := '3'` (network recipes), `TIMEOUT_SECONDS := '600'`
(long recipes under `timeout`), `JOBS_MAX := '8'` (`xargs -P` fan-out).

Exceeding a bound fails naming it — never silent truncation
(undocumented `head -n`) or unbounded loops over external input:
`for f in $(find ...)` over an unowned tree is a finding until
counted, capped, or `xargs`-streamed under a jobs bound. Guards use
`[ n -le MAX ]` with the named constant, not per-recipe magic literals.

## Control flow and errors

- **Dependencies are sequencing** (`build: codegen assets`;
  `recipe: && notify` post-step). Shelling to `just other-recipe`
  loses deduplication and reruns it — forbidden absent a stated
  isolation reason.
- Conditionals: shell `if`/`case`, or just `if` in assignments
  (`x := if env('CI', '') == 'true' { 'ci' } else { 'dev' }`),
  version-floored, value selection only — never destructive reach.
- Early exit: shell `exit`, code + message; continuing past a failed
  precondition is the guard violation. Loops over bounded collections
  or `xargs -0`; never whitespace word-splitting as iteration.
- Failing command fails its line and stops the recipe (just reports
  recipe/line); fail-fast shell flags or shebang recipes where partial
  failure must be atomic. `-` lines / `|| true` are commented
  exceptions (canonical: idempotent cleanup of maybe-absent files).
- Contract failures print `recipe-name: what failed, what was
  expected` to stderr; bare shell errors suit *tool* failures
  (compiler output), never contract failures. Exit codes propagate
  unchanged. Staged mutation cleans temp on failure (`trap`) or
  documents re-running as cleanup.

## Absence, defaults, numbers, variables

Values are strings; keep absence distinct: *undefined* variable
(reference errors), `''` (a value), environment. `env('KEY',
'fallback')` states fallback openly; `env('KEY')` failing when unset
is right for required variables (header documents them). Parameter
defaults are the documented common case, not a vanished decision;
destructive targets get no default. Empty is a value: guards say
`test -n` where non-empty is required; optional parameters document
empty behaviour ("empty means all"). `dotenv-load` stays off unless
deliberately enabled (ambient directory becomes input contract; header
says so). CLI override (`just var=value recipe`) is supported input;
bounds are guard-checked against permitted ranges, not trusted.

Never assume `{{count}}` numeric — guard proves it (`case` on
`*[!0-9]*`, or `[ ] -eq` with `set -e` care). Names carry units
(`TIMEOUT_SECONDS`, `IMAGE_SIZE_MIB`); `MAX` marks a bound. Arithmetic
is shell `$(( ))` or a real tool/script (awk/python one-liners are
findings unless the shebang is *for* that interpreter); just does
concatenation/selection, not math. Versions: string equality only;
ordering via `sort -V`/`dpkg --compare-versions`, never lexical `<`.

Variables = configuration, parameters = inputs (per-run guarded,
per-era documented). Defaults after required parameters; variadic
`+files`/`*args` tails are count-bound in the guard. Structured data
arrives as a file path the owning tool parses, not JSON through three
quoting layers. `--evaluate` prints all variables: secrets are never
variables, read at run time from the secret store. `export` is
per-variable, justified, never blanket `set export`.

## State, mutation, recipe design

State is the mutated working tree; doc comments declare writes, and
write-free recipes say "read-only" (reviewers check). Idempotence by
default (twice = once; tools increment, just does not track);
non-idempotent recipes (migration, release) are named, guarded,
usually `[confirm]`ed. Partial mutation stages to temp and renames,
or documents re-run safety. No justfile state files (`.just-state` is
a finding); derived state uses normal build/cache locations; `clean`
enumerates exactly what it removes.

One recipe, one verb job, ~25 body lines max; past that, a `scripts/`
script reviewed in its language, or a shebang recipe
(`#!/usr/bin/env bash` first line, one script) where cross-line state,
`trap`s, or `set -euo pipefail` coherence matter — absolute `env`
path, its failure is the recipe's. Undocumented env reads are hidden
parameters: surface as `env(...)` variable or parameter.
`[confirm('prompt')]` guards intent on destructive/expensive recipes,
naming target and cost; CI uses a separate explicit parameter/env
opt-in the guard checks (pipelines cannot answer prompts — a feature).
It also fires under `--dry-run` (verified on 1.58: reads stdin, blocks
on terminal), so dry-run gates cover non-destructive recipes;
destructive ones are reviewed from `--dump`. `[private]` plus
`_`-prefix for helpers (prefix alone does not hide). Aliases serve
renames through one transition, then die; an alias farm is a naming
failure.

## Scope and working directory

Scope is the justfile and its modules; nearest justfile wins, so a
subdirectory file shadows root only as stated layout. `import`
splices items (importing definitions win conflicts) for shared
settings/recipes across sibling projects; `mod` namespaces a subtree;
`import?` silent-skip hides drift — only for real supported absence,
commented. Recipes run in the justfile's directory;
`invocation_directory()` for "the file where I stand", `[no-cd]` per
recipe, `set working-directory` (header-level decision) for the file,
`justfile_directory()`/`justfile()` to anchor paths. One-command
variables are shell prefixes, not exports. Module splitting (~15
public recipes/second owner), platforms, doc claims:
`MODULES_AND_PLATFORMS.md`.

## Resources, performance, determinism

Temp files/dirs from `mktemp`, removed by `trap` (shebang) or last line
plus failure story; background processes reaped by their starter
(dev-server = foreground, documented; daemonising records pid + `stop`
recipe); self-concurrency via lock directory/`flock`, owner named,
contention fails fast; caches owned, `clean` enumerates removals,
nothing removes an uncreated/undocumented path. "Memory" is fan-out
and captured output: stream lists (`find -print0 | xargs -0`) rather
than holding them in shell variables, bound captures by
`OUTPUT_BYTES_MAX` (rejection preferred over documented truncation),
review jobs and memory bounds together. Default recipe lists fast,
`check` parallelises real independence, slow steps are separate
skippable recipes; measure before optimising; don't defeat tool
caching (stable cwd, env hygiene, untouched hashed inputs). Same
checkout + environment ⇒ same effect: network/clock/random inputs are
the documented point (named `release` stamp, fixed format) or removed;
`datetime()`/`uuid()` never in hashed build inputs; enumeration sorts
(`LC_ALL=C sort` where order reaches a diff). Full detail:
`ENGINEERING_DETAIL.md`.

## Security and filesystem safety

- **Interpolation is injection.** `{{value}}` substitutes textually
  into shell text. Outside values (parameter, `env(...)`, backtick
  result) are untrusted: `quote()`, `$1`-style argv via
  shebang/positional-arguments, or a guard proving safe shape (enum,
  number, strict regex) first.
- **Backticks execute at evaluation** — `` x := `rm -rf /tmp/cache` ``
  runs on `just --list`. Cheap documented read-only probes only; a
  side effect in evaluation position is this guide's worst finding.
- **Secrets never variables** (`--evaluate` prints them) nor echoed
  parameters; read from the secret store in-body at run time, or
  receive a `0600` file path; never print.
- **`curl | sh` forbidden**, including two-step unverified downloads;
  fetched tools pinned/checksummed or not fetched.
- Untrusted checkout = code execution on open: `--summary`/`--dry-run`
  before running a new repo's recipes; `--list` can execute backticks.
  `[confirm]` is a human gate, not a security boundary; CI opt-ins
  env-gated and logged.
- Paths anchor on `justfile_directory()`, never assumed cwd. Deletion
  is (a) built from project variables, (b) guard-checked non-empty and
  under project root (or named managed system location), (c)
  enumerated in `clean`'s doc comment; unguarded `rm -rf {{anything}}`
  is reject-on-sight. Filenames are data (`-print0`/`-0` or tool
  globbing; space/newline names are test cases). Observable writes
  stage and rename. Secret files `0600` at creation (`umask 077`),
  not chmodded after a window.

## Processes, shells, concurrency

Set the shell explicitly (platform defaults differ; unset = undeclared
dependency). Each line is a fresh shell — cross-line state means
shebang or line-joining; `cd` line 1, work line 2 in the root is a
named silent-no-op defect. Children inherit environment plus exports;
scrub deliberately for security-relevant children. Long children get
deadlines (`timeout`/tool flag), output not captured unbounded;
`pipefail` wherever a failing producer must not hide behind a
succeeding consumer (bash with flags, or check producer status).
Dependencies run sequentially by default; `[parallel]` only for
independent, side-effect-disjoint dependencies, disjointness in the
doc comment. External parallelism (`xargs -P`, `make -j`, `--jobs`)
is bounded by a named variable, conservative for project machines;
shared-state recipes lock or are documented unsafe to overlap (CI
matrix counts); parallel output partitions into per-job logs,
summarised at the end. Full detail: `ENGINEERING_DETAIL.md`.

## Naming, formatting, comments, dependencies

Recipes `snake_case` verbs (`build_docs`); private helpers
`_`-prefixed; variables `snake_case`; constants/bounds
`UPPER_SNAKE_CASE` with units; groups one dialect per file; modules
`snake_case`; aliases old name, transition only. Just admits `-` and
`_`; fix `snake_case` so `rg` finds one spelling. Nouns only for pure
queries (`recipes`, `vars`), which perform no writes. Rename = new
name + alias one release, then delete old.

One formatter, just's own: gate `just --fmt --check --unstable` over
project and module files (Diver pipes buffers via `--justfile -`); it
owns indentation/spacing (pick 4 spaces initially), no hand-aligned
`:=`; failing the check is unformatted however it reads, and format
fixes land separately from recipe changes. Comments above a recipe
are its `--list` documentation (`[doc]` overrides shorter): contract
block states purpose, parameters/defaults, writes, danger class
(plain/expensive/destructive), environment requirements; elsewhere
explain why, delete restatements; non-obvious variables carry a
one-line reason; stale comments corrupt the `--list` UI. Tools are
pinned by project machinery — no `cargo install`/`npm i -g` mid-run;
`scripts/` helpers are sourced dependencies reviewed under their own
guides; network-dependent recipes declare it and fail fast offline.
Full detail: `ENGINEERING_DETAIL.md`.

## Language-specific engineering

**The settings block is the constitution** — each set or deliberately
absent: `shell` (nearly always), `dotenv-load` (off), `export` (off),
`positional-arguments` (script-shaped recipes), `working-directory`
(rare), `unstable` (named features only, floor-checked), `quiet` (off;
echo is the audit log, `@` per pure-output line — a fully-`@` file is
a finding), `default-list`-era conveniences as they stabilise.
`error()` in assignments guards file-level invariants at evaluation,
sparingly (`--list` evaluates too). String functions (`quote()`,
`replace`, `trim`, `join`, `split`, case) are documented transforms —
five chained is a script asking to exist; path functions
(`absolute_path`, `parent_directory`, `file_name`, `extension`)
replace shell path surgery; `shell()` follows backtick discipline
plus a stated reason. Attributes used: `[private]`, `[confirm]`,
`[group]`, `[doc]`, `[no-cd]`, `[no-exit-message]` (sparingly),
`[parallel]`, `[working-directory]`, platform set; unnamed attributes
are floor-checked and commented on first use. Full detail:
`ENGINEERING_DETAIL.md`.

## Gates, testing, review

On Arch, `just` is cargo artefacts in `~/.cargo/bin` on the Owner's
machine (Arch package equally valid; record provisioning + floor —
1.x lines agree only within the compatibility promise, gates verify).
Gates: `just --fmt --check --unstable`, `just --dump > /dev/null`,
`just --dry-run <safe recipe>`, `just --summary`.

Test half validation / half adversarial in a scratch checkout.
Validation: format/dump/summary green, doc comments present, safe
dry-runs show promised commands, `check` green, defaults and guard
boundaries behave. Adversarial: one past each bound, empty required
parameter, disallowed target (guard before side effect, tree
untouched); injection probes (`; rm -rf`, `$(...)`, backticks,
newline) as data or rejected; space/newline filenames; mutating twice
and killed mid-run; from subdirectory and outside tree (clean "no
justfile"). Full lists: `TESTING_AND_REVIEW.md`.

Review in short: floor/platforms/shell stated; default = listing/entry;
contracts documented; guards first; destructive = `[confirm]` + target
guard; no bare external interpolation or evaluation-time backtick work;
cwd assumptions written; fan-out bounded; format/dump/safe dry-runs
green; helpers `[private]`; cleanup owned. Checklist/anti-patterns:
`TESTING_AND_REVIEW.md`; worked justfile: `REFERENCE_MODULE.md`.

**Final rule:** a reviewer should be able to identify the justfile's
limits, invariants, state transitions, resource owners, failure
behavior, and external capabilities without reverse-engineering hidden
conventions.

## Sources

Tiger Style for Lua v1.0 supplies structure/priorities, adapted not
renamed. Conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).
References reviewed 2026-10-17; match docs to your pinned version.

- **[T1]** [Just Programmer's Manual](https://just.systems/man/en/) — settings, attributes, functions, modules, compatibility promise.
- **[T2]** [just repository/changelog](https://github.com/casey/just) — release line, feature floors.
- **[T3]** [just-lsp](https://github.com/terror/just-lsp) — server Diver's `lsp/just_ls.lua` launches (also linked from its header).
- **[T4]** [`--fmt` documentation](https://just.systems/man/en/formatting.html) — Diver's `just --fmt --unstable --justfile -`.

Numeric limits, naming, thresholds, and the example are this guide's
policy, not manual mandates. Toolchain validation: Lang-25 report.

## Detail Files

- `references/REFERENCE_MODULE.md` — worked `toolbelt` justfile, design notes (shebang argv trap verified on 1.58), repository layout. Open when writing from scratch or copying its patterns.
- `references/MODULES_AND_PLATFORMS.md` — scope/import/directories, module splitting, cross-platform bodies, documentation claims. Open for `mod` vs `import` or platform recipes.
- `references/ENGINEERING_DETAIL.md` — resources/performance/determinism, processes/concurrency, naming/formatting/comments/dependencies, settings/attribute catalogue. Open for cleanup, fan-out, or settings choices.
- `references/TESTING_AND_REVIEW.md` — Arch gates/provisioning, full test lists, 12-item checklist, anti-pattern table. Open for gates, tests, full review.
