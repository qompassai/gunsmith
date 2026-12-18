# TOML Toolchain on Arch and Testing Detail

Detail for `TIGER_STYLE_TOML.md`: the verified Arch/Diver wiring and
the full test levels. Open when setting up taplo, debugging which
binary runs, or writing loader tests.

## Toolchain pairing

| Role | Tool | Source of truth |
| --- | --- | --- |
| Language server | `taplo lsp stdio` | Diver `lsp/taplo_ls.lua`, filetype `toml`, root markers `.taplo.toml`, `taplo.toml`, `.git` |
| Formatter | `taplo fmt` (stdin mode `taplo fmt -`) | Diver `formatters/taplo.lua` |
| Validator / linter | `taplo lint` (aliases `check`, `validate`) | taplo CLI 0.10.0; not separately catalogued as a Diver linter — Diver routes diagnostics through the LSP |
| Debugger | not-applicable | A data format has no debugger |
| Indexer | not-configured | No SCIP indexer is catalogued for TOML |

Diver additionally ships a TOML language module
(`lua/config/lang/toml.lua`: buffer header on new files, a modernize
helper). That module is editor behaviour, not a toolchain pairing.

Diver's formatter spec calls `taplo fmt -` on the buffer (stdin in,
formatted text out) with `--stdin-filepath` so path-specific
configuration applies to the buffer exactly as it would to the file
(`formatters/taplo.lua`).

## Arch Linux (verified on the reference machine, 2026-10-17)

```sh
paru -Q taplo-cli            # taplo-cli 0.10.0-1 (also present via cargo bin)
command -v taplo             # /usr/bin/taplo (login shell: ~/.cargo/bin/taplo)
taplo --version              # taplo 0.10.0
taplo lint --help            # lint is the validator; `check`/`validate` are aliases
taplo fmt --check file.toml  # the format gate
```

- The dual install (distro package and cargo bin) is a drift risk:
  the login-shell `command -v` result decides which binary an editor
  launched from a shell actually runs. Pin one per machine and record
  which; version output is the evidence.
- `taplo get dotted.key -f file.toml` is the scripted reader for
  tooling (deployment scripts, CI checks) — never `grep`/`awk` over
  TOML in a pipeline.

## Testing

Documents are tested at three levels, split half validation, half
adversarial:

1. **Gate tests** (the document as committed): `taplo fmt --check`
   and `taplo lint` over every `.toml` in the repository — scripted,
   exit-status-checked.
2. **Loader contract tests** (the consumer's suite): the boundary
   values of every bounded key are loaded and accepted; each bound
   plus one step is loaded and rejected with the named bound in the
   error. Absence of every optional key, and each absence-substitute
   (`""`, `[]`, empty table), is a separate case — the four states
   are four tests, not one.
3. **Adversarial corpus**: duplicate keys, redefined tables,
   dotted-key shadowing, a document one byte over the size bound, an
   integer at 2^63, a `nan` where a measurement belongs, a v1.1.0
   document fed to a v1.0.0 consumer — each must be *rejected*, and
   the test asserts rejection, not merely "did not crash".

Parser round-trip tests cover generated output: emit → parse →
compare model, over the generator's own fixtures. Datetime and
integer edge cases (year-10000 dates, 2^63 integers) belong in the
adversarial corpus: a loader that accepts them "approximately" has a
differential against every other parser in the chain.
