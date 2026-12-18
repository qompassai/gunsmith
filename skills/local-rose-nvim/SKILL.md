---
name: local-rose-nvim
description: 'Work on the Owner''s rose.nvim plugin: local in-Neovim AI chat and bounded planner→coder→validation→reviewer workflows, Ollama backend, MCP/flow integration. Use when editing rose.nvim Lua, config, docs, or tests, or when debugging the rose↔flow link.'
metadata:
  content_label: sfw
---

# rose.nvim

## What it is

Local, native Neovim coding workflows. Native mode is the default: no Plenary,
no plugin manager, no build step — `vim.system`-based, `require("rose").setup(opts)`.
Primary target is Neovim 0.13 nightly. Connects to Flow over MCP stdio; Flow
calls back into Rose's native editor tools over a private Neovim socket.

## Rose's homes (updated 2026-12-01, U-DIVER; pin: A-DIVER)

Rose no longer lives only in the standalone plugin clone. Three homes:

1. **In-diver module — `lua/ai/rose/` inside Diver** (primo
   `~/.GH/Qompass/Diver` @ `63bc481b`). This is the "rose.nvim in-diver
   module" MEMORY.md names, and where rose↔diver integration work
   actually lands. Core modules verified at the pin: `agent`,
   `backend`, `bridge`, `commands`, `config`, `flow`, `http`, `init`,
   `mcp`, `model` (the tree carries further files beside these).
2. **Rust serving tree — primo `~/.GH/Qompass/rose`** @ `9ff29677`
   (2026-11-27, llama.cpp b11556): the serving backend, separate from
   both Lua trees.
3. **Standalone plugin clone** — `~/workspace/repos/rose.nvim`
   (sandbox HEAD `f2de502`, 2026-09-30; primo mirror `2c75128`,
   2026-10-04). Both clones are old; the architecture list below
   describes this tree, verified 10/10 against primo rose.nvim at the
   pin.

**Route-5 pilot (2026-11-27 shape decision, `memory/2026-11-27.md`):**
rose's protocol future is **gRPC-primary, package `rose.core.v1`** —
a versioned protobuf contract, with "diver via sidecar (rose.nvim
folded in, no separate item)". A rose lane briefed without this does
not know the pilot exists; check its current state before designing
any new rose wire surface.

## Repo location (standalone clone)

Live shallow clone at `~/workspace/repos/rose.nvim`. Refresh before work:

```sh
git -C ~/workspace/repos/rose.nvim pull --ff-only
```

## Before editing

Read the repo's `AGENTS.md` and the applicable `SKILLS.md` procedure. They are
authoritative and stricter than general guidance. Essentials:

- Tiger Style; changed functions ≤ 70 physical lines; bound all input,
  buffers, queued work, retries, and time with named limits and units.
- Strict Lua contract is Diver's `lsp/lua_ls.lua` profile
  (`weakNilCheck=false`, `weakUnionCheck=false`, `checkTableShape=true`,
  `castNumberToInteger=false`, `inferParamType=true`, type-check Error,
  `undefined-field` Error). Batch type checks use file status `Any`.
- Formatting follows the repo's `.stylua.toml` (two spaces, preferred double
  quotes, 100 columns). Preserve it; do not migrate files to other defaults.
- `trusted = false` is the default in `Rose.Config`. Never weaken trust
  boundaries unasked. Do not require Flow or Diver for unrelated Rose work.

## Architecture notes

- `lua/rose/native/`: `agent`, `bridge`, `flow`, `http`, `mcp`, `model`,
  `ollama`, `servers`, `ui`, `validation` — the native backend.
- `lua/rose/provider/` and `lua/rose/providers/`: cloud providers, opt-in only.
- `lua/rose/hub.lua`, `pool.lua`, `health.lua`, `config.lua`, `init.lua`.
- Integration seams (keep wire formats stable on both sides; see also the
  `flow-agent` skill):
  - `lua/rose/native/mcp.lua` — MCP stdio client: one JSON-RPC 2.0 object per
    line, no shell/LSP framing/plugins. **Era note (U-DIVER, 2026-12-01):**
    this client already moved to discover-first (the standalone clone's
    HEAD commit, 2026-09-30: "probe server/discover first, fall back to
    legacy initialize") — the prerequisite step for the D-113 flip.
    The fleet ruling (D-113, 2026-10-27) is rmcp + **modern-era ONLY
    (`2026-07-28`)** for Rust estate MCPs, with the rose/diver Lua
    clients gaining modern-era support first; phlow's Rust
    `phlow-mcp` is that target now, **not** the legacy Python
    `flow/mcp.py` version set. Diver's client already stamps
    `MODERN_PROTOCOL_VERSION = '2026-07-28'`.
  - `lua/rose/native/flow.lua` — Flow connection management (epochs,
    writer ownership, supersede handling).

## Validation in this environment

No `nvim`, `lua-language-server`, or Ollama here, so the repo's own gates
(`make test NVIM=nvim ...`, `make typecheck ...`) cannot run. What is
possible: `/tmp/lua-5.4.7/src/luac -p` (parse only — not LuaJIT, not LuaLS)
and `git diff --check`. Report exactly what ran and what was skipped; never
claim the repo's gates passed.

## Output contract

Surgical diffs against the clone. Deliver files/diffs; never push to the Owner's
repos without explicit confirmation.
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
