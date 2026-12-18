<!-- TIGER_STYLE_ELIXIR.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Elixir

> **Safety first. Performance second. Developer experience third.**

Guide v1.0 · Elixir 1.20 / Erlang/OTP 29 (reference 1.20.4/OTP 29) ·
98-column lines (`mix format` default) · 70-line ordinary-function review
threshold · Arch Linux emphasis, portable core, explicit OS adapters.
Independent adaptation of TigerBeetle Tiger Style + supplied Tiger Style
for Lua v1.0, not an official TigerBeetle standard. Provenance, toolchain
catalogue, sources: Detail Files.

## 1. Contract

Hierarchy: (1) correctness, invariants, bounds, authority boundaries;
(2) predictable resources, optimize measured costs; (3) readable,
reviewable, testable. Reveal permitted inputs, failure outcomes, maximum
work, mutable state, resource owners, success postconditions. A compiler
check is evidence, not a trust boundary. **MUST** = safety requirement;
**SHOULD** = default, changeable with documented reason. Language facts ≠
project policy; 70 lines/98 columns are review aids — never damage
formatter output for a metric.

Each public operation: **input → validation → bounded computation →
validated change → commit → cleanup**, stating whether failure leaves
state unchanged, partial, or needing recovery. OTP does not exempt this:
a restarted process with half-written state has a named recovery story.

## 2. Language and Runtime

Declare Elixir/OTP in `mix.exs` (`elixir:`) and version-sensitive module
docs; check the compatibility table before assuming a feature on either
side. Functional/immutable on the BEAM: lightweight processes, isolated
heaps, message passing, preemptive scheduling, no shared mutable memory
(ETS/ports excepted, §15/§21). Pattern matching validates/dispatches;
guards are restricted, side-effect-free. Strings are UTF-8 binaries;
charlists (`~c"abc"`) are integer lists at Erlang boundaries. Integers:
arbitrary precision; floats IEEE doubles (§9). Atoms interned, **never
garbage-collected**, limit default 1,048,576 — exhaustion kills the VM
(§18). `mix` builds/tasks, `mix format` formats, ExUnit tests.

Toolchain (catalogue in Detail Files): ElixirLS for LSP/DAP (0.30.0 on
reference machine; WhatsApp EDB documented alternative debugger);
`mix format` via project `.formatter.exs`; Credo a *project dependency*
run `mix credo`, no standalone binary. A missing tool is a missing gate.

## 3. File and Module Layout

One file/principal module, named alike (`lib/bounded_total.ex` ↔
`BoundedTotal`); tests mirror in `test/*_test.exs`. Module order:
`@moduledoc`, `@behaviour`/imports, `@type`s, bound attributes (§5),
public `@doc`/`@spec` functions, private helpers. GenServer: client API,
`start_link/1`, callbacks in order (`init`, `handle_call`, `handle_cast`,
`handle_info`, `terminate`). `.exs` = tooling/tests; production compiles
from `.ex` under Mix; a script gaining a second caller becomes a Mix
project. `lib/<app>/` domain, `lib/<app>.ex` facade, `application.ex`
only the supervision root (§31).

## 4. Assertions and Contracts

- External preconditions: matches/guards failing into `{:error, reason}`.
  Expected bad input is data and returns (§7).
- Invariants: matches that cannot silently pass (`{:ok, v} = File.read(p)`
  when pre-validated) or precise raises. `MatchError` carries the actual
  value — prefer it over `if` + default.
- Postconditions verified before success: `{:ok, path}` means stat'ed/read
  back as promised. "No exception" is not a postcondition.
- `assert` is test-only; production preconditions are real control flow.

## 5. Bound Everything

Module attributes, named with units, beside governed code: items
`@item_count_max` (`Enum` walks an unbounded producer whole), bytes
`@payload_bytes_max` (`byte_size/1` before decoding), integer magnitude
`@integer_bits_max` (bignums grow, §9), mailbox discipline (a queue is
memory others fill), explicit `timeout_ms` (`GenServer.call/3` defaults
5,000 ms), retries `@retry_attempts_max` + deadline/backoff, idempotent
only, spawns pooled (`Task.async` per item is a fork bomb).

Bound at the producer (`Enum.take(100)` after a full read bounds only the
return); check before work, budget overflow before addition
(`value > total_max - total`, §32). Unbounded sources stream:
`Stream.take/2`, `chunk_every/2` — bound in-pipeline, enforced as data flows.

## 6. Control Flow

