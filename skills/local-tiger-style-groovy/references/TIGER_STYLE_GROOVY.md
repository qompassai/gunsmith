<!-- TIGER_STYLE_GROOVY.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Groovy

> **Safety first. Performance second. Developer experience third.**

**Version:** 1.0 · **Target:** Apache Groovy 6.0 (5.0 supported), JDK 17+ LTS · **Line width:** 100 columns, subject to formatter · **Method threshold:** 70 lines · **Platform:** Arch Linux; JVM-portable core, explicit OS adapters

## 1. Contract

Independent TigerBeetle Tiger Style adaptation (structure: Lua guide v1.0; Detail Files), not an official standard. Hierarchy: (1) correctness, invariants, bounds, authority; (2) predictable resources, measured costs; (3) readability, reviewability, testability.

Dynamic dispatch, coercions, and metaprogramming hide behaviour; shipped Groovy reads like the JVM code it becomes — inputs, failures, maximum work, state, owners visible. A compiler check is evidence, not a trust boundary. **MUST** = safety requirement; **SHOULD** = default changeable with documented reason; facts and policy stay separate. Each public operation records **input → validation → bounded computation → validated change → commit → cleanup** and its failure state (unchanged, partial, or recovery).

## 2. Language and Runtime

Declare Groovy line, JDK, and lane. Current: **6.0** (6.0.0, 2026-09-19); **5.0** (2025-08; JDK 11–25) remains wide in Gradle/Jenkins, whose embedded Groovy is the host's — build logic/shared libraries target the host version, stated in the build file. New standalone work: JDK 17+ LTS. Groovy compiles to JVM bytecode, interoperating with Java both ways.

- **Dynamic by default:** runtime dispatch on all argument types (multiple dispatch), `MissingMethodException` at call sites, little compile checking. `@CompileStatic` = Java-like dispatch/checking; `@TypeChecked` checks without fully static codegen. This guide sets the dial to static (§26).
- **Coercion everywhere:** truthiness (§8), `==` (§9), implicit conversions (List→array, String→File in some APIs). Relied-on coercions are idiomatic-and-visible or removed.
- **Mutable metaclass:** any code can add methods to any class at runtime — DSL superpower, supply-chain hazard (§18, §26).
- **Scripts vs classes:** top-level statements become a `Script` run in `run()`; untyped script variables land in the *binding*, not fields, invisible to static compilation. Shipped code is classes; scripts are the shell lane (§13).

Toolchain: LSP = Groovy language server jar, provisioned per project/machine (Diver `lsp/groovy_ls.lua`); lint = `npm-groovy-lint` (CodeNarc wrapper, Diver `linters/npm_groovy_lint.lua` for `*.groovy`/`*.gradle`/Jenkinsfiles, opt-in fix); no standalone formatter (§23); DAP/SCIP not configured (debug via JVM tooling). A missing tool is a missing gate: verify before relying (§27).

## 3. File and Module Layout

One public class per file, named after it, package matching directory, no default package. Shell scripts are named after their command, stated in the header. Class order: constants, fields, constructors, public operations, private helpers. Imports explicit/alphabetical, no star imports beyond implicit defaults (`java.util`, `java.io`, `groovy.lang`, peers); import explicitly any unplaceable name. No threads/connections/config at class-load; static initialisers assign constants only.

## 4. Assertions

`assert` is always enabled (no JVM flag strips it), throwing `AssertionError` with a rendered expression tree (power assert): invariants/internal postconditions only. External rejection is an explicit precise `throw` (§7) — invariant failure is a bug, bad input is a Tuesday. No side effects/authorization inside `assert`. Assert scalars/sizes, not aggregates (rendering leaks graphs/secrets, §18). Preconditions documented (units, ranges, null policy) *and* enforced.

## 5. Bound Everything

