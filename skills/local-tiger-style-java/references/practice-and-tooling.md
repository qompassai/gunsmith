# Practice and Tooling — Expanded Rules

Detail for `TIGER_STYLE_JAVA.md` §§22–28: naming, formatting, documentation, dependencies, language engineering, Arch development, testing. Open when setting up tooling or debating a practice rule; the main guide carries the imperative form.

## 22. Naming

Packages lowercase, reversed-domain, short (`ai.qompass.bounded`). Types
`PascalCase` nouns; methods/variables `camelCase`; constants
`UPPER_SNAKE_CASE`; units in names (`payloadSizeBytes`, `deadlineMillis`).
A boolean reads as a question (`isClosed`, `hasCapacity`). No `I`-prefixed
interfaces or `Impl` implementations: name contract and mechanism
(`KeyStore`, `Pkcs12KeyStore`). Exception types end in `Exception` and name
the precise condition (`TooManyItemsException`), never `SomethingError` or a
bare `RuntimeException` thrown directly. Test methods name case and
expectation (`rejectsNullElement`, `totalAtExactLimitAccepted`).

## 23. Formatting

One configured formatter: **google-java-format 2.0.0** (estate pin, refreshed
2026-12-12 after verification on Maven Central; the previous 1.36.1 pin was
two majors stale). Google style: 2-space indent, 100-column limit, imports
sorted and unused imports removed by the tool. It is a decree formatter — no
per-project style configuration, deterministic output, nothing to bikeshed.
palantir-java-format (2.96.0, July 2026), its maintained fork with a 4-space
style, is legitimate but not the house formatter: the estate already pins
and wraps google-java-format, and a second decree buys an indent change at
the price of two formatters. One formatter per language. Pin the version in
the build (Spotless `googleJavaFormat("2.0.0")` or the Maven equivalent) so
CI and editor cannot drift; it requires a JDK 21+ runtime and the documented
`--add-exports` flags for `jdk.compiler` internals — the diver adapter
(`formatters/google_java_format.lua`) carries both, plus byte bounds. Never
run a second formatter in sequence or hand-wrap against its output:
formatter output wins (§1). A file it cannot parse is a defect, not an
exemption.

## 24. Comments and Documentation

Javadoc on public API carries the contract: parameter units/ranges,
nullability (§8), thrown exceptions and conditions, thread-safety, side
effects, ownership of returned resources (§14). `package-info.java` states
the package's purpose and `@NullMarked` (§3). Comments explain why — an
invariant, a bound's derivation, a JDK workaround with its JEP — not what the
next line does. Document preview/version-specific behavior at the site,
with the condition that retires it. Documentation examples must compile and
run without production credentials or network unless marked as integration
examples; a sample drifted from the compiler teaches errors confidently.

## 25. Dependencies

- **Pin the build tool.** Gradle: commit the wrapper and
  `distributionSha256Sum`. Maven: commit `mvnw` and
  `.mvn/wrapper/maven-wrapper.properties`. A system `gradle`/`mvn` of
  unknown version is PATH roulette (§2).
- **Pin every version.** No dynamic versions (`1.+`, `latest.release`,
  ranges), no `-SNAPSHOT` in anything that ships. Manage centrally (Gradle
  version catalog or platform/BOM; Maven `dependencyManagement`) so a
  version is stated and reviewed once.
- **Verify artifacts.** Gradle dependency verification
  (`gradle/verification-metadata.xml`, checksums at minimum) or the Maven
  equivalent fails on a changed artifact; dependency locking fails on a
  changed resolution. Use at least one.
- **Review what arrives.** A new dependency runs with full process
  authority (§18): check provenance, maintenance, transitive fan-out, and
  license; prefer the JDK and libraries already present. A vulnerability
  scan (OSV/dependency-check) reports known CVEs in what you declared —
  nothing about what you should not have declared.

## 26. Language-Specific Engineering

- **Records** (JDK 16, JEP 395): default data carrier; validate in the
  compact constructor — a record constructible invalid is a class with
  better marketing. Shallow: a record holding a `List`/array aliases its
  contents; copy in the constructor and on access, or hold only immutable
  components (§11).
