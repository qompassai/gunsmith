<!-- TIGER_STYLE_ZIG.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Zig

> **Safety first. Performance second. Developer experience third.**

**Guide version:** 1.2 · **Baseline:** Zig 0.17 (authored/verified on
0.17.0; primo 0.17.1, probed 2026-12-01); version-sensitive APIs must
match the pin. Older-pin (0.13–0.16) deviations live in
`references/deltas/`: resolve the pin (SKILL.md "Version resolution"),
apply this guide, then its delta (§2). **Review targets:** 100 columns,
70 lines/function — formatter-subject aids, never a reason to damage its
output. **Platform:** Arch Linux; portable core, explicit OS adapters.

## 1. The Tiger Style Contract

Independent adaptation of TigerBeetle's Tiger Style and **Tiger Style
for Lua, version 1.0**; not an official TigerBeetle standard. Hierarchy:
(1) correctness, invariants, bounds, authority boundaries; (2)
predictable resource use, measured costs; (3) readable, reviewable,
testable code. Reveal inputs, failure outcomes, maximum work, mutable
state, owners, postconditions. Compiler checks are evidence, not a trust
boundary. **MUST** = safety requirement; **SHOULD** = default changeable
with documented reason. Language facts ≠ project policy. Per public
operation: **input → validation → bounded computation → validated
change → commit → cleanup**,
stating whether failure leaves state unchanged, partial, or needing
recovery.

## 2. Language and Runtime Assumptions

Pin compiler, target triple, libc, optimization mode. Baseline: 0.17
language, 0.16 I/O architecture; older `std.fs`/child-process snippets
are not portable. Review release notes before moving the pin. §31 is
pure computation. `Debug`/`ReleaseSafe` retain safety checks;
`ReleaseFast`/`ReleaseSmall` do not by default — explicit external
checks in every mode, `ReleaseSafe` preferred for safety-sensitive
production absent a measured, reviewed exception.

Release dates [Z6]; only prescription-changing deltas recorded (delta
files state where notes could not be fetched, never reconstruct):

| Release | Date | Delta affecting this guide |
| --- | --- | --- |
| 0.13.0 | 2024-06-07 | Legacy: re-verify every signature against its own docs. [deltas/0.13.md](deltas/0.13.md) |
| 0.14.x | 2025-03-05 / 2025-05-21 | Nothing gated on a 0.14-only fact; entailed deviations in [deltas/0.14.md](deltas/0.14.md). |
| 0.15.1 | 2025-08-19 | Unmanaged containers default (§10); `std.Io` Reader/Writer redesign (§19–§21). [deltas/0.15.md](deltas/0.15.md) [Z5] |
| 0.16.0 | 2026-04-13 | I/O as interface (§19–§21); `GeneralPurposeAllocator`→`DebugAllocator` (§15); `@cImport` deprecated (§18, §26); built-in fuzzing (§28). [deltas/0.16.md](deltas/0.16.md) [Z2] |
| 0.17.0 | 2026-10-01 | `[_]T{v} ** n` removed, use `@splat` (§31); `@cImport` removed, official translate-c package (§18, §26); build config/execution split + Build Server Protocol, disrupting ZLS build integration. [Z4] |

**ZLS:** tagged ZLS only with same tagged Zig [Z7]; newest verified
pairing 0.16.0/0.16.0, no 0.17.0 tag found as of 2026-10-15 (dev branch
disabled build support for the 0.17 build changes) — on 0.17 expect
diagnostics/editing, not build integration; re-check [Z7] before pinning
an editor. **Debugger:** lldb-dap, pinned compiler/target. `zig fmt` is
the single formatter (§23); ZLS diagnostics are editor evidence, not a
gate. Verification: [version-notes.md](version-notes.md).

### What holds unchanged across 0.13–0.17

