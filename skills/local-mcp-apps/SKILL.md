---
name: local-mcp-apps
description: >-
  Author MCP Apps surfaces (the io.modelcontextprotocol/ui
  extension, SEP-1865) on estate MCP servers, following the
  gunsmith pilot pattern of record: advertise the extension with
  mimeTypes ["text/html;profile=mcp-app"], enable resources,
  serve ONE ui:// surface per server rendered at read time from
  live data, link it from the backing tool's _meta.ui.resourceUri,
  keep the tool's text result byte-identical with or without the
  extension (structural degradation), CSP with no external
  origins and no host permissions, the modern-era guard fix for
  resources methods, and the two-session protocol proof as the
  acceptance gate. Reconciled 2026-12-09 against the primary
  sources (ext-apps Stable specification 2026-01-26 and the
  eleven sibling MCP repositories); see
  references/primary-sources.md. Use when adding, reviewing, or ruling fit for
  an Apps surface on any fleet MCP server, or when running a
  Phase-2 rollout lane. Trigger keywords: MCP Apps, SEP-1865,
  io.modelcontextprotocol/ui, ui://, mcp-app, census dashboard.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# MCP Apps — the estate authoring discipline (SEP-1865)

One job: every MCP Apps surface in this estate is built the same
way the gunsmith pilot was built — one read-only `ui://` surface
per server, rendered at read time from live data, linked from a
tool that keeps answering in plain text exactly as before — and
proven by the same two-session protocol test before it is called
done.

**Stated plainly: no estate client renders Apps yet.** Diver and
the agent runtimes display nothing from this extension today.
This is build-ahead conformance work (Owner ruling 2026-12-09
20:37 PT, overruling the audit's DEFER recommendation): the
surfaces are built now and proven by scripted protocol tests, so
the fleet is conformant and evidenced the day an estate client —
or a third-party host — can render them. Never present an Apps
surface as usable UI for the Owner; its value until a renderer
exists is the conformance evidence. An Apps surface is an
addition to a server's existing surfaces (Slint apps, files,
plain tool text), never a replacement for any of them.

Sources of record: the extensions audit's Apps section
(`~/workspace/mcp-extensions-audit-20261209/AUDIT.md` §3 and its
§10 addendum for item 5) and the pilot implementation itself —
branch `pax/gunsmith-apps-pilot-20261209` (gunsmith 0.4.0,
commit `250f4a0`) in the primo mirror `~/.GH/Qompass/gunsmith`,
chiefly `src/app.rs` (the surface), `src/server.rs` (the
wiring), `src/guard.rs` (the era-guard fix), and `tests/apps.rs`
(the protocol proof). The fleet rollout record is
`~/workspace/mcp-apps-rollout-20261209/RECORD.md`. Where this
skill and the pilot code ever disagree, the pilot code plus its
passing proof govern, and the disagreement is named, not
silently resolved.

## References index

Load this body first; open references on demand.

- `references/pilot-pattern.md` — the pilot's implementation in
  depth: the exact capability construction, resource and tool
  `_meta` shapes, the render-at-read-time handler, the payload
  embedding escape, the bridge script's behaviour, and the
  era-guard code, each traced to its file in the gunsmith tree.
- `references/protocol-proof.md` — the acceptance proof in
  depth: how `tests/apps.rs` builds its fixture fleet and
  scripted stdio client, what each of the five tests asserts,
  the guard's own unit cases, and the battery numbers the pilot
  banked (53/53, clippy/fmt clean).
