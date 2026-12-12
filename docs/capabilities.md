# Capability doc — gunsmith

- **Server:** gunsmith 0.6.0 (`ai.qompass/gunsmith`)
- **Implementation:** rmcp
- **Protocol era:** 2026-07-28
- **Transport:** stdio
- **Surface of record:**
  - The installed server at `/opt/gunsmith/bin/gunsmith` (gunsmith specs at `/opt/gunsmith/specs/server.json` + `agent-card.json`, generated from source commit `97d8e94`)
  - This repo's source at that commit's lineage (`src/server.rs` and neighbours, as named)
- **Evidence rule:** every claim below traces to a live probe of the installed server (2026-12-11) or to source in this tree — file named where it matters.
- **Scope:** this doc is descriptive and prescriptive only; it changes no code.
- **Self-check note:** gunsmith is the fleet's card checker — the server that verifies every other member's card against its live surface. This doc holds gunsmith to that same standard, and §6 records where it falls short of it.

---

## Format spec — the fixed section set for every fleet capability doc

- Every fleet MCP server carries one capability doc in its repo's docs, following this exact section set, in this order:
  - **0. Header**
    - Server name, version, registry name, implementation, protocol era, transport
    - The surface of record (installed binary / card / specs) and the date of the probe the doc rests on
    - Example:
    ```markdown
    # Capability doc — gunsmith

    - **Server:** gunsmith 0.6.0 (`ai.qompass/gunsmith`)
    - **Implementation:** rmcp
    - **Protocol era:** 2026-07-28
    - **Transport:** stdio
    - **Surface of record:** the installed server at `/opt/gunsmith/bin/gunsmith` (probe date 2026-12-11)
    ```
  - **1. Instructions**
    - The server's `instructions` string, drafted to the surveyed pattern (see the fleet instructions survey)
    - First line ≤ 250 chars carrying the key rule (some clients show only the first 250 chars of a deferred server's first line)
    - Call rules paired with skip rules
    - Failure behaviour stated
    - Total ≤ 2,048 chars (the known client truncation ceiling)
    - The doc prints the string verbatim and its two counts
    - Example (excerpt — the string as entered, first and last lines shown):
    ```json
    "instructions": "Call gunsmith before trusting any fleet member's agent card, tool surface, or skill: fleet_census calls the roll first, then card_verify for one member and drift_report for every disagreement.\n…\nRead every refusal by its GUN-* code and stop: a refusal is the gate working, not an error to route around. Member names and tool names are exactly as fleet_census and surface_index return them; never invent or approximate one."
    ```
  - **2. Capability declarations**
    - Field by field, alphabetical (completions, experimental, extensions, logging, prompts, resources, tools)
    - Current declaration (from a live discover/probe or the code)
    - Recommended declaration
    - The behaviour that backs it — or why it stays undeclared
    - No recommended declaration without the behaviour that backs it
    - Example (one field, entered as gunsmith enters it):
    ```json
    "resources": {}
    ```
    - Example (the field's doc entry):
    ```markdown
    - **Current:** declared `{}`
    - **Recommended:** keep `{}`
    - **Why:** `list_resources` returns the census-dashboard App resource plus every served skill file; no `subscribe` (change signalling is the Events extension's poll channel, not resource notifications) and no `listChanged` (no list-change notifications are emitted).
    ```
  - **3. Per-tool annotations**
    - A table over *every* tool from a live `tools/list`
    - The four hints (readOnly, destructive, idempotent, openWorld)
    - Current value (or "unset → spec default") and recommended value
    - Each justified by what the tool does in code
    - The meaning of each hint, with its spec citation
    - Example (one tool's row, and the profile it comes from):
    ```markdown
    | fleet_census | unset → F | unset → T | unset → F | unset → T | Calls the fleet roll over the manifest + /opt layout; changes nothing. |
    ```
    ```json
    "annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
    ```
  - **4. Completions candidates**
    - Which prompt arguments / resource-template variables should complete, and from which server-held set
    - If no surface exists where completions apply, the doc says so plainly, with the evidence
    - Example (the exchange a candidate would serve):
    ```json
    → { "method": "completion/complete",
        "params": {
          "ref": { "type": "ref/prompt", "name": "verify" },
          "argument": { "name": "member", "value": "gun" } } }

    ← { "result": { "completion": {
          "values": ["gunsmith"],
          "total": 1, "hasMore": false } } }
    ```
    - Example (the no-surface verdict, as gunsmith's doc states it):
    ```markdown
    - **Verdict: none.** Live probes return `-32601` (method not found) for both `prompts/list` and `resources/templates/list` — there is no argument surface a `completion/complete` handler could serve.
    ```
  - **5. Structured-output candidates**
    - Which tools should declare `outputSchema` and return `structuredContent` (schema shape sketched for the top candidates)
    - Which stay text, and why
    - Example (one candidate's declaration):
    ```json
    "outputSchema": { "type": "object", "properties": { "member": { "type": "string" }, "verdict": { "type": "string" }, "diffs": { "type": "array" } }, "required": ["member", "verdict"] }
    ```
  - **6. Gaps summary**
    - The delta between current and recommended, ordered by value
    - The implementation backlog this doc creates
    - Example (one gap entry):
    ```markdown
    - **1. No tool carries annotations.**
      - All 13 tools are unset, so the spec defaults describe ten pure reads as destructive and open-world.
      - Fix: set the two profiles in `tool_definitions()` (§3). Declaration only, no behaviour change.
    ```

---

## 1. Instructions

- **Current state: present, but over both surveyed limits.**
  - A live `server/discover` against the installed server returns an `instructions` string of **2,282 chars**, written as **one single line** (first line = 2,282 chars).
  - In source it is the `INSTRUCTIONS` const in `src/server.rs`, set in `get_info` (`info.instructions = Some(INSTRUCTIONS.to_string())`).
  - Two client consequences:
    - Clients truncating at 2,048 chars cut the tail — which is where the current string keeps the catalogue write path, the Events extension, and the Skills extension.
    - Clients showing only the first 250 chars of a deferred server's first line show the first 250 chars of a 2,282-char line: a mid-sentence fragment ending inside the `fleet_census` description.
  - The content itself is accurate against the live surface (all 13 tools, both extensions, the dashboard, the catalogue gates) — the defect is shape, not substance.
- **Recommended string** — a redraft of the current string to the surveyed pattern, same substance, tightened:
  - **Counts:** 1,712 chars total; first line 192 chars.
  - **Cite:** [MCP schema — `instructions` on the discover/initialize result](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **What you enter:**

```json
"instructions": "Call gunsmith before trusting any fleet member's agent card, tool surface, or skill: fleet_census calls the roll first, then card_verify for one member and drift_report for every disagreement.\nGunsmith is the fleet skill/agent-card manager. It holds no member state; its sources of record are the fleet manifest, the members' committed cards, and the members themselves, probed live.\nStart with fleet_census (index-first), then fleet_member for one member's full detail. Use surface_index for a member's tool names and token costs, surface_fetch for one tool's full schema; never guess a member's surface from its card.\ncard_verify is the verdict of record on a card. card_regenerate is the one consequential member write: it rebuilds a card from the live surface, keeps the previous card as a dated .bak, re-stamps server.json, and stages the repo copy without committing.\nskill_census and skill_verify cover the estate's skills; census_export emits the whole census as one hash-identified snapshot document (gunsmith-census-export/1), read-side only.\nThe catalogue_* tools are the wannier template catalogue's write path: catalogue_status reads, catalogue_queue queues a supersession, catalogue_enrol lands it only when every named gate carries evidence. Supersession only — in-place edits are refused (GUN-CAT-INPLACE); gunsmith never runs a gate itself.\nIf the question is not about fleet membership, cards, surfaces, skills, or the wannier catalogue, do not call gunsmith at all.\nRead every refusal by its GUN-* code and stop: a refusal is the gate working, not an error to route around. Member names and tool names are exactly as fleet_census and surface_index return them; never invent or approximate one."
```

- **Drafting notes** — what the redraft changes, and why:
  - The current string's per-tool catalogue prose is compressed; no tool, extension, or rule is dropped.
  - The skip rule ("do not call gunsmith at all" for non-fleet questions) and the failure rule (read refusals by their `GUN-*` code and stop) are new as explicit lines — the current string states neither, and both are load-bearing for a server whose callers are agents deciding whether a card can be trusted.
  - **DRAFT ONLY:** this string is a recommendation in this doc; nothing is wired into `src/server.rs` by this doc.

## 2. Capability declarations

- **Source:** the live `server/discover` result (installed server, 2026-12-11).
- **Current declarations, as returned:**

```json
"capabilities": {
  "extensions": {
    "io.modelcontextprotocol/events": {},
    "io.modelcontextprotocol/skills": {},
    "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] }
  },
  "resources": {},
  "tools": {}
}
```

- **Net:**
  - The declared set is honest and unusually complete — three extensions, all backed live (see below).
  - The capability-class gaps are not in this object: they are the over-limit `instructions` (§1) and the unset tool annotations (§3).

### completions

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - No surface exists for completions to attach to: live `prompts/list` and `resources/templates/list` both return `-32601` (method not found) (see §4).
  - Declaring it would promise a handler with nothing to complete.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (only if a surface existed — gunsmith enters nothing):

```json
"completions": {}
```

### experimental

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server offers no experimental, non-standard capability.
  - Its two non-core surfaces are declared as extensions (below), not experimental flags.
- **Cite:** [MCP schema — `experimental` capability map](https://modelcontextprotocol.io/specification/2026-07-28/schema)
- **What you enter** (gunsmith enters nothing):

```json
"experimental": {}
```

### extensions

- **Current:** three declared —
  - `io.modelcontextprotocol/events`: `{}`
  - `io.modelcontextprotocol/skills`: `{}`
  - `io.modelcontextprotocol/ui`: `mimeTypes: ["text/html;profile=mcp-app"]`
- **Recommended:** keep all three, unchanged
- **Why:**
  - Events (SEP-3415), poll mode: backed live — `events/list` returns two event types (`fleet.census.changed`, `fleet.drift.transition`), and `src/server.rs` routes `events/list` / `events/poll` in `on_custom_request` over the durable log in `src/events.rs`; stream/subscribe modes are refused method-not-found by design (source comment in `on_custom_request`).
  - Skills (SEP-2640): backed live — `skills/list` returns 6 skills with complete frontmatter and SHA-256 file manifests, and the skill files are served as `skill://` resources (23 of them in `resources/list`); routed in `on_custom_request` over `src/skillserve.rs`.
  - UI (SEP-1865): backed live — the `ui://gunsmith/census-dashboard` resource is in `resources/list` with the App mime type, and `fleet_census` carries the `_meta.ui.resourceUri` link in `tools/list` (`src/app.rs`, `tool_ui_meta()` wired in `tool_definitions()`).
  - Both empty-settings declarations are deliberate in source: events advertises no list-change notifications (the event type set is static), skills leaves the optional `directoryRead` feature off (`get_info` comments, `src/server.rs`).
- **Cite:** [MCP — Extensions overview](https://modelcontextprotocol.io/extensions/overview)
- **What you enter:**

```json
"extensions": {
  "io.modelcontextprotocol/events": {},
  "io.modelcontextprotocol/skills": {},
  "io.modelcontextprotocol/ui": { "mimeTypes": ["text/html;profile=mcp-app"] }
}
```

### logging

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server emits no `notifications/message`; nothing in `src/server.rs` sends one.
  - Logging is also deprecated in the 2026-07-28 era.
  - Nothing to declare.
- **Cite:** [MCP — Logging](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/logging)
- **What you enter** (gunsmith enters nothing):

```json
"logging": {}
```

### prompts

- **Current:** undeclared
- **Recommended:** stay undeclared
- **Why:**
  - The server defines no prompts: live `prompts/list` returns `-32601` (method not found), the rmcp default for an unimplemented surface.
  - Its guidance to callers belongs in `instructions` (§1), not in prompt templates it does not have.
- **Cite:** [MCP — Prompts](https://modelcontextprotocol.io/specification/2026-07-28/server/prompts)
- **What you enter** (gunsmith enters nothing):

```json
"prompts": { "listChanged": false }
```

### resources

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed live: `resources/list` returns 24 resources — the census-dashboard App resource (`ui://gunsmith/census-dashboard`) plus 23 `skill://` files — and `read_resource` in `src/server.rs` serves both namespaces, refusing any other URI as invalid params.
  - No `subscribe` — no resource-update notifications exist; change signalling is the Events extension's poll channel (§2 extensions), not resource notifications.
  - No `listChanged` — no list-change notifications are emitted; both flags correctly absent.
  - In source the declaration is `ServerCapabilities::builder().enable_resources()` in `get_info`, which carries neither flag.
- **Cite:** [MCP — Resources](https://modelcontextprotocol.io/specification/2026-07-28/server/resources)
- **What you enter:**

```json
"resources": {}
```

### tools

- **Current:** declared `{}`
- **Recommended:** keep `{}`
- **Why:**
  - Backed: 13 tools served from compiled-in definitions (`tool_definitions()`, `src/server.rs`).
  - No `listChanged` — the tool list cannot change within a build, so the flag's absence is accurate.
- **Cite:** [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter:**

```json
"tools": {}
```

## 3. Per-tool annotations

- **Source:** live `tools/list` against the installed server — **13 tools**, and **not one carries an `annotations` object**.
- **In source:** `tool_definitions()` (`src/server.rs`) builds each tool from `Tool::default()` and sets only name, description, input schema, and (for `fleet_census`) the `_meta.ui` link. Annotations are never set anywhere in the tree.
- **Defaults:** because everything is unset, the spec defaults apply to all 13 tools — and they misdescribe the surface: every pure read currently presents to a defaults-applying client as non-read-only, destructive, and open-world.
- **Cite:** [MCP — Tools (annotations)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)
- **What you enter — the read profile** (the ten reads):

```json
"annotations": { "readOnlyHint": true, "destructiveHint": false, "idempotentHint": true, "openWorldHint": false }
```

- **What you enter — the additive-write profile** (`catalogue_queue`, `catalogue_enrol`):

```json
"annotations": { "readOnlyHint": false, "destructiveHint": false, "idempotentHint": false, "openWorldHint": false }
```

- **What you enter — the overwriting-write profile** (`card_regenerate`; does not exist in source yet):

```json
"annotations": { "readOnlyHint": false, "destructiveHint": true, "idempotentHint": false, "openWorldHint": false }
```

- **What each hint means** (spec wording, [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)):
  - **`readOnlyHint`** — if true, the tool does not modify its environment.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`destructiveHint`** — if true, the tool may perform destructive updates to its environment; if false, the tool performs only additive updates.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`idempotentHint`** — if true, calling the tool repeatedly with the same arguments will have no additional effect on its environment.
    - Meaningful only when `readOnlyHint` is false.
    - Default when omitted: **false**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **`openWorldHint`** — if true, the tool may interact with an "open world" of external entities; if false, the tool's domain of interaction is closed.
    - The schema's own example: the world of a web search tool is open, whereas that of a memory tool is not.
    - Default when omitted: **true**.
    - Cite: [MCP schema — `ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
  - **Standing caveat (the schema's own note):** all annotation properties are *hints* — they are not guaranteed to faithfully describe tool behaviour, and clients should never make tool-use decisions based on annotations received from untrusted servers.
    - Cite: [MCP — Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

### Reads

- **Verdict:** all ten reads should carry the read profile (T / F / T / F); today all ten carry the spec defaults (F / T / F / T) by omission — wrong on all four hints.
- **Why:** each is a pure read over server-held state or over a live probe of a fleet member, with no side effects — so readOnly T, destructive F, idempotent T, openWorld F is exact.
- **On openWorld:** `card_verify`, `surface_index`, and `surface_fetch` spawn and speak MCP to fleet members — but the member set is the closed, manifest-held fleet, not an open world of external entities, so F is correct for them too.

| Tool | readOnly | destructive | idempotent | openWorld | Justification (from the live tool definitions) |
|---|---|---|---|---|---|
| fleet_census | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Calls the fleet roll over the manifest + /opt layout (install state, bins, card state with reasons); changes nothing. Also carries the `_meta.ui` dashboard link — not an annotation concern. |
| fleet_member | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | One member's full census detail, read from the same census facts fleet_census summarizes. |
| card_verify | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Probes one member live and diffs its committed card field by field; writes nothing on either side. |
| skill_census | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Censuses every skill in scope with format verdicts; read-only scan. |
| skill_verify | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Verifies one skill's format and resolves the surfaces it names; changes nothing. |
| surface_index | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Renders one member's live tool surface as a name index + token-budget report; a read of the member. |
| surface_fetch | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Returns one tool's full schema from a member's live surface (plus a display-only rendering); fetching an unserved tool is a typed refusal. |
| catalogue_status | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | The catalogue's read side: entries, update queue, enrolment-ledger tail, writer-lock state. |
| census_export | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Emits the census as one snapshot document; the tool definition states "Read-side only". (`generated_at` may be pinned for a reproducible export.) |
| drift_report | unset → F → **T** | unset → T → **F** | unset → F → **T** | unset → T → **F** | Rolls every disagreement into one list; with `live: true` it folds in live card_verify probes — still reads only. |

### Writes

- **Verdict:** the three writes split — one overwriting write and two additive writes; all three are non-idempotent.
- **The irony worth recording:** the spec default for `destructiveHint` (true) is accidentally right for `card_regenerate` and wrong for everything else — the defaults cannot be left to carry this surface.

| Tool | readOnly | destructive | idempotent | openWorld | Justification |
|---|---|---|---|---|---|
| card_regenerate | unset → F (keep F) | unset → T (keep **T**, now explicit) | unset → F (keep F) | unset → T → **F** | Overwrites `/opt/<name>/specs/agent-card.json` with a card rebuilt from the live surface — an overwrite of stored data, the spec's own destructive example (the previous card is kept as a dated .bak, and server.json is re-stamped). Not idempotent: each run re-stamps the generation date and writes a fresh .bak. Also stages the repo copy in the member's mirror without committing. |
| catalogue_queue | unset → F (keep F) | unset → T → **F** | unset → F (keep F) | unset → T → **F** | Additive: appends one supersession entry to the update queue; the tool definition states nothing in the catalogue tree changes. Not idempotent — a repeat queues a second entry. In-place proposals are refused (`GUN-CAT-INPLACE`, `src/catalogue.rs`). |
| catalogue_enrol | unset → F (keep F) | unset → T → **F** | unset → F (keep F) | unset → T → **F** | Lands a queued supersession as a ref-move commit in the wannier tree plus an enrolment-ledger entry: an additive commit — the superseded ref stays in git history, nothing is deleted or overwritten in place. Not idempotent: a repeat is refused by name ("queue entry … is already landed", `src/catalogue.rs`). |

- **openWorld F is correct for all 13:** gunsmith interacts only with the manifest-held fleet, the estate's skill corpus, and the wannier catalogue tree — a closed domain.
- **Structural note:** because `tool_definitions()` sets no annotations at all, the fix is two profiles (read / write) plus the one overwriting-write override — the same shape the fleet's other servers use. That is gap 1 in §6.

## 4. Completions candidates

- **Verdict: none — plainly, with the evidence.**
- **Why:**
  - Completions attach to prompt arguments and resource-template variables.
  - Live probes of the installed server return `-32601` (method not found) for both `prompts/list` and `resources/templates/list`.
  - The 24 resources are fixed URIs (one `ui://` dashboard, 23 `skill://` files) with no template variables.
  - There is no argument surface a `completion/complete` handler could serve, so the `completions` capability stays undeclared (§2).
- **The near-misses worth recording:**
  - The `member` argument of `fleet_member`, `card_verify`, `card_regenerate`, `surface_index`, and `surface_fetch` is chosen from a server-held set (the census roll — 54 members in the live probe), and `surface_fetch`'s `tool` from that member's live surface; `skill_verify`'s `skill` likewise comes from the skill census.
  - But completions do not apply to tool arguments — only to prompt arguments and resource-template variables.
  - The same near-miss exists inside the Events extension: `events/list`'s `fleet.census.changed` input schema carries a `member` filter — again not a completions surface.
  - If gunsmith ever grows prompts (e.g. a "verify" prompt taking a member argument), that argument becomes the first real candidate, completing from the census roll.
  - Until then: nothing to build.
- **Cite:** [MCP — Completion](https://modelcontextprotocol.io/specification/2026-07-28/server/utilities/completion)
- **What you enter** (the exchange shape, for when a surface exists — gunsmith serves none today):

```json
→ { "method": "completion/complete",
    "params": {
      "ref": { "type": "ref/prompt", "name": "verify" },
      "argument": { "name": "member", "value": "gun" } } }

← { "result": { "completion": {
      "values": ["gunsmith"],
      "total": 1, "hasMore": false } } }
```

## 5. Structured-output candidates

- **The finding:**
  - **No tool returns `structuredContent`, and none declares an `outputSchema`.**
  - Unlike servers whose wrapper already emits structured content, gunsmith's payloads travel as text only.
- **In source:** the `call_tool` handler (`src/server.rs`) wraps every success as one text block — `CallToolResult::success(vec![ContentBlock::text(pretty JSON)])` — and every domain failure as an `isError` text block carrying the `GUN-*` code as compact JSON; params failures return as protocol errors (`-32602`). The header comment of `src/server.rs` states this taxonomy explicitly.
- **Verified live:** `fleet_census`, `fleet_member`, `card_verify`, `catalogue_status`, and `drift_report` calls all return text-only content (no `structuredContent` key), and no tool in `tools/list` carries `outputSchema`.
- **The payloads are already stable JSON documents** — the text is pretty-printed JSON with named top-level keys, observed live for each candidate below — so this is a wrapper change plus declarations, not a payload redesign.
- **Recommendation:** return `structuredContent` alongside the text in the `call_tool` wrapper and declare `outputSchema`, verdict and census surfaces first.
- **Cite:** [MCP — Tools (`outputSchema` / `structuredContent`)](https://modelcontextprotocol.io/specification/2026-07-28/server/tools)

- **Candidate 1 — card_verify** (the verdict every card decision rides on; top-level keys observed live: `member`, `verdict`, `diffs`, `live`, `session`, `transport`)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "member": { "type": "string" }, "verdict": { "type": "string" }, "diffs": { "type": "array", "items": { "type": "object", "properties": { "card": {}, "field": { "type": "string" }, "live": {}, "verdict": { "type": "string" } } } }, "live": { "type": "object", "properties": { "protocol_version": { "type": "string" }, "server_name": { "type": "string" }, "server_version": { "type": "string" }, "tools": { "type": "array" } } }, "session": { "type": "string" }, "transport": { "type": "string" } }, "required": ["member", "verdict"] }
```

- **Candidate 2 — fleet_census / fleet_member** (top-level keys observed live: `member_count`, `card_states`, `members`, `detail`, `manifest`, `manifest_found`, `opt_root`; per-member keys `name`, `install_state`, `card`, `bins`/`bin_count`, `server_json`)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "member_count": { "type": "integer" }, "card_states": { "type": "object" }, "members": { "type": "array", "items": { "type": "object", "properties": { "name": { "type": "string" }, "install_state": { "type": "string" }, "card": {}, "server_json": {} } } }, "manifest_found": { "type": "boolean" } }, "required": ["member_count", "members"] }
```

- **Candidate 3 — drift_report** (top-level keys observed live: `by_kind`, `entries`)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "by_kind": { "type": "object", "additionalProperties": { "type": "integer" } }, "entries": { "type": "array", "items": { "type": "object", "properties": { "kind": { "type": "string" }, "detail": { "type": "string" } } } } }, "required": ["by_kind", "entries"] }
```

- **Candidate 4 — catalogue_status** (top-level keys observed live: `catalogue_head`, `catalogue_root`, `change_kinds`, plus queue and ledger state per the tool definition)
  - **What you enter:**

```json
"outputSchema": { "type": "object", "properties": { "catalogue_head": { "type": "string" }, "catalogue_root": { "type": "string" }, "change_kinds": { "type": "object" } }, "required": ["catalogue_head"] }
```

- **Candidate 5 — census_export** (the export of record: the document already carries its own format id, `gunsmith-census-export/1`, and a `source_snapshot_id` sha256 — the most schema-shaped payload on the surface)
  - Declare once the export document's envelope is pinned as the schema; the document is self-describing, so this is lower urgency than candidates 1–4 despite its value.
- **The remaining tools** (skill_census, skill_verify, surface_index, surface_fetch, and the two catalogue write receipts):
  - Follow the same pattern at lower urgency — declare once the shape is pinned.
  - `surface_fetch`'s `full` field is deliberately another server's tool object verbatim; a schema there would have to be the generic Tool shape, so it is the weakest candidate of the set.
- **What stays text: error results, deliberately.**
  - A refusal is a sentence with a name (`GUN-CAT-INPLACE`, `GUN-CAT-GATE-EVIDENCE`, `GUN-CAT-STALE-BASE`, `GUN-PARAMS`).
  - Forcing it into a schema would spend the schema budget where no client needs machine shape.
  - The `isError` flag (and `-32602` for params failures) already carries the machine-readable part.

## 6. Gaps summary — the backlog this doc creates, ordered by value

- **1. No tool carries annotations — all 13 are unset, so the spec defaults invert the surface.**
  - Ten pure reads present to a defaults-applying client as non-read-only, destructive, and open-world; the three writes are indistinguishable from them.
  - For the server whose whole job is verifying that other members' declared surfaces match their live ones, its own tools/list is the fleet's least-described surface.
  - Fix: the read / additive-write / overwriting-write profiles in `tool_definitions()` (§3). Declaration only, no behaviour change.
- **2. `instructions` is present but over both surveyed limits — 2,282 chars, as a single line.**
  - Clients truncating at 2,048 chars lose the tail (catalogue write path, Events, Skills); clients showing a deferred server's first 250 chars get a mid-sentence fragment.
  - The substance is accurate; only the shape fails.
  - Fix: replace the `INSTRUCTIONS` const in `src/server.rs` with the §1 redraft (1,712 chars, first line 192). One string, no surface change.
- **3. `outputSchema` declared on 0 of 13 tools, and `structuredContent` returned by none.**
  - The payloads are already stable, named-key JSON documents (observed live for fleet_census, card_verify, drift_report, catalogue_status) — they travel as pretty text only, so clients must re-parse text to consume verdicts as data.
  - Fix: emit `structuredContent` alongside the text in the `call_tool` wrapper and declare schemas, card_verify and the census surfaces first (§5).
- **4. Gunsmith's own agent card repeats one skill id four times.**
  - `/opt/gunsmith/specs/agent-card.json` carries four `skills` entries, all with id `gunsmith-surface` (one also differing in name casing) — a card-level defect of exactly the class gunsmith's census exists to catch, in gunsmith's own card.
  - Fix: regenerate gunsmith's card with distinct skill ids per tool group, or collapse to the single entry; then let `card_verify` on gunsmith itself confirm it.
- **Everything else probed needs no work:**
  - The capability declarations, including all three extensions (each verified live)
  - The resources surface (dashboard + skill files)
  - The absence of completions and prompts