`file.text`, `url.text`, materialised ranges, and stream pipelines are unbounded by default. Name bounds: `INPUT_BYTES_MAX = 1_048_576` (files/HTTP/stdin), `ITEM_COUNT_MAX = 1_024` (external collections), `TOTAL_MAX = 1_000_000` (sums, retries×size), `RETRY_COUNT_MAX = 3` with deadline, `OUTPUT_BYTES_MAX = 65_536` (subprocess capture), `DEADLINE_MS = 10_000` (external calls); check `size()` before `addAll`/collect. Exceeding a bound throws naming it — never silent truncation, unasked `take(n)`, or production `OutOfMemoryError`. Ranges come from validated counts (a hostile `n` is an allocation); external lazy iterators/streams end in a counted terminal operation.

## 6. Control Flow

Guard clauses, early returns. Loops for stateful work; closure pipelines (`collect`/`findAll`/`inject`) only for pure bounded transforms. `switch` is `isCase`-driven (types/ranges/collections/closures): use where case semantics are the point; statically, cases are types/constants; `break` required unless returning; one switch style (classic/arrow) per file. Closure parameters typed across boundaries; local `{ it }` fine, guessed `it` not. External recursion: explicit stack, depth cap (§5).

## 7. Error Handling

Checked exceptions are unenforced (any method may throw any `Throwable`, even statically compiled), so `@throws` entries are a reviewed contract checked against the body. Throw precise types (domain hierarchy, `IllegalArgumentException`/`IllegalStateException`/`IOException`); bare `RuntimeException("bad")` is an unreviewed shrug. Catch narrowly where interpretable; `Exception` log-and-continue forbidden; `Throwable` only at a top boundary that rethrows/exits nonzero. Type every catch (untyped = `Throwable`). Cleanup via `finally`/`withCloseable`/try-with-resources; cleanup-plus-swallow is still a swallow. Production `MissingMethodException`/`MissingPropertyException` = dynamic surface leaked past §26. Failed coercions throw; do not pre-empt with truthiness (§8).

## 8. Absence, Null, Defaults

Test `null` explicitly. Safe navigation `x?.size()` suits expected null but hides which link was null — split chains over two. **Groovy truth:** `null`, `false`, `0`, `'\0'`, empty string/collection/map/array, exhausted iterator are false. Truthiness allowed for collections/strings where emptiness is the criterion; numbers/booleans always compared explicitly. **Elvis** `x ?: fallback` fires on truthiness (`count ?: 10` replaces legitimate `0`): write `x != null ? x : fallback`, or Elvis only where falsy set = fallback set. Default parameters are generated overloads for genuine optionality, trailing only. Java `Optional` stays at the boundary, unwrapped once; never mix `Optional`/`null`/truthiness in one expression.

## 9. Numbers, Counts, Units

Decimal literals are `BigDecimal` (`1.5`, `G` explicit): state types (`BigDecimal price`, `double ratio`, `long bytes`). Integer literals widen `Integer`→`Long`→`BigInteger`; counters past 2^31 are `long` at birth. Numeric `==` is `compareTo` across types (`1 == 1.0`, `1 == 1.00`); compare typed values where representation matters. `/` yields decimal (`5/2 = 2.5`); integer division is `intdiv`/`Math.floorDiv` — `/` in counting code is reviewed. `BigDecimal` division names scale/rounding (`divide(d, scale, RoundingMode.HALF_UP)`); money is named-scale `BigDecimal` or integer minor units. Units in names (`timeoutMs`, `sizeBytes`, `retriesMax`); bare `timeout` is a defect. Prefer exclusive `IntRange`/object ranges (`0..<n`) for indices.

## 10. Collections and Data Shapes

Know literal types: `[1,2]` is `List`/`ArrayList`, `[a:1]` is `LinkedHashMap`; declare types at boundaries. GDK methods (`collect`, `findAll`, `groupBy`, `sum`, hundreds more) are the idiom and allocate; pipelines only over bounded data, re-read as loops when unbounded. Never mutate while a closure iterates (`ConcurrentModificationException`); transform into a new collection. `as` coercions (`[1,2] as Set`, `map as Bean` by property name) are real conversions — deliberate, never a cast that "usually works"; prefer compiler-checkable forms. Spreading (`*.name`, `f(*args)`) hides fan-out: bound-check external spreads (§5). Stored caller collections are copied or wrapped unmodifiable, stated which (§11).

