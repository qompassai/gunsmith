# Extended Engineering Detail

Detail for `TIGER_STYLE_CSHARP.md` §§7–8, 10, 14–26. Open with `muse.read` when a task turns on error/absence policy, collections/LINQ, resource lifetime, allocation, performance, determinism, security, filesystem/process safety, async, naming, formatting, documentation, dependencies, or a language feature's full contract; the main guide carries the binding summary of each.

---

## 7. Error Handling

One policy per boundary, applied consistently:

- **Contract violations throw.** Invalid arguments, violated
  preconditions, and states the design says cannot happen are exceptions
  with precise types and messages that name the rejected value's role
  (never its secret content).
- **Expected failures return.** Parsing untrusted text, lookups that may
  miss, and other hot or routine failure paths use the `TryX(out ...)`
  pattern or a small result type. Exceptions are not control flow for
  outcomes the caller expects half the time.
- **Catch narrowly.** Catch the exception types the layer can interpret
  and act on. An empty catch block is forbidden. Catching bare
  `Exception` is permitted only at a top-level boundary (process entry,
  engine callback root, message pump) that logs with context and
  translates or terminates by a stated policy.
- **Preserve the cause.** Wrap with `throw new DomainException(..., ex)`
  so the inner exception survives; rethrow with bare `throw;`, never
  `throw ex;` (which resets the stack).
- **Cancellation is not an error.** `OperationCanceledException`
  propagates; do not catch it to "clean up and continue", and do not
  convert it into a failure result. Cleanup runs in `finally` /
  `using`, which cancellation already honors.
- Custom exception types derive from `Exception`, carry the standard
  constructors, and stay few: a small hierarchy per subsystem (as in
  §31), not one type per throw site. Mark them `sealed` unless they are
  designed as a catchable family base.

In async code, an exception surfaces where the task is awaited, not
where it was thrown — document which failures a `Task`-returning method
can deliver, and never let a fire-and-forget task hold the only copy of
an error (§21).

---

## 8. Absence, False, and Defaults

Nullable reference types are contract law in this guide, not a hint
system. With `<Nullable>enable</Nullable>`:

- `string` means *never null*. `string?` means *null is a designed
  state* the caller must handle. There is no third, undocumented option,
  and a warning suppressed is a contract falsified.
- Null, empty, and missing are three different states. Choose per
  contract: a null collection almost never earns its keep — prefer an
  empty collection (`[]` / `Array.Empty<T>()`) for "no items"; reserve
  null for "not yet known" only when that state is real and named.
