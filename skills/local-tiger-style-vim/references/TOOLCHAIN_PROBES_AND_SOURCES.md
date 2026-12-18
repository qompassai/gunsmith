# Tiger Style Vim — Toolchain, Probe Evidence, and Sources

Detail for `TIGER_STYLE_VIM.md` §2, §27, §33. Open when checking
what was actually verified, wiring Diver tooling, or citing sources.

## Dialect probe evidence (reference machine, 2026-10-17)

The Vim9-vs-legacy decision (§2 of the guide) rests on these probes,
not folklore:

| Probe | Result |
| --- | --- |
| Vim 9.2 sources a `vim9script` file (`vim -Nu NONE -n -es`) | exit 0 |
| Neovim 0.13 (nightly) sources the same Vim9 file | fails: `E492: Not an editor command: export def ...` and cascading errors |
| Neovim sources a legacy file; function callable | exit 0, correct result |
| `vint` 0.3.21 on a legacy file | exit 0 when clean (the reference-module file) |
| `vint` 0.3.21 on a Vim9 file | **does not terminate** within 30 s — its parser is a legacy-dialect parser |

Where a widely repeated claim could not be verified against Vim's
documentation or by probe (notably `vint` on Vim9 files — it hangs,
rather than merely mis-parsing), the probe evidence is what the
guide reports.

## Toolchain pairing (Diver)

| Role | Tool | Source of truth |
| --- | --- | --- |
| Language server | `vim-language-server --stdio` | Diver `lsp/vim_ls.lua`, filetype `vim`, diagnostics enabled |
| Linter | `vint` 0.3.21 (`--enable-neovim`) | Diver `linters/vint.lua` (stdin mode) |
| Formatter | not-configured | No formatter is catalogued in Diver for Vim script; the guide's §23 layout rules + the editor's indent files are the format |
| Debugger | not-configured | No DAP adapter is catalogued for Vim script; `:debug`/verbose logs are the tools |
| Indexer | not-configured | No SCIP indexer is catalogued for Vim script |

`vim-language-server` is installed on the reference machine, so
lint-class feedback exists in-editor as well as at the `vint` gate.
No external test framework is catalogued in Diver for Vim script;
`vader.vim`/`vim-themis` exist upstream and are adopted only as a
recorded project decision, never assumed.

## Arch Linux reference state (verified 2026-10-17)

```sh
paru -Q vim neovim              # vim 9.2.1178-1, neovim-nightly 0.13.0
command -v vim nvim vint vim-language-server
vim --version | head -1         # VIM - Vi IMproved 9.2 (patches 1-1178)
vint --version                  # 0.3.21
vim -Nu NONE -n -es -c 'source file.vim' -c 'qa!'   # the load gate (exit status is the signal)
```

The load gate runs with `-u NONE` so the verdict is about the file,
not the user's configuration — and note the mirror trap: a pass
under `-u NONE` does not prove the file behaves under a real config
(guide §17 lists the ways it might not). Neovim validation uses
`nvim --headless -u NONE` for the same isolation; loading under the
user's actual config is a separate, later check, file by file.

## Sources (reviewed 2026-10-17)

The family Tiger Style guides supply the document structure and
engineering priorities; the language rules are adapted to Vim's
documented semantics and to probe evidence, not mechanically
renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

The editor's own `:help` is the primary language source, cited by
tag in comments (guide §24):

- **[V1]** Vim 9.2 documentation (`:help`): `usr_41.txt` (writing scripts),
  `eval.txt` (expressions, coercion, scopes), `vim9.txt` (the Vim9 dialect),
  `testing.txt` (`assert_*` functions), `options.txt`.
- **[V2]**
  [vim-language-server](https://github.com/iamcco/vim-language-server) — the
  LSP Diver configures in `lsp/vim_ls.lua`.
- **[V3]** [vint](https://github.com/Vimjas/vint) — the linter (0.3.21) and
  its policy set (robust operators, implicit scope, double quotes); Diver
  wires it in `linters/vint.lua` with `--enable-neovim`.
- **[V4]** Neovim documentation (`:help` in Neovim 0.13): legacy-dialect
  support and its limits — the probe table above is this estate's own
  evidence (Vim9 file: `E492` under Neovim; legacy file: clean).
- **[V5]** Diver catalogues, this estate: `lsp/vim_ls.lua`,
  `lua/linters/vint.lua`, and the `vim` row of
  `lua/config/lang/LANG_TODO.md`.

The numeric limits, naming choices, and example plugin in the guide
are its policy choices, not claims that the Vim project mandates
them.
