---
name: local-tiger-style-java
description: >
  Write or review Java code in the Owner's Tiger Style: safety-first Java standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Java - especially plain JVM services, CLI tools, and Android-adjacent library code. Toolchain pairing: jdtls (Eclipse JDT LS) for LSP (diagnostics, completions, code actions), google-java-format for formatting, java-debug (the JDT LS debug plugin) for DAP debugging. Covers contract-first design, null discipline with JSpecify annotations, checked/unchecked exception policy, bounded collections and executors, records and sealed types, virtual threads, and half-adversarial test splits. Trigger keywords: virtual threads, Optional, records, sealed classes, NullPointerException, equals/hashCode, Gradle wrapper, checked exceptions, JSpecify. See references/TIGER_STYLE_JAVA.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires a JDK 21+ toolchain (JDK 25 LTS is the primary target) with jdtls (Eclipse JDT LS) for LSP, google-java-format for formatting, and the java-debug plugin for DAP support. Built for Neovim with the Owner's diver config (lsp/jdt_ls, formatters/google_java_format, lua/dap/java, lua/scip/indexers/java); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    evidence:
        strength: reviewer
        supporting-families: 1
        maturity: provisional
    language: java
    lsp: jdtls
    formatter: google-java-format
    dap: java-debug
    scip_indexer: scip-java
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Java

## Purpose

Apply the Owner's Tiger Style standard to Java code. Priority order, always:
**Safety > Performance > Developer Experience.** The full guide lives in
[references/TIGER_STYLE_JAVA.md](references/TIGER_STYLE_JAVA.md); this
file is the operational core. When the two disagree, the full guide wins.

## Workflow

1. Declare the JDK up front: version, vendor/build, and bytecode level.
   New work targets JDK 25 (LTS); the language/runtime floor is JDK 21
   (LTS). Pin the toolchain in the build (Gradle toolchains or the Maven
   wrapper plus an explicit release), never whatever `java` is on PATH.
2. Lay the file out top-to-bottom: package declaration, imports, one
   public type per file — constants and nested types first, constructors,
   public operations, private helpers last. Put `@NullMarked` in
   `package-info.java` so non-null is the package default.
3. Validate external input by throwing a precise exception at the
   boundary; assert only programmer invariants — the JVM runs without
   `-ea` by default, so external rejection must never depend on `assert`.
4. Bound everything with named `UPPER_SNAKE_CASE` constants: input bytes,
   item counts, nesting depth, retries, thread pools, queues, captured
   output.
5. Review against the checklist below before calling the code done.

## Operating Rules

- **Contracts first.** Every method answers: permitted inputs (including
  nullability), rejected inputs, max work, what state changes, who owns
  each resource, failure behavior. State whether failure leaves state
  unchanged or partial.
- **Null discipline.** Non-null is the default under JSpecify
  `@NullMarked`; mark the exceptions with `@Nullable`. `Optional` is a
  return type only — never a field, parameter, or collection element.
  Reject null arguments at public boundaries with an explicit check;
  never return a null collection or array.
- **Errors:** checked exceptions for boundary conditions the caller can
  act on, unchecked for programming errors. Never catch-and-swallow;
  never catch `Throwable` outside a top-level boundary that logs, cleans
  up, and re-fails. Preserve the cause when wrapping. On catching
  `InterruptedException`, restore the interrupt flag or propagate.
- **Bound everything.** No unbounded executors, queues, caches, or
  retries. `Executors.newCachedThreadPool` and unbounded
  `LinkedBlockingQueue` capacities are defects, not defaults. Retries
  need an idempotent operation, a shared deadline, and bounded backoff.
- **Control flow:** early returns for invalid cases; exhaustive
  `switch` expressions over enums and sealed types with no `default`
  hiding a missing case. Ordinary loops for stateful work; streams only
  for simple transforms of already bounded collections.
- **Absence discipline:** distinguish "no result" (`Optional`), "empty"
  (empty collection), and "not applicable" (a named sentinel or a
  separate method). Never use a null or a magic value for any of them.
