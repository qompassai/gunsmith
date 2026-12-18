# Kotlin toolchain evidence and review — detail

Detail for `TIGER_STYLE_KOTLIN.md`. Open when pinning or upgrading the
toolchain, justifying the formatter choice, or running the full review
checklist. Pins were verified against the tools' official release pages on
2026-10-15 unless a later date is stated.

## Toolchain pairing

The compiler is the authority; the tools below serve it, and each is pinned
like any other dependency.

| Role | Tool | Pin / state (verified 2026-10-15 unless dated later) |
| --- | --- | --- |
| Language baseline | Kotlin | 2.4.21 (2026-10-08); 2.4 line supported to 3 Dec 2027. See [Kotlin releases](https://kotlinlang.org/docs/releases.html) |
| LSP | Kotlin LSP (`kotlin-lsp`, JetBrains) | v263.6379.0. The project is **Alpha**: it provides IntelliJ-powered diagnostics, completion, and quick fixes, ships a standalone archive for editors other than VS Code, and does not yet support Kotlin Multiplatform projects — a KMP lane therefore leans on compiler and Gradle output, not server diagnostics. See the [kotlin-lsp releases](https://github.com/Kotlin/kotlin-lsp/releases) |
| Formatting | ktlint | 2.0.0 (re-pinned 2026-12-08 under the version-of-record rule: primo's installed 2.0.0 is the fleet's version of record and passed the T-B probe — clean Kotlin sample rc=0, violation control rc=1; record `~/workspace/night-hardening-20261208/T-B/VERSION-RULE-20261208.md`). This supersedes the 2026-10-15 pin of 1.8.0, when the 2.0 line was alpha-only; the 2.0 line has since shipped as a stable release and is installed and probe-verified on primo. One pinned version and one committed `.editorconfig` express the guide's four-space, 100-column baseline. See the [ktlint releases](https://github.com/ktlint/ktlint/releases) |
| Static analysis | detekt | 1.23.8, the current stable release. It was built against Kotlin 2.0.21, so on the 2.4 baseline run it as the named analyzer and re-check type-resolution findings against the compiler before treating them as defects; the 2.0 alphas are built against Kotlin 2.4 but an alpha is not a Tiger Style gate — adopt a stable 2.x when one ships. See the [detekt releases](https://github.com/detekt/detekt/releases) |

Why ktlint and not ktfmt as the formatter: ktlint's rules are expressed in the project's own
`.editorconfig`, so the four-space, 100-column baseline above is configuration the project
owns; ktfmt formats to its preset style families instead, which would silently replace the
baseline rather than enforce it. ktlint also keeps formatting and the detekt formatting rule
set on one engine, so editor, CI, and analyzer cannot disagree about style.

A JVM-only Gradle Kotlin DSL **fragment**, inside an already configured compatible Kotlin
project, is:

```kotlin
kotlin {
    jvmToolchain(21)
}
```

This selects a toolchain; it does not configure all Kotlin Multiplatform targets or Android.
Do not paste an application-wide KMP build script from a guide without checking the selected
plugin's current DSL and supported SDK combination.

## Review checklist

- [ ] Runtime, host, OS, CPU, SDK, and package support are separately recorded.
- [ ] Kotlin/JVM, Android, Native, JS, and Wasm APIs are kept in their proper source sets.
- [ ] Toolchains, Wrapper, repositories, dependencies, and native artifacts are reviewed/pinned.
- [ ] External data is validated before allocation, indexing, authorization-sensitive use, or mutation.
- [ ] State and errors are explicit; no default-success path hides a failed operation.
- [ ] Integer sizes, text units, serialized IDs, and numerical tolerances are defined.
- [ ] Aggregate memory, producer count, queues, I/O, retries, and time have limits.
- [ ] Every task, native buffer, handle, and callback has a lifecycle owner.
- [ ] Cancellation is propagated and stale completions cannot publish results.
- [ ] UI effects, background work, accessibility, and restoration are tested per platform.
- [ ] Protocol/database changes preserve the declared compatibility and idempotency contract.
- [ ] Foreign code uses a reviewed ABI, thread model, and allocator/completion contract.
- [ ] Jetson artifacts match the actual board/runtime stack and have hardware evidence.
- [ ] Packaging, signing, update, rollback, and runtime tests cover every claimed target.
- [ ] Documentation distinguishes observed results from proposed architecture and templates.

## Validation record

The attached Lua and Rust guides were reviewed; platform and language claims
were checked against the linked official documentation. Markdown structure
and source-fence layout were checked locally. As of the 2026-10-15 review a
JVM was available but no Kotlin compiler was installed, so the reference
module and Gradle fragment were not compiled or executed, and no
desktop/mobile/Jetson deployment, formatter, Android SDK, Xcode, or Kotlin
language-server validation was performed; the toolchain pins were a
documentation check only. One later exception: ktlint 2.0.0 was installed
and probe-verified on primo on 2026-12-08 (see the table above). The rest
of the not-run list stands until evidence replaces it — a tool that cannot
run on a lane is recorded as not run for that lane, never as passed.

## Maintenance

Revisit the guide when language/toolchain versions, target support, SDKs,
foreign interfaces, security policy, or resource budgets change. Keep
target-specific exceptions and their evidence next to the affected
implementation.
