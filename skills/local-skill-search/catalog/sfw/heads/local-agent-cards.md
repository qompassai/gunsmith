---
name: local-agent-cards
description: >-
  Author, validate, and maintain A2A Agent Cards for the estate's MCP
  fleet: the current A2A v1.0.x standard (proto is normative), the
  spec-valid fleet profile for MCP-over-stdio servers (custom-binding
  interface, D-1605/D-1607) plus the socket-activated binding for
  unix-socket-activated servers, the card <-> server.json join invariant,
  and the validation route (official JSON Schema + positive control).
  Use when creating or updating an agent-card.json for any fleet
  server, when wiring a new server into the fleet's manifests, when a
  card fails validation, or when generating client configs from cards.
license: Apache-2.0
content_label: sfw
metadata:
  evidence:
    strength: independent
    supporting-families: 3
    maturity: corroborated
---


# Agent Cards — authoring the fleet's capability manifests

One job: every fleet server carries an Agent Card that is **valid
against the current A2A standard** and **truthful about what the
server actually is**, so cards can serve as the fleet's canonical
capability manifests (D-1605) — the source from which agent-runtime
client configs are generated (D-1606), replacing hand-provisioning.

Authoritative standard, verified against primary sources 2026-11-16
(full research record:
`~/workspace/research_notes/a2a-agent-card-standard-20261116-1907/report.md`):

- Stable spec is **A2A v1.0**; latest release **v1.0.1 (2026-05-26)**,
  bug fixes only, no card changes. Do NOT author against the
  secondary-reported v1.1 dev line.
- **The proto is normative**: `specification/a2a.proto` (package
  `lf.a2a.v1`) is the single source of truth. The JSON Schema at
  https://a2a-protocol.org/latest/spec/a2a.json is non-normative,
  generated, and does NOT enforce required fields (proto annotations
  do) — schema validation is necessary, not sufficient.
- Field reference: `references/A2A-CARD-REFERENCE.md` in this skill.
  Worked fleet example: `references/fleet-profile-card.json`
  (Meister's card, pretty-printed for reading; the committed form is
  compact JSON with sorted keys).

## The fleet profile (D-1607) — MCP-over-stdio servers

Estate servers are MCP over stdio; none exposes an A2A endpoint.
The profile declares that honestly AND spec-validly:

1. `supportedInterfaces` (REQUIRED, >= 1 entry) carries exactly one
   entry:
   - `protocolBinding`: `https://qompass.ai/extensions/mcp-interface/v1`
     — a URI, the spec's own route for custom transports. A breaking
     change to this binding MUST mint a new URI version.
   - `protocolVersion`: `"1.0"` (the binding's version, Major.Minor).
   - `url`: the stdio command exactly as clients invoke it
     (e.g. `~/.local/bin/meister`). Within this binding, `url`
     carries the command — that is the binding's defined semantics.
   - Never claim a core binding (JSONRPC / GRPC / HTTP+JSON) that
     does not exist.
2. The same URI names a `capabilities.extensions[]` entry
   (`required: false`) whose `params` carry the provisioning facts:
   `interface: "mcp"`, `implementation` (e.g. `rmcp`),
   `registryName` (== server.json `name`), and `invocation`:
   `{transport: "stdio", command, args: [], protocolEra: "2026-07-28"}`.
3. `capabilities` booleans describe the MCP reality: `streaming`
   and `pushNotifications` false unless the server genuinely
   supports the A2A features they name. **`stateTransitionHistory`
   does not exist in v1.0 — never emit it** (its presence fails
   validation; it was Meister's born defect).
4. `skills[]` = the server's real tool groups (id, name,
   description, tags all REQUIRED per skill). One skill per tool
   group is the fleet convention; descriptions state what the group
   does, never aspirational capabilities.
5. `version` = the server's own version, verified against the
   published artifact or the installed binary's version report
   (D-1543) — never copied from a stale server.json or Cargo.toml
   without checking which artifact is the truth of record.
6. `provider.organization` is the studio name (`Qompass AI` /
   `NTRanch`) — never a personal name (D-489).
7. Lane law: a card is authored from its own repo's material only.
   NTRanch servers' cards live in NTRanch repos and are excluded
   from generated Qompass client configs.

### The socket-activated binding — unix-socket-activated servers

One fleet server is not spawned by the client at all: mesmer is
socket-activated by systemd — a user unit listens on a unix socket
and spawns the server per connection, which then speaks MCP over
stdio to that socket. Declaring it under the stdio binding would
misstate how a client reaches it, so it carries its own binding
(minted 2026-12-01, Owner ruling, on the X1 evidence pack):

- `protocolBinding`:
  `urn:ntranch:mcp-interface:socket-activated:v1`
  — same stem and version shape as the stdio binding
  (`mcp-interface` … `:v1`), under NTRanch authority: mesmer is an
  NTRanch server, and its binding does not live under the
  qompass.ai namespace (Owner ruling 2026-12-01 20:15 PT, moving
  the binding off the qompass.ai HTTPS URI minted earlier that
  day; no NTRanch binding-URI convention existed, so the URN form
  was minted). A breaking change to this binding MUST mint a new
  URI version.
- `supportedInterfaces` carries exactly one entry; its `url` is
  the socket endpoint as a `unix://` URL (absolute path).
- The extension entry (same URI, `required: false`) carries the
  profile §2 params, with `invocation`:
  `{transport: "socket-activated", command, args: [], protocolEra,
  socket, service}` — `command` is the binary the activating
  service spawns per connection, `socket` the socket path
  (`~`-form), `service` the activating unit. The per-connection
  wire protocol is MCP over stdio; `transport` names the
  activation mechanism, which is what this binding exists to
  declare.
- Access control is the socket's filesystem permissions (0600,
  owner-only) under the user's systemd manager; there is no
  network listener. A card under this binding states that fact in
  a `securitySchemes` entry (v1.0 oneof form).
- Join invariant under this binding: name / version /
  registryName as below, exactly one interface with this binding,
  and the interface `url` == `unix://` + the expanded
  `invocation.socket` path. Worked example:
  `references/fleet-profile-card-socket-activated.json` (mesmer).


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-agent-cards/SKILL.md (~2612 est. tokens)
- references/A2A-CARD-REFERENCE.md — 5802 bytes
- references/fleet-profile-card-socket-activated.json — 4748 bytes
- references/fleet-profile-card.json — 6067 bytes