- **Names:** `camelCase` methods/variables, `PascalCase` types,
  `UPPER_SNAKE_CASE` constants, units in names (`payloadSizeBytes`,
  `deadlineMillis`). One public type per file, named for the file.
- **Types:** prefer records for immutable data carriers (validate in the
  compact constructor) and sealed hierarchies for closed variant sets.
  A record is shallowly immutable — copy mutable components in and out.
  `equals`, `hashCode`, and `compareTo` are one contract; override them
  together or not at all.
- **Formatting:** 2-space indent, 100 columns, one configured
  formatter — google-java-format 2.0.0, pinned in the build (Spotless)
  and in diver. Never run a second formatter or hand-wrap against its
  output.
- **Functions:** ordinary methods stay near or below 70 lines. No
  boolean flag parameters — use an enum or separate methods. Separate
  decoding, validation, computation, and I/O; return a stable shape for
  similar errors.
- **Resources:** one clear owner per stream, connection, and lock.
  Acquire in `try`-with-resources; register cleanup as acquisition
  succeeds. Never rely on finalization or `Cleaner` for correctness.
- **Security:** never deserialize untrusted Java-serialization streams;
  treat XML parsers and classpath contents as trust boundaries.
  Parameterized SQL, `ProcessBuilder` argv lists (never shell strings),
  validated URL schemes and destinations.
- **Processes:** every `ProcessBuilder` call gets an explicit argv,
  working directory, environment policy, deadline, and output bounds;
  a timeout has a cleanup owner that destroys, escalates, drains, and
  waits. Distinguish exit status, signal, timeout, and launch failure.
- **Concurrency:** virtual threads (final since JDK 21) for I/O-bound
  tasks, with bounded admission in front of any scarce downstream
  resource — never pool virtual threads, never treat them as a CPU
  speedup. Structured concurrency is still preview (JDK 27): do not
  build production contracts on it. Interruption is the cancellation
  protocol; shared state needs a happens-before story, not hope.
- **Determinism:** `HashMap` iteration order is not a wire format —
  sort keys or use an ordered map before serializing. Format numbers
  and dates with an explicit locale and time zone; inject `Clock` and
  randomness; use `SecureRandom` for tokens.
- **Comments explain why**, not what. Javadoc carries the public
  contract: units, nullability, thrown exceptions, thread-safety, side
  effects, and ownership of returned resources.

## Output Contract

Java you produce for the Owner must: compile at the declared JDK level with
no raw types and no unchecked-cast escapes, carry JSpecify nullability
on public APIs, throw precise exceptions on expected failures, assert
only internal invariants (and behave identically without `-ea`), bound
all input/loops/retries/pools/queues with named constants, close every
resource via `try`-with-resources, stay within 100 columns and ~70
lines per method, and pass the review checklist.

## Review Checklist

- [ ] JDK version, vendor, and bytecode level declared and pinned by a
      toolchain or wrapper; no PATH roulette.
- [ ] External input validated by explicit throw; invariants asserted
      (and valid without `-ea`).
- [ ] All input sizes, loops, retries, pools, queues, and output
      captures bounded by named constants.
- [ ] Nullability explicit (`@NullMarked` default, `@Nullable` marked);
      `Optional` return-only; no null collections returned.
- [ ] Checked/unchecked exception policy followed; no swallowed
      exceptions; interrupt flag honored; causes preserved.
- [ ] `equals`/`hashCode`/`compareTo` consistent; records defensively
      copy mutable components.
- [ ] Every resource has one owner; cleanup runs on failure paths.
- [ ] No Java deserialization of untrusted data; processes use argv
      form with timeout and cleanup owner.
- [ ] Concurrency bounded; virtual-thread use justified as I/O-bound;
      no preview APIs in production contracts.
- [ ] Output deterministic where persisted or tested; no `HashMap`
      order reliance.
- [ ] Methods ≤ ~70 lines, lines ≤ 100 cols, one formatter
      (google-java-format).
