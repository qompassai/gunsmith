# Contracts, Data, and State — Expanded Rules

Detail for `TIGER_STYLE_JAVA.md` §§3–14: layout, assertions, bounds, control flow, errors, absence, numbers, collections, state, functions, scope, resources. Open when a rule's rationale or edge case matters; the main guide carries the imperative form.

## 3. File and Module Layout

Standard layout (`src/main/java`, `src/test/java`). One public top-level type
per file, named for the file; inside: constants, nested types, constructors,
public operations, private helpers. Declare the package in every file — the
default package is forbidden. Each package gets `package-info.java` with the
package Javadoc and `@NullMarked` (§8). Static initializers do no I/O, start
no threads, and contact no services: class loading must not start work. With
JPMS, `module-info.java` exports only the intended API packages; without it,
package-private is the default and `public` is a deliberate publication.

## 4. Assertions and Validation

`assert` is for programmer invariants not required for safe rejection: the
JVM evaluates assertions only under `-ea`, which production normally omits,
so an assert-only invariant is unchecked in production. (Gradle `Test` and
Maven Surefire enable assertions by default — a suite can pass while
production skips the same check.) Never mutate or authorize inside an
assertion. Throw explicitly for malformed external values; behavior for
valid and invalid input MUST be identical with and without `-ea`. Prefer
small, independently testable validators with precise postconditions over an
annotation followed by an unchecked cast — an annotation is documentation
and tooling input (§8, §26); the boundary check is the contract.

## 5. Bound Everything

A count bound is not a resource budget. Bound separately: item count,
individual item size, nesting depth, cumulative bytes, concurrent work,
waiting work, elapsed time, retry amplification. Example policy (derive
actual limits from workload and deployment budgets, never copy blindly):

| Resource | Example | On exhaustion |
| --- | --- | --- |
| Input bytes | 1 MiB before decoding | Reject before allocation grows |
| Collection items | 1,024 | Capacity error |
| Nesting depth | 32 | Reject the structure |
| Active jobs / queue | 8 / 64 | Bounded queue, backpressure, or reject; never silently drop |
| Attempts | 3 total, one deadline | Final classified failure |
| Captured output | 256 KiB per stream | Stop capture; terminate or drain by policy |

Streaming, lazy evaluation, and async APIs do not bound total consumption.
Reject compressed data on both compressed and expanded sizes. A long-lived
service may have an open-ended lifetime while each iteration and its owned
work stay bounded. JVM budgets count too: set `-Xms`/`-Xmx` deliberately (a
default heap is an unreviewed budget); every executor queue and cache is a
line item — an unbounded `LinkedBlockingQueue` behind a fixed pool converts
a traffic spike into a delayed out-of-memory failure. Retries MUST require
an idempotent operation or mechanism, a shared deadline, bounded backoff,
and an injected random source for jitter; never multiply independent retry
policies invisibly across layers.

## 6. Control Flow

Early returns for invalid cases; ordinary loops for stateful work. Prefer
`switch` expressions: exhaustive over enums and sealed hierarchies, yield a
value, cannot fall through. Over a sealed type or enum, omit `default` so a
new variant is a compile error at every deciding site — a "can't happen"
default is a silent wrong answer waiting for the next variant. Streams suit
simple transforms of already bounded collections; no side effects in
pipelines, no nested streams with hidden work. Bound recursive input or use
an explicit stack: no tail-call guarantee means deep recursion is a
`StackOverflowError` policy, not a style.

## 7. Error Handling

- **Checked exceptions:** boundary conditions the immediate caller can
  plausibly act on (missing file, rejected record, full queue). Declaring
  one promises recovery is the caller's decision.
- **Unchecked exceptions:** programming errors and contract violations
  (null where non-null was promised, out-of-range argument, broken
  invariant) — bugs to fix, not conditions to handle.
- Never `throws Exception`/`Throwable` on a public API; it erases the
  contract. Never catch-and-swallow: an empty `catch` turns a failure into
  corrupt state that fails later, elsewhere, unrecognizably.
- Catch only what the layer can interpret. Wrap with context, preserve the
  cause, leak no secret values in messages.
- `InterruptedException` is cancellation, not a log line: restore the
  interrupt status or propagate it. Swallowing interruption breaks every
  executor and scope above.
- No exceptions for ordinary control flow (expected "not found" is a return
  value, §8); do not catch `Error` — `OutOfMemoryError` is not recoverable
  at the catch site. A broad catch at a service boundary still needs
  logging, cleanup, and a defined failure response; cleanup failures ride
  as suppressed exceptions (§14), never replace the real failure.

## 8. Absence and Defaults

`null`, `Optional`, and sentinels are three mechanisms; most null defects
come from using them interchangeably.

- **Non-null is the default.** Annotate each package `@NullMarked`
  (JSpecify, `org.jspecify:jspecify` 1.0.x) in `package-info.java`;
  `@Nullable` then names exceptions precisely, in type-use position
  (`private @Nullable String encoding`). JSR-305 (`javax.annotation`) and
  vendor sets are legacy — readable by some tools, specified by none; add
  no new ones.
