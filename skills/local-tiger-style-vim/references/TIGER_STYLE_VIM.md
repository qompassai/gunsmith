<!-- TIGER_STYLE_VIM.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Vim Script

> **Safety first. Performance second. Developer experience third.**

**Version:** 1.0 · **Target:** Vim 9.2 (legacy = shared denominator;
Vim9 Vim-only) · **Review:** 100 columns, two-space indent (four
where the community uses four), ~70 lines/function · Arch Linux,
headless gates, Neovim compatibility per file.

## 1. Contract

Header and structure answer: **Target** (editors + dialect, §2, not
negotiable mid-file); **Interface** (functions/commands/mappings/`g:`
others may rely on; all else `s:`-private); **Effects** (buffer,
windows, options, registers, files, jobs touched; pure code touches
none); **Failure** (`abort` §4 → message or caught named exception,
never silently wrong buffer text). Performance here is startup +
interaction latency; slow or option-dependent behaviour fails.

## 2. Dialects and Runtime

Per file, total. **Vim9** (`vim9script` first line): typed compiled
`def`, `var`/`final`, block scope, classes; Vim only (9.0+, target
9.2). **Legacy**: dynamic, coercion-happy (§9, §26), the only dialect
Neovim loads. Verified 2026-10-17 (probe table in Detail Files):
Vim 9.2 loads Vim9; Neovim 0.13 nightly fails it (`E492`); legacy
loads in both; `vint` 0.3.21 hangs >30 s on Vim9 (legacy parser).
So: Neovim-loaded ⇒ legacy, full stop (estate is Neovim-first);
Vim-only may be Vim9, gated by `vim -es` + Vim's compiler, not
`vint`; never mix dialects in a file (`vim9script` redefines every
line below it). Legacy-first; Vim9 deltas §4/§13/§26. Toolchain: `vim-language-server --stdio`
(Diver `lsp/vim_ls.lua`, diagnostics on), `vint --enable-neovim`
(Diver `linters/vint.lua`); no formatter/DAP/SCIP catalogued in Diver.

## 3. File and Plugin Layout

Runtime layout is the module system. `plugin/` (sourced at every
startup): guard, defaults, commands/mappings only — defer to
autoload (§16). Autoload path **is** namespace:
`figment#words#Count()` ∈ `autoload/figment/words.vim`, sourced on
first call; a `#`-function defined from another path is **E746**, so
validate libraries by calling through the runtimepath (§28), never
sourcing from a scratch path. Guards (`exists('g:loaded_figment') |
finish`) in `plugin/` only; early `finish` in autoload breaks
reload. `scriptencoding utf-8` before the first non-ASCII literal.
Order: header (target/interface/effects), guard/`vim9script`, `s:`
constants, private helpers then public interface, commands/mappings
last (`plugin/`). Plus `doc/*.txt`, `test/` (tree in Detail Files).

## 4. Assertions

1. **`abort`** on every function: first error stops it rather than
   computing on a false world. Omitting it claims all errors benign;
   reviewers make that claim defended.
2. **Boundary validation**: command/mapping/other-plugin arguments
   type- and range-checked, rejected by namespaced `throw`
   (`'figment: lines must be a List'`) or `echomsg` + early return —
   one style per plugin, in its header. Exact type checks
   (`type(x) !=# v:t_list`, §26), never coercion-assisted guessing.
3. **`assert_*`** appends to `v:errors`: test files only (§28).
4. Vim9 `def` types cover part of this; ranges/shapes stay explicit.

Never mutate to "fix" input: silent clamping is a default pretending
to be a contract (§8).

## 5. Bound Everything

Editor is unbounded (a 2 GB log is a buffer); bring named `s:` bounds
with units: lines scanned (`s:MAX_LINES_SCANNED = 10000`), items
collected (quickfix/matches, 1000), `system()`/`readfile()` bytes
(`len()` before use), timer/autocmd re-entry (in-flight flag), jobs
(one named slot per task). A bound reached is reported or designed:
contract states truncation; invisible truncation is named in the
header and the return carries count/flag. Partial never looks whole.

## 6. Control Flow

