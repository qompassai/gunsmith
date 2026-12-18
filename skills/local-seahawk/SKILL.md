---
name: local-seahawk
description: >-
  Operate seahawk, the estate's authenticated MCP broker:
  Unreal Engine 5.8's built-in MCP behind token auth and
  class curation (read/write/execute, execute default-deny),
  the S4 computer-use provider, the Blender provider packs, and
  the TargetAdapter packs (Unity, Godot, generic-GUI floor) —
  all under an append-only op log. Use when brokering editor or
  GUI actions through seahawk, enabling an execute-class tool,
  or auditing what was applied. Trigger keywords: seahawk,
  broker, agent_token, operator_token, execute default-deny,
  op log, blender provider, target.list, seahawk_fetch.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: qompass
  content_label: sfw
---

# Seahawk — authenticated broker (UE MCP + computer use)

Sources of record: primo `~/.GH/Qompass/seahawk`; census
SERVERS.md §seahawk (longest entry in the manifest — read it
before acting). **Version care:** the checked-out primo tree
sits on branch `pax/crates-mcp-names-20261117` @ `4c776b6c`
with `server.json` reading **1.3.1**, while SERVERS.md's line
of record is main @ `66f9046` = **1.2.0** (259/0 at landing).
Name branch + surface for every version claim; the checkout
is not main.

## Why it exists

Epic's editor MCP server is powerful and completely
unauthenticated — any local process reaching its loopback
port gets the full surface including in-editor Python.
Agents never touch that raw server; seahawk is the only route.

## Controls (the contract)

- **Agent auth:** every `tools/call` carries the agent token
  in `_meta["seahawk/agent_token"]` (SHA-256 digests,
  constant-time compare, stripped from the frame, refusals
  logged). Missing/wrong: typed `-32001`. Legacy `initialize`
  refused `-32022` (era guard + sequencer: one settle at a
  time, in order).
- **Class curation:** every downstream tool is classified
  read / write / execute from the verified S0 census.
  Unclassified tools are withheld from `tools/list` and
  refused on call.
- **Execute default-deny:** execute-class tools are refused
  unless the operator enables the specific tool in policy
  **and** the call carries a distinct operator token in
  `_meta["seahawk/operator_token"]`. Enabling a class is not
  a thing; enabling is per-tool, in the TOML config.
- **Op log:** every brokered call and refusal appends one JSON
  line (tool, class, SHA-256 of canonical arguments, outcome,
  downstream latency). Raw argument values are never logged.
  This is the non-idempotency record — audit from it, not
  from memory.
- **Profiles:** bare launch is the in-budget default (4 tools
  at 1.2.0 incl. `target.list`, 473 tok); `--profile full` is
  a deliberate opt-in under a recorded structural budget
  exception (38 tools / 8,519 tok at 1.2.0). Never present the
  full profile as the default surface.

## Computer use + adapters

- S4 provider drives GUI apps on its own X11 display; class
  lattice `read < write < actuate < execute`, classification
  follows reach, not mechanism. Registration is policy data
  only (`[[gui.apps]]` window-match) — there is no
  agent-callable registration.
- 1.1.0 landed the Blender provider (25 `blender.*` tools:
  pose/curve/take capture-apply-validate-render-export +
  `sim_bake`); 1.2.0 generalized the TargetAdapter core
  (Unity pack proven live, Godot `run_script`, generic-GUI
  floor). The floor/Godot packs were deliberately
  **unconfigured in deployment** at landing — floor actuation
  drives the live desktop and is a separate decision.
- D-1397 note: the broker proves a hand-authoring route;
  shipped animation still freezes to deterministic
  spec/curve data.

## Gates

- Suite counts are version-stamped: 174/0 @ 1.0.3, 221/0 @
  1.1.0, 259/0 @ 1.2.0. Re-probe the installed binary's
  serverInfo before quoting any of them (D-1543).
- No registry publish under the lab-only charter (D-171)
  without a new ruling.