- The null-forgiving operator `!` is an assertion that the compiler
  cannot check. It is permitted only with a comment naming the proof
  ("the engine guarantees this is assigned in Awake before any use;
  validated in the smoke test"). An unproven `!` is a rejected review
  finding.
- `default(T)` is a designed value only where you have made it one
  (e.g. a `readonly record struct` whose zero is meaningful). For
  ordinary structs, `default` skips constructors and invariants — treat
  it as uninitialized, because it is.
- Default parameter values are compiled into callers. Changing one is a
  behavioral change to every existing call site, and for public APIs a
  breaking change; choose defaults as if they were permanent.
- `??` and `?.` are tools, not wallpaper: a `?? fallback` that converts
  a missing required value into a plausible wrong value hides the exact
  failure §7 wants surfaced. Use them where absence is genuinely benign.

Value-type absence uses `Nullable<T>` or an explicit result type — not
sentinel values smuggled through the domain (`-1` meaning "none" is a
bug that has not happened yet).

---

## 10. Collections and Data Shapes

Choose the collection by contract, and say the contract:

- Fixed-size, owned, hot: arrays. Growable, owned: `List<T>` with a
  stated capacity bound (§5). Exposed to callers: `IReadOnlyList<T>`,
  `IReadOnlyCollection<T>`, or `ReadOnlySpan<T>` — never hand out the
  mutable collection you own and keep using.
- Shared across threads: immutable collections (`ImmutableArray<T>` and
  family) or a locked/confined mutable one (§11) — never a plain
  `List<T>` that two threads hope about.
- Dictionary keys define equality: string keys state their comparer
  (`StringComparer.Ordinal` for machine keys). A key type without a
  deliberate `Equals`/`GetHashCode` story does not go in a dictionary.

**LINQ discipline.** A LINQ query is a deferred plan, not a result:

- Materialize once, at a named point, under a count bound:
  `var items = query.Take(ItemCountMax).ToArray();` Every additional
  enumeration of an unmaterialized query re-runs it — against possibly
  mutated state, at possibly unbounded cost.
- Never return an unmaterialized query over state the caller can mutate
  and call it a snapshot; it is a live view with action-at-a-distance
  bugs scheduled.
- Deferred execution defers exceptions too: a query built from invalid
  input throws at enumeration, far from the boundary that should have
  rejected it. Validate first, then build.
- In measured hot paths, prefer an explicit loop over a LINQ chain
  (§16); in ordinary code, prefer the readable LINQ and let the
  profiler argue.

Data shapes are records (§26) or small sealed classes with validated
constructors — not bags of settable properties assembled in stages that
pass through invalid states.

---

## 14. Resource Lifetime

The rule is short: **whoever creates an `IDisposable` disposes it, on
every path, and the documentation says who that is.**

- `using` declarations and statements are the mechanism; `try/finally`
  is what they compile to and what to reach for when the lifetime is
  conditional. Register cleanup as acquisition succeeds, so a failure
  halfway through setup disposes the earlier resources in reverse
  order.
- `IAsyncDisposable` pairs with `await using`. Mixing the two —
  disposing an async resource synchronously — is a design smell to be
  resolved at the boundary, not inside a hot method.
- Ownership transfer (a factory returning a stream the caller must
  dispose) is stated in the return documentation (§24) and visible in
  the API shape. Undocumented transfers leak.
- Finalizers are almost never the answer: implement them only when the
  type directly owns an unmanaged handle, and then prefer `SafeHandle`,
  which exists precisely so you do not write one.
- The usual suspects, each with its failure mode: `HttpClient` — one
  long-lived instance per service (or `IHttpClientFactory` in hosted
  code); a new client per call exhausts sockets under load.
  `CancellationTokenSource` — dispose it, and dispose the registration
  returned by `token.Register(...)`. Timers — a running `Timer` is a
  root; stop and dispose it, or it keeps the owner alive and firing.
  Streams, readers, writers, and database connections — scoped to the
  operation that opened them, never parked in a field "for later".
- Engine objects (`UnityEngine.Object` and kin) are **not**
  `IDisposable`, and the engine's lifetime rules (Destroy, scene
  unload) are a separate discipline. Keep the two worlds separate in
  code and in comments: a wrapper that owns both a .NET resource and an
  engine object documents both lifetimes, or the cleanup will be
  written for one and needed for the other.
- Disposal is idempotent in your own types and safe to call on a
  partially constructed object; a `Dispose` that throws turns cleanup
  paths into failure paths.

---

## 15. Memory and Allocation

The garbage collector owns memory, which makes allocation a design
quantity rather than a bookkeeping one: you cannot leak in the C sense,
but you can retain forever and allocate relentlessly.

- Know the retention graph. Objects live as long as they are reachable:
  event handlers (§11), static fields, caches, and closures capturing
  `this` are the classic roots. A cache without a bound and an eviction
  story is a leak with good PR (§5).
- Make allocation visible in hot paths (§16): boxing a value type into
  `object`, a `params` array, string interpolation in a per-frame log
  call, and a LINQ chain in a loop each allocate where a reader might
  not expect it. Ordinary code may allocate freely; measured hot code
  accounts for every allocation.
- Buffers that cycle fast and large rent from `ArrayPool<T>` /
  `MemoryPool<T>` and return on every path — a rented array not
  returned is worse than an allocation, because the pool's accounting
  now lies.
- Objects over ~85,000 bytes land on the large object heap, which is
  collected and compacted on a different schedule. Know when your
  design allocates them (media buffers, big payloads) and reuse those
  buffers deliberately.