Early returns for degenerate cases; main path at one indent level.
`for` over collections; `while` counter tied to a §5 bound, with an
iteration deadline when waiting on external state (the UI thread
spins). Flow existing only inside an `execute` string is
unreviewable — direct calls, `call()`/Funcref, `function()` (§18).
Mappings/commands thin: parse, one function call, end (mapping-string
logic is test-unreachable, §28). `finish` only near the top.

## 7. Errors

Uncaught + `abort` unwinds loud and located (`:messages`) — the
default channel. `try/catch` only for interpretable errors (missing
optional file, absent pattern as value), patterns naming the family
(`catch /^Vim\%((\a\+)\)\=:E484/`). Bare `catch` swallows the user's
interrupt and the plugin's bugs: forbidden. Recovery/`finally`
restores options, cursor, registers touched on the failed path.
Report once at the command layer (`echohl ErrorMsg` interactively);
libraries `throw`, interfaces report. `silent!` only for a named
meaningless class (comment it, e.g. probing an optional mapping);
around real work it is the loudest anti-pattern in the file.

## 8. Absence and Defaults

Three distinct absences: nonexistent (`exists('g:x') == 0`), empty
(`empty(x)`: true for `0`, `''`, `[]`, `{}`, Vim 9 `v:null`/`v:none`
contexts), option-at-default. `empty()` as universal "missing"
rejects legitimate `0`/`''`. Config read in one place only —
`get(g:, 'figment_timeout_ms', 5000)` — unit in the name, documented
in help; six readers = six drifting defaults. Optional arguments
(`a:0`/`get(a:, ...)`; Vim9 defaulted parameters) validated like any
input. Needing `&magic` off / `&cpoptions` whole: set locally
(§11, §17) or write setting-independent expressions (§26); never
lean on the user's setting as contract.

## 9. Numbers, Strings, Coercion

Legacy coerces silently: string arithmetic takes the longest numeric
prefix (`'12abc' + 0 == 12`, `'abc' + 0 == 0`). Validate numeric
input (§4), never parse by `+0`; an unvalidated "number" in
`execute` is a string in a number's coat (§18). `.` concatenation
coerces numbers; `printf()` states intended types. Float printing is
locale-sensitive in places; money/exact decimals are strings or
integer minor units. Integers signed 64-bit in Vim 9 (32-bit old
Vim — hence §2 versions); write bit ops/counters to the 64-bit
contract.

## 10. Collections

Lists: 0-indexed; `add()`/`extend()`/`insert()` mutation is an
ownership statement (§11) — mutating an argument's list is declared,
default is building new. Dicts: string keys (numbers stringified;
numeric keys = a list gone wrong), `.key` literal / `[expr]`
computed, `has_key()` probe not exception fishing. `is`/`isnot` =
identity, `==#` = contents; equal-but-distinct lists are `==#`, not
`is` — a real bug class. Dict order unspecified: `sort(keys(d))`
before display/serialisation, always (§17). `deepcopy()` where
sharing aliases mutable state across an interface; shallow `copy()`
is a documented decision. `map()`/`filter()`/`sort()`/`reduce()` (where provided):
plain `for` when the body has effects or mutates the iterated list.

## 11. State and Mutation

State has owners. Changing current window/buffer: restore it, or the
name says it navigates. `winsaveview()`/`winrestview()` bracket
view-sensitive work; save `getcurpos()` before helper jumps. Options
local (`setlocal`/save-restore) for exactly the work needing it;
`cpoptions` idiom (`let s:save_cpo = &cpo | set cpo&vim | … |
let &cpo = s:save_cpo`) wraps `plugin/` files using continuations. Don't clobber unnamed register
or marks as a side effect; if the feature must (yank-shaped), that
is the interface, stated in the header. Globals: `g:loaded_*` +
documented config only; invented cross-plugin `g:` = declared
dependency (§25). Persistent `s:` = named cache/session, invalidated
by a named event (`BufEnter`, config change), never silent growth.

## 12. Functions

