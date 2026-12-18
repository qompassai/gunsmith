<!-- TIGER_STYLE_RUBY.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Ruby

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.0. **Target:** Ruby 3.4 (house 3.4.10, Prism);
3.3 supported with notes. **Line width:** 100 columns, set explicitly
in `.rubocop.yml` (RuboCop default 120). **Method threshold:** 70
physical lines. **Platform:** Arch Linux; portable core, OS adapters.

## 1. The Tiger Style Contract

Independent adaptation of TigerBeetle's Tiger Style and Tiger Style
for Lua 1.0; not an official TigerBeetle standard. In order: (1) correctness,
invariants, bounds, authority; (2) predictable resources, measured costs;
(3) readable, reviewable, testable code. Reveal permitted inputs, failure
outcomes, maximum work, mutable state, owners, postconditions. A linter
pass is evidence, not a trust boundary — Ruby checks almost nothing at
load time. **MUST** = safety requirement; **SHOULD** = default changeable
with documented reason. The 70-line/100-column targets are review aids;
never damage formatter output for a metric. Each public operation:
**input → validation → bounded computation → validated change → commit →
cleanup**, stating whether failure leaves state unchanged, partial, or
requiring recovery.

## 2. Language and Runtime Assumptions

Declare interpreter, minimum minor, supported upper versions. Floor Ruby
3.4 (2024-12-25; house 3.4.10):

- **Prism** is the default parser; `--parser=parse.y` is a diagnosis
  escape hatch, never a build target.
- **`it`** is the implicit one-argument block parameter, like `_1` (§22).
- Mutating a literal without `frozen_string_literal` warns deprecated
  (`-W:deprecated`); §3's mandatory comment retires that class.
- **Modular GC** only when built `--with-modular-gc`; assume default GC
  unless the deployment record says otherwise.
- **Happy Eyeballs v2** (RFC 8305) in `Socket.tcp`/`TCPSocket.new` unless
  `fast_fallback: false`.
- **YJIT is a flag** (`--yjit`): code MUST be correct interpreter-only.

Toolchain: ruby-lsp, RuboCop, `ruby -c`, rdbg, scip-ruby (Diver-
catalogued). Missing tool = missing gate; see Detail Files.

## 3. File and Module Layout

`# frozen_string_literal: true`, blank line, `require` grouped stdlib /
gems / internal (alphabetical inside), constants and public API before
private helpers. Entry points: small file, one `main`-shaped call,
`if __FILE__ == $PROGRAM_NAME` guard. Loading MUST NOT start threads,
open sockets, read config, or call what it defines. One public
class/module per file, named after it (`bounded_sum.rb` → `BoundedSum`).

## 4. Assertions, Preconditions, Postconditions

No strippable assertion exists; every check runs in production. External
rejection raises `DomainError` in every run mode; invariants raise an
invariant-named class or plain `raise`. Never a private `assert`
differing test vs production. Small validators, precise postconditions
(`parse_port` → Integer 1..65_535 or raise), over check-here-use-
unchecked-elsewhere. `freeze`/`defined?`/`is_a?` are runtime facts, not
proofs: validate once at the boundary, not at every use.

## 5. Bound Everything

Bound separately: item count, item size, depth, cumulative bytes,
concurrent work, waiting work, elapsed time, retry amplification.
Examples (derive real limits from workload/deployment): 1 MiB input
before parsing; 1,024 items; depth 32; 8 active jobs; 64 `SizedQueue`
entries (backpressure, never silent drop); 3 attempts in one deadline;
256 KiB captured output per stream (stop, terminate or drain by policy).
Exhaustion rejects/returns a capacity or final classified failure before
allocation grows further.

Unbounded Ruby conveniences — bare `read`, `each_line` on untrusted
streams, `Dir.glob` on user paths, `JSON.parse` of arbitrary bodies —
each boundary names its byte budget and enforces it *before* the call
(`IO#read(length)`, counted loops, `String#bytesize`). Retries require
idempotence or an idempotency mechanism, one shared monotonic deadline
(`Process.clock_gettime`), bounded backoff, injected jitter.