- Value types copy. A large struct passed by value in a loop pays its
  size per call; pass `in` / `ref readonly` where the measurement says
  so, and keep hot structs small enough that the question rarely
  matters. Size assertions on the few genuinely hot structs are this
  estate's standing habit in its other languages; in C# the same
  discipline applies where per-frame or per-item counts are high.

---

## 16. Performance

Performance work is measured or it is folklore. Profile the real
workload (BenchmarkDotNet for library code, the engine's profiler for
gameplay code), fix the measured cost, and record the before/after
numbers with the change.

- Spend complexity where the measurement points: usually I/O batching,
  allocation in loops (§15), and accidental O(n²) collection use
  (a `List.Contains` inside a loop over the same list) — in that order,
  long before micro-optimization.
- `Span<T>` and `Memory<T>` earn their place in parsing, slicing, and
  buffer work: they remove copies and allocations without changing the
  contract. The rules of the house: `Span<T>` is a stack-only view —
  never stored in a field, never carried across an `await`;
  `Memory<T>` is the heap-safe form for async and stored contexts.
  Reach for them where a profile or an obvious copy says so, not as a
  default costume for ordinary code.
- Strings: `AsSpan()` slicing over `Substring` chains, `string.Create`
  for composed output of known shape, and no string building in a
  per-frame engine path. `StringBuilder` with a stated capacity for
  genuinely incremental composition.
- Engine frame code has its own budget law: per-frame allocations are
  GC spikes on a shipping cadence; cache component and object
  references instead of fetching them per frame, and keep managed
  wrappers out of the inner loop where the engine offers a batch API.
- Async is not a speedup. It frees a thread during a wait (§21); CPU
  work moved into a task is the same work plus scheduling.

---

## 17. Determinism

Persisted output, hashed output, and tested output must not depend on
ambient machine state:

- Enumeration order is specified, not observed. Dictionary and set
  enumeration order is an implementation detail; sort keys before
  serializing anything that persists, diffs, or hashes.
- Culture is ambient state, and ambient state is a bug source. Machine
  strings (ids, keys, file formats) compare and sort with
  `StringComparison.Ordinal`; parsing and formatting for machines uses
  `CultureInfo.InvariantCulture`. Human-facing text names its culture
  deliberately. `ToLower()` without a culture, in code that decides
  equality, is a rejected finding.
- Time comes from an injected `TimeProvider` (tests use its fake), not
  from static clock reads sprinkled through logic. Deadlines use a
  monotonic source; wall clocks jump.
- Randomness is injected and seeded in tests; `Random` instances are
  shared deliberately (the type is not thread-safe) or created per
  thread. Security tokens come from `RandomNumberGenerator`, never from
  `Random`.
- Floating-point results can differ across runtimes and engines
  (JIT vs IL2CPP, x64 vs ARM). Code whose correctness needs bit-exact
  float agreement across platforms must say so and be tested for it;
  ordinary code tolerates by design.
- Serialization of persisted formats uses explicit options: property
  naming, ordering, and number handling are chosen in code, not
  inherited from serializer defaults that can move between versions.

---

## 18. Security

- Validate at the boundary, then trust inside (§4). The boundary
  includes deserialization, reflection, `P/Invoke`, engine callbacks,
  and anything a plugin or mod can call.
- Banned outright: `BinaryFormatter` (obsolete because it is
  unsafe-by-design) and its relatives; `dynamic` execution of external
  text; loading assemblies from untrusted paths without a stated trust
  decision. Deserializing untrusted data uses a bounded, allowlisted
  format with size limits applied *before* parsing (§5).
- SQL is parameterized, always — including the "internal" query with
  the "trusted" id; string interpolation into a command is a rejected
  finding wherever it appears.
- XML from outside is read with `DtdProcessing` prohibited and no
  external resolution (XXE). Regular expressions over untrusted input
  carry a match timeout; an unbounded regex is a denial-of-service
  invitation.