Match first: heads with patterns/guards, specific→general; unreachable-
clause warnings stay meaningful at zero warnings. `with` chains fallible
happy paths, `else` enumerating actual failure shapes. `case`/`cond`/`if`
for shapes/boolean ladders/one boolean; nesting >2 levels extracts a
function. Tail-recursive accumulators (stream-shaped) or `Enum`/`Stream`
(collection-shaped); non-tail recursion over input data = unbounded stack.
`for` builds collections (`:into`/`:uniq` named); side effects in
`Enum.each`.

## 7. Error Handling

Expected failure is a value: `{:error, reason}` — atom from a named set or
context struct, listed in `@spec` (§12); unlisted = bug in code or spec.
Unexpected failure crashes: precise raises (`ArgumentError`,
`defexception`) or failed match; supervised crashes are §31, request-path
crashes are availability bugs. Bang (`File.read!/1`) = crash on failure,
non-bang = tuples; never both for one input class. `try/rescue` only at
interop boundaries; rescue-returning-fallback makes defects silent wrong
data (§30). Wrap context once where it exists:
`{:error, {:read_failed, path, reason}}`.

## 8. Absence, False, Defaults

Only `false`/`nil` falsy; `0`, `""`, `[]` truthy — empty≠absent.
Absent key (`Map.fetch/2` → `:error`) ≠ present-`nil` (`{:ok, nil}`);
where it matters (config, partial updates) `fetch` only, `Map.get/3`
defaults erase it. Struct defaults are type contract; `@enforce_keys`
for non-defaultable fields. `\\` defaults generate clauses — genuine
optionals only, no arity salad. `nil`-yielding stages are `case`d, never
wished through.

## 9. Numbers and Units

Bignums never overflow, they grow: magnitude bounds are size bounds
(`@integer_bits_max`, `:erlang.external_size/1`/digit counts). Floats:
`0.1+0.2 != 0.3`; money = integer minor units or `Decimal` (deliberate
Hex dep, not stdlib). `/` always floats; `div/rem` truncate toward zero
(`rem(-5,3) == -2`) — document signs. Units in names (`timeout_ms`,
`size_bytes`, `rate_per_second`); `System.monotonic_time/1` + explicit
unit for deadlines, wall clock for display only.

## 10. Collections

By access pattern: **lists** linked — prepend O(1), append/`length/1`
O(n), prepend+reverse once, `++` in loops quadratic; **tuples** small
fixed shapes (>~4/named access → map/struct); **maps** keyed, iteration
order implementation detail (§17), representations not contract;
**structs** field contract validated at construction (`new/1` tuples —
literals accept anything); **keyword lists** ordered/duplicates — options,
not unique-keyed data; **binaries** protocol-matched
(`<<length::32, payload::binary-size(length), _::binary>>`), sizes checked
against `@payload_bytes_max` before trusting; **ranges/MapSet** over
`in`-list scans.

## 11. State and Mutation

Values don't mutate; processes hold state, variables rebind. Pure
functions dominate; a process *owns* something (resource, serialisation,
cache), stated in `@moduledoc`. GenServer state: named shape, `init/1`
from validated args, changed only in callbacks. Directly shared mutable
state = ETS, deliberate with written concurrency story (§21), never a
global substitute. Rebinding fine; `^` pin = match existing vs rebind —
pin when comparing (§26). Agent callbacks containing decisions = an
unadmitted GenServer.

## 12. Function Design

Public: `@doc` (§1 contract) + `@spec` with real types and full error set;
`term()` everywhere says nothing. ≤~70 lines. Pipes transform one value
linearly; kind-changing three times = `with`. Subject first, options last
(keyword, keys documented, unknown-key policy stated). `defp` truly
private; shared helpers move to a shared module, never `@doc false` public.

## 13. Scope

Lexical per-function; `if`/`case`-bound variables used after trigger
unsafe-variable warnings — zero warnings enforces it. Attributes are
compile-time constants set once; runtime config from `Application` env or
arguments. `import` only bare-called modules; `alias`/`require` for
namespacing/macros; importing a large module into a small file is a
finding. Process dictionary banned outside documented framework internals.

## 14. Resource Lifetime

Owner = a process; VM closes its files/sockets/ports on death, but orderly
paths still `close` — "dies eventually" is not a flush. Prefer
`File.open/2` function form (scoped handle); open/close triples get
`try/after`. Ports: one owner, `:exit_status`, bounded drained output
(§20). Connections belong to supervised pools (DBConnection-style);
checkout/checkin is the lifetime.

## 15. Memory

Per-process heaps + shared binaries; §5 bounds are the memory contract.
Binaries >64 bytes reference-counted/shared; a retained sub-binary pins
the whole allocation — `:binary.copy/1` where the slice's lifetime starts,
comment why. Immutable data shared within a node; large terms to
ports/across nodes serialise. ETS: outside heaps, no per-entry GC,
outlives owner absent `:heir`/ownership — deliberate, named reaper.

## 16. Performance

