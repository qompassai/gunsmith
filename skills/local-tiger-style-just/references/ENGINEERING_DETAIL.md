# Tiger Style for Just — Resources, Processes, Naming, Settings Detail

Detail for `TIGER_STYLE_JUST.md`. Open when designing resource cleanup,
parallel fan-out, shell/process handling, naming/formatting/comment
conventions, or choosing settings, string/path functions, and attributes.

## Resource lifetime, memory, performance, determinism

Temp files/dirs come from `mktemp`/`mktemp -d` inside the recipe (or
called script), removed by `trap` on exit in shebang recipes or by the
last body line plus the failure story — "left behind on failure for
debugging" only when the path is printed and the recipe is a debugging
recipe. Background processes are reaped by their starter: a dev-server
recipe is foreground by design (documented); a daemonising recipe
records the pid and pairs with a `stop` recipe — no orphaned watchers
with the project's name on them. Self-concurrency exclusion uses a lock
directory/`flock` with the owner named; contention fails fast with a
message rather than queueing silently. Caches have owners; `clean`
enumerates the cache paths it removes; nothing removes a path it did
not create or document owning.

For a command runner, "memory" is fan-out and captured output.
Materialising a list (every file in a tree, every log line) into a
shell variable holds it whole — stream instead
(`find ... -print0 | xargs -0`, process substitution within a shebang
recipe) once a list can outgrow comfortable bounded sizes. Command
substitution captures the command's whole output, bounded by
`OUTPUT_BYTES_MAX` discipline (counting/`head -c` guard only where
truncation is documented behaviour; rejection is preferred). Parallel
fan-out multiplies memory by the jobs bound; review the two bounds
together. The justfile itself stays small; a `--dump` dwarfing the
project's source means it has become the project — modules are the exit.

Recipe time is developer-loop time: the default recipe lists fast (no
backtick probes doing work), `check` recipes parallelise where
independence is real, and slow steps are separate skippable recipes —
not a monolith with internal flags re-implementing recipe selection.
Measure with the shell's `time` or just's durations on the real
machine; a recipe optimised by folklore (readable tool call replaced
by a shell-builtin micro-trick) is reversed at review unless numbers
ride along. Tool-level caching (cargo, ccache, test runner) is the
tool's business; the justfile's job is not defeating it — stable
working directories, env hygiene, not touching inputs a tool hashes.
`--dry-run` and `--evaluate` are the cheap inspection paths; a justfile
that cannot be dry-run safely (evaluation side effects) has already
failed.

Determinism: same checkout + same environment ⇒ same recipe effect.
Inputs that break that (network state, wall-clock names, random names)
are either the documented point (a `release` recipe stamping a version
— named, stamp format fixed) or removed. `datetime()`/`uuid()` appear
only in such recipes, never in build inputs a tool hashes. Recipes
that enumerate sort before output or effect; locale-shaped sorting
names its locale (`LC_ALL=C sort`) where order reaches a diff.
`just --dump` is the file's canonical-ish mirror: same justfile, same
dump modulo formatting — which is why the formatter gate exists.

## Processes, shells, concurrency