- Secrets never appear in source, logs, exception messages, or test
  fixtures. A credential in a committed file is an incident, not a
  cleanup task (§25 covers config hygiene).
- `unsafe` code is a declared trust boundary: the block is small,
  commented with the invariant that makes it sound, and covered by
  adversarial tests (§28). `P/Invoke` signatures validate everything
  that crosses — lengths, handles, and error codes are checked, never
  assumed.
- Permissions and capabilities stay narrow: a tool that reads files
  gets the paths it needs, not the filesystem; a helper that shells
  out gets one named program (§20).

---

## 19. Filesystem Safety

- Compose paths with `Path.Combine`; never by string concatenation,
  which breaks on separators and invites traversal.
- Containment is checked on canonicalized paths: `Path.GetFullPath`
  both sides, then compare with the directory separator appended, under
  an ordinal comparison. A raw string-prefix check is not containment —
  `/data-evil` starts with `/data`.
- Check-then-open has a race (TOCTOU): prefer opening with the sharing
  and creation modes that express the intent (`FileMode.CreateNew` for
  "must not exist") over `File.Exists` followed by a hopeful open, and
  state the symlink policy for paths that cross a trust boundary.
- Writes that must not corrupt: write to a temporary file on the same
  volume, flush, then `File.Move` with overwrite. A crash mid-write
  leaves the old file or the new file, never half of each.
- Temporary files get unique names inside a directory the program owns
  — never a predictable name in a shared temp directory.
- User applications on Linux keep configuration, caches, and state in
  their XDG locations and honor explicit overrides; the current working
  directory is not trusted and usually not writable on a shipped
  target.

---

## 20. Processes and Shells

Launching a process is an authority decision plus a lifetime decision:

- No shell. `ProcessStartInfo` with `UseShellExecute = false`, the
  program named exactly, and arguments passed via `ArgumentList` (a
  list, never one interpolated string). A shell command string built
  from program data is command injection with extra steps.