## 6. Control Flow

Guard clauses/early returns for invalid cases; `each`/`times`/`while`
with stated bounds. Modifier `if`/`unless` only single-line guards.
`case`/`when` over `if/elsif` type-switches; `case`/`in` (§23) for shape,
always `else` raising — silent `nil` fall-through is §8's bug. Never
exceptions as loop control. `throw`/`catch`: documented non-local exits
inside one subsystem only.

## 7. Error Handling

`StandardError` is the rescueable layer; `Exception` also covers
`Interrupt`, `SignalException`, `SystemExit`, `NoMemoryError`,
`ScriptError` (`SyntaxError`, `LoadError`) — never a library's to catch.

- Rescue named classes. Bare `rescue` means `StandardError`; write it.
- NEVER `rescue Exception` (Ctrl-C/OOM/failed `require` become
  retryable-looking).
- Re-raise with context: `raise DomainError, "…"` in a rescue chains the
  original as `Exception#cause`; report via `cause`, never flatten.
- `ensure` cleans up every path (§13); `retry` only under §5, never first
  reaction to unknown failure. `raise`, not alias `fail`.
- Errors carry identifiers, never secrets or whole payloads (§16).

Boundary: unhandled `StandardError` + backtrace + nonzero exit is
legitimate; rescue-everything-exit-0 is not.

## 8. Absence, False, and Defaults

Only `nil`/`false` are falsy; `0`, `""`, `[]`, `"false"` are truthy.

- One `nil` meaning per interface: "no value", never error (raise) or
  not-yet-loaded (model the state).
- `value || default` is a defect when `false` is legitimate; use
  `value.nil? ? default : value` or `fetch`.
- `hash[key]` merges missing with present-nil. `fetch(key)` raises
  `KeyError`; `fetch(key, default)` is explicit. `fetch` at boundaries.
- Keywords: default (`limit: DEFAULT_LIMIT`), required (`limit:`),
  `**nil` = none accepted (3.4 also at call sites).
- `dig` nils at the first missing step, deferring shape errors to distant
  `NoMethodError`; only inside validated shapes (§10).

## 9. Numbers, Counts, and Units

`Integer` never overflows; hostile arithmetic is itself the DoS
(`10 ** 10 ** 8`). Validate magnitude/digit count before expensive
conversion. `Float` is IEEE 754; `"Infinity"`/`"NaN"` parse via
`Float()` — reject non-finite where bounds assume finite. `Integer()`/
`Float()` raise on malformed text; `to_i`/`to_f` coerce (`"abc".to_i ==
0`): raising forms at boundaries, coercing forms are findings. Money:
integer minor units or `BigDecimal` from strings, never Float or
`BigDecimal(1.5)`. `Rational` for exact ratios. Units in names
(`timeout_ms`, `size_bytes`, `deadline_monotonic_s`); monotonic clocks
for spans, `Time.now` only for human timestamps. Booleans are not
Integers — exact-class checks need no bool case (§26).

## 10. Collections and Data Shapes

- **Arrays** ordered/mutable/default. State `Enumerable` vs indexable
  Array; `each` over unbounded external input is an unbounded loop (§5).
- **Hashes** guarantee insertion order, not canonical order — sort at
  emission (§15). Symbol keys internal, string keys at JSON, never mixed.
- **Shapes** documented by class, `Data.define` (§23), or frozen
  constant, validated at boundaries. A bare hash through three layers is
  an unowned contract.
- **Set** is core in 3.4, no `require` (verified house toolchain). Array
  membership O(n) is a hot-path finding.
- Copy retained mutable input (§11); `dup`/`freeze` shallow; `Marshal`
  is not a casual deep-copy API (§16).

## 11. State and Mutation

Literals frozen by magic comment; all else mutable unless frozen, so
ownership is explicit: mutate argument (named/documented; bang only the
dangerous pair variant), return new, or borrow read-only. Constants are
references — freeze aggregates (`LIMITS = { … }.freeze`; shallow).
Globals at the process boundary only, never library config. Class-level
mutable state is shared (§19). Validate updates fully before mutating;
failure leaves old state intact.