- `references/primary-sources.md` — the 2026-12-09
  reconciliation against the twelve primary-source MCP
  repositories: per-repo licence, what was taken into this
  skill, what was deliberately not taken and why, the drift
  found (including one correction to this skill's own text),
  and each domain's content volume for the extensions-skill
  family. Read it before citing any sibling extension
  (Tasks, Skills-over-MCP, tool annotations, MCPB, Server
  Cards, auth, interceptors, variants) from this skill.

## 1. The fit test — when an Apps surface is warranted

An Apps surface is warranted when **all** of these hold:

1. The server holds **view-worthy live state**: data a human
   would rather look at than read as a tool answer — a census,
   a set of verdicts, a workflow/queue state, a catalogue. The
   pilot's case: gunsmith's fleet census + drift roll.
2. That state is **already served by a tool** whose text result
   is complete without the App (the degradation rule, §3, needs
   a real text path to degrade *to*).
3. The surface is **read-only in shape**: a view over state the
   server already computes. An App whose primary job is driving
   mutations is a different design and is not covered by this
   pattern.

**No-fit ruling:** a narrow, single-purpose tool — one call, one
answer, nothing to explore — gets **no App**. An App over it
would be decoration over one call: it adds a resource, a CSP
surface, and a proof burden to buy a rendering of the same
sentence. Record the no-fit verdict with its reason in the
rollout record (§7); a no-fit ruling is a result, not an
omission. CLI-only members that are not MCP servers at all are
out of scope by construction (the rollout record names
model-gate, gguf-radar, sam3rs, rose).

## 2. The pilot pattern, step by step

Build in this order; each step is small and each is checkable.

1. **Advertise the extension.** In the server's capabilities,
   insert `io.modelcontextprotocol/ui` into the extensions map
   with settings `{"mimeTypes": ["text/html;profile=mcp-app"]}`
   — exactly the MIME types this server can serve as Apps.
   Modern-era negotiation only: the fleet is modern-era-only
   (D-113, protocol 2026-07-28); never implement the pre-2026
   initialize-handshake shape.
2. **Enable the resources capability** alongside tools
   (`ServerCapabilities::builder().enable_tools()
   .enable_resources()` in rmcp terms). Apps ride ordinary
   resources; there is no Apps-specific transport.
3. **Serve ONE `ui://` surface per server.** One resource, one
   URI (`ui://<server>/<surface>`; the pilot:
   `ui://gunsmith/census-dashboard`), listed by
   `resources/list` with the Apps MIME type
   `text/html;profile=mcp-app`. One surface is the discipline:
   it keeps the proof small and the CSP surface singular. A
   second surface needs its own fit argument, not momentum.
4. **Render at read time from live data.** `resources/read`
   computes the page from a fresh snapshot of the server's real
   state at the moment of the read (the pilot renders from a
   live `fleet_census` + file-level `drift_report` call). No
   cached page, no build-time artefact. Bound the read's cost
   deliberately: the pilot's dashboard renders with
   `live: false` — a resource read never spawns member sessions.
   Name whatever your surface's equivalent bound is.
5. **Link from the backing tool's definition.** The tool whose
   data the App renders carries `_meta.ui.resourceUri` pointing
   at the `ui://` URI **on its tool definition** (the
   `tools/list` entry — the pilot sets `tool.meta` in its tool
   spec builder), exactly where SEP-1865's Resource Discovery
   section puts it: hosts read the link from the definition to
   prefetch and render. That link is the whole tool-side change
   (plus §3's guarantee that nothing else about the tool
   changes). The link is NOT carried on call results; an earlier
   wording of this skill said "on every result" — that was this
   skill's error, corrected 2026-12-09 against the pilot code
   and its proof (the proof asserts the link on the
   `tools/list` entry), per the sources-of-record rule above.
   Two neighbouring spec facts, recorded so rollout lanes do
   not rediscover them: (a) the tool `_meta.ui` may also carry
   `visibility` (`["model", "app"]` by default; `["app"]`
   hides a tool from the model while keeping it callable by
   the App) — the estate pattern omits it, since the backing
   tool is an ordinary model-visible tool and the bridge's
   refresh call goes through the host like any `tools/call`;
   (b) the spec permits a server to omit UI-only resources from
   `resources/list` (discovery via tool metadata alone) — the
   estate pattern deliberately lists its one surface anyway
   (step 3): enumerability is part of the auditability the
   pilot was built to evidence.
6. **The bridge is enhancement only.** The page may carry the
   SEP-1865 postMessage bridge (`ui/initialize`, then host
   `tools/call` refresh, `ui/notifications/tool-result` pushes)
   so a rendering host can refresh it — but the page must be
   complete and correct from its embedded snapshot if no host
   ever answers. If the bridge is the only way the page gets
   its data, the build is wrong (see §3). Known pilot gap,
   recorded 2026-12-09: the stable spec's lifecycle is
   `ui/initialize` → `ui/notifications/initialized`, and a host
   MUST NOT send the View any message before the `initialized`
   notification; the pilot's bridge never sends it. No estate
   host exists to observe this yet, so it does not block the
   server-side pattern — but the first lane that builds or
   tests against a real host fixes the bridge to send it, and
   names the fix in its record.

## 3. The structural degradation rule — HARD GATE

**The underlying tool's text result is byte-identical whether
or not the client negotiated the extension.** Not "equivalent",
not "the same information": byte-identical, proven by the
two-session test (§6) diffing session A's text against session
B's.

This is structural, not a fallback path: the tool's handler does
not branch on the client's capabilities at all. The App is an
enhancement layered beside the tool, never the only path to the
data — a client that declares nothing receives the complete
answer as ordinary text, exactly as it did before the surface
existed. Any design in which data is reachable only through the
App, or in which the text result shrinks when the extension is
absent (or present), fails this gate regardless of its other
merits.

## 4. CSP discipline

- The resource's `_meta.ui.csp` allows **no external origins**:
  `connectDomains`, `resourceDomains`, `frameDomains`, and
  `baseUriDomains` are all empty lists. The page loads nothing
  from anywhere.
- **No host permissions are requested**: `_meta.ui.permissions`
  is the empty object.
- **The spec's other two resource-`_meta.ui` fields are omitted
  by default**: `domain` (a dedicated sandbox origin — only for
  OAuth callbacks, CORS, or API-key allowlists, none of which a
  read-only estate surface has) and `prefersBorder` (the host
  decides the border). Setting either needs its own reason in
  the lane's record. The pilot carries `_meta.ui` on both the
  `resources/list` entry and the `resources/read` content item;
  keep both — the draft spec's precedence rule (content item
  wins over listing entry) only matters if the two ever
  disagree, and under this pattern they are the same object.