Legacy header comment declares argument/return shapes and effects
(§1); Vim9 signature does — its main argument. ~70 lines; split
longer at validate/compute/present seams into `s:` helpers. One
return shape: List-or-`-1` makes callers type-switch; `throw` (§7)
or a shaped Dictionary, uniform per plugin. `range` functions
declare it, use `a:firstline`/`a:lastline`, test empty-adjacent and
buffer-sized ranges, never read `line('.')` (hidden state).
Stored Funcrefs/lambdas (`{x -> ...}`, legacy 8+/Vim9 closures) name
their signature where stored. Varargs
(`...`, `a:0`, `a:000`) for genuine variadics only, each validated.

## 13. Scope

Explicit prefixes everywhere: `l:` local (default, written); `a:`
argument (copy before mutating); `s:` script-private; `g:` documented
interface only; `b:`/`w:`/`t:` die with buffer/window/tab — preferred
over `g:` for per-view data; `v:` Vim-owned, written only where
defined writable. Unprefixed in a function reads a global if no local
exists — the trap vint's implicit-scope policy flags (§28). Vim9:
block-scoped, declaration required (`var`/`final`/`const`),
undeclared assignment errors — the largest dialect delta. Autoload
prefix = path (§3); renaming moves the file or breaks the contract.

## 14. Resource Lifetime

Autocmds inside an `augroup` cleared (`autocmd!`) at its start:
re-sourcing replaces, never duplicates; outside a group is a leak
with a trigger. Buffer-local autocmds die with the buffer; global
ones guard re-definition (`exists('#Group#Event')`/flag). Jobs/timers:
handle in one `s:` slot, stopped before replacement
(`job_stop()`/`timer_stop()`), callbacks re-validate their world
(`bufexists()`, `win_id2win()`, §21). Channels follow their job.
`VimLeavePre` cleanup (temp files, jobs) by their creator (§19).

## 15. Memory

A list of every line duplicates the buffer: §5's line bound is the
memory bound. `getline(a, b)` in bounded slices, not whole-buffer
materialisation; no `s:` buffer copies without an invalidation event
(§11); size-check `system()` output before splitting (§20).

## 16. Performance

Startup tax is daily: `plugin/` minimum (§3), rest autoload (first
use), `ftplugin` (per filetype), command implementation (invoked).
Measure with `--startuptime`/`:profile` — claims without them are
guesses; state a startup budget in the README, verify on the target
machine class. Hot paths (completion, statusline, `CursorMoved`):
little allocation, bounded scans (§5), cache with named invalidation
(§11). Regexes compile per use: build a loop's pattern once outside
it where possible; never from unvalidated user text unescaped (§18).

## 17. Determinism

Same behaviour in every user's editor; neutralise ambient variables.
`'ignorecase'`: `==#`/`==?` (§26), `\c`/`\C` where case is meaning.
`'magic'`/`'cpoptions'`/`'iskeyword'`: `\m`/`\M` explicit or `\v`
with its discipline; explicit patterns over `\<...\>` where keywords
matter. Locale: output sorts state collation (`sort(..., 'i')` is a
decision); byte-order sorts use numeric/`uniq` deliberately.
Encoding explicit at read boundaries (`iconv`);
`scriptencoding` covers source (§3). Sort dict keys (§10); rely on
`glob()` sortedness only where sorted is the contract.

## 18. Security

**`execute` is eval**: strings built from user text/buffer content/
filenames without `fnameescape()`/`shellescape()` are injection into
the user's editor; prefer direct API (`writefile`, `setline`,
`bufload`) over Ex commands. **`system()` string form** is shell:
List form (`system(['git', 'status'])`) default, string only behind
per-argument `shellescape()`. **Modelines/file content are hostile**:
validate embedded directives acted on; `'modelineexpr'` off.
**Loading is execution**: review `runtime!`/package paths like
imports (§25); never source a path from buffer content/config
unvalidated. Executing options (`'foldexpr'`, `'formatexpr'`,
`'makeprg'`, `'shell'`) set only to plugin-constructed values, never
project-file values — a repo is not consent to run its code (estate
project-local loaders are opt-in per project for this reason).

## 19. Filesystem

`readfile()` size-checked (§5, §15); missing file is named
(`filereadable()`/§7 E484), not empty-list-as-content. `writefile()`
whole-file; partial updates to a possibly-edited file via buffer API
(undo/`'modified'`/view stay coherent). `tempname()` temps deleted
by creator (§14). Never defeat `'backup'`/`'writebackup'`/swap by
writing behind the buffer to its own file. Validate config paths
(`expand()` checked, `fnamemodify()` deliberate); traversal is §18 in
§19's clothes.