- Every launch states: program, arguments, working directory,
  environment (deliberately pruned for children that do not need the
  parent's secrets), and a deadline with a kill owner — wait with a
  `CancellationToken`, and on expiry kill the whole process tree, then
  reap.
- Redirected output is captured with bounds (§5) and drained
  concurrently; waiting for exit before reading a redirected stream is
  the classic full-pipe deadlock.
- The result distinguishes: exited with a code (state which codes mean
  success), killed on timeout, and failed to launch. A boolean "ran"
  hides all three.
- On Windows targets — this estate ships there — the same rules hold;
  `cmd /c` and PowerShell wrappers around a launch are shells (see
  above), including when the engine or a tool suggests them.

---

## 21. Concurrency and Async Work

Async discipline is where C# codebases most often hurt themselves, so
the rules are exact:

- **Async all the way.** An async operation is awaited by its caller,
  up to the entry point. Never `.Result`, `.Wait()`, or
  `.GetAwaiter().GetResult()` in library, service, or engine code:
  blocking on a task risks deadlock under a synchronization context
  and starves the thread pool everywhere else. The sole exception is a
  documented shim at a synchronous entry point the framework forces on
  you, named as such.
- **`ConfigureAwait` position.** Library code awaits with
  `ConfigureAwait(false)` unless it genuinely needs the caller's
  context — a library must not capture a UI or engine context it knows
  nothing about, and analyzer CA2007 enforces this under the house
  build policy. Application and engine code that must resume on its own
  context (UI thread, Unity main thread) captures deliberately and
  does not sprinkle `ConfigureAwait(false)` it does not mean. One
  position per codebase layer, stated in the project docs.
- **Cancellation flows.** Every async API takes a `CancellationToken`
  (last parameter) and passes it down; loops and long operations check
  it; I/O calls receive it. A token accepted and ignored is a broken
  promise — the caller believes it can stop work it cannot stop.
- `Task.Run` is for measured CPU-bound offload (§16) with the reason
  named; it is never how an I/O method "becomes async". A library that
  wraps synchronous work in `Task.Run` and calls it async is lying
  about its contract.
- `async void` exists for event handlers and nothing else; an
  `async void` method's exceptions have no caller to catch them.
- `ValueTask` only where profiling shows the hot, usually-synchronous
  path matters, and then under its consumption law: await it once, or
  convert with `AsTask()` before doing anything else with it; never
  await twice, never block on it.
- Fire-and-forget is a decision with an owner: the task is stored,
  its exceptions are observed and logged somewhere named, and its
  lifetime is bounded (§5). An unobserved task is an unowned resource.
- Thread-shared state follows §11. `lock` regions are short, never
  span an `await`, and follow a stated order where more than one lock
  exists. Prefer the concurrent collections or a channel over a lock
  when the shape fits.
- Engine hosts add one more boundary: engine async (coroutines,
  engine awaitables, main-thread callbacks) and `Task` async are two
  worlds. Cross between them at explicit adapter points that state
  which thread resumes and who owns cancellation — never let the
  conversion be implicit in a helper nobody reviewed.

---

## 22. Naming

The framework's own conventions are the house baseline; consistency
with the BCL beats consistency with any single codebase's habits:

- `PascalCase`: types, methods, properties, events, constants, and
  enum members. `camelCase`: parameters, locals. `_camelCase`: private
  instance fields. Interfaces carry the `I` prefix. Type parameters
  are `T` or `T`-prefixed descriptives (`TKey`, `TValue`).
- Public async methods end in `Async`. Methods that try and report
  start with `Try`. Factories say `Create`. A name that needs a
  comment to explain what the method does is the wrong name.
- Units in names or in types (§9): `Timeout` is a `TimeSpan`;
  `BufferSizeBytes` is a number of bytes. Names never encode the
  private implementation (`_listItems` for a dictionary is a lie in
  waiting).
- Constants are `PascalCase` here — a deliberate, stated deviation from
  the `UPPER_SNAKE_CASE` used by several sibling guides in this family.
  The invariant across the family is the rule (bounds are named,
  single-sourced constants); the casing follows the language's own
  convention so the code reads as native C#.
- Abbreviations only from the framework's vocabulary (`Id`, `Url`,
  `Http` as the BCL spells them). Project jargon earns its abbreviation
  in the project glossary or not at all.
- Hungarian notation, `m_` prefixes, and type-encoding names are not
  used. The IDE knows the types; the name must carry the meaning.

---

## 23. Formatting

One formatter owns whitespace, and its output is the law:

- **House default: CSharpier**, pinned as a local dotnet tool in
  `.config/dotnet-tools.json`, configured in `.csharpierrc.json` with
  `printWidth: 100` and 4-space indentation stated explicitly.
  Rationale: CSharpier re-prints code by its own rules (it is a
  Prettier-style, opinionated formatter), so its output is
  deterministic across machines and editor setups — the only way the
  100-column contract is actually enforced rather than approximated.
  `dotnet format`, by contrast, normalizes according to
  `.editorconfig` settings and does not re-wrap long lines; it cannot
  by itself hold the width bound this guide sets.
- `dotnet format` still runs — in CI, in verification mode
  (`--verify-no-changes`) for the style and analyzer rules it owns:
  import ordering, qualification and naming diagnostics from
  `.editorconfig`. It does not reformat files in this estate. Two
  tools rewriting the same whitespace is a merge-conflict generator
  and is forbidden.
- Formatting is a gate, not a preference: `dotnet csharpier check`
  failing is a failing check like any other (§27).
- Engine-generated files, vendored code, and designer output are
  excluded via `.csharpierignore` (§3), never formatted into a diff
  war with their generator.
