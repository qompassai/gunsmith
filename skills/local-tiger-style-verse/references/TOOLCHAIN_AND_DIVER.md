# Tiger Style for Verse — Toolchain, Diver, and Sources (detail)

Full §15 of `TIGER_STYLE_VERSE.md`. Open when wiring Verse tooling,
placing files in Diver, or checking what evidence a claim rests on.
Researched 2026-11-23; statuses are as of that date.

## The honest toolchain table

The standard Tiger Style toolchain table cannot be filled in for Verse
the way it is for Lua or Rust. It is printed as-is; claiming a cell is
wired when it is not would break the evidence rule.

| Slot | Verse today | Status |
| --- | --- | --- |
| Compiler | Only inside UEFN (Verse → Build Verse Code). The language server does no bytecode generation; Verse rides the Blueprints VM. No standalone compiler exists; Epic's 2022–23 promise of a permissively-licensed open-source compiler/verifier/runtime has not shipped. | **Blocked on Epic.** Build Verse Code in UEFN is the only compile gate, and it is a manual, in-editor act. |
| LSP | **Estate Rust server, in-build** (Q2 redirect ruling, 2026-11-23). Epic's own `verse-lsp`/uLangServer is closed-source, bundled as a VSIX inside the UEFN install, and officially VS Code-only (Epic staff) — it is the *reference behaviour*, never a dependency. The one independent community LSP (Rust, digest-based) is archived, diagnostics-free, single-file. | **In-build.** Diver's `verse_ls.lua` targets the estate server and is inert until its binary exists. |
| Syntax / tree-sitter | `taku25/tree-sitter-verse`: real external scanner (INDENT/DEDENT, nested block comments), test corpus, highlights/locals/tags queries; not in upstream nvim-treesitter; young (created 2026-04, 0★ at research time) but actively developed and test-backed. | **Wired** — the one fully honest wiring available at research time. |
| Formatter | Epic's canonical printer exists internally (it generates the digests) but is "not yet ready for general public release" (Epic staff). Community options are editor-bound; no CLI exists. | **No format gate can exist.** `NAMING_AND_FORMATTING.md` is a written convention enforced by review. |
| Linter | None. Static checking is the compiler + language-server diagnostics; no configurable rule set exists. | **No.** The main guide's §17 checklist carries the weight a linter would. |
| DAP / debugger | Epic's Verse Debugger is a future-tense roadmap post. Current practice is `Print()` + UEFN logs. | **No.** Coverage records `dap = {}` honestly. |
| Test runner | None; in-island `creative_device` patterns only (main guide §14). | **No.** Tests are specified and run manually in UEFN. |
| Package manager | None from Epic. Forest is a Luau-first beta; Verse module paths carry no versions. | **No.** Vendor deliberately, record provenance, pin by digest/Fortnite version. |

## The estate Rust LSP (Q2 redirect)

By Owner ruling (2026-11-23), the estate builds its own Verse language
server in Rust rather than wiring Epic's extracted proprietary binary.
No extracted Epic binary appears anywhere in Diver. The server is its
own programme (planning first, separate from the main guide); the
guide's contract with it is:

- it consumes the same digest files as API truth — digests are the
  machine-readable reference every independent tool already builds on;
- its Diver spec (`lsp/verse_ls.lua`) follows the estate LSP shape:
  `filetypes = { 'verse' }`, `root_dir` keyed on `.uefnproject`,
  `workspace_required = true`;
- until the binary exists and is executable at the configured path, the
  spec is **inert by construction** (the cmd is guarded on
  executability) and the coverage manifest describes the slot as
  in-build, not wired;
- Epic's closed server remains the reference for behaviour questions
  (feature set, diagnostics style), cited from Epic-staff statements —
  never run, never extracted, never depended on.

## Diver placement

Place the main guide at `lua/config/lang/TIGER_STYLE_VERSE.md` in Diver,
with its `references/` detail files beside it so the guide's Detail
Files pointers resolve there too. Markdown is reference material; do
not `require()` it from `init.lua`.
The language's own pieces are separate modules, per the TyranoScript
precedent and the lang-module template:

- `lua/config/lang/verse.lua` — lazy-load lang module (registered in
  `lua/config/lang/init.lua`'s alphabetical `filetype_modules` map);
  carries the digest-path configuration and the estate-LSP settings.
- `lua/config/core/filetype.lua` — extension mapping for `.verse`,
  `.versetest`, `.vson` (Q3 ruling: all three registered now;
  `.versetest` has no execution path yet — filetype registered, gate
  honestly empty).
- `lua/config/core/tree.lua` — the taku25 grammar registered as a
  custom parser, pinned by revision, TyranoScript pattern;
  `queries/verse/{highlights,locals,tags}.scm` are the grammar's own
  queries, adopted with it.
- `lsp/verse_ls.lua` + enable lines in `lsp/init.lua` and
  `lua/config/lsp.lua`.
- `after/ftplugin/verse.lua` — `commentstring` (`// %s`).
- `lua/config/lang/coverage.lua` — **generated, never hand-edited**;
  regenerate with `:LangCoverage` or
  `scripts/gen_lang_coverage.lua`. The honest Verse entry records the
  empty formatter/linter/DAP slots truthfully.

## Sources

Epic Verse Code Style Guide (dev.epicgames.com, read via its
verseisland mirror); Book of Verse (verselang.github.io/book) —
Failure, Effects, Concurrency, Persistable Types, Control Flow
chapters; Epic-staff forum statements (style-guide §4.2 citation;
digests as header-like reference; folders as implicit modules; LSP
closed and VS Code-only; internal formatter unreleased); the
Fortnite 30.00 → 30.10 digest diff (community archive) for declaration
layout; Augustsson et al., "The Verse Calculus," ICFP 2023
(DOI 10.1145/3607845); Epic, State of Unreal 2026 / The Road to UE6.
Community sources (UEFN Verse Codex; indieisland rules reference;
UEFN Central testing example) are labelled community where used.
Full research record: `~/workspace/verse-research-20261123/`.