Policy contracts on every pin: external input by error returns,
invariants asserted (§4, §7); loops/allocations/retries/queues bounded
by named constants (§5); one owner per allocation, `defer`/`errdefer`
discipline (§14, §15); `?T` vs `E!T` (§8); `zig fmt` sole formatter
(§23). Error-union/optional/`defer` model verified unchanged on
0.16.0/0.17.0; 0.16's breaks were I/O/container/process APIs, not error
semantics [Z2]. On 0.13–0.15 keep contracts; never transplant
version-sensitive syntax/signatures — deltas mark those.

## 3. File and Module Layout

Imports, domain constants, public types/error sets, validation, private
leaf work, public orchestration, tests. Export only the intended API.
`build.zig`/`build.zig.zon` small enough to audit as executable config.
Platform I/O behind a narrow module, not `builtin.os` branches through
domain logic.

## 4. Assertions, Preconditions, and Postconditions

`std.debug.assert` for internal invariants, `comptime` for provable
properties; assert before dereference/narrowing on internal premises,
validate external values with error returns. `unreachable` is a
correctness claim, not a fallback — unchecked illegal behavior in unsafe
builds. Never `catch unreachable` malformed packets, OOM, timeouts, or
user configuration [Z1]. Postconditions state a returned slice's
ownership and length. Rejection is tested in optimized builds too.

## 5. Bound Everything

Bound separately: item count, item size, nesting depth, cumulative
bytes, concurrent work, waiting work, elapsed time, retry amplification.
Examples, not defaults — derive from workload/deployment budgets:

| Resource | Example | On exhaustion |
| --- | --- | --- |
| Input bytes | 1 MiB pre-decode | Reject before allocation grows |
| Collection items | 1,024 | Capacity error |
| Nesting depth | 32 | Reject structure |
| Active jobs / queue | 8 / 64 | Bounded queue or reject; backpressure, never silent drop |
| Attempts | 3, one deadline | Final classified failure |
| Captured output | 256 KiB/stream | Stop capture; terminate or drain by policy |

Streaming/lazy/async APIs do not bound total consumption; reject
compressed data on compressed *and* expanded size. Open-ended service
lifetime is fine while each iteration and its owned work are bounded.
Retries MUST be idempotent (or have a mechanism): shared deadline,
bounded backoff, injected jitter source, no invisible multiplication
across layers.

## 6. Control Flow

Exhaustive `switch` over tagged unions; no broad `else` hiding a new
state. Loops in bounded leaf operations, policy outside hot loops.
Recursive parsers: explicit stacks or depth budgets. Never raise
compile-time branch quotas to hide exponential metaprogramming.

## 7. Error Handling

Documented error unions (`ValidationError!u64`) for expected rejection;
`try` propagates, `catch` only for a specific recovery. No generic
`anyerror` public surface. `defer` = unconditional scope cleanup;
`errdefer` = error-exit cleanup until ownership transfers; never both
freeing one allocation [Z1]. Cleanup failure is reported without
discarding the original cause.

## 8. Absence, False, and Defaults

`?T` absence, `E!T` failure; `!?T` only with each outcome documented.
Unwrap via `if`/`orelse` at boundaries; `.?` only on an established
invariant. Zero/`false` are values. `undefined` is not a default: every
read follows a write.

## 9. Numbers, Counts, and Units

Widths by domain; `usize` for addressable lengths, never an implicit
wire format. Test untrusted increments against remaining capacity
before adding. `@addWithOverflow`/`@mulWithOverflow` for explicit
reporting; `+%`/`+|` only when that behavior is the specification.
Validate narrowing and float-to-int domains. Bytes ≠ UTF-8 code points;
protocol endianness explicit.

## 10. Collections and Data Shapes

Slices with lengths over many-item pointers at ordinary boundaries; a
slice borrows, never owns or extends lifetime. Enums/tagged unions stop
incompatible fields coexisting. Bound capacity and each element's size.
Unmanaged containers are the only 0.17 form (default 0.15.1 [Z5], only
form 0.16+ [Z2]): pass the allocator where required, never transplant
allocator-owning constructors (older pin: delta file).

## 11. State and Mutation

One owner per mutable object, or a documented synchronization protocol.
Compute locally, commit after all fallible validation. Document
invalidation on resize/removal/arena reset. `const` does not prove no
alias mutates. Never publish pointers into growable storage before its
lifetime is stable.

