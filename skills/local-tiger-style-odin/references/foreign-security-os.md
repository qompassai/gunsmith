# Tiger Style for Odin — Foreign Interfaces, Security, and OS Boundaries

Open when designing a C ABI or other language boundary, a worker protocol, persistence, or
OS-facing code (paths, subprocesses, durable updates, service privileges).

## Foreign interfaces

Use an explicit C calling convention for an exported C ABI; the default Odin convention has
an implicit context and other ABI behavior that must not be assumed compatible. Non-Odin
entry points must establish context before calling procedures that need it.
See [calling conventions and context](https://odin-lang.org/docs/overview/#calling-conventions).

Keep foreign headers and generated bindings versioned. Wrap C++-only APIs behind a small C
surface instead of pretending that a C++ class layout is a stable C ABI. Use fixed-width
status fields, explicit lengths, opaque handles, and a version/capability query.

| Interface field | Required contract |
| --- | --- |
| Pointer | Alignment, nullability, allocation extent, initialized region |
| Length | Bytes or elements; signedness, upper bound, overflow checks |
| Handle | Owner, generation, allowed threads, closed-state behavior |
| Callback | Calling convention, registration lifetime, threading/reentrancy |
| Result | Status code, partial-write policy, who owns returned storage |
| Allocator | Exact matching free API; never mix runtimes by assumption |

Do not pass Odin slices, strings, maps, or dynamic-array descriptors directly as a public C
wire contract. Define a C-compatible representation with separately stated ownership. Network
serialization remains a different boundary from the C ABI.

Kotlin/JVM and Android generally enter native code through a JNI adapter; Kotlin/Native uses
its C interop path. A Rust library should expose a reviewed C surface or speak IPC. Lua state
and callbacks require their own thread/lifetime policy. Wasm exports/imports require a host
bridge and are not equivalent to loading a system shared library.

Foreign failures must not unwind through unsupported boundaries. Do not let a Kotlin exception,
Rust panic, C++ exception, or fatal Odin invariant masquerade as an ordinary cross-language
return. Test invalid handles, short buffers, cancellation, callbacks-after-close, and ABI
layout on each supported architecture.

## Full-stack security and persistence

Odin is not automatically an HTTP framework, identity provider, database driver, or TLS
implementation. Select maintained libraries or put those responsibilities in an established
API layer. A binding's presence does not establish application-level safety.

Authenticate service peers and authorize each operation. Workers must not assume every local
caller is authorized merely because IPC is used. Bind to deliberately selected addresses,
restrict peer access, and validate all framed messages before allocation or dispatch.

A worker protocol needs version, request ID, payload bounds, deadline/cancellation semantics,
result code, and an idempotency policy. Reject unknown critical fields or versions according
to the compatibility contract. Use shared golden test vectors across Kotlin, Rust, Odin, and
Lua tools; do not parse log text as a protocol.

Use established TLS/crypto libraries with verification enabled. Keep secrets out of argv,
traces, and crash artifacts. Do not embed reusable service credentials in a distributed
mobile client. Restrict file/network/device capabilities to the operation being performed.

Use parameterized database operations and explicit transactions. Bound query results and
connection pools. Schema migrations need forward/backward compatibility and rollback or
roll-forward policy. A successful filesystem rename is not proof a database transaction is
durable, and an unacknowledged write can still have committed.

For disconnected devices, persist a bounded job/outbox record with stable identity and schema
version. Include replay/reconciliation behavior after reboot. Do not persist raw pointers,
GPU handles, allocator state, or thread-local context as application recovery data.

## Operating-system boundaries

Keep path discovery, filesystem access, process supervision, clocks, synchronization, and
service installation behind small OS adapters. Never scatter platform conditionals across
domain algorithms merely to access a path or timer.

Use XDG locations on Linux, known folders on Windows, Apple application/sandbox directories,
and mobile app-specific storage as appropriate. Keep cache, durable state, logs, and secrets
separate. Validate environment overrides. Do not hardcode `/home/...` or assume a writable
working directory in a packaged application.

Containment requires more than string prefixes or a one-time canonicalization. Define
symlink behavior and use race-resistant handle-based operations where required. Create secret
files with restrictive permissions initially. Bound recursive traversal, archive expansion,
file reads, and diagnostic output.

Use executable plus separate arguments for subprocesses through the selected OS adapter.
Avoid shell interpolation; arguments can still invoke dangerous options in the child, so
validate those semantics too. Account for Windows quoting, process trees, and inherited
handles. Drain stdout/stderr concurrently with caps; terminate and reap on deadline or cancel.

For durable updates, prepare in the destination filesystem, validate, flush/sync as required,
and publish with the target filesystem's supported atomic operation. Test locked files and
sharing behavior on Windows. Atomic visibility, write durability, and recoverability are
three different guarantees.

Run services with narrowly scoped filesystem/network/device access. Do not run the entire
application as root because one device permission is missing. Container CPU architecture,
libc, device runtime, and host driver compatibility must all be checked independently.