## 11. State and Mutation

Fields `private` by declaration — a property is field + generated accessors, not encapsulation; controlled mutation = written accessors or `final` + read view. `@Immutable`/records default across layers; mutable holders named as holders. Builders mutate in a bounded phase, freeze at `build()`; half-built objects never escape. Static mutable state only in a named synchronized registry with documented lifecycle; the script binding is global state too. Validate all, then mutate (§1).

## 12. Method Design

Near/below 70 lines. Typed parameters; past five, an options object — a `Map` parameter only in dynamic DSL layers, never static code. Named arguments (map sugar) likewise a smell outside Gradle/Jenkins. One return shape or throw; `null` = not-found only if documented. Closure parameters last, typed (`Closure<Integer>`), contract documented (call count, threading, `delegate`/`owner`); convention-set delegates say so loudly. Overloading + defaults + dynamic dispatch: at most one per family. Multiple dispatch can select differently from Java on subtype overloads; static compilation removes this, dynamic families are tested with production runtime types.

## 13. Scope

Smallest scope: locals, fields, rarely justified statics; script bindings widest/least visible, shell lane only. Shadowing beyond one closure level is renamed. Closures capture by reference — capture a final copy (`final int snapshot = count`) when one escapes. `this`/`owner`/`delegate` are distinct; resolution strategies (`DELEGATE_FIRST` etc.) belong to the DSL layer, named in doc comments. Explicit visibility on shipped methods; unmodified = public, accidental public is a finding (package-private is the field/property default).

## 14. Resource Lifetime

One owner, deterministic close per `Closeable`: `withCloseable`/`withStream`/`withReader`, try-with-resources, or convenience methods (`file.eachLine`) that close what they open. Whole-resource readers (`file.text`/`bytes`) bounded (§5) or streaming with a byte budget. JDBC/HTTP/process handles likewise; a `Process` is reaped by its starter (§20). Cleanup reverse-acquisition, registered as acquisition succeeds; half-built pipelines tear down on the full path. No `finalize`; no "script ends soon" in Gradle daemons/Jenkins controllers.

## 15–16. Memory and Performance

GDK stages allocate per stage — fine over bounded data; a profiled hot pipeline becomes an indexed loop/lazy iterator chain, measurement recorded. GStrings retain interpolated values, build lazily, never equal same-content `String`s: `toString()` at storage boundaries, never map keys. Closure retention (listeners, delegates) is the leak shape; registrations carry deregistration (§14). Metaclass changes are process-global (§26). Cap large `byte[]`/buffers; uncapped `ByteArrayOutputStream` is an unbounded buffer.

`@CompileStatic` is the performance posture; dynamic hot paths are findings. JMH/profile before optimising; measure on the pinned version (5/6 changed GDK costs). Primitive locals avoid boxing. `StringBuilder` for loop building (`+=` quadratic). Repeated regexes bind a compiled `Pattern` (`~/.../` compiles per evaluation unless bound via `~pattern`); slashy strings suit patterns/paths, still interpolate `$`, and end at unescaped `/`.

## 17. Determinism

Map literals preserve insertion order; Java/JSON maps do not. Serialised/hashed/golden output sorts keys; set order never reaches output. Inject `Clock`/seeded `Random`/`SplittableRandom` where outputs depend on them; read wall clock at the boundary. Name `Locale` for case/formatting/collation. State floating/`BigDecimal` serialisation scale (§9).

## 18. Security

