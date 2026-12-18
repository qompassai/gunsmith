# Tiger Style Typst — Toolchain Evidence and Sources

Detail for `TIGER_STYLE_TYPST.md`: open when verifying the
toolchain, checking a version claim, or following a source. Dated
evidence is as verified 2026-10-17; re-verify before treating it
as current.

## Arch Linux Development (verified 2026-10-17)

```sh
paru -Q typst typstyle          # typst 1:0.15.1-2, typstyle 0.15.2-1
command -v typst typstyle typstfmt tinymist
typst --version                 # typst 0.15.1 (9dfd3a08)
typstyle --column 100 --check file.typ
typst compile file.typ          # the compile gate
```

- `tinymist` was present via the cargo bin directory
  (`~/.cargo/bin/tinymist`); its `--version` prints build metadata
  rather than a semver on this machine, so LSP availability is
  evidenced by the binary's presence and a diagnostics round-trip
  in the editor, not by a version string.
- `typstfmt` (0.2.9) was also installed — the guide §15 rule (one
  formatter per project) exists precisely because a machine can
  carry both.
- Fonts: the machine's fontconfig set is large; the guide §16 rule
  (name required families in build docs) keeps that from becoming
  "works on my machine" typesetting.

## Sources

The family guides supply the structure and engineering priorities;
the language rules are adapted to Typst's documented semantics, not
mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-17; use documentation
matching your pinned version):

- **[Y1]** [Typst documentation](https://typst.app/docs/) — language reference (modes, types, `assert`/`panic`, `set`/`show`, `context`), scripting, and the stdlib.
- **[Y2]** [Typst CLI reference](https://typst.app/docs/reference/cli/) — `compile`, `eval` (and the deprecated `query`), `--root`, `--input`, `--timings` (present in 0.15.1, marked experimental).
- **[Y3]** [Typst packages](https://typst.app/docs/packages/) — the `@preview`/`@local` namespaces, version pinning in import strings, and the local package cache layout.
- **[Y4]** [typstyle](https://github.com/Enter-tainer/typstyle) — the formatter Diver catalogues with `--column 100` (`formatters/typstyle.lua`); `--check`/`--diff` semantics verified against 0.15.2 `--help`.
- **[Y5]** [typstfmt](https://github.com/astrale-sharp/typstfmt) — the alternate formatter Diver catalogues (`formatters/typstfmt.lua`, 0.2.9 on the reference machine).
- **[Y6]** [tinymist](https://github.com/Myriad-Dreamin/tinymist) — the language server Diver configures in `lsp/tinymist_ls.lua`.
- **[Y7]** Diver catalogues, this estate: `lsp/tinymist_ls.lua`, `lua/formatters/typstyle.lua`, `lua/formatters/typstfmt.lua`.

Feature-availability statements are made against the Typst 0.15
target verified on the reference machine; where documentation and
the installed toolchain disagreed, the toolchain won.