The shell is set explicitly — just's defaults differ per platform (sh
on Unix; Windows has its own story), so an unset shell is an
undeclared dependency. Each body line is a fresh shell: a recipe
needing shell state across lines (variable, `cd`, function) is a
shebang recipe or uses `set shell` plus line-joining discipline;
reviewers check the silent no-op (`cd subdir` line 1, work line 2 in
the root) as a named defect class. Children inherit just's environment
plus exports; a recipe scrubs or sets deliberately for
security-relevant children (`env -i`-shaped invocations are a security
decision where they appear). Long children have deadlines (`timeout`
from coreutils, or the tool's own flag) and output is not captured
unbounded. Pipelines run under the set shell's semantics; where
`pipefail` matters (usually — a failing producer with a succeeding
consumer is silent success), the shell is bash with flags set, or the
recipe checks producer status itself.

Dependencies of one recipe run **sequentially** by default; the
`[parallel]` attribute runs them concurrently — adopted only where
independent *and* side-effect-disjoint (two compilers writing one
output directory are not), disjointness stated in the doc comment.
External parallelism (`xargs -P`, `make -j` under a recipe, a tool's
own `--jobs`) is bounded by a named variable and defaults
conservatively for the project's machines, not the host's optimistic
core count. Concurrent recipes over shared state (shared target dir,
database) take the lock or are documented unsafe to overlap; CI's
matrix is a concurrency environment too. Output from parallel work
interleaves; where a human or parser reads it, partition per job with
per-job logs named by job key, summarised at the end.

## Naming, formatting, comments, dependencies

| Element | Convention | Example |
| --- | --- | --- |
| Recipes | `snake_case` verb phrases | `build_docs`, `check_links` |
| Private helpers | `_`-prefixed `snake_case` | `_guard_target` |
| Variables | `snake_case` | `target_dir` |
| Constants/bounds | `UPPER_SNAKE_CASE` with units | `TIMEOUT_SECONDS` |
| Groups | kebab or snake, one dialect per file | `[group('docs')]` |
| Modules | `snake_case` file/dir names | `mod deploy` |
| Aliases | the old name, transition only | — |

Just admits both `-` and `_`; this guide fixes `snake_case` so `rg`
finds one spelling. A recipe name is the command a human types: verbs
for actions (`build`, `test`, `serve`), nouns only for pure queries
(`recipes`, `vars`) — and a query-named recipe performs no writes.
Rename = new name + alias through one release, then delete the old.

One formatter: just's own. The gate mirrors Diver's invocation
(`formatters/just_fmt.lua`): `just --fmt --unstable` formats (Diver
pipes the buffer via `--justfile -`); as a repository gate it runs
`just --fmt --check --unstable` over the project's justfiles and each
module file, failing on any diff. The formatter owns indentation and
spacing; authors pick the indent (4 spaces) in the file's initial form
and the formatter keeps it — no hand-alignment of `:=` columns it will
not preserve. Failing the check is unformatted regardless of how it
reads; formatting fixes land as their own change, not mixed into a
recipe change's diff.

Comments directly above a recipe are its documentation — just shows
them in `--list`; `[doc('...')]` overrides where shorter list text is
needed. A public recipe's contract block (ordinary comments) states:
what it does, parameters and defaults' meanings, writes, danger class
(plain, expensive, destructive), environment requirements. Comments
elsewhere explain why — guard history, bound origin, platform quirk —
and a comment restating a recipe line is deleted. Variables with
non-obvious roles (exported, env-read) carry a one-line reason each. A
stale comment in a justfile is worse than in code: the comment *is*
the `--list` UI every newcomer reads first.

Dependencies: the version floor is the headline dependency; features
above it are adopted deliberately. Tools recipes call are pinned by
the project's own machinery (lockfiles, distro, version file) — a
recipe that `cargo install`s or `npm i -g`s a tool mid-run mutates the
environment as a side effect of a build, and the fetch rule applies
(pinned and checksummed, or not fetched). Helper scripts under
`scripts/` are dependencies with source; the justfile names them by
project-relative path and they are reviewed in their own languages
under their own guides. A recipe depending on a network service
(registry, API) says so in its doc comment with offline behaviour
(fail fast with a message); a `check` recipe hanging offline for
minutes is a finding.

## Language-specific engineering

**The settings block is the file's constitution.** Settings considered,
each set or deliberately absent: `shell` (nearly always set),
`dotenv-load` (default off), `export` (default off — per-variable
`export` only, justified, e.g. "the test harness reads `QOM_…` from
its environment"), `positional-arguments` (script-shaped recipes),
`working-directory` (rare), `unstable` (only features the file names,
each floor-checked), `quiet` (off; silencing echo hides the command
log that is just's audit trail — recipes opt into `@` per line
instead), and `default-list`-era conveniences as they stabilise.

**Recipe echo is the audit log**: just echoes each line before running
it unless `@`-silenced. `@` is for pure-output lines (guards' internal
tests, `echo` of results); a fully-`@` justfile has opted out of its
own audit trail and is a finding.

`error()` in assignments (`x := if ok { 'a' } else { error('why') }`)
is the evaluation-time guard for file-level invariants (a required
tool's absence detected once) — used sparingly, because evaluation
happens for `--list` too. String functions carry data shaping:
`quote()`, `replace`, `trim`, `join`, `split`, case functions — each a
documented transform; a chain of five is a script asking to exist.
Path functions (`absolute_path`, `parent_directory`, `file_name`,
`extension`) replace shell text surgery on paths. `shell()` (function
form) runs a command at evaluation to compute a value — same
discipline as backticks, plus a stated reason the function form was
needed. Attributes this guide uses: `[private]`, `[confirm]`,
`[group]`, `[doc]`, `[no-cd]`, `[no-exit-message]` (for recipes whose
own message is the diagnostic, used sparingly), `[parallel]`,
`[working-directory]`, and the platform set (`[unix]`, `[windows]`,
`[linux]`, `[macos]`). An attribute the guide does not name is
floor-checked and commented on first use.
