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
metadata:
  evidence:
    strength: independent
    supporting-families: 3
    maturity: corroborated
  content_label: sfw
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

## The join invariant (held by test, not by care)

Card and `server.json` are a provisioning pair. These must agree
exactly, and every fleet repo with a card carries a test asserting
it (Meister's `tests/manifest_agreement.rs` is the pattern):

- card `name` == server.json `title`
- card `version` == server.json `version`
- extension `params.registryName` == server.json `name`
- card declares exactly one interface, with the fleet binding URI,
  and its `url` == the extension's `invocation.command`
  (stdio binding; under the socket-activated binding, the
  `url` == `unix://` + expanded `invocation.socket` relation in
  that binding's section above)
- `capabilities.stateTransitionHistory` is absent

If a server has no `server.json`, author the card to the verified
truth and flag the gap in the commit — do not invent a server.json
version to match the card.

## Authoring procedure

1. Gather truth from the server's own repo: README, Cargo.toml,
   the live tool surface (source or `tools/list`), and how clients
   actually invoke it today (diver `declared_servers.lua`, Claude
   Code config, Codex `config.toml` on primo).
2. Verify the version of record (published artifact / installed
   binary probe). If sources disagree, STOP: reconcile first, name
   the conflict in the commit or report. A card asserting a version
   its tree contradicts is worse than no card.
3. Write `.well-known/agent-card.json` at the repo root, compact
   JSON, sorted keys.
4. Validate (below). 5. Add/extend the manifest-agreement test.
   6. Commit on a local `pax/agent-card-<date>` branch. Pushes
   follow the standing per-push rule — never part of authoring.

## Validation (all three, in order)

1. **Official schema**: fetch
   https://a2a-protocol.org/latest/spec/a2a.json, validate the card
   against its `AgentCard` $def (Draft 2020-12).
2. **Positive control**: re-validate a deliberately broken copy
   (empty `supportedInterfaces` + `stateTransitionHistory` added).
   It MUST come back invalid. A validator that passes the control
   proves nothing — this control caught a vacuous PASS during
   Meister's gate (an empty-def lookup), which is why it is here.
3. **Structural check** (the schema does not enforce these):
   all 8 required top-level fields present; required arrays
   non-empty; every skill has id/name/description/tags; provider,
   if present, has both organization and url.
   Tooling traps: never pass `$`-bearing code through a shell
   heredoc (it expands before the interpreter sees it — write the
   validator to a file and run the file); the official A2A
   Inspector (github.com/a2aproject/a2a-inspector) is the heavier
   route when a card will be served over HTTP.

## Serving and discovery (when a card goes public)

- Canonical path: `https://{domain}/.well-known/agent-card.json`
  (IANA-registered). The pre-0.3 `agent.json` path is NOT required
  or recommended by v1.0; mirroring it is community practice only.
- Caching (spec SHOULD-level): Cache-Control max-age, ETag from
  version or content hash.
- The draft AI Catalog (`/.well-known/ai-catalog.json`, ARD) would
  list MCP server cards and A2A cards side by side — draft status;
  do not build on it yet, note it when it stabilizes.

## Signing (recorded, not yet fleet practice)

Optional in v1.0 (spec §8.4): exclude `signatures`, apply proto
presence/default rules, canonicalize with JCS (RFC 8785), sign as
JWS (RFC 7515); protected header MUST include `alg` + `kid`, typ
SHOULD be `JOSE`. No standard JWKS endpoint exists. Fleet cards are
unsigned until the Owner rules otherwise; a signed fleet card on
qompass.ai is the recorded future direction for anti-impersonation.

## Version discipline

- Protocol versions in a card are Major.Minor only — patch numbers
  MUST NOT appear in `protocolVersion`.
- Card `version` is the AGENT's version, unrelated to the spec
  version; the two are confused constantly — check both.
- When the spec next changes, re-verify this skill against the
  proto before authoring (no preemptive migration; track on change).