## 20. Processes

`system()`/`systemlist()` synchronous — editor waits. Noticeable
duration ⇒ job (§21); interactive ⇒ never `system()`. List argv,
`v:shell_error` checked, output bounded (§5), UTF-8 only where the
tool promises it. `job_start()` options (callbacks, in_io, cwd, env)
explicit per job; inherited cwd is a works-on-my-machine bug. Exit
callback reconciles what was actually produced; status alone doesn't
prove intent matched.

## 21. Concurrency

Single-threaded: interleaving at callback boundaries. Every callback
(job/timer/channel) **re-validates its world** — buffer numbers are
reused, windows close, user moved; acting on a stale number writes
the wrong file's view. Capture identity (name + `b:changedtick`),
check `bufexists()`/`bufnr()`, not position. Timers one-shot or
repeating with §5 re-entry guard; throwing repeating callbacks catch
named errors (§7) or disarm — never die silently armed. Job chunks
accumulate bounded (§5), parse at exit/record boundary, never
partial lines. Callback-vs-user-edit ordering is not guaranteed.
Callback buffer writes pass identity check and use
`setbufline()`/append without moving the user's cursor (§11).

## 22. Naming

Autoload dirs `snake_case`, leaf `PascalCase`
(`figment#words#Count`), uniform per plugin; helpers `s:PascalCase`;
commands plugin-prefixed (`:FigmentCount`). Scope always (§13);
constants `s:UPPER_SNAKE` with units (`s:MAX_LINES_SCANNED`,
`s:TIMEOUT_MS`); loop temporaries scoped (`l:line`). Booleans as
assertions (`l:is_sorted`); config names mirror help spellings. No
Hungarian types except where dynamism hides shape — headers carry
shapes (§12), names meaning.

## 23. Formatting

