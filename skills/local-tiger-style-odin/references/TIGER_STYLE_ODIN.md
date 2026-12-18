# Tiger Style for Odin

**Safety > performance > developer experience.**

A coding standard for Odin libraries, native workers, services, desktop components, and Linux
aarch64 device software, modeled on the supplied Lua/Rust guides; an independent adaptation of
[TigerBeetle's engineering philosophy](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md),
not an official Odin or TigerBeetle standard.

| Policy | Baseline |
| --- | --- |
| Toolchain | Exact reviewed Odin release/commit and matching base/core/vendor tree |
| Foreign toolchain | Pinned compatible linker, SDK, C/C++ dependencies, deployment ABI |
| Memory | Explicit owner, allocator, lifetime, aggregate limit |
| Formatting | Four-space house style, 100-column target; odinfmt (from ols) via reviewed `odinfmt.json` — house values differ from ols example defaults, set explicitly |
| Function size | Review ordinary procedures above 70 physical lines |
| Primary hosts | Arch Linux x86-64; tested Linux aarch64, macOS, Windows lanes as required |
| Product scope | Desktop/native components and services; mobile/browser needs explicit target evidence |
| Review date | 2026-10-14; target support is a dated snapshot |

Odin need not own every UI, database driver, or auth layer: a Kotlin client/API with an Odin
worker is coherent. In-process integration only where its coupling is justified; keep a CPU
or remote path where portability is promised.

## 1. Engineering contract

Per important procedure a reviewer identifies inputs, maximum work, valid state, owner,
mutation point, failure behavior, evidence — no invariant requiring reading the whole program.
Odin gives control, not Rust ownership proofs: pointers, aliases, foreign data, manual
lifetimes, concurrency need deliberate review; compiling/bounds checks ≠ “memory-safe”.
Simple data, shallow flow; fixed buffer/loop/arena can clarify a proof, not automatically
superior — choose by limits, failure policy, lifetime. Every exception records rule, need,
affected targets, owner, compensating check, and removal condition; no blanket
“performance” waiver for bounds checks, allocator errors, authentication, or release testing.

## 2. Platforms in brief

A CPU architecture is not a deployment target: record OS, ABI, object format, libc, minimum
SDK/runtime, native libraries, graphics/compute APIs, and package format separately. Never
infer Android from Linux ARM64, iOS from macOS ARM64, or Windows ARM64 from Linux/macOS ARM64.
Baseline lane Linux x86-64; Linux aarch64 (incl. tested Jetson) and Windows x86-64 (reviewed
MSVC/SDK) native with own evidence; Windows ARM64 conditional, not claimed; macOS ARM64
released (x86-64 source-only, out of CI/releases from dev-2026-10); Android/iOS Kotlin/Swift
shell + remote service; browser reviewed Wasm or remote API. “Conditional” ≠ impossible — no
turnkey mobile pipeline is established, so prototype it whole before committing. Cross-compile
from the pinned target list/help with pinned sysroot/foreign libraries and a deployment CPU
baseline, not the build host's; build success ≠ runtime test, emulation validates no
GPU/driver/real-time/device behavior. One component owns each stateful device (camera, GPU
stream, fd, model); IPC (socket/HTTP by trust) to cut coupling, no new transport without need.
Lane table, full-stack split, client forms: `platforms-and-full-stack.md` (same directory).

## 3. Toolchains and build trust

Pin compiler release/full commit, matching collections, linker, and external SDK/library
revisions; inventory `base`/`core`/`vendor` as one compatibility set, never mix a new
compiler with an old ODIN_ROOT, and record ODIN_ROOT in reproducibility diagnostics. Use a
reviewed LLVM/linker compatible with the pin; Windows SDK/MSVC and Apple SDK in their CI
lanes; never let workstation libraries leak into a cross build
([build prerequisites](https://odin-lang.org/docs/install/)). Dated facts (2026-10-14):
then-current release dev-2026-10 (monthly); source builds LLVM 17–22; Unix links via system
Clang; Windows needs MSVC + SDK, `radlink` default linker from dev-2026-10; `ols` tracks
master, pin by commit/nightly not release tag; upstream will never officially support a
package manager, so manifest-and-vendoring is the upstream stance, not a workaround.

Build as an ordinary user; on Arch review PKGBUILDs/AUR, isolate toolchains from rolling
changes; pin/verify downloads and Git revisions; never pipe an unreviewed script into a
privileged shell. No automatic dependency trust/locking: manifest, submodule commits,
vendored revisions, or lock file — native binaries, bindings, shader tools, generators
included. Compiler, build scripts, foreign compilation, tests, debugger: same execution-trust
decision in editor, terminal, CI. Flags are reviewed inputs; assertions/bounds checks stay in
ordinary release code (removal: measured benefit + replacement proof + adversarial tests);
never ship a generic binary built only for the dev CPU.

## 4. Packages and naming

Packages are directories by ownership/domain; OS code split at narrow boundaries. Explicit
imports, no broad `using` hiding origins; declarations public by default, mark implementation
private ([overview](https://odin-lang.org/docs/overview/)). House naming (not compiler rules):
`snake_case` procedures/variables/fields, `Upper_Snake_Case` types, `UPPER_SNAKE_CASE`
constants; foreign spelling at its boundary. Names carry units (`payload_size_bytes`,
`deadline_ns`, `queue_capacity`, `generation_id`); native counts ≠ protocol lengths; named
option records over unclear booleans. One formatter config for the pin; four spaces is house
rule, not universal upstream; checking/semicolon removal ≠ formatter; review >70-line
procedures at ownership boundaries. Layout: `cmd/worker`, `domain`, `protocol`, `platform`,
`accelerators`, `ffi`, `tests/fixtures`.

## 5. Types, state, contracts

Enums/unions for alternatives, not contradictory booleans. Zero state valid or visibly
uninitialized; zero handle ≠ authenticated/open without the API contract. Distinct domain
types where mixing harms; raw pointers/integer handles ≠ validated identity; validate wire/C
enums, lengths, variants before use. Document invariants fields can't hide — public struct
relationships are unprotected (unlike Rust privates); stronger boundary: operations around a
private implementation/opaque handle, generation/liveness validated. Contract states input
(valid borrowed bytes ≤4,096), ownership (caller retains, callee copies), concurrency (one
mutator), mutation (length only after all admitted bytes written), failure (rejection leaves
buffer unchanged), lifetime (nothing retained). Assertions: programmer invariants only;
malformed external data: structured rejection; no required state change inside an assertion.

## 6. Bounds, arithmetic, representation

Bound before allocation, decoding, indexing, pointer construction, publication — per request
and in aggregate: input/output (bytes, records, decoded expansion, nesting), memory
(payloads, descriptors, queues, scratch, alignment, allocator overhead), work (iterations,
recursion/explicit-stack, fan-out), time (monotonic deadline, cancellation interval),
concurrency (workers, queued, waiting producers), retry (attempts, elapsed budget,
idempotency). Never rely on overflow wrapping or a diagnostic to validate external sizes:
check nonnegative counts, prove `count <= capacity - used` only after `0 <= used <= capacity`,
prove `count <= limit / element_size` before multiplying (explicit zero handling), validate
narrowing before casting. Fixed-width integers for serialized fields, declared ABI types for
C; never raw-copy a native struct as a wire format (padding, endianness, alignment, `int`
width, pointers, layout); `size_of`/`align_of`/ABI checks live in interop tests, not amd64
assumptions. Strings/slices are views; `len` is not a UI character count (track UTF-8
bytes/scalars/graphemes separately); bound foreign `cstring` before scanning/copying. Bound parser
stacks — malformed-nesting recursion becomes a bounded work stack; graph tests include cycles (node
count alone doesn't stop repeated traversal without visitation).

## 7. Allocation and context

Context carries allocator state; helpers may use `context.allocator` and changing it affects
callees — choose per lifetime, record the matching release
([core:mem](https://pkg.odin-lang.org/core/mem/)). Process config: long-lived allocator,
release on orderly shutdown, no mutable global sharing. Worker/request scratch: dedicated
bounded arena, reset only when no borrowed view, callback, or GPU operation can use it.
Async queued payload: owned allocation/pool entry, explicit transfer + completion/cancel
release. Frame UI data: frame scratch, never retained into a later frame/foreign callback.
Foreign/GPU storage: SDK allocator/handle, freed via that SDK after confirmed completion.
Arenas aren't automatically allocation-free/bounded (some grow by blocks): enforce
capacity/failure policy, test exhaustion; tracking allocators expose leaks, prove nothing
further. Capture the allocator explicitly across procedure/thread/callback boundaries;
context is no sandbox/auth/sync primitive; a worker thread may inherit no valid thread-safe
scratch. Prefer initialized allocation; uninitialized storage fully written before any read,
error/partial-I/O included. Allocator failure is normal where recovery is contracted; match
pinned core semantics, not old examples — dev-2026-10 reverted a `core:mem` change that
misunderstood `mem.Scratch` and added Scratch tests, so verify Scratch/Dynamic_Arena
against the pinned pkg docs
([release notes](https://github.com/odin-lang/Odin/releases/tag/dev-2026-10)).

## 8. Lifetimes, aliases, cleanup

Copies transfer no ownership and run no destructors: a copied slice/descriptor/handle is
another view of the same resource. Explicit destruction + `defer`
([FAQ](https://odin-lang.org/docs/faq/)); cleanup registered right after successful
acquisition, never close before that check, per-iteration resources scoped to the iteration,
cleanup idempotent where retries/shutdown converge. `defer` ≠ crash recovery (termination,
faults, power loss, some aborts bypass it): persistence needs transaction/recovery design;
correctness cleanup failures need a visible error, not just a log, where durability was
promised. Never return views into locals/reset scratch; document copied/borrowed/owned;
borrowed views expire per owner contract regardless of pointer value. Review overlapping
slices (overlap-ok vs disjoint-required); never double-delete copied descriptors; clear/reset
≠ secure erasure or revoked aliases.

## 9. Errors and commit points

Result enum or `(value, error)` consistently; zero/success reserved deliberately; no
plausible default after I/O/allocator/parser/foreign failure. Prepare fallible resources
before publishing; with external effects distinguish rejected / failed-before-commit /
committed / unknown — timeout after an external write ≠ rollback. Failure context without
payloads/credentials/native memory; diagnostics bounded count+bytes; stable machine codes,
human strings free to change. Close/flush/commit fail independently: main+cleanup both
failing preserves the main failure, reports cleanup, never false success. Invariant
corruption: process health policy, no serving from unrevalidated state. Propagation:
`or_return`, `or_else`, `or_continue`/`or_break` over hand-rolled check-and-return;
multi-value `or_return` needs named results ([overview](https://odin-lang.org/docs/overview/)).

## 10. Concurrency and cancellation

Each mutable object: one owner or documented synchronization; lock invariant/order visible;
no broad lock over network, disk, GPU completion, or possibly reentrant callbacks. Bounded
queues, byte-based admission; reject / wait-with-deadline / replace obsolete work per policy
(fixed threads can still retain unbounded payloads elsewhere). Service loop owns shutdown,
bounded batches, defined cancellation points and pending/active fates. Thread cancellation ≠
foreign-library cancellation; never free in-use memory because a caller stopped waiting.
Monotonic deadlines; generation tokens under the same owner/sync publishing results; x86
behavior must not hide missing ARM64 synchronization; atomics need an ordering argument.
Capture valid context at foreign/thread entry; establish allocator concurrency and callback
lifetime. Shutdown: stop admission, signal, observe completion, then release allocators/devices.

## 11. Foreign, security, OS — in brief

Explicit C calling convention for a C ABI (default Odin carries implicit context); non-Odin
entries establish context first. Versioned headers/bindings, C++ behind a small C surface,
fixed-width status, explicit lengths, opaque handles, version/capability query; never Odin
slices/strings/maps/descriptors as a public C contract; network serialization ≠ C ABI.
Foreign failures never unwind through unsupported boundaries (Kotlin/Rust/C++ exceptions,
fatal invariants ≠ ordinary returns); test invalid handles, short buffers, cancellation,
callbacks-after-close, ABI layout per architecture. Odin is not automatically HTTP/IdP/DB/TLS
— maintained libraries or an established API layer; a binding ≠ application safety.
Authenticate peers, authorize each operation (local IPC ≠ authorized); protocol carries
version, request ID, bounds, deadline/cancellation, result, idempotency, golden vectors across
languages; never parse logs as protocol. Verified TLS/crypto; secrets out of
argv/traces/crash artifacts and mobile clients; parameterized DB in explicit transactions;
disconnected work as bounded job/outbox records, never persisted pointers/handles/allocator/
thread context. OS access behind small adapters, no platform conditionals in domain code; XDG
on Linux (known folders/sandbox/mobile storage elsewhere), cache/state/logs/secrets separate,
env overrides validated, no hardcoded `/home/...`/writable-cwd; subprocess = executable +
separate args, no shell interpolation; atomicity/durability/recoverability distinct; narrow
privileges, never root for one device permission. Full: `foreign-security-os.md`.

## 12. Jetson, accelerators, performance — in brief

Linux ARM64 lane for Orin Nano/AGX Orin, validated on the actual board, carrier, Jetson
Linux/JetPack, and devices; aarch64 codegen proves neither camera/GPU compatibility nor CUDA
kernels — use a reviewed CUDA/TensorRT adapter. Async launch returns while the GPU may still
access memory: completion evidence before reuse/free/arena reset; cancellation may stop
publication without stopping a kernel. Do not assume TensorRT engines move between
workstation and Jetson. Budget real board memory and admit below the measured safe ceiling.
Performance: bounded batching, contiguous data, less copying, allocator lifetimes before
tricks; layout matches measured access. Measure throughput/latency distributions, RSS, peaks,
CPU/GPU, startup, power, rejected inputs and sustained load included, recording compiler,
flags, CPU, linker, dataset, SDK, board, cooling, power mode — a cool-board burst is not
steady state. Scalar fallbacks/distinct builds for optional ISA; validate alignment
(x86-friendly access may fail on ARM64); define the numerical contract, don't assume identical
FP reductions/FMA/denormals. Detail: `jetson-and-performance.md`.

## 13. Reference package

Worked `bounded_bytes` example: 4,096-byte fixed storage, bounded append with pre-mutation
capacity check, copy-out instead of a returned alias, no dynamic allocation, tests proving
rejection without mutation. Not compiled when written. Code, contract, caveats, validation
commands: `reference-package.md`.

## 14. Tests, packaging, editor — in brief

Test contracts first: zero, one, limit−1, exact limit, limit+1, signed/unsigned conversion,
malformed enums, short buffers, overlap where supported, allocator exhaustion, failure before
commit, repeated close/cancel, stale handles, races, delayed callbacks, shutdown with active
work; invalid-pointer tests only in an isolated harness. Leak-sensitive suites:
`-define:ODIN_TEST_FAIL_ON_BAD_MEMORY=true`; pin `ODIN_TEST_RANDOM_SEED`; `testing.expect_leaks`;
`testing.set_fail_timeout` ([core:testing](https://pkg.odin-lang.org/core/testing/)).
“Full strength” is a named flag set: `odin check`/`build -vet -strict-style
-warnings-as-errors`, same via ols `checker_args` in the editor; `-sanitize:address`/`thread`
where supported; per-file `#+vet` needs the §1 exception record. Checking, formatting, tests,
sanitizers, packaging are separate gates — record exclusions, an unavailable tool is no pass;
test optimized builds. No compiler fmt: ols ships `odinfmt` (on by default, reads
`odinfmt.json`, example tabs/`character_width: 80`), so house four-space/100-column goes in
explicitly. Editor/terminal agree on ODIN_ROOT, collections, defines, target. Detail:
`testing-packaging-editor.md`.

## 15. Review checklist

- [ ] Host/target/SDK/ABI/package matrix recorded and tested; mobile/Windows ARM64/browser claims have target evidence, not CPU inference.
- [ ] Compiler and base/core/vendor revisions match; external artifacts reviewed/pinned.
- [ ] Input validation precedes arithmetic, allocation, indexing, privileged operations.
- [ ] Types/state transitions carry domain meaning; zero states deliberate.
- [ ] Work, memory, queues, producers, output, nesting, retries, time bounded.
- [ ] Every allocation/view/handle: documented owner, allocator, lifetime.
- [ ] Scratch reset cannot invalidate an active callback, queued payload, or GPU access.
- [ ] Owning descriptors not accidentally copied, double-freed, or retained after close.
- [ ] Error and cleanup paths preserve the commit/result contract.
- [ ] Concurrency argument valid on ARM64 as well as amd64.
- [ ] Cancellation cannot publish stale output or release still-used foreign resources.
- [ ] FFI convention, context, layout, alignment, lengths, release API explicit.
- [ ] Protocols/database changes preserve authorization, idempotency, compatibility.
- [ ] GPU code/engines match the actual Jetson software/hardware stack.
- [ ] UI, packaging, signatures, update/recovery, device behavior tested per target.
- [ ] Performance claims include sustained-load measurements and environment.
- [ ] Validation records distinguish review, compilation, execution, hardware evidence.

**Validation record:** the Lua/Rust guides it was modeled on were reviewed; linked official
Odin/Kotlin/NVIDIA docs
informed target/interface guidance; Markdown/fence layout checked locally. No Odin compiler
was installed — reference package, test commands, formatter config, language server, foreign
adapters, OS/device packages were not compiled or executed; no mobile/Jetson hardware
validation. This guide does not certify an untested mobile toolchain.

**Maintenance:** revisit when compiler/core APIs, target support, SDKs, allocator policy,
foreign contracts, deployment privileges, or resource budgets change; keep rule, justified
exceptions, and evidence together.

## Detail Files

Sibling files in this `references/` directory; open with `muse.read` when:

- `platforms-and-full-stack.md` — lane/evidence table, full-stack split, client design; choosing a target or splitting languages/clients.
- `foreign-security-os.md` — C ABI contract, JNI/Kotlin-Native/Rust/Lua/Wasm paths, protocol security/persistence, OS/containment/subprocess/durable-update rules; foreign/protocol/OS design.
- `jetson-and-performance.md` — accelerator ownership/completion, memory-budget formula, board tests, measurement/reproducibility; Jetson work or performance claims.
- `reference-package.md` — complete `bounded_bytes.odin` + tests/caveats; adapting that pattern.
- `testing-packaging-editor.md` — lane evidence, `core:testing` defines, flags/sanitizers, packaging/signing, ols/odinfmt; gates, packaging, editor setup.