- **Sealed hierarchies** (JDK 17, JEP 409) + **pattern matching**
  (`instanceof` patterns JDK 16; `switch`/record patterns JDK 21) make
  closed variant sets exhaustive at compile time (§6), replacing visitor
  boilerplate and `instanceof` chains.
- **`equals`/`hashCode`/`compareTo` are one contract.** Equal objects need
  equal hash codes; `compareTo` inconsistent with `equals` breaks sorted
  collections silently; mutable fields in `equals` corrupt hash collections
  when they change. Records and enums get it right by construction.
- **Streams:** bounded transform of a materialized, bounded source (§6): no
  side effects in `map`/`filter`, no I/O in pipelines, no stream where a
  two-line loop is clearer, `parallelStream` essentially never (§16).
  Collectors allocate; count it in hot paths.
- **Type erasure is real:** no `new T()`, no `instanceof List<String>`, no
  arrays of parameterized types. Runtime type information takes an explicit
  `Class<T>` token.
- **Reflection/annotation processing** have their own failure modes: treat
  processors as build dependencies (§25), reflective access as a security
  decision (§18).
- **Android-adjacent libraries** play by two rulebooks: language level is
  not API availability — no virtual threads or structured concurrency on
  the Android runtime, many `java.*` APIs only via API levels or
  core-library desugaring, §2's desktop assumptions do not transfer. Stay on
  the intersection (records, sealed types, pattern matching within the
  toolchain's desugaring limits), state minimum API level beside bytecode
  level, and never let a desktop-JVM idiom cross unexamined.

## 27. Arch Linux Development

Supported Arch install, coherent full-system updates, no partial upgrades.
Estate JDKs are 17 and 21 (per shell/project via `archlinux-java`); JDK 25
is present on primo as `java-25-openjdk` (verified October 2026), so new
services start on it directly. Estate Gradle is 9.8.1, invoked through each
project's wrapper (§25). Prefer distribution packages (`jdk25-openjdk`,
`jdk21-openjdk`, `jdk17-openjdk`, rolling `jdk-openjdk`) meeting the
declared toolchain contract; review AUR `PKGBUILD`s, sources, checksums, and
hooks before any AUR tool — a formatter or LSP from the AUR is code in your
build path (§18). Build as an ordinary user; never `sudo` for project
package managers. User applications keep configuration, caches, state, and
temporary files in proper XDG locations, honor explicit overrides, and do
not assume the current directory is trusted. No credentials in a repo, build
cache, environment dump, or command line. Run project build code only after
reviewing the repository and its dependencies. Validation recipes and the
suggested repository layout: `toolchain-and-layout.md`. Verify the
production launch line matches its runbook: no accidental `-ea`, no
assert-only invariant (§4). Choose one authoritative static-analysis policy —
JDT LS diagnostics plus Error Prone/NullAway or the Checker Framework for
nullness beyond annotations (§8) — and explain genuine tool differences
instead of globally suppressing diagnostics. Debugging pairs with it:
java-debug (the JDT LS debug plugin) provides DAP debugging (diver's
`lua/dap/java`); launch configurations are reviewed, pinned project state.

## 28. Testing

JUnit is the estate runner (JUnit 6 current; Java 17 baseline, already
exceeded by the §2 floor). Split roughly evenly: validation (contract holds)
and adversarial (contract resists violation). Cover missing values (null
where non-null promised, null elements), false/zero, empty, maximum count,
one past maximum, oversize, wrong types at raw boundaries, negatives,
integer overflow at the exact boundary, resource exhaustion (full queues,
closed streams, interrupted threads). Run boundary validation with
assertions disabled as well as enabled (§4). Concurrent components: timeout,
cancellation and interrupt restoration, sibling failure in a shared scope,
cleanup after failure, stale results after a newer generation committed.
Property tests (jqwik): bounded generators, fixed seeds or recorded failing
examples. Every test gets a timeout — a hung test also eats the CI budget.
