---
name: local-periscope
description: >-
  Work on Periscope, the MCP server that brokers to a real Neovim
  running the user's actual diver config (ai.qompass/periscope): MCP
  clients query the same language servers, formatter and linter
  registries and DAP tree the user edits with, in managed or attach
  mode, plus the MATE joint-attention board. Use when editing periscope
  code, docs or tests, adding a brokered tool, debugging the
  msgpack-RPC bridge or a managed/attach session, or syncing its
  version surfaces. Trigger keywords: periscope, ai.qompass/periscope,
  Neovim broker, managed mode, attach mode, attention board, MATE.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# Periscope — the Neovim broker MCP

Repo `qompassai/periscope`, primo mirror `~/.GH/Qompass/periscope`.
A single Rust binary: MCP over stdio (NDJSON JSON-RPC) to the
client, msgpack-RPC to Neovim. Fleet rmcp pin `=3.8.0`, MCP modern
era only. One configuration source of truth — the user's diver
config — with no duplicate servers and no translated config files.

## Modes (never blur them)

- **Managed (default):** periscope spawns its own
  `nvim --headless --listen <tmp socket>` with cwd at the workspace;
  the config loads exactly as it does for the user. Project-local
  config execution is refused (`--cmd "set noexrc"`).
- **Attach (`--attach <socket>`):** connects to a Neovim the user
  already runs. The broker **never signals or closes an editor it
  did not spawn**.

## Tool discipline

- Tools are small Lua programs run inside the editor via
  `nvim_exec_lua`, native APIs only (`vim.lsp`, `vim.diagnostic`,
  runtime files), inheriting every per-server setting in the
  config's `lsp/*.lua` — including deliberate choices (e.g.
  rust-analyzer's native diagnostics off in favour of bacon-ls).
  A tool that re-implements config instead of inheriting it is a
  defect.
- Read-only intelligence (`broker_status`, `get_*`, `list_*`) plus
  two execution tools: `run_format` and `run_lint` run the config's
  own pipelines in the brokered buffer. Formatting is returned as
  text — **the file on disk is never written** (`written` is always
  `false`); write-to-disk is a later phase behind an explicit
  enable flag. Linting only reads.
- The four `attention_*` tools serve the MATE joint-attention board
  held in the server process (vendored from phlow-attention): the
  board never touches the editor or the filesystem, and a publish is
  bound to the identity the client presented at `initialize`.

## Version surfaces

Root `Cargo.toml`, both `server.json` fields and
`.well-known/agent-card.json` move together. Development register
(0.x — a 1.x stamp was corrected back to the dev register by the
2026-12-01 version-legitimacy audit; do not re-cross without the
Owner's register-crossing ruling). Repo landing ≠ crates.io /
Registry republication (`local-mcp-publish-verify`,
`local-crates-publish`).

## Working rules

- Measure on a pristine clone of the live head, before and after;
  primo's mirror is parked. Land via Git Data API, non-force,
  read-back verified.
- A broker bug is reproduced against a headless editor running the
  real config before any fix is proposed (investigate-and-reproduce
  first).
