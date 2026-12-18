# Mojo Tiger Style — Kernels, Boundaries, and Performance Detail

Detail for `TIGER_STYLE_MOJO.md`. Open when writing SIMD/GPU kernels,
crossing the Python or operating-system boundary, or reporting performance.

## State transitions

```mermaid
stateDiagram-v2
    [*] --> Validating
    Validating --> Rejected: invalid request
    Validating --> Running: admitted within budget
    Running --> Discarded: cancelled or obsolete
    Running --> Published: complete and current
    Running --> Failed: operation failed
    Rejected --> [*]
    Discarded --> [*]
    Published --> [*]
    Failed --> [*]
```

Text equivalent: only a completed, still-current request publishes a result. Rejection,
failure, cancellation, and obsolescence remain distinguishable terminal outcomes.

## SIMD review

Specify lane type, width, alignment, input extent, and tail handling. Test lengths zero,
one, one less than a vector width, exactly one width, and one more. A masked operation still
requires checking the documented behavior of its inactive lanes and memory accesses.

Do not assume every supported CPU has the build machine's instruction set. Record the target
baseline or runtime dispatch policy. Compare both numerical results and performance against
the scalar reference. State whether reassociation or fused operations are permitted.

## GPU review

Current GPU examples use MAX accelerator APIs, including `max.gpu` and
`max.gpu.host.DeviceContext`. Compilation and execution are asynchronous relative to host
submission; synchronize or use the documented completion mechanism before consuming results.
See the [official GPU introduction](https://max.modular.com/gpu/intro-tutorial/).

For each kernel, review these application contracts:

- Dtype, rank, dimensions, strides, and address space agree with actual storage.
- Grid and block choices cover the valid domain without out-of-range accesses.
- Tail handling covers sizes that do not divide evenly by the block or vector width.
- Every required barrier is reached by the participating execution group.
- Concurrent writes are disjoint or use a specified synchronization/reduction method.
- Host and device allocations remain owned until all work using them has completed.
- Launch/submission errors and completion errors are both observed.
- Retry after uncertain completion cannot silently duplicate effects.

Keep host validation outside kernels where practical. A device assertion is diagnostic
support, not a substitute for a valid host-side launch contract. Establish what happens if a
device is unavailable, a transfer fails, or execution does not complete promptly.

A timeout does not automatically cancel a GPU kernel. Document the runtime's actual behavior
and keep ownership valid during shutdown. For isolation-critical untrusted workloads, define
a process/device-level recovery policy rather than pretending a task cancellation resets the
device safely.

GPU access expands a sandbox's permissions. On hybrid systems, select and report the compute
device explicitly; do not infer it from the desktop renderer. Validate the installed driver,
compiler, runtime, and GPU together before claiming compatibility.

Time completed work. Host submission duration alone is not kernel runtime. Include the cost
of transfers and synchronization when they belong to the user-visible operation. Separate
first-use compilation from warmed execution in benchmark reports.

## Python interoperability

Treat Python as a dynamic and executable boundary. Validate imported objects, return values,
shapes, dtypes, lengths, and exceptions before using them as trusted Mojo inputs. Keep dynamic
conversion outside tight loops where possible.

Current examples import through `from std.python import Python`. Follow the pinned version's
interop and runtime configuration rules; do not assume every Python object becomes a safe,
zero-copy Mojo view. See
[Python from Mojo](https://mojolang.org/docs/manual/python/python-from-mojo/).

Importing a module executes code and searches configured locations. Review the interpreter,
module search path, project environment, and dependency sources. Do not import an untrusted
project merely to discover metadata for an editor view.

For shared buffers, document the owner, writable aliases, release rule, and how long foreign
references remain valid. Check contiguity and strides instead of assuming them. Account for
copies, pinning, and synchronization explicitly.

Bound conversion work and error messages. Avoid serializing an entire foreign object for a
log entry. Propagate useful error context without logging tokens, payloads, or arbitrary
`repr` output containing sensitive values.

## Files, processes, and network

Validate paths against the operation's authority. String prefix checks and a one-time
canonicalization are not complete defenses against symlinks or concurrent path changes.
Use a reviewed filesystem boundary for sensitive operations.

Keep config, state, and cache distinct and respect configured XDG locations. Create secret
files with restrictive permissions from the outset. Use secure temporary-file creation and
bound file reads, traversal, archive expansion, and output sizes.

Launch tools with a reviewed executable and separate argument values, explicit cwd, and a
minimal environment. Avoid shell interpolation. The tool's own option parser still matters:
validate option-like input and use its documented end-of-options mechanism where appropriate.

Supervise processes with bounded output, deadlines, cancellation, and child reaping. Manage
descendants according to a deliberate policy. A sandbox restricts accessible resources; it
does not automatically impose CPU, memory, output, or time budgets.

For network work, set operation deadlines and bounded response sizes, preserve certificate
verification, and separate transport success from application authorization. Use established
security libraries; do not invent cryptographic primitives or credential protocols.

## Performance measurement

Measure the real workload after correctness is established. Record dataset, shape distribution,
dtype, target, compiler, flags, assertion mode, device, warmup, and sample count. Report tail
latency and peak memory when those are part of the operational budget.

Attribute cost before optimizing: Python conversion, host allocation, compilation, transfer,
synchronization, kernel execution, or output processing. A faster kernel may not make the
whole operation faster if transfers dominate.