Costs: large-term message copying, list appends, `<>` in loops (accumulate
iodata, flatten once), unpooled process-per-item (§5). Return iodata, let
sinks (`IO`, `:gen_tcp`) flatten. `Enum` eager / `Stream` lazy-fused:
big inputs stream with §5 bounds inside; eager only if provably bounded.
Measure `:timer.tc`/Benchee (dev dep) on realistic data; reductions and
process counts explain BEAM performance, not folklore.

## 17. Determinism

Map iteration order is **not contractual** (small: term order today;
large: hash order). Serialisation/hashing/byte-compare sort explicitly —
never ship iteration order. Message order guaranteed only per process
pair; cross-sender is a race — tests synchronise with replies. `:rand`
per-process seeded: pass seed/value in; `Enum.random/1` over map order is
two nondeterminisms. Inject `now`; clocks at boundaries (§9).

## 18. Security

**Atom exhaustion:** `String.to_atom/1`, `List.to_atom/1`,
`binary_to_term/1` on atom-bearing data mint atoms against the ≈1M table
— hard DoS. Use `to_existing_atom/1`+rescue or a string→atom allowlist.
**Eval:** `Code.eval_string/1`, evaluated `string_to_quoted`, `EEx` from
input = RCE, forbidden on untrusted text. **`binary_to_term`:** even
`:safe` allocates from wire format; unsafe makes atoms/funs — untrusted
bytes get JSON/hand-validated binary match (§10). Charlist/command edges
validate (§2); shells take argument lists (§20). Secrets in runtime
config only — never source or compile-time env in committed beams.

## 19. Filesystem

Input paths: `Path.join/2`, expand, stay under intended root
(`Path.safe_relative/1`) before `File` calls; `../` is traversal. Writes
consumers depend on: sibling temp + `File.rename/2` (atomic commit);
direct final-path write tears under crash. Resolve symlinks
(`File.read_link`) when the root boundary matters. Secret files: explicit
modes (`0o600` via `File.chmod`); umask is not policy.

## 20. External Programs

`System.cmd/3` or port `{:spawn_executable, path}` with explicit
**argument list** — no shell, no quoting host. `:os.cmd/1` banned for
data-built strings. `System.cmd` collects all stdout: unbounded producers
get a draining port owner or `File` redirection (§14). Capture and branch
on `{output, status}`; ports request `:exit_status` in the owner. Caller
owns timeouts: supervised task + deadline (§21).

## 21. Concurrency

`Task.async/1` **links** — crashing task takes caller; right for
request-scoped parallelism, else `Task.Supervisor` named children.
`Task.await/2` explicit timeout; `:infinity` defended in review. Messages
copy terms (large binaries excepted, §15) — huge per-request terms are a
copying budget. `call` = backpressure; `cast` fire-and-forget = unbounded
mailbox (§5), admitted via bounded front (queue/rate limiter/pool). ETS
`:protected` default; `:public` only when write concurrency is the point.

## 22. Naming

Modules `PascalCase`, functions/variables/atoms `snake_case`, `is_` guards,
`?` predicates, files snake_case matching module. Units at boundaries:
`timeout_ms` never `timeout`. Failure mode in name: `fetch_` tuples,
`get_` value-or-default/nil (policy stated), `!` raises. Registered names
are API: `__MODULE__`-relative in libraries, one registry decision per
app, never runtime-minted atoms (§18).

## 23. Formatting

`mix format`, configured only by `.formatter.exs` (`line_length` ≠98 is a
documented project decision); `--check-formatted` is the gate. Formatter
breaks pipes/specs; settle arguments by reshaping code. No hand-alignment
— next format deletes it, diff noise hides changes.

## 24. Documentation

`@moduledoc` = contract: responsibility, shape, bounds, failure behaviour,
supervision role — "handles stuff" is missing. `@doc` every public
function, executable `## Examples` as doctests (§28). Comments explain why
(forced conversion, bound provenance, surprising OTP), never narrate.
`@typedoc` non-obvious types; `t()` in home module.

## 25. Dependencies

`mix.exs` requirements pinned by committed/reviewed `mix.lock`; know
`mix deps` tree. Trust decision each: stdlib first (`Enum`, `Stream`,
`Task`, `:crypto`, `:ets`), OTP, then maintained Hex with load-bearing
source read; a dep for five lines is negative value. Overrides/git/path
deps comment reason + exit to a release. `mix hex.audit` for
advisories/retirements; upgrades deliberate, suite run (§28).

## 26. Language Traps

- **Pin:** bare match variables rebind, `^` compares — `{:ok, ^expected}`
  asserts, `{:ok, expected}` binds anything (§11).
