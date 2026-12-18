<!-- TIGER_STYLE_JAVA.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Java

> **Safety first. Performance second. Developer experience third.**

**Version:** 1.0 · **Target:** JDK 25 (LTS), JDK 21 (LTS) floor · **Review targets:** 100 columns (formatter permitting), 70 lines per ordinary function · **Platform:** Arch Linux; portable core, explicit OS adapters

Adapted from TigerBeetle's Tiger Style and Tiger Style for Lua v1.0; not an
official standard. Imperative rules here; rationale in detail files below —
open the matching one before bending a rule.

## 1. Contract

1. Correctness, invariants, resource bounds, authority boundaries.
2. Predictable resource use; optimize measured costs.
3. Easy to read, review, test, maintain.

Reveal inputs, failure outcomes, maximum work, state, owners,
postconditions. A compiler check is not a trust boundary. **MUST** = safety
requirement; **SHOULD** = documented-reason default. Never damage formatter
output for the size targets. Per public operation: **input → validation → bounded computation → validated change →
commit → cleanup**; state whether failure leaves state unchanged, partially
updated, or requiring recovery.

## 2. Language and Runtime

Declare JDK version, vendor/build, bytecode level, operating systems.
Landscape verified October 2026 — reverify update numbers before relying on
them (`sources.md`):

- **JDK 25 (LTS), primary:** 25.0.4 (2026-07-21); 25.0.5 was scheduled
  2026-10-20. Track quarterly Critical Patch Updates.
- **JDK 21 (LTS), floor:** 21.0.12 (2026-07-21). Minimum for final virtual
  threads, `switch`/record patterns, pinned tooling (JDT LS 1.44+,
  google-java-format 1.29+).
- **JDK 17:** legacy (17.0.20); library bytecode only if required, no new services.
- **JDK 27:** non-LTS (2026-09-15), next-LTS preview (G1/compact headers),
  not a target; structured concurrency preview (JEP 533).

