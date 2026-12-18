# Tiger Style Elixir — Sources and Toolchain

Detail file for `TIGER_STYLE_ELIXIR.md`. Open when checking provenance,
installing or verifying the Arch toolchain, or following a source link.
Version facts below are dated machine facts, not current claims: re-verify
with `elixir --version` before trusting a pairing.

### Toolchain pairing

The tools this guide assumes, verified against the Owner's diver catalogues:

- **LSP:** ElixirLS (Diver `lsp/elixir_ls.lua`, binary `elixir-ls`,
  package 0.30.0 on the reference machine), providing diagnostics and
  the `source.organizeImports`/`source.fixAll` code actions the Diver
  config advertises.
- **Formatting:** `mix format`, built into Elixir (Diver
  `formatters/mix_format.lua` uses `mix format -` over stdin, applying
  the project's `.formatter.exs`).
- **Lint:** Credo, catalogued in Diver (`linters/credo.lua`). Credo is
  a *project dependency* run as `mix credo`; there is no standalone
  `credo` binary, and this guide never pretends otherwise.
- **Debugging (DAP):** the ElixirLS debug adapter (`debug_adapter.sh`
  in the ElixirLS install; Diver `lua/dap/elixir.lua`). That file also
  documents WhatsApp's EDB as an alternative debugger; the pairing
  here is ElixirLS, matching the LSP.

A missing tool is a missing gate, not a passed one.

---

## 27. Arch Linux Development

On Arch (the reference machine), Elixir and ElixirLS install from
the official repositories; OTP arrives with the dependency chain:

```bash
sudo pacman -S elixir elixir-ls   # Elixir 1.20.4, ElixirLS 0.30.0
elixir --version                  # verify the pairing before trusting it
```

Verified on the reference machine (2026-10-17): `elixir 1.20.4-1`
(reporting Erlang/OTP 29), `elixir-ls 0.30.0-1`, binaries `elixir`,
`mix`, `elixir-ls` in `/usr/bin`. Credo has no package because it is
not a binary (§2): a project adds `{:credo, "~> 1.7", only: [:dev,
:test], runtime: false}` to `mix.exs` and runs `mix credo` — the
version requirement in `mix.exs` is reviewed like any dependency
(§25), and the exact current requirement is read from Credo's Hex
page when the dependency is added, not copied from this guide.

The working loop for a bare module (no project yet):

```bash
elixirc --warnings-as-errors ref.ex     # compile gate
mix format --check-formatted ref.ex     # format gate (mix is present
                                        # without a project for files)
elixir -e 'Code.require_file("ref.ex"); IO.inspect(BoundedTotal.verify())'
```

---

## 33. Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities. Its language-specific rules are adapted,
not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-17; use documentation matching your
pinned version):

- **[E1]** [Elixir getting started and language guides](https://elixir-lang.org/getting-started/introduction.html)
  — semantics used across §2, §9, §26. The version pairing itself
  (Elixir 1.20.4 on Erlang/OTP 29) is a machine fact, verified with
  `elixir --version` on the reference machine on 2026-10-17.
- **[E2]** [Elixir `Enum`, `GenServer`, `Task`, `Supervisor` module docs](https://hexdocs.pm/elixir/)
  — process and collection semantics behind §10, §21, §31.
- **[E3]** [Erlang/OTP documentation — design principles](https://www.erlang.org/doc/system/design_principles.html)
  — the supervision contract of §31 in its original form; if the
  deep link has moved, start from the OTP docs index at
  [erlang.org/docs](https://www.erlang.org/docs).
- **[E4]** [ElixirLS](https://github.com/elixir-lsp/elixir-ls) — the LSP
  and debug adapter Diver wires (`lsp/elixir_ls.lua`,
  `lua/dap/elixir.lua`); WhatsApp EDB, the documented alternative
  debugger, is at [whatsapp/edb](https://github.com/whatsapp/edb).
- **[E5]** [Credo](https://github.com/rrrene/credo) — the catalogued
  linter, run as the `mix credo` project task (§2).
- **[E6]** Diver catalogue files consulted 2026-10-17:
  `lua/config/lang/elixir.lua`, `lsp/elixir_ls.lua`,
  `lua/formatters/mix_format.lua`, `lua/linters/credo.lua`,
  `lua/dap/elixir.lua`.

The numeric limits, naming choices, function-size review threshold, and
example API are this guide's policy choices, not claims that the language
specification mandates them.
