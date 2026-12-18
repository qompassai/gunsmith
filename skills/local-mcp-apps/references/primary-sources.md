# Primary-source reconciliation — the twelve MCP repositories

Review performed firsthand 2026-12-09 (lane B2): each repo was
cloned shallowly and its README, `specification/` tree, and
reference implementations/templates read in the tree. This file
is the evidence base for the extensions-skill family: the
follow-on family lane (B3) builds the sibling skills from
these findings, and **every family skill carries the §8
standing rule of the skill body (extension adoption is
additive; conversion of an existing tool call to an
extension mechanism requires a recorded trial-and-compare on
the same workload first)**.

Licence discipline applied throughout: text was re-derived
into estate wording, never copied, except for protocol
identifiers, method names, and field names (facts, not
expression). Where a repo is mid-transition MIT → Apache-2.0,
that is recorded as found.

## 1. `modelcontextprotocol/ext-apps` — MCP Apps (the spec of record)

- **Licence:** transition licence in `LICENSE` — new code and
  specification contributions Apache-2.0, documentation
  CC-BY-4.0, pre-transition contributions without relicensing
  consent remain MIT. README badge: Apache 2.0.
- **Taken into the skill:** verification of the pilot pattern
  against `specification/2026-01-26/apps.mdx` (SEP-1865,
  Status: **Stable (2026-01-26)**); the `visibility` field and
  its default; the spec's permission to omit UI resources from
  `resources/list` (estate deliberately does NOT take that
  permission — see drift); the `domain` / `prefersBorder`
  resource-`_meta` fields (estate default: omit both);
  the `ui/notifications/initialized` lifecycle step (pilot
  bridge gap, recorded); the draft spec's `_meta.ui` precedence
  rule (content item over listing entry).
- **Not taken, and why:** the TypeScript SDK surface
  (`@modelcontextprotocol/ext-apps`, `registerAppTool`,
  `registerAppResource`, `getUiCapability`) — the estate is
  Rust/rmcp; the pilot already expresses the same shapes. The
  spec's "servers MAY register different tool variants based on
  host capabilities" — the estate's structural degradation rule
  (§3) is deliberately stricter: one tool, no capability
  branching, byte-identical text. The spec's graceful-degradation
  text ("Tools MUST return meaningful content even when UI is
  available") supports the estate rule; the variant permission
  is declined. Host-side material (sandbox proxy, host context,
  display modes, theming variables) — no estate host exists;
  noted only where it constrains the View (the `initialized`
  gap). The four upstream Agent Skills the repo ships
  (`create-mcp-app`, `migrate-oai-app`, `add-app-to-server`,
  `convert-web-app`, in `plugins/mcp-apps/skills/`) — read for
  shape; they are TypeScript/Node scaffolding skills and their
  one overlapping discipline ("UI is an enhancement, not a
  replacement") already exists here as §3 in stronger form.
  The draft spec's in-flight additions (bidirectional
  app-registered tools, `sampling/createMessage` from Views,
  `ui/download-file`, `ui/update-model-context`) — draft only,
  host/View-facing; tracked, not adopted.
- **Drift found:** (a) **In the skill, not the pilot** — the
  skill said the `_meta.ui.resourceUri` link rides the tool's
  results; pilot code (`tool.meta` in the spec builder), the
  proof (asserts on `tools/list`), and the spec (Resource
  Discovery) all put it on the tool DEFINITION. Skill and both
  references corrected, correction named in place. (b) The
  pilot never sends `ui/notifications/initialized` (see §2
  step 6 of the body). (c) The pilot's unknown-URI error names
  the URI in the message but not in `data.uri` (SEP-2164
  SHOULD; see repo 3). (d) Estate-vs-spec divergences that are
  deliberate, not drift: listing the surface the spec would
  let us omit; refusing the spec's capability-variant
  permission. (e) No drift in the core shapes: extension id,
  MIME type, settings object, CSP fields, bridge
  `protocolVersion: "2026-01-26"` all match the Stable text.
- **Volume:** spec 3,261 lines (Stable) + a diverging draft;
  SDK + 20+ example servers + 4 shipped skills. Apps is the
  family's anchor domain and stands as its own skill (this
  one).

## 2. `modelcontextprotocol/ext-skills` — Skills over MCP