Pin the toolchain in the build (Gradle toolchains, or explicit `release` +
wrapper-pinned Maven) — never whatever `java` is on PATH. Preview features
(`--enable-preview`) never enter a production contract. Record the deployed
build: Oracle JDK 21 moved from no-fee to OTN terms at the 2026-10-20 update;
OpenJDK builds (Arch's) did not.

## 3. Layout

`src/main/java`, `src/test/java`; one public top-level type per file, named
for the file; inside: constants, nested types, constructors, public
operations, private helpers. Package declared in every file, never the
default package; `package-info.java` per package with Javadoc and
`@NullMarked` (§8). Static initializers: no I/O, threads, or service contact.
JPMS exports only intended API packages; otherwise package-private is the
default and `public` a deliberate publication.

## 4. Assertions and Validation

`assert` only for programmer invariants: `-ea`-only, omitted in production,
enabled by Gradle `Test`/Surefire. No mutation/authorization inside one.
Throw explicitly for malformed external values; behavior MUST be identical
±`-ea`. Validators over annotation + unchecked cast — the boundary check is
the contract.

## 5. Bound Everything

Bound separately: item count, item size, nesting depth, cumulative bytes,
concurrent work, waiting work, elapsed time, retry amplification. Examples
(derive real limits from workload/deployment budgets):

| Resource | Example | On exhaustion |
| --- | --- | --- |
| Input bytes | 1 MiB pre-decode | Reject before allocation grows |
| Items / depth | 1,024 / 32 | Capacity error / reject structure |
| Active jobs / queue | 8 / 64 | Bounded queue, backpressure, or reject; never silently drop |
| Attempts | 3, one deadline | Final classified failure |
| Captured output | 256 KiB/stream | Stop capture; terminate or drain by policy |

Streaming/lazy/async do not bound consumption; reject compressed data on
both sizes. Set `-Xms`/`-Xmx` deliberately; every queue/cache is a budget
line (unbounded `LinkedBlockingQueue` = delayed OOM). Retries: idempotency,
shared deadline, bounded backoff, injected jitter, no layered multiplication.

## 6. Control Flow

Early returns for invalid cases; ordinary loops for stateful work. `switch`
expressions over enums/sealed types, omitting `default` so a new variant is
a compile error at every deciding site. Streams only for simple transforms
of bounded collections: no side effects, no nested hidden work. Bound
recursion or use an explicit stack — no tail-call guarantee, so deep
recursion is a `StackOverflowError` policy.

## 7. Errors

Checked exceptions = boundary conditions the caller can act on; declaring one
promises recovery is the caller's decision. Unchecked = programming errors,
bugs to fix. Never `throws Exception`/`Throwable` on a public API; never
catch-and-swallow. Catch only what the layer can interpret; wrap with
context, preserve the cause, leak no secrets in messages.
`InterruptedException` is cancellation: restore the interrupt status or
propagate. No exceptions for ordinary control flow (§8); do not catch
`Error`. A broad boundary catch still logs, cleans up, and returns a defined
failure; cleanup failures ride suppressed (§14), never replace the real one.

## 8. Absence

- Non-null default: `@NullMarked` (JSpecify 1.0.x) in `package-info.java`;
  `@Nullable` marks exceptions in type-use position. JSR-305/vendor
  annotations are legacy; add none.
- Check boundaries anyway — Kotlin, reflection, and native code ignore
  annotations.
- `Optional` is a return type only: never field, parameter, element, or
  record component; no unchecked `get()` (prefer `orElseThrow` with a domain
  exception); no `Optional<Collection<T>>`.
- Never return null collection/array/string; empty means "none," and
  "not applicable" gets a different method or an `Optional`.
- Sentinels named and typed; `-1` indexes are consumed, not imitated. Boxed
  `Boolean` null is a defect unless documented three-valued.

## 9. Numbers and Units

`int`/`long` wrap silently. Security/money totals use `Math.addExact`/
`multiplyExact` or pre-validation (`value > MAX - total`, §31), at the width
the domain lives at. Money is `BigDecimal` from strings (never `double`) or
integer minor units; `equals` is scale-sensitive, `compareTo` numeric.
Reject `NaN`/infinities where finite is assumed. Units in names
(`payloadSizeBytes`); `Duration`/`Instant`, never bare `long` with the unit
in a comment. Possibly-zero divisors are a validation case.

## 10. Collections and Shapes

Records document shapes; external data still needs validation —
deserialization yields shapes, not contracts. Immutable factories/copies
(`List.of`/`copyOf`, `Map.copyOf`) at publication. State live-view vs copy
and who may mutate. Prefer `List` over arrays in APIs; clone arrays at
boundaries. Bound peer-growable collections. House maps store no nulls, so
`Map.get` null = absent. Sequenced collections where order is contractual.

## 11. State and Mutation

One owning object/thread, or a named lock with a documented protocol.
Validate before changing persistent/shared state. Prefer immutable values.
Never let `this` escape construction (listeners, threads, overridable
calls). State safe publication: final fields if `this` does not escape,
else `volatile`/concurrent structure/lock, named in Javadoc. Copy mutable
input retained beyond the call or document the borrow; defensive copies are
shallow — say so when it matters.

## 12. Functions

Options object, enum, or separate methods, not boolean flags. Separate
decoding, validation, computation, I/O; return one stable shape (§8). Avoid
overloads differing only in a nullable/lambda parameter. Named factories
(`of`, `from`, `parseValidated`) over telescoping constructors. PECS
(producer `extends`, consumer `super`); no raw types outside interop shims;
unchecked casts are defects to redesign around. No class hiding a stateless
two-liner; extract a method when a block needs its own contract.

## 13. Scope

Short-lived references to large payloads; lexical scopes; loop variables in
the loop; per-iteration values passed explicitly to lambdas, not via shared
holders. Private by default, package-private for the unit, public as
published API. Static mutable state must be a constant, an owned registry
with stated lifetime, or absent. Re-check state after every suspension point
(lock release, queue hand-off, virtual-thread park).

## 14. Resources

One owner per `AutoCloseable`, via `try`-with-resources in acquisition
order, closing in reverse on every path. Register cleanup as acquisition
succeeds. Never finalization/`Cleaner`/GC for correctness. Ownership
transfer (returned stream) is stated in Javadoc with the close obligation.
Cleanup failure during another exception is suppressed on it; on the success
path it surfaces as a real failure.

## 15. Memory

Bound caches, buffers, decoded objects, exception chains, queues (§5).
Heap/metaspace/direct buffers/stacks are review items. Hoist boxing, loop
concatenation, per-call regex. Retention leaks: static collections,
listener lists, pooled `ThreadLocal`. GC by measurement; JDK 27 defaults
pinned, not inherited.

## 16. Performance

JFR and JMH on representative loads; JIT intuition is not measurement.
Simple, monomorphic, allocation-light hot paths. Plain primitive loops over
streams/lambdas where hot; `parallelStream` almost never (common pool, no
admission bounds, pool-wide stalls). Virtual threads aid I/O concurrency,
not CPU throughput. Batch I/O into bounded batches. Every performance claim
records workload, JDK build, and flags.

## 17. Determinism

`HashMap`/`HashSet` order never defines a wire format, file layout, or test
expectation: sort keys, or `LinkedHashMap`/`TreeMap` where order is the
contract. Explicit charset despite the UTF-8 default (JDK 18, JEP 400).
Machine formatting with `Locale.ROOT` and explicit `ZoneId` (UTC default);
presentation is a separate layer. Inject `Clock`/randomness; `SecureRandom`
for tokens, never `Math.random`/seeded `Random`.

## 18. Security

Never deserialize untrusted native streams; bounded formats + shape
validation (`ObjectInputFilter` JEP 290 is defense in depth, not permission).
XML DTDs/XXE off absent reviewed contract. Parameterized SQL only.
Classpath = trust boundary; dependency review is a security control;
cross-module reflection needs justification. Validate URL
schemes/destinations/redirects. Secrets never in logs/messages/args/unredacted
JFR (enable JDK 27 redaction).

## 19. Filesystem

Normalization ≠ authorization; `startsWith(root)` ≠ containment (lexical,
symlink race). Define symlink/hard-link/type policy; under hostile changes
open relative to a trusted directory, opened object is authority. Sensitive
files exclusive + restrictive POSIX perms. Replace via same-dir temp,
checked write/flush/close, `ATOMIC_MOVE`; atomic ≠ durable — force
file+directory when required. Recursive delete only validated/depth-bound/
no-follow — or refuse.

## 20. Processes

`ProcessBuilder` argv only; never `Runtime.exec(String)`/`sh -c` interpolation.
Executable from trusted config, `--` only where documented. Explicit
cwd/environment (scrubbed default). Drain both streams concurrently, cap
bytes, distinguish exit/signal/timeout/launch failure. Timeout owner:
destroy → `destroyForcibly`, drain/close, wait, handle descendants.

## 21. Concurrency

- Virtual threads (JDK 21, JEP 444) for I/O: one task/thread, straight-line
  blocking; bounded admission before scarce resources; never pool.
- No CPU speedup from virtual threads; CPU work gets a bounded
  platform-thread executor sized from cores and measured load.
- `synchronized` pinned carriers before JDK 24 (JEP 491 removed it); on the
  21 floor, I/O inside `synchronized` in a virtual thread is a defect —
  `ReentrantLock`, with the reason commented.
- Structured concurrency is preview (JEP 533; finalization proposed JEP 543
  for JDK 28): mirror its shape — one owner, one lifetime, cancellation
  propagates — with `ExecutorService` (AutoCloseable since JDK 19) and
  explicit deadlines.
- Interruption is the cancellation protocol; audit tasks that cannot observe
  it. Shared mutation needs a checkable happens-before story (lock,
  concurrent structure within its contract — `ConcurrentHashMap` atomicity
  is per-operation, not check-then-act — `volatile`, or confinement).

## 22. Naming

Packages lowercase reversed-domain (`ai.qompass.bounded`); types `PascalCase`,
methods/variables `camelCase`, constants `UPPER_SNAKE_CASE`, units in names.
Booleans read as questions (`isClosed`). No `I`/`Impl` prefixes: contract and
mechanism (`KeyStore`, `Pkcs12KeyStore`). Exceptions end in `Exception`,
name the precise condition, never a bare `RuntimeException`. Tests name case
and expectation (`rejectsNullElement`).

## 23. Formatting

**google-java-format 2.0.0** pinned in build (Spotless/Maven; refreshed
2026-12-12, 1.36.1 stale): 2-space, 100 cols, sorted imports, decree style.
palantir-java-format (2.96.0) not house — one formatter/language. JDK 21+
runtime + `jdk.compiler` `--add-exports` (diver adapter carries both + byte
bounds). No second formatter/hand-wrapping; unparseable = defect.

## 24. Documentation

Javadoc = contract (units, nullability, exceptions, thread-safety, side
effects, ownership). Comments explain why, not what. Version-specific
behavior documented at site with retirement condition. Examples compile/run
credential-free unless marked integration.

## 25. Dependencies

Pin build tool (wrapper + `distributionSha256Sum`) and every version: no
dynamic/range/shipped `-SNAPSHOT`; manage centrally. Verify artifacts
(`verification-metadata.xml`/equivalent) and/or lock resolution. New deps:
provenance, maintenance, fan-out, license reviewed; prefer JDK/present.
Vuln scans find known CVEs, not bad choices.

## 26. Language Engineering

- Records (JDK 16): validate in the compact constructor; shallow — copy
  mutable components in and out or hold only immutables.
- Sealed hierarchies (JDK 17) + pattern matching (`instanceof` 16;
  `switch`/record 21) for compile-time-exhaustive variants, not visitor
  boilerplate or `instanceof` chains.
- `equals`/`hashCode`/`compareTo`: one contract; mutable fields in `equals`
  corrupt hash collections. Records/enums get it right by construction.
- Streams: bounded, materialized source; no side effects or I/O in
  pipelines; collectors allocate.
- Erasure: no `new T()`, `instanceof List<String>`, or parameterized arrays;
  runtime type info via explicit `Class<T>`.
- Annotation processors are build dependencies; reflective access is a
  security decision.
- Android-adjacent: language ≠ API availability (no virtual threads);
  intersection only, minimum API stated, no unexamined desktop idioms.

## 27. Arch Linux

Full updates, no partial upgrades. JDKs 17/21 via `archlinux-java`; 25 on
primo (Oct 2026). Gradle 9.8.1 via wrappers. Distro JDK packages preferred;
review AUR `PKGBUILD`s/checksums/hooks. No `sudo` package managers. XDG
locations, untrusted cwd, no credentials in repo/cache/env/args. One
static-analysis policy (JDT LS + Error Prone/NullAway or Checker), no global
suppression. java-debug DAP (diver `lua/dap/java`). Recipes:
`toolchain-and-layout.md`.

## 28. Testing

JUnit 6, ~50/50 validation/adversarial. Cover nulls/elements, false/zero,
empty, max/max+1, oversize, raw-boundary wrong types, negatives, exact-
boundary overflow, exhaustion; assertions on *and* off. Concurrency:
timeout, cancellation, sibling failure, cleanup, stale-generation results.
jqwik bounded/fixed-seed. Every test has a timeout.

## 29. Review Checklist

- [ ] JDK/vendor/bytecode/platform explicit, pinned by toolchain/wrapper; input bounded before decoding/validation; rejection survives no-`-ea` production.
- [ ] Nullability explicit and boundary-checked; numeric domain/units/overflow documented, checked arithmetic where totals matter.
- [ ] Collections count- and byte-bounded, published immutable/copied; ownership clear on all paths, try-with-resources closes.
- [ ] Commit only after validation (or partial mutation documented); cancellation interrupts/joins, interrupt status honored; stale async results cannot mutate newer state.
- [ ] Symlink/race policy stated; processes have argv/cwd/environment/deadlines/output bounds; secrets absent from logs/args/outputs/fixtures.
- [ ] Dependencies, wrapper, hooks pinned/verified/reviewed; ordering/clock/locale/charset/randomness explicit where reproducibility matters.
- [ ] Boundary/exhaustion/cleanup/production-mode tested 50/50; ~70-line functions, one pinned formatter; guide exceptions name owner, reason, evidence, review date.

## 30. Anti-Patterns

| Avoid | Prefer |
| --- | --- |
| `assert authorized` | Explicit rejection |
| `catch (Exception e) {}` | Narrow handling, defined failure |
| `Optional` field/parameter; null collection return | `Optional` return only; empty collection |
| Cached thread pool, unbounded queues | Bounded executor, named limits, rejection policy |
| `ObjectInputStream` on untrusted bytes | Bounded format, shape validation |
| `parallelStream()` for "speed" | Measured; sequential or admission-bounded executor |
| `new BigDecimal(0.1)` | String construction or integer minor units |
| Swallowed `InterruptedException` | Restore flag or propagate |
| Preview APIs in shipped contracts | Final features, or discipline on stable APIs |

## 31. Reference Module

`BoundedSum`: ≤1,024 nonnegative integers, total ≤1,000,000; count first,
in-order, first error, `value > TOTAL_MAX - total` before adding. Borrowed
input, no partial result; upstream parsing bounded separately. O(n),
constant auxiliary state. Source + 13 cases: `bounded-sum-reference.md`.
Arithmetic/contracts only, not file/process/concurrency policy.

## 32. Resource Models

Checkable contracts, prose fallback. Slice of `length` at `offset`/`count` is
valid iff `0 ≤ offset ≤ length` and `0 ≤ count ≤ length - offset` — check
before subtracting, avoiding overflowing `offset + count` (same discipline
as §31). Admission with J active/Q queued: retained ≤ base + J·max-job +
Q·max-queued + max-cache, counting parser expansion, allocator overhead,
stacks, heap/metaspace/direct buffers (§15). Latency budgets separate queue
wait, I/O, compute, commit. No hard-real-time guarantee.

**Final rule:** a reviewer can identify the limits, invariants, state
transitions, resource owners, failure behavior, and external capabilities
without reverse-engineering hidden conventions.

## Detail Files

Relative to this file; open with `muse.read`.

- `contracts-data-state.md` — §§3–14 expanded. Open for rationale/edge cases.
- `runtime-security-concurrency.md` — §§15–21 expanded. Open when working there.
- `practice-and-tooling.md` — §§22–28 expanded. Open for tooling/practice debates.
- `bounded-sum-reference.md` — complete `BoundedSum` source, contract, 13
  validation cases. Open when implementing/reviewing the reference.
- `toolchain-and-layout.md` — Arch recipes + Gradle/Maven layout. Open at project setup.
- `documentation-rendering.md` — media/HTML/CSS/SVG/JS in docs, renderers. Publishing only.
- `sources.md` — provenance, [J1]–[J12], JEP index. Open to verify/refresh §2.