## 12. Function Design

Allocator, I/O, ownership parameters explicit. Pure validation separate
from acquisition/side effects. Options struct over positional booleans.
Generics only where constraints and behavior stay clearer than concrete
code.

## 13. Scope

`const` by default. Borrows scoped inside their owner; never return
stack pointers or keep arena values past the arena. Minimize concurrent
captures; transfer stable owned data to callbacks that can outlive the
call.

## 14. Resource Lifetime

`defer` at acquisition; `errdefer` while constructing an owned result,
explicit transfer on success. State the freeing allocator for every
returned allocation. Fallible flush needs a checked finish step.
Teardown idempotent, or second call rejected by documented state.

## 15. Memory and Allocation

Caller buffers/fixed capacities when the maximum is known; else accept
an allocator, cap sizes, test allocation failure. An arena retains
transients until reset — not a memory bound. Never mix allocators across
free/resize. Check count×element-size before requesting bytes. Small
sub-slices can retain a large owner.

## 16. Performance

Measure allocations, cache locality, copies, syscalls, tail latency.
Never drop runtime safety for an apparent benchmark win. Validation
leaves a hot loop only while its premises hold. Representative
optimized builds on real target CPUs; cross-compiling ≠ target testing.

## 17. Determinism

Never serialize hash-map iteration order — sort, or protocol order.
Inject clocks/random sources in tests; crypto randomness only from an
approved entropy API. Never serialize raw struct memory (layout,
padding, endianness, undefined bytes are not a format).

## 18. Security

FFI, pointer casts, int-to-pointer, dynamic libraries, build scripts,
external processes: privileged boundaries. Casts localized with
alignment/provenance/length/lifetime justification; runtime safety
cannot validate external C ownership. Reviewed crypto only; never log
secrets. C headers: official translate-c package (`@cImport` removed in
0.17 [Z4]); on 0.16 prefer `b.addTranslateC` (present 0.16+),
`@cImport` deprecated
[Z2]; pre-0.16 `@cImport` was the route (delta file). Never transplant
pre-0.16 `@cImport` into 0.16+ unmigrated.

## 19. Filesystem Safety

Normalization ≠ authorization. Reject embedded NUL where APIs may
truncate; define absolute/relative, symlink, hard-link, file-type
policy. `startsWith(root)` is not containment. Against hostile changes
resolve via trusted directory handle + OS constraints (Linux `openat2`
where available); `realpath` + open races. Sensitive files: exclusive
create, restrictive permissions. Replacement: temp file in the destination directory, checked
write/flush/close, rename; atomic ≠ durable — sync file and directory
when durability is required. Preserve or deliberately change
permissions/ownership. Never recursively remove an unvalidated path.
0.16+: pinned `std.Io` filesystem interfaces, trusted directory handle
retained; a path slice is not a capability; review backend symlink/
cancellation/partial-write handling [Z2]. (Pre-0.16: delta, §19.)

## 20. Processes and Shells

Argv prevents shell parsing, not option injection or an untrusted
program: executable from trusted config, `--` only where documented,
explicit cwd/environment. Drain stdout/stderr concurrently (pipe
deadlock), cap retained bytes, distinguish exit/signal/timeout/launch
failure; nonempty stderr alone is not failure. A timeout MUST have a
cleanup owner — stop, escalate by policy, drain/close pipes, reap/join;
killing a process need not stop descendants (POSIX groups vs Windows
ownership are separate implementations). Pinned `std.process`/`std.Io`
interface, explicit argv slices; 0.16 changed these APIs and 0.17 keeps
the model — copy signatures from that stdlib, test termination [Z2].
Never hide a shell in a "safe argv" helper. (Pre-0.16: delta, §20.)

## 21. Concurrency and Async Work

