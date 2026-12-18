# Tiger Style for Swift — Toolchain, Repository Layout, and Sources

Detail file for `TIGER_STYLE_SWIFT.md`. Open it when adopting or pinning a
Swift toolchain, laying out a new SwiftPM repository, checking what was
actually installed on the house machines, or following a source citation
(W1–W5) from the main guide.

## Arch Linux house state (probed 2026-10-17)

Probed 2026-10-17: **no Swift toolchain was installed on primo or the
sandbox** — package query (`paru -Q swift`,
`swift-bin`, `swift-format`, `swiftly` — none installed), directory search
(`/opt/swift`, `~/swift`, `/usr/lib/swift` — absent), and login-shell
command lookup (`swift`, `swiftc`, `swift-format`, `swiftformat`,
`sourcekit-lsp` — all absent). `lldb-dap` **was** present system-wide,
matching Diver's DAP wiring. This dated probe is why the reference module
in `REFERENCE_MODULE.md` is reviewed, not compile-validated; re-probe
before claiming the state still holds.

When a toolchain is adopted, the house route is the official one: swiftly
(the Swift project's toolchain manager) installing a pinned release
(6.2.x) from swift.org, with the version recorded in the repo's tooling
record — not an AUR floating build, because concurrency diagnostics are
part of the gate and must be reproducible.

```sh
# Recorded as the intended gate commands once a toolchain exists.
swift --version
swift build
swift test
swift-format lint --strict Sources/ Tests/
```

## Diver toolchain pairing (catalogue truth, independent of installs)

- **LSP:** sourcekit-lsp (`lsp/sourcekit-lsp.lua`, filetypes including
  `swift`), the toolchain's own server.
- **Formatting:** `swift-format` (Apple's formatter;
  `formatters/swift-format.lua`, stdin with `--assume-filename`). Diver
  also catalogues **SwiftFormat** (the third-party formatter,
  `formatters/swiftformat.lua`) — a project picks exactly one; the house
  default is swift-format because it ships with the toolchain and its
  configuration is one JSON file.
- **Linting:** no separate linter is wired in Diver for Swift; compiler
  warnings under complete strict concurrency are the lint floor, and zero
  warnings is the bar.
- **Debugging (DAP):** `lldb-dap`, wired in Diver's backend map for the
  `swift` filetype.
- **Indexing (SCIP):** not configured in Diver for Swift (its SCIP roster
  does not include a Swift indexer).

## Suggested repository layout

A minimal SwiftPM repository places the guide at
`docs/TIGER_STYLE_SWIFT.md`, the manifest at the root (`Package.swift`,
`Package.resolved` committed beside it), sources under
`Sources/<Target>/` (one directory per target, library targets separated
from the executable target, which stays a thin `@main` shim over a
library), tests under `Tests/<Target>Tests/` mirroring target names,
`.swift-format` at the root, and the toolchain pin (swiftly's or the
repo's tooling record) next to the manifest. Generated code is marked and
regenerated, never edited; vendored C dependencies live under their own
target with a Swift-shaped facade above them.

## Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities; its language-specific rules are
adapted, not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).
An older untrusted draft in a side worktree (Oct-14-era, 16 sections,
template placeholders) was not used as a source for any claim without
verification against the primary sources below.

Language and tool references (reviewed 2026-10-17; use documentation
matching your pinned version):

- **[W1]** [Swift 6.2 Released](https://www.swift.org/blog/swift-6.2-released/) —
  Swift.org, September 15, 2025: approachable concurrency, InlineArray,
  Span, and the 6.2 release contents.
- **[W2]** [The Swift Programming Language (TSPL)](https://docs.swift.org/swift-book/documentation/the-swift-programming-language) —
  the language guide: typed throws, concurrency, error handling, ARC.
- **[W3]** [Swift API Design Guidelines](https://www.swift.org/documentation/api-design-guidelines/) —
  the naming law the main guide enforces.
- **[W4]** [swiftlang/swift-format](https://github.com/swiftlang/swift-format) —
  the formatter, its `.swift-format` configuration, and its stated
  defaults (2-space indentation, 100-column line length).
- **[W5]** [swiftlang/swiftly](https://github.com/swiftlang/swiftly) —
  the official toolchain manager named above.

The numeric limits, naming choices, function-size review threshold, and
reference module are this guide's policy choices, not claims that the
language documentation mandates them.
