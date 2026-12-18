---
name: local-sf-mcp
description: 'Work on sf-mcp, the Neovim client module for Salesforce''s Hosted MCP servers: Lua client over Streamable HTTP, OAuth 2.0 + PKCE via an External Client App, pass-held credentials, and the :SfMcp* commands. Use when editing sf-mcp''s lua/salesforce/mcp.lua, wiring it into an editor, or walking its one-time org-side setup. Not the sf CLI, not Code Analyzer, not AgentScript.'
metadata:
  content_label: sfw
---

# sf-mcp — Salesforce Hosted MCP client for Neovim

## What it is (and is not)

`qompassai/sf-mcp` is a **client**, not a server. Salesforce hosts the
MCP servers; this single Lua module (`lua/salesforce/mcp.lua`, 549
lines at the pin) speaks JSON-RPC over HTTPS (Streamable HTTP, MCP
protocol `2025-06-18`) directly — a remote hosted server cannot be
spawned locally, so there is no stdio transport and nothing to launch.
Every tool call runs as the signed-in Salesforce user, under that
user's field-level security and sharing rules.

Companions, not substitutes: `local-sf-org-workflows` (sf CLI org
work), `local-sf-code-analyzer` (scans), `local-agentscript-dev`
(Agentforce authoring). sf-mcp is the in-editor hosted-MCP route.

## Homes and pin

- **GitHub:** `qompassai/sf-mcp`, main @ `004e4b2b` (2026-12-02).
- **Primo mirror:** `~/.GH/Qompass/sf-mcp` — created 2026-12-02 by
  the Cluster A census (the repo had no primo mirror, against the
  GitHub local-mirror rule); clone of record, verify HEAD before work.
- The repo also carries `tris/` (TRIS worksheet docs) — paperwork,
  not code surface.

## Surface

Nine known hosted servers (keys): `api-catalog`, `data-360`, `flows`,
`invocable-actions`, `prompt-builder`, `sobject-all`,
`sobject-deletes`, `sobject-mutations`, `sobject-reads`. URLs are
built as `https://api.salesforce.com/platform/mcp/v1/[sandbox/]platform/<key>`.

Six user commands, all registered idempotently by
`require('salesforce.mcp').setup()`:

| Command | Effect |
|---|---|
| `:SfMcpServers` | List the known hosted servers |
| `:SfMcpSetup` | Show the one-time setup steps |
| `:SfMcpAuthStatus` | Whether the `pass` entries exist (never their values) |
| `:SfMcpTools [server] [sandbox]` | List a server's tools (default `sobject-reads`) |
| `:SfMcpCall <server> <tool> [json-args] [sandbox]` | Call a tool — **always asks for confirmation first** |
| `:SfMcpForgetToken` | Clear the cached access token |

Bounds: responses capped at 8 MiB, HTTP timeout 30 s, tool results
truncated for display.

## Auth — the traps that bite

- OAuth 2.0 + PKCE through an **External Client App**. Connected Apps
  are **rejected** by the MCP gateway ("Invalid token") — the #1
  setup failure.
- Required scopes: `mcp_api` (Access MCP servers) and
  `refresh_token` / `offline_access`.
- Credentials live in `pass`: `salesforce/mcp-client-id` and
  `salesforce/mcp-refresh-token`. The module stores **no client
  secret** and never logs a token. Never print, echo, or commit
  either value; `:SfMcpAuthStatus` presence-only is the sanctioned
  check.
- New External Client Apps can take up to ~30 min to propagate to
  Salesforce's API gateways; an immediate "invalid token" after
  setup is propagation until proven otherwise.

## Status — read before promising anything

**Org-side activation is NOT done for any org.** The module is built
and validated as a module (`luac -p` clean at the pin); nothing has
run against a live org. Remaining Owner-side acts (SETUP.md):
activate a hosted MCP server in the org, create the External Client
App, complete the one-time browser OAuth flow, and have Flex Credits
available (hosted MCP is billed; no free tier). Start with
`sobject-reads` (read-only) in a sandbox org. Never point first
validation at a production org, and map-dev remains sealed per
`local-sf-org-workflows`.

## Editing rules

- Single-module discipline: keep the client in `mcp.lua`; changes
  follow tiger-style-lua (bounded input, named limits, no hidden
  behavior).
- Preserve the confirmation-before-call behavior of `:SfMcpCall`
  and the never-log-a-token rule — they are the safety surface.
- Validate with `luac -p` at minimum; a live call requires the
  org-side setup above and is an Owner-gated act, not a smoke test
  to improvise.