## 12. Function Design and Scope

Keywords for options/policy (no trailing positional options hash in new
code); positionals for obvious subjects. One return shape: value or
raised domain error, never `false` beside a Hash. Separate parsing,
validation, computation, I/O. Module/class methods for pure work over a
stateless class. Block methods document yield count and block-return
meaning; `yield`/`block.call` consistent per file. Methods near/below 70
lines; RuboCop Metrics defaults (MethodLength Max 10) are stricter — set
`.rubocop.yml` to meant numbers.

Locals stay small-lived. `private` binds only explicit receivers; still the not-API marker
(placement via `Style/AccessModifierDeclarations`). No block-parameter
shadowing (`items.each { |items| … }`). Instance variables assigned in
`initialize`/documented lazy accessor, never first-touched elsewhere.
Module constants public unless `private_constant`.

## 13. Resource Lifetime

One owner per file/socket/lock, cleanup every path: block form
(`File.open(path) { |f| … }`) for lexical lifetimes, `close` in `ensure`
otherwise. `IO#close` errors are real; rescue-and-ignore is a finding
unless policy says why. No finalizers/GC timing for correctness.
`Tempfile.create` block owns deletion; paths kept past it dangle.

## 14. Memory, Allocation, Performance

Bound retention: cache capacity + eviction, output byte caps (§5), drop
references instead of `GC.start` in hot paths. Build strings with `<<`
buffers or `Array#join` over bounded fragments; interpolation allocates a
new string each time — profiler decides if it matters. `to_sym` on unbounded input
grows an attacker table despite symbol GC: allowlist, keep the string.
Same watch: `Hash` growth from untrusted keys.

Profile (`Benchmark.realtime`; `profile`/`stackprof` where deployed),
never guess. Costs: `method_missing`/`OpenStruct` hot paths, `+` in
loops, interpolated regexes rebuilt per call (use a `Regexp` constant),
`Struct`/`Data`/`Hash` confusion. YJIT rewards simple monomorphic code;
don't contort for it. Batch I/O within bounds (§5).

## 15. Determinism

Hash order is insertion order; persisted output sorts keys at emission.
`Dir.glob` sorts by default — sort anyway where order matters, visibly.
`Time`, randomness, `object_id`, address-bearing `inspect` never enter
stored output. Inject randomness (`SecureRandom` tokens,
`Random.new(seed)` tests). Persisted formats explicit, UTC (§9).

## 16. Security

- `Marshal.load` of untrusted bytes is code execution — forbidden.
  `YAML.safe_load` with explicit `permitted_classes`, `aliases: false`
  unless reviewed; never `YAML.load`. `JSON.parse` `create_additions`
  off for untrusted text.
- No `eval`, string `instance_eval`/`class_eval`, `send` with user names,
  `const_get` on untrusted text. `ERB` templates are code.
- Shell per §18; interpolated backticks/`%x[]` near input are findings.
- `Kernel#open` treats `|cmd`/URLs specially (open-uri): `URI.open` with
  scheme validation, redirects bounded/re-validated. Happy Eyeballs is
  transport, not trust (§2).
- Secrets never in argv (process lists), logs, errors, fixtures. Token
  comparison constant-time (`OpenSSL.fixed_length_secure_compare` after
  length check), not `==`.

## 17. Filesystem Safety

Normalization ≠ authorization. Reject embedded NUL (OS `ArgumentError`
is last defense, not the check). State absolute/relative, symlink,
file-type policy; `start_with?(root)` is not containment —
`File.expand_path` + separator-aware comparison minimum,
descriptor-relative under hostile concurrent change. Sensitive files
`File::CREAT | File::EXCL`, mode `0600`. Replacement: temp in destination
directory, flush/close checked, `File.rename`. Before `FileUtils.rm_rf`
on any computed path, assert resolved path inside the owned root.