- **Licence:** Apache-2.0.
- **Taken:** the consumption note in §9 of the body — skills
  served as resources under `skill://` URIs via SEP-2640
  (`io.modelcontextprotocol/skills`, Status: Final SEP,
  extension at Beta lifecycle stage), with `skills/list` /
  `skills/get`, optional `resources/directory/read`
  (`directoryRead`), per-file SHA-256 digests
  (`sha256:{hex}`) and verbatim-frontmatter manifest entries;
  the identity rule (a served skill's identity is the pair
  server-identity + URI, never the URI alone) as the fact a
  future serving lane must honour. Also the structural point
  that this extension rides the same Resources primitive and
  therefore the same era-guard fix as Apps.
- **Not taken:** the full serving discipline itself — no estate
  server serves skills yet; building one is the registry T2
  lane's work, and this repo's findings are its evidence base
  (see volume). Host-side consent rules (per-skill approval,
  nested-skill fresh consent) — host behaviour, no estate host.
- **Drift:** none against this skill (the pilot-derived draft
  never mentioned skills-over-MCP; this is an addition, not a
  correction).
- **Volume:** spec `specification/beta/skills.mdx` 966 lines +
  machine schema (TS + generated JSON) + decision log and
  rationale docs; conformance has dedicated server and client
  skills scenarios (enumeration, manifest, directory,
  capabilities, verification, no-prefetch, negative cases).
  **Stands alone** as a family skill when the T2 serving work
  is commissioned.

## 3. `modelcontextprotocol/conformance` — the conformance suite

- **Licence:** same transition licence as ext-apps (Apache-2.0
  new / CC-BY-4.0 docs / MIT remainder).
- **Taken:** the §6 conformance reconciliation — the mapping
  from the two-session proof to scored scenarios
  (`resources-list`, `resources-read-text`,
  `sep-2164-resource-not-found`, `tools-list`,
  `tools-call-simple-text`, `server-stateless`, synthetic
  `wire-schema-valid`), the SEP-1730 fact that extensions are
  `not_scored` in the frozen requirement sets, and the
  SEP-2164 `data.uri` SHOULD (the one pilot gap found).
- **Not taken:** running the suite itself — its server harness
  speaks HTTP to a URL endpoint; estate servers are stdio and
  era-guarded, so a suite run is a separate harness act, not
  folded into the Apps gate. The expected-failures baseline
  mechanism — estate gates use documented per-tree baselines
  already (§6 item 2), same idea, existing machinery.
- **Drift:** the pilot's `-32602` unknown-resource refusal,
  which a reader might suspect of being the retired `-32002`,
  is confirmed CORRECT by SEP-2164 (the scenario explicitly
  warns `-32002` is superseded). No other drift.
- **Volume:** a full TypeScript test framework (server, client,
  and authorization-server scenario trees; two frozen
  requirement sets). Not a skill domain of its own — it is the
  family's shared acceptance-discipline reference, cited by
  each family skill the way §6 cites it here.

## 4. `modelcontextprotocol/mcpb` — MCP Bundles

- **Licence:** same transition licence as ext-apps.
- **Taken:** the §9 packaging note — `.mcpb` zip +
  `manifest.json` (`MANIFEST.md` is the spec; `mcpb init` /
  `mcpb pack` the CLI), `server.type: "binary"` as the estate
  Rust shape, and the rule that the App page is runtime-served
  by the bundled server, never a bundle asset.
- **Not taken:** the node/python/uv bundle shapes (estate
  servers are compiled Rust binaries); the Claude-desktop
  loader code (`src/index.ts`) — a host implementation, not
  authoring discipline.
- **Drift:** none (the pilot draft was silent on packaging;
  this is the install-story gap the addendum named, now
  filled).
- **Volume:** `MANIFEST.md` ~500 lines + `CLI.md` + examples
  (node/python/binary/uv). A packaging REFERENCE inside a
  family skill (or the registry skill), not a standalone
  authoring skill on its own.

## 5. `modelcontextprotocol/experimental-ext-tool-annotations`

- **Licence:** Apache-2.0 (the repo notes SEP-2133 requires
  official extensions to be available under it).
