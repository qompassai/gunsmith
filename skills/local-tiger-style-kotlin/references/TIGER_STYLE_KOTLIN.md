# Tiger Style for Kotlin

**Safety > performance > developer experience.**

For Kotlin applications, services, shared libraries, and device-facing
software, modeled on the Lua/Rust guides; an independent adaptation of
[TigerBeetle's engineering philosophy](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md),
not an official Kotlin or TigerBeetle standard.

| Policy | Baseline |
| --- | --- |
| Language | Pinned Kotlin 2.4.21 (2026-10-08; 2.4 supported to 3 Dec 2027; stdlib 18-month security window from 2.4.0); stable features by default |
| Build | Committed Gradle Wrapper, compatible plugin/JDK/SDK versions, reviewed dependencies |
| JVM | JDK 21 toolchain where the framework/plugin matrix supports it; bytecode/runtime targets declared separately |
| Format/tools | Four spaces, 100 columns; ktlint, Kotlin LSP, detekt, warnings-as-errors gate (§4); review functions over 70 lines |
| Deployment | Windows, Linux, macOS, Android, iOS, browser, Linux aarch64 services |
| Dev host | Arch Linux where supported; Apple final builds on a supported macOS host |
| Reviewed | 2026-10-15; target support is a dated snapshot, not a perpetual guarantee |

Kotlin fits client/service layers; Rust/Odin native workers, Lua controlled
tooling. A language earns its cost or stays out of the process.

## 1. Engineering contract

Each substantial operation identifies accepted input, maximum work, owner,
commit point, failure mode, cancellation behavior, and evidence. Budgets are
named configuration with units. Reject invalid input before expensive
allocation or publishing state.

Assertions cover internal facts; error paths cover expected external
failures. Type safety is not application security: authorization, deadlines,
queue admission, and secret handling remain application responsibilities.

Prefer direct, bounded implementations. Sealed hierarchies, extensions,
collection operations, and coroutines are welcome when cost and lifetime are
clear; do not mechanically translate Rust ownership or Lua naming.

Exceptions documented near the code (rule, reason, targets, owner, bound,
test/removal condition); no blanket whole-application exceptions.

## 2. Platforms and runtime choices

A target is **OS + CPU + runtime/ABI + SDK + dependencies + packaging**, not
an architecture name: `aarch64`/`arm64`/`ARM64` name one CPU family, but
Android, Apple, and GNU/Linux need different binaries. Per-deployment
starting points and evidence: platforms detail file.

Stable: Android, iOS, JVM desktop/server, Kotlin/JS. Beta: Kotlin/Wasm,
Compose web. Compose has its own matrix; neither table proves dependency
support (links: platforms detail).

Kotlin/Native `linuxArm64` is a Tier 2 **target**; Linux ARM64 is not a
supported host for final native binaries — build on a supported host, run on
the board. Apple finals require macOS. `macosX64` deprecated; `mingwX64` and
Android Native Tier 3. Android apps use the Android Kotlin/JVM toolchain,
not `androidNativeArm64` by default. Independent decisions: JVM on an ARM64
JRE needs no Native host support; a Compose "native distribution" bundles a
JVM and was not compiled with Kotlin/Native; desktop packaging has host
constraints.

## 3. Full-stack boundaries

Start with one service and explicit modules; add a process only for
independent deployment, fault isolation, hardware ownership, or measured
scaling. A shared repository is not shared mutable memory; database
internals never reach a phone (detail: platforms file). Clients treat server responses and restored state as
untrusted; common source sets use no desktop-only APIs; the service
authorizes each resource and operation; native workers sit behind versioned
IPC first (narrow C ABI only when in-process cost is justified);
CUDA/TensorRT stays out of ordinary clients; Lua embedding is not a sandbox
— capabilities are explicit. Clients call the API, the API authorizes and
admits jobs, workers execute and publish. API and queue may share a process
while keeping these ownership boundaries.

One versioned protocol specification and shared test vectors. Share validated
domain logic; keep platform permissions, native handles, ORM entities, and
UI state out of wire models. Network peers need not share a compiler version.

## 4. Toolchains and build trust

Pin compatible Kotlin, Gradle, Android Gradle Plugin, Compose, coroutines,
serialization, JDK, Android SDK/NDK, Xcode, and native SDK versions — an
exact tested combination, never a moving "latest."

Commit Wrapper, version catalog, dependency locks, and verification
metadata; review Wrapper changes as executable changes. Record the Gradle
JVM separately from the compilation toolchain: JDK 21 installed does not
establish minimum runtime or Android API compatibility. Review repositories,
plugins, transitive dependencies, and native downloads; verification
metadata from an untrusted first download does not establish authenticity
([Gradle verification](https://docs.gradle.org/current/userguide/dependency_verification.html)).

On Arch: rolling system tools separate from pinned project tools, AUR
PKGBUILDs reviewed, no sudo builds/installs, no disabling TLS verification,
no undeclared home-directory dependencies.

The load-bearing gate is the pinned compiler with warnings as errors; ktlint
and detekt run in the same CI lane. Pins (verified 2026-10-15, ktlint later;
evidence in the toolchain detail file): Kotlin 2.4.21; Kotlin LSP
v263.6379.0, **Alpha**, no Multiplatform support yet — KMP lanes lean on
compiler/Gradle output; ktlint 2.0.0 (re-pinned 2026-12-08, probe-verified on
primo, superseding 1.8.0) with one `.editorconfig`; detekt 1.23.8 built
against Kotlin 2.0.21 — re-check type-resolution findings against the
compiler, adopt stable 2.x when it ships. ktlint over ktfmt: rules in the
project's `.editorconfig`, not a preset replacing the baseline. A tool that
cannot run on a lane is recorded not run, never passed.

## 5. Structure and naming

`UpperCamelCase` types, `lowerCamelCase` functions/properties/locals,
`UPPER_SNAKE_CASE` true constants, lowercase packages; names carry units
(`outputBytesMax`, `retryCount`, `timeoutMs`, `queueCapacity`)
([conventions](https://kotlinlang.org/docs/coding-conventions.html)).

Four spaces, 100 columns, one ktlint version and `.editorconfig` in editor
and CI — no second formatter. Review functions over 70 lines at their
contract boundaries; do not split coherent logic into trivial wrappers.

Explicit public return types; visibility private, then internal, then public.
Extensions are clear operations on their receiver, never network access
hidden behind a property. Avoid `let`/`also`/`run`/`apply` chains that
obscure mutation or what `this` is.

## 6. Types, nullability, and state

Nullable types mark legitimate absence; outcome types mark expected failure.
Distinguish not found / not authorized / unavailable / invalid internally;
the external API may conceal distinctions that leak resource existence.

No `!!` on network data, database rows, Java platform types, saved UI state,
or FFI results. Validate Java/native nullability at the boundary; a cast
validates neither range nor authorization.

Sealed states over interacting booleans: a request is not queued, running,
cancelled, and committed at once. Define transitions and their lock or
event-loop owner. Value classes where they prevent confusion, without
assuming unboxing on every backend or serialization path.

`val` stops reassignment, not mutation; a `List<T>` view observes other
references' changes. Copy at ownership boundaries (budgeted) or use an
immutable representation. DTOs stay separate from domain objects;
deserialization/migration preserve factory invariants; `copy` must not
bypass validation.

## 7. Contracts and error handling

Untrusted invalid request: structured rejection, bounded nonsecret context.
Programmer-supplied argument: `require`. Broken internal state: `check`.
Normal absence: nullable. Recoverable failure: domain outcome or narrowly
handled exception. Cancellation: propagate, with owned cleanup.

Never rely on JVM `assert` for production validation (enabling differs from
`require`/`check`), and no required mutation inside an assertion
([exceptions](https://kotlinlang.org/docs/exceptions.html)). Catch specific
failures where recovery is owned; never catch `Throwable` into an empty
success, never generic-recover from out-of-memory. Messages are for humans;
machine decisions use stable codes and typed fields.

Rethrow `CancellationException` before translating failures — `runCatching`
captures it too. Application handlers preserve cancellation and expose no
stack traces or payloads to remote clients.

## 8. Bounds, arithmetic, and text

Bound input/decoded bytes, nesting, elements, fan-out, concurrent jobs,
retained output, elapsed time. Compressed requests expand; count-limited
queues retain payloads by reference.

Overflow is not an automatic error. Prove arithmetic before allocation sizes
and end offsets; validate narrowing. `Math.*Exact` is JVM-only, not common
code ([numbers](https://kotlinlang.org/docs/numbers.html)); the checked
slice-end helper is in the reference-module detail file. Allocation products:
validate dimensions and prove `count <= limit / elementBytes` before
multiplying (zero/negatives first); no floating-point byte counts. Policy
for 64-bit IDs over JavaScript/JSON: decimal strings avoid precision loss.

Separate UTF-8 bytes, UTF-16 units, scalars, graphemes; limits name the
quantity. Normalize only per domain, never filesystem bytes/identifiers by
accident; malformed encodings rejected or deliberately replaced at the
boundary. Money/exact counters exact; model output gets NaN/infinity rules
and tolerances; CPU/GPU agreement a numerical contract, not a universal epsilon.

## 9. Memory and resource ownership

Managed object memory does not own sockets, transactions, native buffers,
GPU work, or callbacks — those get explicit owners. Kotlin/Native's shared
heap and tracing GC are not a borrow checker
([Native memory](https://kotlinlang.org/docs/native-memory-manager.html)).

`use` for closeable APIs, `try/finally` otherwise; fallible commit/flush is
explicit; finalizers/GC are not completion mechanisms. No activity/window
references in long-lived singletons.

Primitive arrays when allocation predictability matters (`MutableList<Byte>`
is not `ByteArray` for planning). Bound serializer, snapshot, database, and
UI-state copies. Pooling must earn its complexity and reset ownership and
authorization state. Logical clearing is not secret erasure on a managed
runtime: minimize secret lifetimes, use platform credential storage, never
promise to wipe an immutable string.

## 10. Coroutines and cancellation

Work attaches to a lifecycle: request, screen, worker, service. No
`GlobalScope` in normal code; a long-lived scope has a shutdown owner and
keeps its task handles. Structured concurrency observes children; supervision
only for intentionally independent, individually handled siblings. `suspend`
can block: no blocking I/O or long CPU work on the UI thread, `runBlocking`
only at a reviewed entry boundary.

Bounded channels and worker limits, with a full-queue policy: reject,
suspend to a deadline, or replace obsolete work. Suspended producers retain
memory; a semaphore does not bound waiters. Observe `trySend`; define who
releases undelivered native resources.

Cancellation is cooperative: CPU loops check it, blocking native calls and
GPU kernels need their own termination design, and `withTimeout` does not
prove the external effect stopped. Acquire/use/close inside a protected
lifetime, completion/cancellation race included. Freshness tokens guard
publication of search, model, and diagnostic results, under the same owner
as publication: cancelling saves resources, rejecting stale completion
preserves correctness.

## 11. UI and mobile lifecycle

UI state is a bounded projection of domain state. Separate events, effects,
and rendering; rendering never launches a network request. Lifecycle-aware
collection, explicitly owned effects.

Test keyboard, mouse, touch, focus, screen readers, font scaling, contrast,
IME, rotation, resize, split-screen, low-memory restoration. Layout follows
available space and capabilities, not platform names.

Processes get suspended/terminated: minimal recovery state only, never
sockets, pointers, or secrets in saved UI state; platform background
scheduling/permissions, not a kept-alive service; foreground/background
budgets differ. Permissions at the feature boundary, unavailable state when
denied; test camera/GPU absence and disconnection. Browser client or remote
Jetson legitimately reaches a phone without accelerator dependencies.

## 12. Services, data, and offline operation

Ktor may own the API layer — engine/plugins deliberate, domain logic outside
handlers; its [project guide](https://ktor.io/docs/server-create-a-new-project.html)
is setup, not a security design.

Authentication, resource-level authorization, schema validation, and
admission limits precede expensive work. Bound headers, bodies,
decompression, uploads, WebSocket messages, connections, and result sets.
Parameterized queries, explicit transaction boundaries, and never trust an
object ID because your own UI sent it.

Tokens out of logs/URLs; established TLS/identity libraries; no reusable
server secrets in client bundles; outbound destinations restricted — a valid
URL is not an authorized target.

Retryable writes carry idempotency keys with bounded retention; a write
timing out after possibly committing is reported uncertain or reconciled by
operation ID — payments, deployments, inference jobs never blindly retried.
Offline outboxes: bounded bytes/count, sensitive state encrypted via platform
facilities, specified expiry, ordering, conflicts, tombstones, user-visible
failure. Persist jobs and schema versions, not coroutine state; upgrades
honor the compatibility window.

## 13. Operating-system boundaries

In brief (table: platforms detail): platform paths (Linux XDG,
Windows known folders, Apple sandbox/Application Support, Android
app-specific storage), file picker for user documents, reviewed symlink
policy with restrictive creation and bounded reads, executable and arguments
separate, OS credential facilities and no secrets in argv, platform service
manager at least privilege with graceful shutdown and bounded restart.

A path prefix is not containment (case, Unicode, reserved names, Windows
drive/UNC, separators, TOCTOU); handle-based operations where required.
Temp-file plus rename improves publication, not power-loss persistence or
Windows sharing semantics.

Supervise subprocesses by draining bounded stdout/stderr concurrently,
enforcing a deadline, terminating per policy, and waiting. Windows quoting
is not POSIX argv; never build a shell string from untrusted values.
`ProcessBuilder` is JVM-only, not commonMain.

## 14. Native and cross-language interfaces

Versioned IPC when isolation and ownership clarity beat call latency.
In-process: a small C ABI — fixed-width scalars, explicit byte lengths,
status codes, opaque handles. Kotlin collections, Rust trait objects, Odin
slices, and C++ containers are not shared binary layouts.

JNI (JVM/Android) is distinct from Kotlin/Native cinterop; JS/Wasm need host
bindings and cannot load a desktop `.so`. Pin cinterop dependencies, contain
experimental opt-ins in the adapter.

Write down allocation, freeing, borrowing, callback threads, and
unregistration. Pinning does not let foreign code retain memory past the
pin. Async native work completes by handshake; release only after foreign
access ends. Exceptions, panics, and unwinding stay in their own boundaries;
the ABI returns bounded errors. Odin uses the matching C convention and
establishes its context; Rust wrappers explain unsafe invariants.

## 15. Jetson and aarch64 deployment

Detail and budget equation: platforms file. Rules: each Orin is a specific board/BSP — preserve the tested Jetson
Linux/JetPack/CUDA/TensorRT set, record installed versions first, never
replace the board OS with Arch. Headless API/worker on an ARM64 JRE first if
measured memory and latency fit; measure the whole path before native. A
container image brings no host GPU driver; CPU emulation validates no GPU
behavior. `linuxArm64` does not make Kotlin a CUDA kernel: accelerator
adapter or inference service, CPU fallback only if promised, else explicit
unavailable. TensorRT engines are not assumed portable across OS/GPU/runtime.

## 16. Performance and reproducibility

Measure latency distributions, throughput, allocations, RSS, startup,
battery/power. JVM warmup/GC, Native GC, serialization, network, GPU
queueing, thermals dominate different deployments. Never block UI for
deterministic-looking timing; bounded batching/buffer reuse before
specialization/unsafe interop; advertised acceleration keeps its fallback.
Record CPU/GPU/SDK baselines. Sort keys when order matters; reproducible
seeds, explicit locales, monotonic clocks; no bitwise FP promise across
CPU/GPU orders unless implemented and tested.

## 17. Complete reference module

`BoundedBytes` (typed capacity rejection, no mutation on rejected append,
stdlib only, common-code core, JVM `main` self-check) and `checkedEnd`:
reference-module detail file. Uncompiled in the authoring environment; its
commands validate JVM behavior only.

## 18. Testing and release gates

Test zero, one, limit−1, limit, limit+1, invalid conversions, cancellation,
timeouts, failure before commit; rejected operations leave published state
unchanged. Property tests and bounded fuzzing for parsers, codecs, foreign
wrappers. Per-lane minimum evidence: platforms detail file.

`./gradlew --version`, then registered verification tasks; `check` proves
only what is wired into it, not every target (`gradlew.bat` on Windows;
inspect real task names). Build/sign in appropriate CI lanes; pin OCI
digests; distinct amd64/arm64 images; inspect native deps/libc — compile
success is not installation success. Upgrade/rollback/schema tests precede
migrations.

## 19. Editor integration and documentation

Markdown reference (e.g. `lua/config/lang/TIGER_STYLE_KOTLIN.md` in Diver),
not a Lua module. Same JDK, project model, formatter, compiler in Neovim,
terminal, CI: Kotlin LSP in the editor, ktlint owns formatting, detekt and
warnings-as-errors identical in both lanes, no duplicate analyzer.

Workspace trust covers Gradle import/build logic, tests, native tools, debug
launches; read-only editing works before trust. Async diagnostics carry
input version/buffer identity; stale responses rejected. Snippets marked
complete/fragment/template; only actual media referenced; safety contracts
never require scripts, remote images, or executable HTML.

## 20. Review card and validation

Checklist, validation, maintenance: toolchain detail. Claims checked
against official docs 2026-10-15; reference module uncompiled, no
desktop/mobile/Jetson/Android/Xcode/LSP validation — except ktlint 2.0.0
probe-verified on primo 2026-12-08. Revisit on version/support/SDK/FFI/
security/budget changes.

## Detail Files

- `~/workspace/custom-skills/local-tiger-style-kotlin/references/platforms-architecture-and-deployment.md`
  — deployment/layer/OS tables, diagram, repo split, Jetson detail, lane
  evidence. Open with `muse.read` for targets, layout, OS boundaries,
  Jetson, or lane claims.
- `~/workspace/custom-skills/local-tiger-style-kotlin/references/toolchain-evidence-and-review.md`
  — pin evidence, ktlint-over-ktfmt, Gradle fragment, 15-item checklist,
  validation, maintenance. Open with `muse.read` for pinning/upgrading or
  the full review.
- `~/workspace/custom-skills/local-tiger-style-kotlin/references/reference-module.md`
  — `checkedEnd`, complete `BoundedBytes`, API references. Open with
  `muse.read` for the worked examples.
