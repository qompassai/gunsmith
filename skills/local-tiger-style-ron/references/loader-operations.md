# RON Loader Operations — Detail

Detail for `TIGER_STYLE_RON.md`: scope, lifetime, memory, performance,
processes, concurrency, documentation, dependencies, Arch Linux, and
repository layout. Open when building or reviewing the Rust loader around
a document, not for ordinary document edits.

## Scope

A document's scope is its file. RON has no include, import, or anchor
mechanism: a value that must be shared between documents is either
duplicated (with the duplication owned and reviewed) or the documents
are merged into one. Do not invent indirection: a string field naming
another file is a path the loader must validate as a path, with its own
bounds, and the indirection must be justifiable in review — most of the
time it is a sign the document boundary was drawn wrong.

Loader scope: one loader owns one document (or one document family with
identical type and flags). A generic "load any .ron into Value" utility
has no scope and no contract; it is forbidden for application
configuration and tolerated only inside migration tooling with its own
review.

## Resource lifetime

The parsed value owns its data; serde's borrowed deserialization
(`&'a str` fields) ties the value's lifetime to the input buffer.
Application configuration MUST deserialize into owned types (`String`,
not `&str`) so the input buffer can be dropped and the value outlives
the load call without lifetime plumbing leaking into the program. The
buffer itself is freed when the load function returns — retained input
text is retained memory with no owner, and keeping it "for debugging"
is a policy that must be stated (and is usually wrong for secrets).

File handles: read the whole bounded document, close, then parse.
Holding a handle across parsing buys nothing and couples error handling
across two resources.

## Memory and allocation

The input byte bound is the memory bound's foundation: parse cost and
value size are both proportional to input size for this format, so a
bounded input is a bounded load, up to the expansion of escaped strings
and raw-string literals — count decoded size where a single string
field has its own bound. Deserializing into `ron::Value` allocates a
tagged tree and loses the type's size discipline; another reason it is
a tooling-only type. Pretty-printing a value for storage allocates the
output string; bound it by the same byte budget before writing, and
never pretty-print an unbounded in-memory value into a file watcher
loop.

## Performance

Parsing human-readable text is not free, and is also almost never the
bottleneck in a program that loads configuration at startup or on
explicit reload. Load once, share the value; never re-parse per
request, per frame, or per lookup. If a profile genuinely shows parse
cost, the fix order is: parse less often (cache the value), parse a
smaller document (split cold data out), then consider a binary format
for the hot document — with the format change reviewed as a format
change, not smuggled in as an optimization. Loader benchmarks use
documents at the stated byte bound, not toy inputs.

## Processes and shells

No process is involved in parsing RON, and a loader never shells out to
a "ron validator" binary: validation is the crate, in-process. Where a
pipeline generates documents with external tools, those tools follow
the family rules (argv arrays, no shell string interpolation of
document content, bounded captured output). Editor integration
(ron-lsp) is a convenience layer; its absence degrades editing, never
validation.

## Concurrency and async work

A loaded value is shared by construction: publish it behind an
`Arc<Config>` (or the program's equivalent) and swap the whole value on
reload. Readers never observe a half-updated configuration because
there is no in-place update. Reload triggers are events (file watcher,
signal, explicit call); each reload is a full bounded load with the
previous value retained on failure. Watch out for watcher event
storms: debounce by policy (a named quiet period), and bound
concurrent reloads to one — a second reload while one runs replaces
the pending one, it does not queue unboundedly. Do not hold a lock
across the parse; parse into a fresh value, then swap under the lock.

## Comments and documentation

Documents comment their *why*: why this limit, why this endpoint, why
this feature is off. Values explain themselves through names. The
type's Rust doc comments carry the contract the text cannot: field
rules, default meanings, deprecation and migration notes. A field
removed from the type is removed from documents in the same change; a
field deprecated in the type gets a removal version, and documents
still carrying it fail `deny_unknown_fields` loudly rather than decay
silently. Examples in documentation are real documents parsed by a
test, not illustrations — an example that does not parse is a bug in
the documentation.

## Dependencies

The format's dependency is the `ron` crate plus serde — a small,
explicit surface. Pin both in `Cargo.lock` for applications; review
crate upgrades as format changes (new extensions, changed error
behavior, changed emission defaults are all possible in a minor
release line, and the pinned-emitter rule exists to catch them). A
second RON parser (a "lightweight" hand-rolled subset for one tool) is
forbidden: parser differentials start exactly there. Tools that must
read documents without Rust use the same pinned semantics through the
LSP's parser or a reviewed binding — or they do not read the documents.

Feature flags on the crate (such as `integer128`) change the legal
value space; enabling one is a contract decision recorded with the
document family, like an extension flag.

## Arch Linux development

The loader toolchain is the distribution Rust toolchain or a pinned
rustup toolchain, per the Rust guide; the `ron` and `serde` crates come
from crates.io through Cargo with the lockfile reviewed; Diver's
`lsp/ron_ls.lua` expects the `ron-lsp` binary on PATH. These are
checks, not
installation scripts; run loader code only after reviewing the
repository and its dependencies.

```sh
cargo --version
ron-lsp --version   # where installed; absence degrades editing, not validation
cargo test          # loader tests, including the document corpus
```

Keep configuration, caches, and state in their proper XDG locations in
loader programs that run as user applications. Do not put credentials
in a document to test the loader; fixtures use invalid example values
(`example.invalid` hosts, obviously fake tokens).

## Suggested repository layout

A minimal repository keeps the guide at `docs/TIGER_STYLE_RON.md`, the
documents beside the code that owns them (`src/config/config.ron` next
to `src/config/mod.rs` carrying the type and loader), and the corpus
under `tests/ron/` split into `valid/` and `invalid/` by expectation.
Development-tool configuration (the pinned crate versions in
`Cargo.toml`/`Cargo.lock`) is under version control; generated `.ron`
artifacts state their generator in a leading comment and are rebuilt,
never edited. Keep build caches, credentials, and test scratch out of
version control.