- **Status as found:** experimental incubation for the Tool
  Annotations Interest Group; explicitly NOT official spec.
  SEP-1913 was split into two draft-skeleton extensions —
  `io.modelcontextprotocol/trust-annotations` (small wire
  vocabulary `sensitive` / `untrusted` on result `_meta`, plus
  the `evidenceRef` pointer) and
  `io.modelcontextprotocol/action-metadata` (`inputMetadata` /
  `returnMetadata` / outcome classifiers incl.
  `requires_review`, ex-SEP-2061) — with concrete labelling
  models kept as interchangeable SCHEMES behind `evidenceRef`
  (FIDES `ifc.fides.v1` the worked example; `data-class.v1`
  from the SEP-1913 taxonomy a candidate).
- **Taken:** the §9 vocabulary note naming both extension ids
  and the `evidenceRef`/scheme split as the convergence point
  for the registry RATINGS ruling's reserved
  `verification.tool_classes`.
- **Not taken:** any annotation on estate tools today —
  draft-skeleton status, and adoption is a registry-lane act.
  `maliciousActivityHint` and propagation rules — the repo
  itself keeps them out of scope (structural reviewer
  concerns), recorded so no estate lane reinvents them.
- **Drift:** none against this skill; the convergence is a
  naming alignment, recorded before either side hardens.
- **Volume:** two draft spec skeletons + schemes folder +
  decision/trust-model docs. Vocabulary-note size for the
  family; grows into a reference if/when a draft graduates.

## 6. `modelcontextprotocol/ext-tasks` — Tasks

- **Licence:** Apache-2.0.
- **Status as found:** `io.modelcontextprotocol/tasks`,
  SEP-2663, **Stable schema/spec revision 2026-07-28**
  (specification/2026-07-28/tasks.md, 911 lines, plus an
  identical-length draft), TypeScript package
  `@modelcontextprotocol/ext-tasks`, 350-line schema per
  revision.
- **Taken:** the §9 composition note — task-augmented
  `tools/call` (currently the ONLY task-eligible method)
  returning `CreateTaskResult` with `resultType: "task"`;
  server is sole decider per request; a server MUST NOT return
  `CreateTaskResult` to a client that did not declare the
  extension on that request, and MUST answer `-32021`
  (Missing Required Client Capability) when it cannot serve
  the request without one; lifecycle via `tasks/get` /
  `tasks/update` / `tasks/cancel`, statuses `working` /
  `input_required` / `completed` / `failed` / `cancelled`,
  `ttlMs` + `pollIntervalMs` discipline, status notifications.
  And the §8 rule's worked example: converting a call to
  task-shape is the addendum's canonical trial-and-compare
  case.
- **Not taken:** the implementation discipline itself — no
  estate server is task-shaped yet; that is the family lane's
  build (see volume).
- **Drift:** none against the Apps pattern (the two compose;
  nothing in Tasks changes the read-only surface, its CSP, or
  its degradation rule — a task's RESULT, when it completes,
  is the same tool result).
- **Volume — STANDS ALONE, with evidence:** a 911-line stable
  spec with its own capability negotiation, polymorphic result
  type, five-state lifecycle, three dedicated methods plus
  notifications, its own error code (`-32021`), HTTP routing
  headers, and a full error-handling chapter; a published TS
  package with requester/receiver halves; and TEN dedicated
  conformance scenarios (`tasks-lifecycle`,
  `tasks-capability-negotiation`, `tasks-wire-fields`,
  `tasks-request-state-removal`, `tasks-mrtr-input`,
  `tasks-request-headers`, `tasks-dispatch-and-envelope`,
  `tasks-status-notifications`, `tasks-required-task-error`,
  `tasks-mrtr-composition` — all `not_scored`/extension in the
  2026-07-28 requirement set, pending against the reference
  fixture). That is a larger discipline than the Apps pilot
  pattern itself; a reference section inside another skill
  would underserve it.

## 7. `modelcontextprotocol/ext-server-card` — Server Cards

- **Licence:** Apache-2.0. Status: experimental, tracks
  SEP-2127.
