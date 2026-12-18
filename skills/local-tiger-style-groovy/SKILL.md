---
name: local-tiger-style-groovy
description: >
  Write or review Groovy code in the Owner's Tiger Style: safety-first Groovy standard with explicit contracts, assertions, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging Groovy - especially Gradle build logic, Jenkins shared libraries, and JVM services or scripts. Toolchain pairing: groovy language server (groovy-language-server, run as a Java jar) for LSP, no formatter catalogued in Diver for Groovy (npm-groovy-lint is catalogued as the linter, with an opt-in fix pass), no DAP adapter catalogued. Covers contract-first design with @CompileStatic as the default posture, def discipline, GString and truthiness traps, metaprogramming bans on production paths, GroovyShell evaluation security, bounded I/O and retries, and half-adversarial test splits. Trigger keywords: CompileStatic, def, GString, closure, Spock, Gradle, Jenkinsfile, metaclass, safe navigation, Elvis. See references/TIGER_STYLE_GROOVY.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires a JDK and Groovy (guide target: Apache Groovy 6.0, 5.0 supported) with the groovy language server jar for LSP support. Built for Neovim with the Owner's diver config (lsp/groovy_ls.lua; linters/npm_groovy_lint.lua); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: groovy
    lsp: groovy
    formatter: not-configured
    dap: not-configured
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Groovy

## Purpose

Apply the Owner's Tiger Style standard to Groovy code. Priority order,
always: **Safety > Performance > Developer Experience.** The full guide
lives in [references/TIGER_STYLE_GROOVY.md](references/TIGER_STYLE_GROOVY.md);
this file is the operational core. When the two disagree, the full guide
wins. Groovy's danger is its kindness: dynamic dispatch, truthiness
coercion, and GString interpolation all hide behaviour. This standard
makes the hidden explicit.

## Workflow

1. Declare the target up front: Apache Groovy version (6.0 current,
   5.0 supported), the JDK (17+ LTS for new work; Groovy 5.0 supports
   JDK 11–25), and the execution lane — application code, Gradle build
   logic, Jenkins pipeline, or throwaway script. The lane decides how
   much dynamism is admissible.
2. Lay the file out top-to-bottom: package, imports (no star imports),
   class or script body with constants first, public operations, then
   private helpers. `@CompileStatic` at class level is the default for
   anything that ships.
3. Validate external input by throwing a precise exception type;
   `assert` states programmer invariants only, and Groovy's `assert`
   is a real statement (it throws `AssertionError` with a rendered
   explanation and is not stripped by JVM flags) — keep it for
   invariants, never for user input or authorization.
4. Bound everything with named constants: input bytes, item counts,
   retries, subprocess output, HTTP response sizes, closure invocation
   fan-out.
5. Review against the checklist below before calling the code done.

## Operating Rules

- **Contracts first.** Every method answers: permitted inputs, rejected
  inputs, max work, what state changes, who owns each resource, failure
  behaviour. `@CompileStatic` (or `@TypeChecked` where full static
  compilation is impossible) is how the contract is machine-checked.
- **`def` discipline:** `def` is for script-local temporaries only.
  Fields, parameters, and return types are declared. A `def` in a
  public signature is an unreviewed `Object`.
- **Errors:** throw specific exception types (a domain exception or the
  precise JDK type); never catch `Throwable`/`Exception` and continue;
  never swallow with an empty catch. Groovy makes every exception
  effectively unchecked — that is a reason to be *more* explicit about
  what a method can throw, in its doc comment.
- **Absence discipline:** `null` checks are explicit (`x == null`,
  `x != null`). Groovy truth (`if (x)`) coerces empty strings, empty
  collections, zero, and `null` to false — use it only when all of
  those genuinely mean "absent", and never for numbers or strings
  whose empty/zero value is meaningful.
- **Strings:** `GString` (`"..."`) interpolates and is lazy and
  unequal to `String`; use single quotes for literals, double quotes
  only for real interpolation, and never interpolate into SQL, shell
  commands, or URLs (parameterize). A `GString` is never a map key.
- **Equality:** `==` calls `equals` (and `compareTo` for `Number`
  pairs) — know which one your types get. Decimal literals are
  `BigDecimal` by default; money and measures state their type and
  scale explicitly.
- **No metaprogramming on production paths:** no `metaclass` surgery,
  no `methodMissing`/`propertyMissing` catch-alls, no `GroovyShell`
  evaluation of anything not committed source. DSL magic belongs to
  reviewed DSL layers (§26 of the guide), not to business logic.
- **Processes and I/O:** Groovy's `String.execute()` and
  `File.text` conveniences hide bounds and encodings — production code
  uses `ProcessBuilder` with explicit argv, charset, deadline, and
  output caps, and reads files with explicit charset and size limits.
- **Concurrency:** GPars or `java.util.concurrent` with bounded
  queues and named thread pools; shared mutable state follows the JVM
  memory model, not Groovy's relaxed surface syntax. Closures that
  capture mutable locals are a data race with good PR.
- **Determinism:** map iteration in Groovy preserves insertion order
  for `LinkedHashMap` (the default literal) — wire formats sort keys
  explicitly anyway; never let a `HashMap` from Java interop define an
  output order.

## Output Contract

Groovy you produce for the Owner must: compile with `groovyc` clean,
carry `@CompileStatic` on shipped classes, declare types in public
signatures (no `def`), validate external input with explicit throws,
bound all input/loops/retries/output with named constants, keep
metaprogramming and dynamic evaluation out of production paths, and
pass the review checklist.

## Review Checklist

- [ ] Lane and versions declared (Groovy, JDK); `@CompileStatic` posture stated.
- [ ] No `def` in fields, parameters, or return types of shipped code.
- [ ] External input rejected by explicit throw; `assert` only for invariants.
- [ ] Groovy-truth coercions audited; explicit null checks where 0/""/[] are values.
- [ ] GStrings deliberate; no interpolation into SQL/shell/URL; no GString keys.
- [ ] Numbers typed on purpose (BigDecimal scale, long vs int); `==` semantics known.
- [ ] No metaclass/methodMissing magic, no GroovyShell on uncommitted text.
- [ ] Processes via ProcessBuilder with argv, deadline, output caps; files charset-explicit.
- [ ] Concurrency bounded with named pools; closure captures audited.
- [ ] Formatting consistent (no catalogued formatter — the file's own style is the gate).