- **Charlists:** `to_charlist/1` at boundary; Erlang "strings" are
  codepoints; convert via `IO.iodata_to_binary/1`/`List.to_string/1` at a
  named point.
- **`==` vs `===`:** `1 == 1.0`, `===` kind-strict; choose at boundaries,
  `is_integer` guards (§32) moot it.
- **Term order:** number < atom < reference < function < port < pid <
  tuple < map < list < binary — cross-shape `<`/`>` that "works" is a
  landmine; validate shapes first.
- **Pipes** insert first argument: subject-first design (§12), plain calls
  over anonymous shims.
- **Macros last:** hide flow from readers/tooling; survivors need expansion
  tests + `@moduledoc` defence. `use` injects code — libraries document
  it, applications read the injected surface once.

## 27. Arch Linux

Official repos: verified reference machine 2026-10-17, `elixir 1.20.4-1`
(OTP 29), `elixir-ls 0.30.0-1`, `/usr/bin` binaries. Credo: no package,
not a binary — `mix.exs` dep `only: [:dev, :test], runtime: false`,
version read from its Hex page when adding. Install/bare-module commands:
Detail Files.

## 28. Testing

ExUnit ~50/50: **validation** — accepted shapes, exact bounds
(items == max, total == max pass), empty, §4 postconditions;
**adversarial** — one past each bound, wrong shapes (`true`/`1.5`/string
for list; `is_integer(true)` false), keyword-for-map, invalid UTF-8,
mailbox flood. Improper lists outside §32 contract. `async: false` with
shared state (ETS/names/env), `true` earned by isolation. Doctests run
`@doc` examples. StreamData property tests fit invariants, a §25 decision.
Gates in order: format check, `compile --warnings-as-errors`, `mix test`,
`mix credo` where carried. A standing warning redefines the gate downward.

## 29. Review Checklist

- [ ] Moduledoc contract: shapes, bounds, failures, supervision (§24)
- [ ] Boundary input → `{:error, _}` by match/guard (§4, §7)
- [ ] Bounds at producers; totals checked pre-addition (§5)
- [ ] Bang/non-bang honesty (§7); no atoms/code/terms from untrusted data (§18)
- [ ] Single ownership, named state, supervisor + restart stated (§31)
- [ ] Map order never feeds output (§17); specs list errors, units in names
- [ ] Format/compile/test/Credo gates green (§28)

## 30. Anti-Patterns

Rescue-and-default (§7) · `String.to_atom` on input (§18) · god GenServer
(§31) · cast storms (§5) · `++` loops (§10) · map-order output (§17) ·
`nil` junk drawer (§8) · compile-time runtime config/secrets (§18).

## 31. OTP and Let-It-Crash

A process is an ownership boundary (§14); spawning to "make it async"
without ownership makes an orphan. Supervision is the failure contract:
strategy (`:one_for_one`/`:one_for_all`/`:rest_for_one`) and restart
intensity chosen/stated at the tree, not inherited blindly. Restart
rebuilds state from `init/1` at cost; unrebuildable state lives
restartable (ETS+heir, database) by design. **Let it crash, scoped:**
invariant violation inside a supervised process crashes to a known state
instead of coding around corruption — never skipping boundary validation,
swallowing expected errors, or unsupervised silent feature removal.
Links/monitors are commitments (`Task.async` links, `Process.monitor`
observes); draw link graphs in moduledocs. Registered names make
singletons; a taken-name crash is loud and correct.

## 32. Reference Module

Bounded total: ≤**1,024** non-negative integers, max total **1,000,000**;
count first, in order, first error returned, overflow checked
`value > total_max - total` pre-addition; input unmodified, no partial
result, improper lists excluded; O(n), constant auxiliary state.
`verify/0`: 4 validation + 8 adversarial match-enforced cases. Full code
+ run command in Detail Files — a small contracts reference, not the
file/process/OTP policies above.

## 33. Sources

Lua v1.0 supplied structure/priorities; TigerBeetle Tiger Style primary
concept. Limits, naming, 70-line threshold, example API are this guide's
policy, not language mandates. Full list/dates: Detail Files.

**Final rule:** a reviewer should be able to identify the program's limits,
invariants, state transitions, resource owners, failure behavior, and
external capabilities without reverse-engineering hidden conventions.

## Detail Files

Beside this guide in `references/`; open with `muse.read`:

- `REFERENCE_MODULE.md` — full `BoundedTotal` code (§32),
  contract, case split, run command. Open with `muse.read` when
  implementing/checking the reference or needing a worked example.
- `SOURCES_AND_TOOLCHAIN.md` — Diver toolchain catalogue (§2),
  Arch install/bare-module loop (§27), full sources (§33) with links and
  dated verification. Open with `muse.read` for provenance, install/
  verification, or following a source.