## 18. Processes and Shells

Argv stops shell parsing, not option injection or untrusted programs.
`system("tool", arg)` never shells; `system("tool #{arg}")` always does
— single-string interpolated form forbidden. Trusted executables; `--`
where documented. Each child: explicit argv, built env hash, cwd,
deadline, output bounds (`Open3.capture3` is unbounded; untrusted
children get `Open3.popen3` bounded readers or a file policy). Timeout
owner terminates, escalates, reaps (`Process.wait`); distinguish exit,
signal, timeout, `Errno::ENOENT`. Nonempty stderr ≠ failure.

## 19. Concurrency: GVL, Threads, Ractors, Fibers

- **Threads** share memory. The GVL runs one thread's Ruby bytecode at a
  time, but C extensions release it and I/O blocks without it: no
  pure-Ruby CPU parallelism on threads, and the GVL is not
  synchronization — read-modify-write across a call, I/O, or C call can
  interleave. Shared state gets `Mutex`/`Queue`/`SizedQueue` (§5)
  regardless. Thread exceptions are silent unless
  `Thread#report_on_exception` is set or the value joined; set the
  policy at the boundary, always.
- **Ractors** are isolated: objects cross by copy or move, sharing only
  shareable values (deeply frozen constants, `Ractor.make_shareable`).
  Processes with cheap messaging: clear in/out contracts, bounded
  rendezvous (`Ractor.receive`/`yield`), no visibility of graphs built
  inside. Class instance variables/globals are per-Ractor or restricted;
  a design fighting that wants threads.
- **Fibers** are cooperative, per-thread: without a fiber scheduler
  (`Fiber.scheduler`, e.g. Async) a blocking call blocks the thread —
  fibers organize concurrency, not create it. State the scheduler
  assumption where fibers carry I/O; document `Fiber[]` storage (who
  sets, who reads, when it dies).
- **Processes** isolate untrusted/crashy work under §18.

Re-check state after any suspension point (queue pop, condition
variable, fiber resume). Long-running work carries a generation token;
stale results must not commit over newer state.

## 20. Naming, Formatting, Comments

`snake_case` methods/variables, `CamelCase` classes/modules,
`SCREAMING_SNAKE_CASE` constants (Ruby Style Guide). Predicates end `?`,
strict booleans where callers branch; dangerous pair variant `!`;
setters `=`. Units in names; collections plural, block element singular.
Don't shadow core methods (`class`, `method`, `hash`, `display`) with
locals. Files are the `snake_case` of their constant (§3).

2-space indentation, no tabs, one formatter per project. House RuboCop,
pinned in `.rubocop.yml`: `TargetRubyVersion: 3.4`, `Layout/LineLength:
100` set deliberately (factory 120 is not a decision). rubyfmt,
standardrb (fixed RuboCop configuration), cookstyle (Chef) are
alternatives — any one; two over one file does not satisfy this.
`Style/StringLiterals`: single quotes without interpolation (RuboCop's
default, verified 1.82). The frozen comment is contract, not taste.

Comments explain why: invariant, bound derivation, external fact.
RDoc/YARD on public API states inputs, raised errors, units, retained
references, side effects. Doc examples run without production
credentials/network or are marked integration. A comment contradicting
code is worse than none. Magic comments are
configuration reviewed as code; `# typed:` is Sorbet's, never decoration.

## 21. Dependencies

Gems execute at require time with full authority — supply-chain rules.
Bundler-pin (`Gemfile` + reviewed `Gemfile.lock`); no floating
`gem install` in production paths. Default vs bundled gems differ (3.3
`require` may need a 3.4 Gemfile line): declare non-stdlib-forever deps.
Native extensions are in-process C, bypassing GVL/memory/Ractor stories.
One analysis stack per project (RuboCop, or + Sorbet/Steep).
bundler-audit is a check, not proof. Pinning/update detail:
`toolchain-layout-sources.md` (Detail Files).

## 22. Language-Specific Traps