0.16 I/O-as-interface (futures/groups/cancellation), kept in 0.17; old
language-level async examples do not describe today's stdlib [Z2].
(Pre-0.16: delta, §21.) Pass I/O explicitly, follow its ownership
rules; bound group size before starting; cancel and await owned work
before freeing its data; cancellation is a real error path. CPU threads:
shared state/synchronization defined separately — a thread-safe
allocator does not make its objects thread-safe.

## 22. Naming

`TitleCase` types, `camelCase` functions, `snake_case` values/fields;
units in names (`payload_size_bytes`, `timeout_ms`, `item_count_max`; no
all-caps requirement). Stable exports; no abbreviation hiding ownership
or units.

## 23. Formatting

`zig fmt` owns formatting (four-space layout; no custom cross-language
rule): ~100 columns, functions reviewed ~70 lines, one statement per
line in explanatory code, `zig fmt --check` in CI, never fight its
stable output.

## 24. Comments and Documentation

`//!` modules, `///` public declarations. Document ownership, borrowed
lifetimes, aliasing, limits, error sets, build-mode assumptions — why an
unchecked operation is valid there, not its syntax. Examples pinned to
the recorded compiler version.

## 25. Dependencies

Pinned config, integrity metadata where supported; a hash identifies
bytes, not benignity. `build.zig` runs with the build user's authority —
review as code. Stdlib/small internal code where it meets the contract;
mature reviewed dependency where reimplementation is riskier. **Packages
pin different Zig versions** (many 0.13–0.16): read
`minimum_zig_version` in `build.zig.zon` first — a declared floor
(toolchain template's definition, verified in 0.17.0's
`lib/init/build.zig.zon`), not a guarantee amid breaking stdlib changes
(§2). Floor ≠ pin: build/test isolated before vendoring, prefer
matching-floor releases, carry older-floor code only as a recorded
reviewed patch/fork. Your floor = oldest release compiled/tested.

## 26. Language-Specific Engineering

Review explicitly: allocator identity, borrow lifetime, build-mode
safety, `comptime` cost, C ABI assumptions. `extern` only for a declared
foreign ABI; packed structs are not packet parsing — decode bytes
deliberately. Stdlib pinned with the compiler; migration checklist
(I/O, containers, build, processes) at each upgrade. C interop per §18;
generated bindings are build inputs — pin production, review as
dependencies (§25).

## 27. Arch Linux Development

Full-system updates, no partial upgrades. Distro packages where they
meet the contract; pin separately when Arch rolls past it. Review AUR
`PKGBUILD`/sources/checksums/hooks; ordinary user, never `sudo` package
managers. XDG config/cache/state/runtime locations, overrides honored,
cwd untrusted, no credentials in repo/cache/env dump/command line.
Validation recipes, not install scripts — review before running build
code:

```sh
zig version
zig fmt --check bounded_sum.zig
zig test bounded_sum.zig
zig test bounded_sum.zig -O ReleaseSafe
zig test bounded_sum.zig -O ReleaseFast
```

The last proves rejection survives disabled safety checks, not an unsafe
production endorsement. **Static analysis:** upstream names no standalone
analyzer (0.16/0.17 add none); ZLS diagnostics are editor feedback [Z7].
Gate = compiler (warnings as review items) + ZLS + `zig fmt --check`;
never record a lint gate no tool can run.

## 28. Testing

`std.testing` (+`.allocator` for owned allocations); failure-injection
per allocation/acquisition step; zero, one, maximum, maximum+1,
overflow, invalid; cancellation/cleanup on an instrumented backend.
§31 allocates nothing, tests only its arithmetic. **Fuzzing (0.16+):**
untrusted-byte parsers/decoders get fuzzable cases under `zig build test --fuzz` [Z2]
(`-ffuzz` verified in 0.17.0) — a supplement, never a replacement:
deterministic matrix stays the gate, findings reduced into it, fuzz
runs time-bounded (§5). (Pre-0.16: no built-in fuzzer; delta, §28.)

## 29. Review Checklist