- **Dynamic evaluation is code execution:** `GroovyShell.evaluate`, `GroovyClassLoader.parseClass`, `Eval.me`, `ScriptEngine` on uncommitted text forbidden. Genuine user-Groovy evaluation is isolated: `SecureASTCustomizer` (restricted imports/star imports/method definitions), allow-list classloader, `TimedInterrupt`-style timeout, security review.
- **`@Grab`/Grape** forbidden in shipped code; dependencies come through the build (§25).
- **Interpolation ≠ parameterisation:** GStrings into SQL/shell/LDAP/XPath are injection. Sole sanctioned form: `groovy.sql.Sql` GString → prepared statement; concatenation into `execute(String)` forbidden.
- Monkey-patching dependencies vetted at adoption, forbidden at runtime (§25–26). No Java native deserialisation of untrusted bytes; `XmlParser`/`JsonSlurper` state hardening (no external entities; size/depth bounds).
- Secrets never in GString logs, `assert` renderings, or exception messages.

## 19–20. Filesystem and Processes

`java.nio.file.Path` + `resolve`, never string concatenation; normalised containment check before I/O under a caller root. Observable writes are atomic (sibling temp + `Files.move(ATOMIC_MOVE)`); `file.text =` truncate-write only for build outputs. Explicit charset on every read/write (`getText('UTF-8')`, `withReader('UTF-8')`). Symlink policy per feature: follow user-chosen inputs, refuse in untrusted trees (`LinkOption.NOFOLLOW_LINKS`, real-path checks). Temp files via `Files.createTempFile` in a stated directory, creator deletes. Secret files `0600` at creation (`PosixFilePermissions`).

Processes via `ProcessBuilder` argv `List<String>`: no shell string/interpolation, explicit `directory()`, pruned `environment()` (`"cmd".execute()`, `<<` pipes, `AntBuilder` hide argv). Each call: deadline (`waitFor(timeout, unit)`, `destroyForcibly`, corpse owner), both streams drained concurrently with caps (blocked stderr = classic deadlock), exit check throwing with status + captured tail. `|` pipeline sugar is shell-lane only; shell lanes (scripts, Gradle `exec`) name their shell, `bash -euo pipefail` where bash is meant.

## 21. Concurrency

JVM memory model governs; closures change nothing. Shared mutable state: synchronized, confined, or immutable; cross-thread mutable capture is a race (§13). `java.util.concurrent` bounded queues + named threads by default; GPars adopted deliberately as a dependency. Unbounded `newCachedThreadPool`/queues are findings. `@Synchronized` (private lock) over `this`. Parallel stages: pure transforms only. Timeout is a request, cleanup is joined, stale cancelled results cannot publish (§1).

## 22–24. Naming, Formatting, Documentation

`PascalCase` classes, `camelCase` methods/variables, `UPPER_SNAKE_CASE` constants, lowercase dotted packages, kebab-case script files, predicate boolean accessors (full table: Detail Files). Names carry units; `data`/`obj`/`result2` fail review. A getter doing I/O is renamed to method shape (`obj.value` ≡ `obj.getValue()`). Tests mirror classes (`BoundedTotalTest`/`Spec`).

No Diver formatter (`formatter: not-configured`): `npm-groovy-lint --fix` is a gate only by recorded project decision, pinned, whole-tree. Until then: 4 spaces (Gradle/Jenkins convention), no tabs, 100 columns, alphabetical single imports, same-line braces, spaced operators/commas, no aligned columns. File consistency beats any single choice; mixed files reformat wholesale in their own commit.

Groovydoc (`/** ... */`, `@param`/`@return`/`@throws`) carries contracts: inputs/units/ranges, null policy, unchecked `@throws`, side effects, threading, failure atomicity, DSL delegates (at the method, not a wiki). Comments say why dynamic-looking code is safe or static annotation absent; restating/commented-out code is deleted. Prose examples: §34 in Detail Files.

## 25. Dependencies

Build-managed (Gradle/Maven), pinned, locking/BOM; `@Grab`/`files()` jars are not management. Groovy itself (`org.apache.groovy:groovy`) is pinned, updated deliberately (6.0/5.0 GDK additions differ); libraries publish Groovy/JDK floors. Metaclass-patching/`ExpandoMetaClass`/GDK-replacing libraries rejected unless the chosen DSL framework. Spock/JUnit test-scoped; Spock pairs with the Groovy line (2.x = 4/5-era — verify Groovy 6 pairing, record in the build file). Transitives reviewed, pinned, scanned.