- `and`/`or`/`not` bind looser than assignment (`x = true and false`
  assigns `true`): symbolic operators in expressions, word forms only
  for established flow idioms, never mixed in one file.
- Method body is an implicit `begin` — don't nest both. Modifier rescue
  (`expr rescue nil`) swallows `StandardError` broadly: a finding.
- Lambdas check arity and return locally; procs don't and `return` exits
  the enclosing method. A stored callback's kind is contract.
- `it`/numbered parameters only where identity is obvious; a
  three-line block with `_2` is a naming failure.
- Literal mutation raises `FrozenError`: fix the code, never remove the
  magic comment. Subclassing core classes (`class MyHash < Hash`)
  inherits surprising behavior; composition wins.
- `==`/`eql?`/`equal?` are value / hash-key value+type / identity;
  override together with `hash` or membership breaks silently.
- No chained comparison: `1 < x < 5` is `(1 < x) < 5`; write both.

## 23. Pattern Matching and Data.define

Pattern matching (`case`/`in`, one-line `=>`/`in`) is the preferred
decoder for structured external data: pattern = contract, mismatch =
`NoMatchingPatternError` at the boundary, not `NoMethodError` later.
Name accepted fields, pin the rest (`in { id: Integer => id, **nil }`);
extra keys accepted = holes. Non-throwing `case/in` gets an `else`
raising a domain error. No pattern-matching as hot-loop boolean filter.

`Data.define` (3.2+): house value object — immutable, value equality/
`hash`, `with` copy-update. Prefer over mutable `Struct` across layers
and hand-rolled pure values. Frozen: tweak via `with`; mutation needs a
real owned class (§11).

## 24. Testing

Minitest default (ships with Ruby); RSpec where the project speaks it.
Half validation (empty, singleton, at-bound, typical), half adversarial
(nil for value, false for nil-absence, wrong types, oversize, negatives,
non-finite float strings, frozen-input mutation). Run `ruby -w` plus
deployment options. Own tests: `fetch` vs `[]`, rescue classes, every
§5 bound at limit and one past. Thread/Ractor tests use bounded queues
and join deadlines — hanging is failing.

## 25. Review

Check, in order: version/Prism/JIT/GC assumptions explicit; frozen
comment everywhere, no literal mutated; bytes bounded before parsing,
collections count-budgeted; named `StandardError` only, `Exception`
never; `nil`/`false`/`0` deliberate, `fetch` for missing keys; causes
chained, no secrets in errors; numeric domain/units/`Integer()` boundary
documented; one owner per resource, cleanup on failure; synchronization
rule for shared state; path symlink/race policy, atomic replacement;
argv processes with env/deadline/bounds/cleanup; no
`Marshal.load`/`YAML.load`/`eval` on untrusted data; Bundler-pinned deps,
native extensions reviewed as C; canonical persisted output, injected
clocks/randomness; methods near 70 lines, one formatter, RuboCop values
chosen; exceptions name owner, reason, evidence, review date. Full
checklist and anti-pattern table: `review-checklist.md`.

## 26. Reference Contract

Family reference in Ruby: total of ≤ **1,024 nonnegative integers**, max
total **1,000,000**; count first, elements in order, first error
returned; `value > TOTAL_MAX - total` before addition; input unmodified,
unretained; booleans rejected by `is_a?(Integer)`. O(n), two integers
auxiliary. Full validated module: `reference-module.md`.

**Final rule:** a reviewer can identify limits, invariants, state
transitions, owners, failure behavior, and external capabilities without
reverse-engineering hidden conventions.

## Detail Files

Same directory as this file; open with `muse.read` when needed.

- `reference-module.md` — full validated `BoundedSum` module (§26),
  13-case self-test, recorded gate results. Implementing the reference.
- `review-checklist.md` — §25 as checkboxes, plus the anti-pattern
  table. Reviewing code.
- `toolchain-layout-sources.md` — Diver toolchain pairing, Arch
  recipes, Bundler pinning/update discipline, repository layout,
  sources B1–B6. Setting up tools, pinning gems, checking a source.