- The documented exception: a project that cannot take the tool
  (a locked engine template, a vendor SDK drop) formats with
  `dotnet format` plus a *complete* `.editorconfig` and records the
  exception and its reason in the project docs (§1's exception rule).

---

## 24. Comments and Documentation

- XML doc comments on every public API member; under the house build
  policy, a public member without documentation is a warning, and
  warnings are errors in CI (§3). The docs carry the contract:
  parameter units and nullability meaning, return meaning, exceptions
  the member can throw, thread-safety, and disposal ownership (§14).
- Comments explain *why* — the invariant, the bound's origin, the
  engine quirk, the rule from this guide — never restate the code.
  A comment that would be false if the code changed is a liability;
  either tie it to a test or delete it.
- A `TODO` names an owner and a reason, or it is not committed.
  Commented-out code is not committed, ever; version control remembers.
- File headers are not required by this guide; the file-scoped
  namespace and type name do that work (§3). License headers follow
  the repository's own policy where one exists.
- Documentation that lives outside the code (architecture notes,
  engine integration guides) follows the family documentation
  standard: plain Markdown, collapsible sections where they help,
  every claim about behavior traceable to code or a test.

---

## 25. Dependencies

Every NuGet package is code you ship and build scripts you run:

- Versions are pinned and single-sourced: multi-project solutions use
  Central Package Management (`Directory.Packages.props`), and
  applications restore with a lock file
  (`RestorePackagesWithLockFile`) so a restore is reproducible, not a
  fresh negotiation with the feed.
- Package sources are declared in `nuget.config`. A repo that restores
  from "whatever sources the machine has" has an unaudited supply
  chain.
- Packages execute code at build time (`.props`/`.targets`, source
  generators, analyzers). Adding a package is adding a build
  dependency and a runtime dependency; review both, prefer the BCL
  where it already does the job, and keep the count honest.
- Vulnerability scanning is part of CI: `dotnet list package
  --vulnerable --include-transitive`, reviewed like a failing test.
- Source generators and analyzers are dependencies with the same
  rules: pinned, reviewed, and their output treated as generated code
  (§3).
- Engine packages follow the engine's own distribution (Unity Package
  Manager, Godot addons) but the discipline is identical: exact
  versions recorded in the repo, changelogs skimmed before bumps,
  nothing auto-updating beneath a shipped build.

---

## 26. Language-Specific Engineering

The features that make C# pleasant are the ones with contracts worth
stating:

- **Records** are the default data shape (§10): positional records for
  values whose whole meaning is their components. Choose `record
  class` vs `record struct` by semantics — copying cost, identity,
  nullability — not by habit; a `with` expression copies, and on a
  large record that copy is real work (§15). Records do not validate:
  a record whose components have domains still needs a validating
  factory or constructor checks for boundary data.
- **Pattern matching** carries dispatch (§6) and validation shapes:
  property and relational patterns over hand-rolled if-chains. A
  switch expression over an enum that crosses a trust boundary keeps
  its throwing discard arm; exhaustiveness the compiler proves is
  about the values it can see, not the values a deserializer can
  invent.
- **Primary constructors** suit DI-shaped and record-like classes.
  Know that their parameters are captured state with wider visibility
  inside the type than a normal constructor's — when the capture
  surprises, write the explicit constructor.
- **Collection expressions** (`[...]`) and target-typed `new()` are
  welcome where the target type is obvious at the declaration; spread
  (`..`) copies, and its cost follows §15.
- **Nullable flow analysis** is strong — and routinely lied to:
  deserialization, reflection, `Activator`, engine serialization, and
  unannotated third-party APIs can all produce nulls the analysis
  cannot see. Boundary code validates regardless (§4), and annotations
  from a dependency are trusted only after checking whether that
  dependency enables nullable itself.
- **String interpolation** is the default composition; raw string
  literals serve embedded formats (JSON, shader text, SQL *shapes*).
  An interpolated string is never a SQL statement (§18) and never a
  shell command (§20).
- `Span<T>`/`Memory<T>` placement follows §16 above.
- `sealed` is the default for classes not designed for inheritance;
  inheritance is a contract (virtual surface, constructor discipline)
  that must be designed, not an accident of omitting a keyword.
- Events, indexers, operators, and conversions are syntax over
  method semantics — they obey §12's cost honesty. An implicit
  conversion that can fail or allocate heavily is a defect.