## 26. Language-Specific Engineering

- **Static posture:** `@CompileStatic` at class level (`@TypeChecked` only for documented dynamic interop); deviations per-method with reasons. Statically, `def` is still `Object`, selection is Java-like, closures coerce to SAM types.
- **Properties are accessors:** check cost/side effects of foreign property access once, then trust.
- **`methodMissing`/`propertyMissing`:** reviewed DSL classes only; elsewhere they turn compile errors into runtime mysteries.
- **Traits** over deep inheritance for orthogonal behaviour; conflicts (last-declared wins) tested.
- **AST transforms** are compile-time code: project-defined ones reviewed like compiler changes; standard ones (`@CompileStatic`, `@Immutable`, `@Slf4j`-style logging, `@Synchronized`) named in review.
- **Builders** (`MarkupBuilder`/`JsonBuilder`/`StreamingJsonBuilder`, closures-with-delegates): bounded output (§5), validated input; raw external maps are structured injection.
- **`tap`/`with`** for construction; a `with` reading like a method becomes one.

## 27. Arch Linux Development

Verify the toolchain (`pacman -Q groovy`, `groovy --version`, `groovyc --version`) before trusting §2. Compile gate: `groovyc`; lint gate: `npm-groovy-lint --path src/main/groovy --failon warning` once installed. JDK = distro LTS unless the project pins one (`pacman -Q jdk-openjdk`); Gradle via wrapper only. The LSP jar is not the compile gate. Exact commands: Detail Files.

## 28. Testing

Half validation, half adversarial; Spock/JUnit 5 at the pinned pairing (§25). Self-checking `main` suits reference classes, not suites. Validation: boundaries (empty, one, exactly max, total at cap), postconditions, property tests (jqwik/`where:`) with recorded seeds. Adversarial: forbidden null; `GString` for `String`; count/total one past caps; negatives; `Long` narrowing (assert the *build* rejects it); truth traps `0`/`""`/`[]`; closure-capture mutation; metaclass pollution between tests (random order); missing/oversized files, nonzero exit, timeout.

## 29–30. Review Checklist and Anti-Patterns

- [ ] Lane/versions declared; host Groovy respected for Gradle/Jenkins.
- [ ] `@CompileStatic` posture stated, deviations reasoned; no `def` in shipped signatures.
- [ ] Explicit throws for external input; `assert` invariants only; bounds named (§5).
- [ ] Truthiness/Elvis audited (§8); GStrings deliberate, none into SQL/shell/URL or as keys (§18).
- [ ] Number types/scale/rounding deliberate; `/` vs `intdiv` audited (§9).
- [ ] No metaclass surgery, `methodMissing`, or evaluation of uncommitted text (§18, §26).
- [ ] `ProcessBuilder` argv + deadline + drained capped streams; one owner per resource (§14, §20).
- [ ] Bounded named concurrency pools; captures audited (§21); formatting consistent (§23).

Anti-patterns/reference (§30–31): Detail Files.

**Final rule:** limits, invariants, transitions, owners, failure behaviour, and external capabilities are identifiable without reverse-engineering hidden conventions.

## Detail Files

- `~/workspace/custom-skills/local-tiger-style-groovy/reference-and-arch-gates.md` — exact Arch commands and the full `BoundedTotal` reference module (§27, §31). Open with `muse.read` to compile/run or copy it.
- `~/workspace/custom-skills/local-tiger-style-groovy/gradle-jenkins-lanes.md` — Gradle (§32), Jenkins CPS/shared libraries (§33), documentation examples (§34), repository layout (§35). Open with `muse.read` for build logic/pipelines/scaffolding.
- `~/workspace/custom-skills/local-tiger-style-groovy/naming-and-anti-patterns.md` — naming table (§22) and anti-pattern pairs (§30). Open with `muse.read` when naming or reviewing.
- `~/workspace/custom-skills/local-tiger-style-groovy/sources.md` — provenance and references V1–V6 (§36), reviewed 2026-10-17. Open with `muse.read` to verify claims.
