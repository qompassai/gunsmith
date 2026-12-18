---
name: local-flow-agent
description: 'Work on phlow, the Owner''s agent runtime (Rust workspace; legacy Python tree is history): bounded planner→coder→reviewer workflows with a shared safe runtime for CLI, TUI, MCP, and the A2A face, plus operator-approved checks. Use when editing phlow crates or its MCP surface (the eight flow_* tools), the legacy Python tree, or when debugging the flow↔rose MCP/editor link.'
metadata:
  content_label: sfw
---

# flow (phlow)

## What it is

Local, bounded planner → coder → reviewer agent workflows with real file tools
and a host-enforced verification gate. CLI, terminal UI, and MCP server share
one safe runtime. Ollama is the default backend. POSIX file I/O with
containment; read-only defaults; explicit operator-reviewed TOML config with
fixed approved check argv.

## Repo location

**Updated 2026-12-01 (U-DIVER, pin: A-DIVER).** The old path
`~/workspace/repos/flow` no longer exists — do not use it. Phlow's homes:

- **Mirror of record:** primo `~/.GH/Qompass/phlow` @ `aa1ddac5`
  (2026-12-02, phlow-mcp 0.1.3; parent `ba1ef24` wired the A2A face)
  — the source of truth when sandbox and primo disagree.
- **Sandbox clone:** `~/workspace/repos/phlow` (HEAD `670dd5d`,
  2026-10-13, dirty at audit time — a month-plus behind primo; refresh
  and re-verify before trusting it).

Refresh before work:

```sh
git -C ~/workspace/repos/phlow pull --ff-only
```

## Before editing

Read the repo's `AGENTS.md` and the applicable `SKILLS.md` procedure. They are
authoritative. Hard invariants:

- Never restore the legacy unrestricted shell, raw writes, executable plugins,
  or model-selected command execution. The shared safe runtime stays
  authoritative for CLI, TUI, and MCP.
- Preserve read-only defaults, explicit operator configuration, exact approved
  check argv, containment, no-follow/descriptor-relative file operations,
  atomic writes, root-freshness checks, and size caps. `--trusted` is not
  permission to invent commands.
- Preserve loopback defaults, explicit remote opt-in, no silent cloud
  fallback. Never log secrets. Never pull an Ollama model or hit a paid API
  to test offline code.
- Do not require Rose or Diver for unrelated Flow development.

## Architecture notes

**Phlow is now primarily a Rust workspace** (MEMORY.md: "agent runtime
ported Python→Rust"). Primo phlow's workspace carries 35 members
(33 crates under `crates/` plus `kernels/mojo` and
`workers/phlow-mojo-worker`; Cluster A count, 2026-12-02) —
`phlow-cli`, `phlow-runtime`, `phlow-mcp`,
`phlow-llm`, `phlow-tui`, `phlow-trainlab`, `phlow-autoresearch`, among
others. Crate-level work is the default surface for new phlow work.

The legacy Python tree still exists on primo and is described here as
**history / legacy half**, not as the whole:

- `flow/flow/`: `agent/`, `checks.py`, `codegen/`, `config.py`, `editor.py`,
  `llm/`, `mcp.py`, `runtime.py`, `skills/`, `tools/`, `tui/`, `workspace.py`.
- `flow/plugins/`: example tool only — plugins are not auto-loaded.
- Integration seams (keep wire formats stable on both sides; see also the
  `rose-nvim` skill):
  - **MCP seam — D-113 governs (fleet ruling, 2026-10-27).** All Rust
    estate MCPs migrate to **rmcp, modern-era ONLY (protocol version
    `2026-07-28`)**; Diver's Lua MCP server is replaced by a Rust rmcp
    sidecar, and the rose/diver Lua clients gain modern-era support
    first. Primo phlow implements exactly that: `crates/phlow-mcp/src/`
    is the async rmcp server/client, modern era only (`guard.rs`:
    "behind the rmcp SDK (the fleet standard, D-113)"), and Diver's
    client already speaks it (`MODERN_PROTOCOL_VERSION = '2026-07-28'`
    in primo Diver `lua/ai/mcp/client.lua`). The legacy Python server
    `flow/mcp.py` declares only `2025-11-25 / 2025-06-18 / 2025-03-26`
    — that legacy-era set is **not** the compatibility target; do not
    freeze new seam work to it.
  - `flow/editor.py` — drives Rose's Neovim socket editor tools (legacy
    Python tree).
- Python style (legacy tree): 100-column Ruff formatting; changed
  functions ≤ 70 lines; bound input, context, tool calls, iterations,
  and subprocess output with named limits.

## The MCP surface (phlow-mcp, census 2026-12-02)

The wire contract lives in `crates/phlow-mcp/src/protocol.rs` —
every string there is contract; do not rename tools, renumber
codes, or reword messages without a named, itemized delta.

- **Eight tools**, single-sourced in `tool_specs()`: `flow_run`
  (write-class: destructive, non-idempotent), `flow_check`
  (operator-configured named checks only — never arbitrary argv;
  non-read-only, non-destructive, idempotent), `flow_status`
  (read-only), and the attention board: `flow_attention_publish`
  (additive write, non-idempotent — the board refuses a
  non-advancing `seq`), `flow_attention_focus`,
  `flow_attention_alignment`, `flow_attention_decide` (all
  read-only), and `flow_attention_lease` (additive write,
  non-idempotent — mints a bloch attention lease for the
  caller's own identity on a repo: reads bloch's current
  fencing generation via `tracker_state` and writes the
  lease into the board export file bloch's serve policy
  reads; expiry hours-bounded, default 4h, max 12h).
  `flow_attention_lease` is the eighth tool, absent from
  the 2026-12-02 census above in this section's earlier
  form; verified live 2026-12-16 against the /opt binary
  (8 tools, server version 0.1.3). Every tool carries all four MCP annotations from
  birth and a strict schema (`additionalProperties: false`).
