# Tiger Style Groovy — Gradle, Jenkins, Documentation, Layout

Detail for `references/TIGER_STYLE_GROOVY.md`: host-pinned Groovy lanes. Open for Gradle build logic, Jenkins shared libraries, Groovy examples in prose, or scaffolding a repository.

## 32. Gradle Build Scripts

Gradle build scripts and plugins are Groovy (or Kotlin) running inside
Gradle's own Groovy version — the host pins the language (§2), and
build logic targets Gradle's API surface, which is only partially
statically checkable. Rules specific to the lane:

- Build logic that outgrows a few declarations moves to `buildSrc` or
  an included build as compiled classes, where `@CompileStatic` and
  tests apply. A 500-line `build.gradle` is a program pretending to be
  configuration.
- Tasks declare inputs and outputs (`inputs.files`, `outputs.dir`) so
  up-to-date checks and the build cache are honest; a task that reads
  undeclared files is a stale-output bug on a timer.
- No network, shell-outs, or environment reads at *configuration*
  time unless the value is a declared input; configuration runs on
  every invocation, including `gradle help`.
- Version catalogues (`libs.versions.toml`) and dependency locking
  carry §25's pinning discipline; dynamic versions (`1.+`) are
  forbidden.
- Custom task types are classes with `@Input`/`@OutputDirectory`
  annotations, not ad-hoc closures in the script.

---

## 33. Jenkins Shared Libraries

Jenkins pipelines run Groovy under the CPS (continuation-passing
style) transform on the controller's embedded Groovy; the constraints
are stricter than standalone Groovy and are stated here because
violating them fails at runtime, in production builds:

- Pipeline code is only partially `@CompileStatic`-able; library
  classes under `src/` are compiled more conventionally and should
  carry the static posture, while `vars/` step scripts stay small and
  delegate into `src/` classes.
- Objects kept between steps must be `Serializable` or confined to a
  `@NonCPS` method; a non-serializable field in a CPS-transformed
  class is a restart-time failure.
- `@NonCPS` methods cannot call pipeline steps; mark the boundary
  deliberately and keep such methods pure computation.
- Iteration and GDK methods have CPS quirks (some are not supported
  in sandboxed pipelines); prefer the forms the controller's script
  security configuration allows, and never request a sandbox approval
  to make unreviewed code pass — the approval *is* the review failure.
- Global variables and shared-library versions are pinned (`@Library('name@1.2.3')`);
  `@master`/`@main` library references make every build a supply-chain
  event (§25).

---

## 34. Groovy in Documentation

Code blocks in prose are real code: a `groovy`-fenced example is
extracted and compiled with the project's pinned `groovyc` before the
document ships, or it is visibly a fragment (a signature, a three-line
idiom) and labelled as one. Examples obey this guide — an example that
uses `def` in a signature or evaluates a string teaches the
anti-pattern (§30) no matter what the surrounding prose says. REPL
transcripts (`groovysh`) show the version banner line or are trimmed
with the elision marked.

---

## 35. Suggested Repository Layout

```text
project/
  build.gradle.kts          # or build.gradle; the build owns versions (§25)
  gradle/
    libs.versions.toml      # version catalogue
  src/
    main/groovy/ai/qompass/example/
      BoundedTotal.groovy   # shipped classes, one per file (§3)
    test/groovy/ai/qompass/example/
      BoundedTotalSpec.groovy
  scripts/
    rotate-logs.groovy      # shell-lane scripts, named as commands (§3)
```