- [ ] Compiler/platform/build modes explicit; external bytes bounded pre-decode.
- [ ] Assertions for bugs; external rejection survives release settings.
- [ ] Numeric domain, units, conversions, overflow policy documented.
- [ ] Collections: count and byte budgets. Ownership/borrowing clear on all paths.
- [ ] Commit only after validation, or partial mutation documented.
- [ ] Cancellation joins owned work; timeout ≠ cleanup; stale async results
      cannot mutate a newer generation.
- [ ] Path symlink/race policy stated; prefixes are not containment.
- [ ] Processes: argv, cwd, environment, deadlines, output bounds explicit.
- [ ] No secrets in logs, arguments, build outputs, fixtures.
- [ ] Dependencies/build hooks reviewed, versions recorded.
- [ ] Ordering, clocks, locale, randomness explicit where reproducibility matters.
- [ ] Boundary/exhaustion/cleanup/production-mode behavior tested.
- [ ] ~70-line functions, one formatter; exceptions name owner/reason/evidence/date.

## 30. Anti-Patterns

| Avoid | Prefer |
| --- | --- |
| `catch unreachable` on input/OOM | Domain or allocation error |
| Returned stack slice | Caller buffer or owned allocation |
| `undefined` as default | Initialize before observing |
| Hidden global allocator | Explicit ownership |
| `+%` silencing overflow | Documented arithmetic policy |
| Old I/O snippets, new compiler | Version-matched APIs and tests |

## 31. Reference Module

Bounded sum: ≤1,024 nonnegative integers, total ≤1,000,000, count first,
first error in order, no partial result, borrowed input unchanged.
`@splat` is the 0.17 form; `[_]T{v} ** n` removed in 0.17.0 [Z4], valid
only through 0.16 — prefer `@splat`, record any pin forcing legacy.
Contract, source, 2026-10-15 two-toolchain verification:
[reference-module.md](reference-module.md).

## 32–40. Documentation Media, Mathematics, and Layout

Images, HTML, CSS, SVG, video, JavaScript, resource mathematics,
renderer compatibility, layout:
[documentation-and-layout.md](documentation-and-layout.md). Core point:
no rule exists only in a medium plain-Markdown readers cannot see; no
untrusted script/SVG/HTML is enabled by this guide.

## 41. Sources

From **TIGER_STYLE_LUA(8).md** v1.0, adapted not renamed; primary
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).
Reviewed 2026-09-23, version pass 2026-10-15; match docs to your pin:

- **[Z1]** [Zig 0.17 language reference](https://ziglang.org/documentation/0.17.0/)
- **[Z2]** [Zig 0.16 release notes / I/O migration](https://ziglang.org/download/0.16.0/release-notes.html)
- **[Z3]** [Zig documentation / stdlib entry point](https://ziglang.org/documentation/)
- **[Z4]** [Zig 0.17 release notes](https://ziglang.org/download/0.17.0/release-notes.html)
- **[Z5]** [Zig 0.15.1 release notes](https://ziglang.org/download/0.15.1/release-notes.html)
- **[Z6]** [Zig download index (dates, SHA-256 sums)](https://ziglang.org/download/index.json)
- **[Z7]** [ZLS releases / compatibility rule](https://github.com/zigtools/zls/releases)
- **[Z8]** [Zig 0.14 release notes](https://ziglang.org/download/0.14.0/release-notes.html)
- **[Z9]** [Zig 0.13 release notes](https://ziglang.org/download/0.13.0/release-notes.html)

Limits, naming, size threshold, example API: guide policy, not spec.

**Final rule:** a reviewer can identify limits, invariants, state
transitions, owners, failure behavior, and external capabilities
without reverse-engineering hidden conventions.

## Detail Files

Skill-root paths:

- `references/reference-module.md` — §31 contract, source/tests,
  `@splat` gate, verification; `muse.read` for the worked example.
- `references/documentation-and-layout.md` — §32–§40; `muse.read` when
  publishing/rendering documentation.
- `references/version-notes.md` — §2 verification/ZLS history;
  `muse.read` when auditing version claims or pinning an editor.
- `references/deltas/0.13.md` … `0.16.md` — per-pin deviations;
  `muse.read` the resolved pin's, after this guide.
