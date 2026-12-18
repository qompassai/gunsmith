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
origin_lane: qompass
content_label: sfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-seahawk/SKILL.md (~991 est. tokens)