- **Taken:** the §9 note only (per the brief): Server Cards are
  the registry family's discovery format of record — a static
  JSON document (recommended at `GET <http-url>/server-card`)
  carrying identity, remote endpoints, and server-level
  extension information, deliberately omitting primitive
  listings and local-install metadata (which belong to the
  registry's `server.json`).
- **Not taken:** card authoring discipline — registry T1's
  lane, and estate servers are local/stdio, the case cards
  explicitly do not cover.
- **Drift:** none.
- **Volume:** one `schema.ts` source of truth + generated
  schema + examples. Note-size; correctly a reference in the
  registry skill, never a standalone.

## 8. `modelcontextprotocol/experimental-ext-interceptors`

- **Licence:** Apache-2.0. Status: experimental, SEP-2624;
  C# implementation in progress, Go/Python/TypeScript planned.
- **Taken:** the §9 vocabulary note only (per the brief) —
  "interceptors" is the upstream name for protocol middleware;
  phlowgard is the estate's neighbouring mechanism and a
  separate lane.
- **Not taken:** everything else — no estate adoption, and the
  reference implementations are pre-1.0 in every language.
- **Drift:** none.
- **Volume:** one SEP document + partial C# SDK. Note-size.

## 9. `modelcontextprotocol/access` — NOT an auth source

- **Licence:** MIT (declared in `package.json`; no LICENSE
  file in the tree).
- **Finding:** despite the name, this repo is the MCP
  PROJECT's internal access administration — who gets which
  GitHub team, Google Workspace account, Discord role, and
  Cloudflare Access policy, applied with Pulumi. It contains
  no protocol authorization material at all.
- **Taken:** only the disambiguation note in §9, so no future
  lane mistakes it for an auth source.
- **Not taken:** everything else — it is another project's
  org administration, not a specification.
- **Drift:** the lane brief grouped it with ext-auth as an
  auth source; firsthand reading corrects that grouping.
- **Volume:** n/a for the family (no skill content).

## 10. `modelcontextprotocol/ext-auth` — Authorization extensions

- **Licence:** MIT.
- **Taken:** the §9 auth-shapes note — the repo's Stable shelf
  (both keyed to protocol 2026-07-28):
  Enterprise-Managed Authorization and OAuth Client
  Credentials; its Experimental shelf: the DPoP profile and
  Workload Identity Federation. Plus the framing fact an Apps
  author needs: an Apps surface adds no auth surface (the View
  lives in the host's sandbox under the host's session).
- **Not taken:** the authorization disciplines themselves —
  the EMA lab and OAuth CC builds are separate commissioned
  lanes, and core MCP authorization lives in the base spec,
  not this repo.
- **Drift:** none against this skill.
- **Volume:** four extension specs (2 stable with dated +
  draft copies, 2 experimental). Family-sized as a reference
  set for the auth lanes; the Apps skill needs only the note
  recorded here.

## 11. `modelcontextprotocol/servers` — reference servers

- **Licence:** same transition licence as ext-apps.
- **Taken:** shape confirmation only — the reference set
  (Everything, Fetch, Filesystem, Git, Memory, Sequential
  Thinking, Time) still demonstrates the one-server /
  one-purpose shape the estate pattern assumes, and Everything
  remains the canonical kitchen-sink reference for resources +
  tools coexisting. No pattern in it changes the Apps
  authoring discipline: none of the reference servers carries
  an Apps surface.
- **Not taken:** the servers' individual tool designs
  (educational, explicitly not production-ready per the repo's
  own warning) and the dual stdio/Streamable-HTTP serving
  shape — estate servers are stdio, era-guarded, by ruling.
- **Drift:** none.
- **Volume:** seven small servers. Background reading for the
  family; no skill content of its own.

## 12. `modelcontextprotocol/experimental-ext-variants` — Variants

- **Licence:** Apache-2.0. Status: experimental, SEP-2053
  (per-model/per-context tool-surface variants).
- **Taken:** nothing into the discipline — **track-only,
  confirmed**: every SDK implementation in the repo is listed
  "Planned" (Go, Python, TypeScript), with only Go example
  servers present. Recorded in §9 so the tracking state is
  explicit.
- **Not taken:** the variants concept itself — no
  implementation exists to adopt, and per-variant tool
  descriptions would in any case collide with §3's
  no-capability-branching rule until a §8 trial-and-compare
  said otherwise.
- **Drift:** none.
- **Volume:** proposal + examples only. Re-check at the next
  family review; the trigger to revisit is any implementation
  leaving "Planned".