- The page is **one self-contained HTML file**: inline style,
  inline script, data embedded in the page itself. No external
  assets of any kind — that is what makes the empty CSP
  truthful rather than aspirational.
- **Markup-carrying payload data must not be able to break out
  of the embedded data block.** Payload values come from the
  server's live state (member names, reason strings, file
  contents) and are attacker-shaped until proven otherwise. The
  pilot embeds its JSON in an `application/json` script block
  with every `<` escaped to `\u003c`, so no payload string can
  close the block early; the pilot's unit test drives a payload
  of `</script><script>alert(1)</script>` and asserts the only
  literal closing tags in the page are the template's own. Any
  equivalent embedding on another surface carries the same
  obligation and the same kind of test. Values rendered into the
  DOM are escaped at render time as well (the pilot's `esc()`).

## 5. The era-guard note — the pilot's enabling fix

Modern-era-only estate servers sit behind an era guard that
answers non-forwarded methods itself. Before the pilot, the
guard answered `resources/list` and `resources/read` with
`-32601` (method not found), so **no resource could ever reach
the SDK** — an Apps (or any resources) build on a guarded server
fails silently at this layer, not in the handler.

The fix, of record in the pilot's `src/guard.rs`:

- `resources/list` joins the forward list (with params
  normalization, like the other forwarded reads).
- `resources/read` is **shape-validated at the guard**, the way
  `tools/call` already was: a missing or non-string `uri` is
  refused at the guard with the baseline `-32602` and the
  message `resources/read requires a uri`; a well-shaped read
  is forwarded to the server handler, which owns the
  unknown-URI refusal (§6).

Rule for rollout lanes: when adding resources to a guarded
server, audit the guard's forward list *first*. If it refuses
resources methods wholesale, the enabling fix is part of the
lane's scope — and wholesale refusal is never the correct end
state for a server that serves resources.

## 6. The acceptance gate

An Apps surface is done when **all** of these pass, with the
numbers recorded (§7):

1. **The two-session protocol proof** (the pilot's
   `tests/apps.rs` shape — a scripted stdio client driving the
   real binary against a fixture state):
   - *Negotiated session* (client declares
     `io.modelcontextprotocol/ui`): discover advertises the
     extension back with the `mimeTypes` settings; the tools
     and resources capabilities are both present;
     `resources/list` returns exactly the one surface with its
     URI, Apps MIME type, and CSP `_meta`; `resources/read`
     returns the rendered page with live fixture data visibly in
     the payload; `tools/list` shows the backing tool's
     definition carrying the `_meta.ui.resourceUri` link.
   - *Unnegotiated session* (client withholds the extension):
     the backing tool's text result is **byte-identical** to the
     negotiated session's (§3).
   - *Adversarial half*: an unknown-URI `resources/read` is a
     typed refusal (`-32602`, invalid params, naming the URI);
     a URI-less `resources/read` is refused at the guard
     (`-32602`, `resources/read requires a uri`); a
     markup-carrying payload cannot break out of the embedded
     data block (unit test, §4).
2. **The server's full battery** green — or, where a tree has a
   documented pre-existing failure baseline, set-compared
   against that baseline with the delta named.
3. **Clippy `-D warnings` clean and `cargo fmt --check` clean.**

Pilot numbers, for calibration: battery **53/53** (lib 26,
apps 5, battery 9, catalogue 6, t3 7), clippy and fmt clean.

**Conformance reconciliation (2026-12-09, against
`modelcontextprotocol/conformance`).** The official suite has
**no Apps-specific scenario** — under SEP-1730, protocol
extensions are `not_scored` in the frozen requirement sets
(`requirements/2026-07-28.yaml`: extensions are "not required
for any tier"), so the two-session proof above remains the
Apps acceptance gate; it is not replaced by the suite. What
the suite does supply is the scored core scenarios the proof
rides on, and a rollout lane's record names them where they
map: `resources-list` and `resources-read-text` (the surface's
list/read shape), `sep-2164-resource-not-found` (the
unknown-URI refusal — it standardises on `-32602`, matching
the pilot, and adds a SHOULD the pilot does not yet meet: the
error's `data` field SHOULD carry the requested `uri`; the
pilot names the URI in the message only — recorded as a
known, non-blocking gap for the next gunsmith touch, not a
reason to reopen the pilot), `tools-list` (where the §2
step-5 definition link lives), `tools-call-simple-text` (the
degradation comparison's substrate), `server-stateless` (the
modern-era lifecycle the guard enforces), and the synthetic
`wire-schema-valid` check every scenario emits. The suite's
own harness speaks HTTP to a URL endpoint, while estate
servers are stdio and era-guarded; running the official suite
against a fleet server is therefore a separate harness act,
not part of this gate — the mapping above is the discipline,
claimed as mapping, not as a suite run.

## 7. The per-server record shape

Every rollout lane — fit or no-fit — lands one entry in the
rollout record (`~/workspace/mcp-apps-rollout-20261209/RECORD.md`;
lanes report their entry to the rollout's coordinator, they do
not improvise the record's shape) carrying:

- **Fit verdict** — FIT or NO-FIT, with the §1 reason either
  way.
- **Surface name / URI** — the surface's resource name and its
  `ui://` URI (FIT only).
- **Base commit** — the commit the lane's branch stacks on.
- **Branch** — the lane's branch in the server's primo mirror
  (local commits only; no pushes, no /opt refreshes — those are
  separate acts).
- **Gate numbers** — the §6 battery counts and the clippy/fmt
  verdicts, as run, on the machine they ran on.
- **Degradation proof** — the two-session result: negotiated
  session's checks passed, unnegotiated text byte-identical
  (the comparison actually performed, not asserted by design).
- The **template/skill state built from** — Phase-2 lanes build
  from the landed wannier MCP Apps template and this skill; a
  lane dispatched before they landed says so and names the
  pilot as its pattern instead (per the rollout record's
  dependency note).

## 8. Standing rule — extension adoption is additive; conversion is trial-and-compare

(Owner discipline addendum, 2026-12-09 21:07 PT: "if it
makes sense to change tool calls to extensions/tasks/etc with
the mcp app please trial and compare first." This rule binds
the whole extensions-skill family, not only this skill; every
family skill carries it.)

- **Additive by default.** Adopting an extension (Apps, Tasks,
  or any sibling) ADDS a mechanism beside the existing one. An
  existing tool call, surface, or workflow keeps its current
  shape unless a conversion decision (below) replaces it.
- **Conversion requires a trial-and-compare, first.** Before
  any existing tool call is CONVERTED to an extension mechanism
  — a plain `tools/call` becoming a Task (`resultType: "task"`,
  SEP-2663), a text result becoming App-only, a synchronous
  flow becoming task-shaped — the two shapes are run on the
  SAME workload and compared on, at minimum: **correctness**
  (same result, or the difference named), **latency and
  round-trips** (wall time and message count for each shape),
  **client-visible behaviour** (what a client that negotiates
  the extension sees vs one that does not — including the
  §3 degradation property), and **failure modes** (what each
  shape does on error, timeout, and disconnect; for Tasks this
  includes the `-32021` missing-capability path and task TTL /
  polling behaviour).
- **The comparison is recorded BEFORE the conversion**, in the
  lane's record, and the conversion happens only where the
  comparison favours it. A conversion with no recorded
  comparison is not a completed conversion; it is reverted or
  held until the comparison exists.
- **The evidence artefact is the comparison harness**: the
  family templates ship a two-shape runner plus a record table
  (workload, shape A, shape B, the four comparison axes, the
  verdict) as gate tooling, and a conversion decision cites
  that harness's output by name. Until the harness lands with
  the templates, the comparison is run by hand in the same
  table shape and the record says so. (For Apps surfaces the
  two-session proof of §6 already IS the client-visible /
  degradation half of this comparison; a conversion to
  task-shape still needs the full four axes.)

## 9. Neighbouring extensions — pointers, not coverage

This skill governs Apps only. The sibling domains below were
reviewed firsthand on 2026-12-09; the full per-repo findings
(licence / taken / not-taken / drift / volume) are in
`references/primary-sources.md`, which is the evidence base
the family lanes build from.

- **Tasks** (`io.modelcontextprotocol/tasks`, SEP-2663, Stable
  2026-07-28): a server whose surface is task-shaped (long
  computations, approval waits, call-now/fetch-later) composes
  Tasks UNDER the same tools — a task-augmented `tools/call`
  returns `CreateTaskResult` instead of the tool result, and
  the App, if any, renders task state like any other state.
  The read-only Apps pattern is unchanged by Tasks; what
  changes is the call lifecycle (`tasks/get`, `tasks/update`,
  `tasks/cancel`, status notifications, TTL/poll discipline).
  Converting an existing call to task-shape is a §8
  conversion, never a default. Tasks' discipline is large
  enough to stand as its own family skill.
- **Skills over MCP** (`io.modelcontextprotocol/skills`,
  SEP-2640, Beta): skills are served as resources (`skill://`
  URIs, `skills/list` / `skills/get`, per-file SHA-256
  digests). This bears on how THIS skill may one day be
  consumed — served by a fleet server rather than read from
  disk — and it reuses the same resources primitive and era
  guard as Apps. It does not change Apps authoring.
- **Tool annotations vocabulary**: the experimental
  tool-annotations work (`io.modelcontextprotocol/trust-annotations`
  and `io.modelcontextprotocol/action-metadata`, ex-SEP-1913 /
  SEP-2061) is the vocabulary the registry RATINGS ruling's
  reserved `verification.tool_classes` converges with — rich
  labelling lives out-of-band behind the `evidenceRef` pointer
  (schemes such as FIDES `ifc.fides.v1`), never baked into the
  wire. Named here so Apps authors do not invent a parallel
  vocabulary on tool definitions; adopting any of it is a
  registry-lane act, and a §8 conversion where it changes an
  existing tool's shape.
- **Packaging (MCPB)**: an Apps-carrying server is packaged
  like any local server — an `.mcpb` zip with a `manifest.json`
  (spec in mcpb's `MANIFEST.md`; `mcpb init` / `mcpb pack`).
  Estate Rust servers use `server.type: "binary"` with the
  compiled executable under `server/`. The App adds nothing to
  the bundle: the `ui://` page is served at runtime by the
  server inside the bundle, never shipped as a bundle asset.
  This is the bundle path the registry install story cites.
- **Server Cards** (`ext-server-card`, SEP-2127, experimental):
  the registry family's format of record for remote-server
  discovery metadata — a note here only; cards intentionally
  omit tool/resource listings, so an Apps surface never appears
  in a card beyond server-level extension information.
- **Auth shapes an Apps author may meet** (`ext-auth`):
  core authorization plus the Stable extensions
  Enterprise-Managed Authorization and OAuth Client Credentials
  (both 2026-07-28), and the experimental DPoP profile and
  Workload Identity Federation. An Apps surface adds no auth
  surface of its own — the View runs in the host's sandbox
  under the host's session; a server that requires auth does
  so at the transport/session layer exactly as it does without
  the App. (The `modelcontextprotocol/access` repository is
  NOT an auth source: it is the MCP project's own GitHub /
  Workspace / Discord access administration — nothing in it
  bears on protocol authorization.)
- **Interceptors** (SEP-2624, experimental): vocabulary note
  only — middleware interception of MCP traffic is phlowgard's
  neighbouring concept, a separate lane; nothing here adopts
  it.
- **Variants** (SEP-2053, experimental): track-only, confirmed
  2026-12-09 — every SDK implementation in the repo is still
  "Planned"; nothing is adopted, and per-variant tool surfaces
  would in any case be a §8 conversion question, not a default.