- **Era:** modern only (`2026-07-28`, D-113). No `initialize`
  handshake; per-request `_meta` carries
  `io.modelcontextprotocol/protocolVersion` and
  `.../clientCapabilities`. The era guard (`guard.rs`) refuses
  legacy frames fail-closed; golden tests pin the refusal bytes.
- **Identity:** attention tools bind publishes to the
  `.../clientInfo` `_meta` name (anti-spoofing); a request with no
  identity fails closed. Max frame 1 MiB.
- **Server identity:** `serverInfo.name` is `"flow"` (compatibility
  with existing clients; the repo is phlow). `SERVER_VERSION` is
  single-sourced from the crate version since 0.1.3 (2026-12-02) —
  the old literal `"1.0.0"` had drifted from the dev-register
  correction. Crate, `server.json` (both entries), and the agent
  card must agree; `tests/manifest_agreement.rs` is the gate.
  Version register: dev SemVer (`0.1.3` current); the CLI's manual
  `--version` string `"Phlow 1.0.0"` is a separate, deliberate
  surface — do not "fix" it into agreement.
- **Second face:** since `ba1ef24` the same binary serves A2A
  (`phlow a2a-serve [--a2a-port N]`, `PHLOW_A2A_PORT` env; unset =
  off, malformed = fail-closed) over loopback HTTP, behind the same
  operator-approval gate: an inbound task waits in
  `TASK_STATE_INPUT_REQUIRED` until the operator approves at the
  serving terminal. The agent card describes both faces; there is
  no second execution path.
- **Gate for MCP changes:** `cargo test -p phlow-mcp` on primo
  (53 passed / 0 failed at both ba1ef24 and 0.1.3, measured
  2026-12-02), plus `cargo check` on dependent crates when pins move.

## Validation in this environment

No `uv`, `pytest`, `ruff`, or Ollama here, so the repo's gates
(`.venv/bin/python -m pytest -q`, `ruff check .`, `ruff format --check .`)
cannot run. What is possible: `python3 -m py_compile` (syntax only) and
`git diff --check`. Report exactly what ran and what was skipped; never claim
the repo's gates passed.

## Output contract

Surgical diffs against the clone. Deliver files/diffs; never push to the Owner's
repos without explicit confirmation.
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.

## Amendment 2026-11-27 — training/eval harness discipline (from Vuk Rosić's freeCodeCamp from-scratch course, studied 2026-10-08; Karpathy autoresearch loop, wired 2026-10)

Folded in by the tutorial synthesis (~/workspace/tutorial-synthesis-20261127/SYNTHESIS.md); phlow's training tooling was built on this pattern in 2026-10 but the discipline was never stated in this skill. (U-DIVER note, 2026-12-01: the discipline's home has since moved Rust-side — primo phlow carries the `phlow-trainlab` / `phlow-autoresearch` crates.)

- **Seed-frozen splits.** Train / dev / confirmation splits are frozen by seed before any run. The confirmation set is sealed: it is opened once, at the end, to confirm — never to select.
- **Executable rewards.** Rewards and scores come from hidden tests / executable checks, not from a model's or a human's impression of the output.
- **Checkpoint selection on dev only.** Select checkpoints, prompts, and hyperparameters against dev. A result tuned on the confirmation set is not a result.
- **Autoresearch loop shape (Karpathy).** The loop proposes one bounded change at a time, evaluates it against the frozen harness, and keeps or discards by the dev number — the harness is the contract, the loop never edits its own scoring.


## Install of record (/opt) — 2026-12-08

The surface of record is the /opt install on primo:
`/opt/phlow/bin/phlow` (sha256 `7a4dc105…`), built from
qompassai/phlow main `fb4afcd`. The MCP face is
`phlow serve`; verified 2026-12-08 by modern-era
handshake from the /opt path: **7 tools** (flow_run,
flow_status, flow_check, flow_attention_alignment,
flow_attention_decide, flow_attention_focus,
flow_attention_publish). Refreshed 2026-12-16: **8 tools**
— the seven above plus `flow_attention_lease` (see the
MCP surface section); the /opt binary's sha256 is now
`d1e0e835…` (the 2026-12-08 pin above is superseded).
Companion tools in
`/opt/phlow/tools/`: randori, phlow-trainlab,
phlow-autoresearch, gauntlet (the binaries keep their
produced names; there is no phlow-gauntlet and no
phlow-randori). Config of
record: `/opt/phlow/config/config.toml`. Registry pair:
`/opt/phlow/specs/server.json` +
`/opt/phlow/specs/agent-card.json`.

Version split, recorded not resolved: the MCP pair
(server.json, card) is phlow-mcp **0.1.3**, while the
binary's CLI banner reports "Phlow 1.0.0". Cite the
server.json version for the MCP surface. A bare `phlow`
invocation starts the interactive REPL — always name
the subcommand (`serve`, `run`, …) in scripts.
