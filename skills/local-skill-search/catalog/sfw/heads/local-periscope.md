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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-periscope/SKILL.md (~808 est. tokens)