No Diver formatter (§2): this section + editor machinery is the
format. Two-space indent (match a file's four); continuations align
under opener, leading `\`, `cpoptions` defended (§11). One statement
per line; `if ... | ... | endif` for guards/trivial only. `gg=G`
(runtime indent) is the mechanical check: re-indent differing from
written form fails review until understood. Single-quoted strings
unless escapes/interpolation needed (`"\<CR>"`, `"\n"`) — vint agrees,
exception visible. No trailing whitespace; final newline;
`scriptencoding` first where required (§3).

## 24. Comments and Documentation

Comments: **why and which quirk** — version floor, option defended,
historical behaviour. Cite `:help` by tag
(`:help internal-variables`). Public
function header (purpose/shapes/effects, §12) is legacy's only
contract surface. Help file (`doc/*.txt`, vimdoc guide governs) is
part of the deliverable; no help entry ⇒ command doesn't exist for
users. TODOs name owner + closing condition or are deleted in review.

## 25. Dependencies

Declare another plugin by interface used (README) and `exists()`
probe at optional use: absence degrades the feature, not the editor.
Runtime files (syntax/indent/ftplugin) keep their contracts
(`b:did_ftplugin`, `cpo`): guide governs style, runtime shape.
Version floors probed (`has('patch-...')`, `exists('*func')`,
`has('nvim-0.10')`), degraded behaviour written down (§2). Vendored
code is owned: attributed, same lints, README-listed; gate-exempt
vendored file = known-risk entry, not silent.

## 26. Language-Specific Engineering

- **`==` two traps**: `'ignorecase'`-subject on strings; mixed
  operands coerce (`'abc' == 0`). Strings: `==#`/`!=#`, or `==?`
  deliberately; identity/exact type: `is`/`isnot`; bare `==` on
  strings never (vint robust-operator, §28).
- **`empty()` ≠ null check** (§8): `empty('0')` false; `empty(0)`,
  `empty('')` true.
- **Parsing numbers**: `str2nr()` explicit base; `str2float()` whole
  string validated; `+0` never (§9). Prefix parsing used, not
  inherited by accident.
- **Varargs**: `a:1` errors absent, presence is `a:0`; dynamic
  `a:{name}` is `execute` by another route (§18) — pass a Dictionary.
- **`range` cursor**: Vim places it; helpers moving it restore (§11).
- **`<SID>`/`<Plug>`**: script-local calls from mappings via `<SID>`
  or `<Plug>` public handle; defaults offered, users remap, never
  forced.
- **Keywords in full**: `func`/`endf` legal, unreadable (vint flags).
- **Vim9 deltas**: typed `def` compile-checks §4's manual work,
  `final` constants, block scope ends `l:` discipline, `==` always
  case-sensitive, no implicit number coercion. Cost: §2, no Neovim.

## 27. Arch Linux Development

Verified 2026-10-17 (detail in Detail Files): Vim 9.2.1178, Neovim
nightly 0.13.0, `vint` 0.3.21, `vim-language-server`. Load gate:
`vim -Nu NONE -n -es -c 'source file.vim' -c 'qa!'`, exit status the
signal. `-u NONE` verdict is about the file, not user config — and
passing there doesn't prove real-config behaviour (§17). Neovim:
`nvim --headless -u NONE`; real-config loading is a separate later
file-by-file check.

## 28. Testing

Headless, in `test/`:

1. **Load gate**: every shipped `.vim` in Vim, plus Neovim for legacy
   targets. `plugin/` sourced (§27); `autoload/` called via
   runtimepath (scratch-path sourcing is E746, §3). Exit status is
   the assertion; needing plugin-manager state fails on purpose.
2. **Lint gate**: `vint --enable-neovim` exits 0; `.vintrc.yaml` in
   repo, policy deltas commented — disabled policy = recorded call.
3. **Behaviour tests**: Vim harness (`assert_*`, `v:errors` out,
   `cquit` on failure; example in Detail Files). Half validation
   (empty input, the bound), half adversarial (String for List,
   bound+1, lying Dictionary) asserting the *designed* failure.
   `vader.vim`/`vim-themis` only by recorded decision (§25).

## 29. Review Checklist

- [ ] Dialect/target declared; never mixed (§2). `plugin/` thin;
  autoload paths match prefixes (§3).
- [ ] `abort` + boundary validation (§4); bounds named/enforced (§5).
- [ ] No bare `==` on strings; `is` for identity (§26); scopes
  explicit, globals = documented interface (§13).
- [ ] Options/registers/view restored on all paths (§11); autocmds
  grouped/cleared, jobs/timers owned/stopped (§14).
- [ ] `system()` List-form; `execute` unescaped-data-free (§18, §20).
- [ ] `vint` + load gate green; tests half adversarial (§28).

## 30. Anti-Patterns

Option-dependent plugin (§17) · `execute` string-building (§18) ·
working `plugin/` (§3, §16) · bare `catch` + silent continue (§7) ·
unrestored register/option on error path (§11) · logic in mappings
(§6) · assuming Neovim loads Vim9 (§2) · `g:` junk drawer (§11, §22).

## 31. Reference Module

In `REFERENCE_MODULE.md`: bounded word counting (`figment`, legacy)
with extraction contract. Shows §1/§3 header, §4 `abort`+`throw`, §5
bound, §13 scopes, §26 comparisons, §28-testable purity.

## 32. Repository Layout

`plugin/` entry, `autoload/` library, `doc/` help, `test/` harness,
`.vintrc.yaml`, `README.md` — tree in `REFERENCE_MODULE.md`.

## 33. Sources

Family guides: structure/priorities. Rules: Vim semantics + probe
evidence. Conceptual source: TigerBeetle Tiger Style; language
source: `:help`. [V1]–[V5] (2026-10-17) in Detail Files.
Limits/naming/example are guide policy, not Vim mandates.

**Final rule:** header + one reading tells a reviewer which editors
load it, what it touches, its bounds, and how failures surface.

## Detail Files

- `references/TOOLCHAIN_PROBES_AND_SOURCES.md` — probe table, Diver
  toolchain, Arch versions/commands, sources [V1]–[V5]. Open with
  `muse.read` to verify dialect/toolchain claims or cite sources.
- `references/REFERENCE_MODULE.md` — `figment#words#Count` module +
  extraction contract, §28 harness, repo tree. Open with `muse.read`
  to validate/copy the example or lay out a repo.