- **Check at boundaries anyway.** Annotations are tooling input, not runtime
  guarantees (Kotlin, reflection, native code ignore them). Public entry
  points validate arguments explicitly (§4).
- **`Optional` is a return type only** ("this query may have no result"):
  never a field, parameter, collection element, or record component; never
  unchecked `Optional.get()` — prefer `orElseThrow` with a domain
  exception. No `Optional<Collection<T>>`: empty already answers.
- **Never return a null collection, array, or string.** Empty means "none";
  distinguishing "empty" from "not applicable" gets a different method or
  an `Optional`, not a null.
- **Sentinels are named and typed.** A `-1` index is a JDK convention to
  consume carefully, not imitate; prefer `Optional`, a result type, or a
  `contains`-style query. A boxed `Boolean` is a tri-state: null is a
  defect unless explicitly documented as three-valued.

## 9. Numbers, Counts, and Units

`int`/`long` arithmetic wraps silently modulo 2³²/2⁶⁴. Where a total,
offset, or size is security- or money-relevant, use checked operations
(`Math.addExact`, `Math.multiplyExact`, …) or validate before computing
(`value > MAX - total`, §31) — and decide the width the domain lives at.
Floating point is not money: `BigDecimal` from strings (never from
`double`) or integer minor units; `BigDecimal.equals` is scale-sensitive,
`compareTo` is the numeric comparison. Reject non-finite values (`NaN`,
infinities) where bounds assume finite numbers. Names expose units
(`payloadSizeBytes`, `deadlineMillis`); spans travel as `Duration`, instants
as `Instant`, never bare `long` with the unit in a comment. Division/modulo
by a possibly-zero value is a validation case, not a surprise.

## 10. Collections and Data Shapes

A record or small final class documents a shape; data from JSON, files,
network peers, or plugins still needs validation — deserialization produces
shapes, not contracts (§18, §26). Prefer immutable factories/copies
(`List.of`, `List.copyOf`, `Map.copyOf`) at publication points; `copyOf`
also rejects null elements, the house default. State whether a method takes
a live view or a defensive copy and who may mutate afterwards: a returned
`subList`, `keySet` view, or array component is a live window into someone
else's state. Arrays are covariant and mutable — prefer `List` in APIs,
clone arrays crossing a boundary. Bound every collection a peer can grow
(§5): an unbounded `HashMap` cache is a memory leak with good latency.
House maps never store null values, so `Map.get` returning null means
absent, and the code says so. Sequenced collections (JDK 21) give defined
encounter order where order is contractual; a plain `HashSet` never does.

## 11. State and Mutation

Mutable state is owned by one object or thread, or protected by a named lock
with a documented protocol. Validate a proposed update before changing
persistent or shared state. Prefer immutable values (records with final
components, unmodifiable collections) so sharing is safe by construction.
Never let `this` escape during construction — no registering listeners,
starting threads, or calling overridable methods; observers would see a
partially built object. Safe publication is stated, not assumed: final
fields publish correctly when `this` does not escape; anything weaker needs
`volatile`, a concurrent structure, or a lock, and the Javadoc says which.
Copy mutable input retained beyond the call, or document the borrow
contract; a defensive copy of a `Date`, array, or collection is shallow, and
the doc says so when it matters.

## 12. Function Design

Options object, enum, or separate methods instead of boolean flags —
`process(data, true, false)` states nothing. Separate decoding, validation,
computation, and I/O. Return a stable shape; never alternate null, sentinel,
and object for similar outcomes (§8). Keep overloads unambiguous (differing
only in a nullable or lambda parameter is an ambiguity farm). Prefer named
static factories (`of`, `from`, `parseValidated`) over telescoping
constructors. Generics follow PECS (producer `extends`, consumer `super`);
raw types are forbidden outside interop shims; an unchecked cast is a defect
to redesign around, not a warning to suppress. No class solely to hide a
stateless two-line function — but extract a named method when a block needs
its own contract.

## 13. Scope

Keep references to large payloads short-lived and scopes lexical: a variable
declared in the `try`-with-resources, loop, or block that uses it dies with
that block. Declare loop variables in the loop; lambda captures must be
effectively final, so pass per-iteration values explicitly, never through a
shared holder. Visibility is scope discipline: private by default,
package-private for the unit, public only as published API (§3). A static
mutable field is global state: it must be a constant, an explicitly owned
registry with a stated lifetime, or absent. In concurrent code, re-check
state after every suspension point (lock release, queue hand-off,
virtual-thread park) that lets another thread mutate it.

## 14. Resource Lifetime

Every `AutoCloseable` has exactly one owner, exercised through
`try`-with-resources: acquire in the resource specification, in acquisition
order; closing runs in reverse on every path — success, exception, `return`.
Register cleanup as acquisition succeeds, so a second resource closes even
when the third acquisition fails. Never rely on finalization, `Cleaner`, or
GC reachability for correctness; they are leak detectors of last resort.
Where ownership transfers (a returned stream the caller must close), the
Javadoc states the transfer and close obligation. A cleanup failure during
another exception becomes suppressed on the primary; on the success path it
is a real failure and must surface, not be logged into invisibility.
