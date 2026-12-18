# Runtime, Security, and Concurrency — Expanded Rules

Detail for `TIGER_STYLE_JAVA.md` §§15–21: memory, performance, determinism, security, filesystem, processes, concurrency. Open when working in one of those areas; the main guide carries the imperative form.

## 15. Memory and Allocation

Bound caches, buffers, decoded objects, retained exception chains, and
queued work (§5). JVM budgets are explicit review items: heap (`-Xmx`),
metaspace, direct buffers, per-thread stacks — a thousand platform threads
are a memory commitment (one reason §21 prefers virtual threads for I/O).
Boxing in hot loops, string concatenation in loop bodies, and regex
compilation per call are allocation defects with simple shapes: hoist, use
primitives, `StringBuilder`/`String.join` for assembled output. Retention is
the usual leak: a static collection, listener list, or `ThreadLocal` on a
pooled thread outlives the work that filled it. Choose the GC by measurement
on the deployment's own load; JDK 27 makes G1 the default everywhere and
enables compact object headers by default — defaults that change under an
application are a reason to pin and measure your own, not inherit silently.

## 16. Performance

Measure with Java Flight Recorder and JMH on representative loads; intuition
about JIT behavior is not measurement. The JIT rewards simple, monomorphic,
allocation-light hot paths, not cleverness. Avoid streams/lambdas where a
plain primitive loop is the hot path, and `parallelStream` almost everywhere:
it spends the common ForkJoinPool, has no admission bounds, and turns one
slow task into a pool-wide stall. Virtual threads improve I/O concurrency,
not CPU throughput (§21). Batch I/O without making the batch an unbounded
collection. Record workload, JDK build, and flags beside any performance
claim; a number without its runtime is anecdote.

## 17. Determinism

`HashMap`/`HashSet` iteration order is unspecified and varies by run, JDK
build, and insertion history: it never defines a wire format, file layout,
or test expectation. Sort canonical keys explicitly, or use
`LinkedHashMap`/`TreeMap` where encounter/sorted order is the contract.
Since JDK 18 the default charset is UTF-8 (JEP 400), but APIs taking a
charset still get one explicitly — an unchosen default is a platform
dependency. Format numbers/dates for machines with `Locale.ROOT` and an
explicit `ZoneId` (UTC by default); locale-aware presentation is a separate
layer. Inject `Clock` and randomness; `SecureRandom` (never `Math.random`
or a seeded `Random`) for tokens and security-meaningful identifiers.

## 18. Security

Native deserialization (`ObjectInputStream.readObject`) of untrusted bytes
is a code-execution boundary: never deserialize attacker-controlled streams.
Prefer bounded formats with explicit shape validation (§10); between trusted
peers where serialization is unavoidable, an `ObjectInputFilter` (JEP 290)
is defense in depth, not permission. Treat XML parsers as hostile-input
surfaces: disable DTDs/external entities (XXE) absent a reviewed contract.
Parameterized SQL, never string-built queries. The classpath is a trust
boundary — code on it runs with full process authority, so dependency review
(§25) is a security control, and reflection/`setAccessible` across module
boundaries is a privilege escalation to justify. Validate URL schemes and
destinations before network access; redirects get the same policy. Secrets
never appear in logs, exception messages, command arguments, or unredacted
JFR recordings (JDK 27 adds in-process JFR redaction — enable the policy,
do not assume it).

## 19. Filesystem Safety

Path normalization is not authorization. Define absolute/relative path,
symlink, hard-link, and file-type policy. `startsWith(root)` on normalized
paths is not containment: `Path.normalize` is lexical, and check-then-open
can race a symlink swap. Under hostile concurrent filesystem changes, open
relative to a trusted directory (`FileChannel`/`DirectoryStream` patterns,
OS facilities where available) and treat the opened object, not the path
string, as the authority. Create sensitive files exclusively with
restrictive permissions (`Files.createFile` with POSIX attributes on
Linux). Replace via a temporary file in the destination directory: check
write/flush/close errors, then move (`ATOMIC_MOVE` where supported). Atomic
replacement is not crash durability; when required, force file and
containing directory (`FileChannel.force` / fsync-equivalent). Preserve or
intentionally change permissions and ownership. Never recursively delete an
unvalidated path from another process: walk with an explicit depth bound
and no-follow-links, or refuse.

## 20. Processes and Shells

An argv API prevents shell parsing, not option injection or executing an
untrusted program. `ProcessBuilder` with an argument list — never
`Runtime.exec(String)`, never `/bin/sh -c` with interpolated data. Choose
the executable from trusted configuration; `--` only where the tool
documents it. Explicit working-directory and environment policy (scrubbed
environment by default for children that do not need the parent's). Consume
stdout and stderr concurrently (pipe deadlock), cap retained bytes, and
distinguish exit status, signal, timeout, and launch failure; nonempty
stderr is not by itself a failed exit. A timeout MUST have a cleanup owner:
`waitFor(timeout)` returning false means destroy, escalate to
`destroyForcibly` by policy, drain or close pipes, and wait for actual exit.
Killing one process need not stop descendants (`ProcessHandle.descendants()`
exists because of this); POSIX process groups and Windows process ownership
are separate platform implementations.

## 21. Concurrency and Async Work

- **Virtual threads** (final since JDK 21, JEP 444) are the default for
  I/O-bound tasks: one task, one virtual thread, blocking code straight-line.
  Cheap, not free — a million parked virtual threads hold stacks and
  sockets, and admission before any scarce downstream resource (database
  pool, rate-limited API) stays bounded by a semaphore or queue with a named
  limit (§5). Never pool virtual threads; pooling defeats their economics.
- They do not speed CPU-bound work or parallelize anything alone; CPU work
  gets a bounded platform-thread executor sized from cores and measured load.
- `synchronized` pinned carrier threads before JDK 24; JEP 491 removed that.
  On the JDK 21 floor, a `synchronized` block doing I/O in a virtual thread
  is a scalability defect — use `ReentrantLock`, and say why in a comment.
- **Structured concurrency is still preview** (seventh preview, JDK 27,
  JEP 533; API changed between rounds, joiners redesigned in 26/27;
  finalization only proposed, JEP 543, for JDK 28). Mirror its shape — one
  owner, one lifetime, cancellation propagates — with `ExecutorService`
  (`AutoCloseable` since JDK 19) plus explicit deadlines; do not ship
  `--enable-preview` contracts.
- Interruption is the cancellation protocol (§7): a task that cannot observe
  interruption makes its scope unclosable — audit for it.
- Shared mutation needs a checkable happens-before story: a lock, a
  concurrent structure within its own contract (`ConcurrentHashMap` makes
  single operations atomic, not check-then-act), `volatile` for
  visibility-only flags, or confinement. "Worked in the test" is not a
  memory-model argument.
