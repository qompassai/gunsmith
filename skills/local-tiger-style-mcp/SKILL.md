---
name: local-tiger-style-mcp
description: "Write or review MCP servers and tools in the Owner's Tiger Style: safety-first MCP standard with bounded tool surfaces, complete schemas, annotations from birth, and explicit error, timeout, and security contracts. Use when writing, regenerating, refactoring, or reviewing MCP servers — tool counts, tool schemas, annotations, error contracts — for any estate MCP (ardor, atelier, bloch, broadside, eigenstyle, fathom, lovense, lumen, lupin, neemu, periscope, phaedrus, phlow, seahawk, slipway, theodolite, torogao, torori). Trigger keywords: MCP, Model Context Protocol, tools/list, inputSchema, outputSchema, tool annotations, readOnlyHint, MCP Inspector, trigger-scoped loading, EFLO. See references/TIGER_STYLE_MCP.md for the full guide."
metadata:
  evidence:
    strength: independent
    supporting-families: 2
    maturity: corroborated
  content_label: sfw
---

# Tiger Style MCP

## Purpose

Apply the Owner's Tiger Style standard to Model Context Protocol servers
and tools. Priority order, always: **Safety > Performance > Developer
Experience.** The full guide lives in
[references/TIGER_STYLE_MCP.md](references/TIGER_STYLE_MCP.md); this
file is the operational core. When the two disagree, the full guide
wins.

**Normative language.** **MUST** and **MUST NOT** are release-blocking.
**SHOULD** is the default; a departure needs a written reason in the
server's program document. **MAY** names an allowed option. A feature
optional under MCP can still be mandatory here. These rules apply to
every new estate server and tool, every material change to an existing
tool surface, and the release gate at which a surface is called
conforming; they do not retroactively make an existing server
conforming.

**Companion skill.** This skill states the build rules. The gate
mechanics — live probe, strict schema validation, declared-versus-live
drift diff, declared-versus-detected access comparison — live in
`local-mcp-contract-testing`; run that gate, don't re-derive it here.

**Corpus generation.** Tools and pipes that write asset records
carry a second codified layer — the D-865 metadata stamp, lane
refusals, genesis pinning, the flash gate, keeper chains, OPST
lesson context, and the modern-era probe shape — in
[references/CORPUS-GENERATION.md](references/CORPUS-GENERATION.md).
Read it before building or reviewing anything that produces
assets.

**Normative basis (current).** The estate's standing build standard is
**rmcp** as the fleet implementation for Rust MCPs, serving the
**modern era ONLY (protocol version 2026-07-28)** — dual-era/legacy
support is dropped fleet-wide (Owner ruled 2026-10-27, D-113;
MEMORY.md). New estate MCPs are built on rmcp against the modern era;
the MCP specification 2025-06-18 text cited in the guide's Evidence
section remains as history of where the rules were first read, not as
the standing basis.

**Client-shape rule.** Do not design for a terminal UI as though it
were the protocol. MCP mandates no user interaction model and tools
are model-controlled; build the contract so any conforming client —
desktop, IDE, web, embedded, headless — can present and call it.

## Workflow

1. **Fix the domain first.** Name the server's one coherent domain in
   its program document before writing a tool. A capability that is a
   workflow or playbook and needs no server state, enforcement,
   daemon, or multi-client reach is a skill, not a tool.
2. **Budget the surface.** Count planned tools against the 25-tool
   soft budget (Rule 1) and the ~40-tool session ceiling for the
   surfaces it will realistically be co-loaded with (Rule 2).
3. **Draft schemas before implementations.** Every tool gets a full
   object `inputSchema` with an explicit `properties` key (Rule 3)
   and behaviour annotations (Rule 5) in the same first commit as the
   tool itself.
4. **Bound the behaviour.** Pagination and result caps (Rule 4),
   per-tool timeout behaviour, and the error split between execution
   failure and protocol failure (Rule 6) are part of the tool's
   contract, written before the happy path is tuned.
5. **Group for scoping.** Record the role-shaped tool groupings in
   the program document so trigger-scoped loading can select them
   (Rule 8).
6. **Gate the release.** Run the contract-testing gate against the
   client-tolerance matrix (Rule 7) and write the per-release EFLO
   record from that evidence (Rule 9). A release is not gated until
   the Review Checklist below passes from live evidence.

## The Nine Rules — Enforceable Checks

### Rule 1 — One server, one domain; ≤25-tool soft budget

One coherent domain per server; a tool from a second domain means a
split server or no tool. **25 tools is the soft per-server budget** —
an estate design budget, not an MCP limit (the specification sets no
numeric cap). Exceeding 25 requires a written reason in the program
document *before* the release is gated; fathom at 25 is the proven
edge of the envelope.

*Combination-matrix exception path.* This budget governs one server's
surface, not a research programme's scope. A school-style combination
matrix, conformance battery, or other deliberate multi-server study
may exceed session budgets as a *measured experiment*; the excess is
recorded as the experiment's design, never shipped as a default
session surface.

**Verify:** count the live `tools/list` (from the contract-gate diff,
not a model's reading) and compare with the program document's stated
domain, count, and any >25 justification.

*Metadata budget (added 2026-10-23).* Tool count is a proxy; the real
cost is tokens. Measured on the official SDKs (Varshney,
arXiv:2610.30151): a model reading a counterpart's capability
inventory pays **24–107 tokens per capability**, so a 200-capability
counterpart spends ~11% of a 200k context window before any task
text. A server inside the 25-tool budget therefore also keeps its
full served `tools/list` payload — names, descriptions, and schemas
as served — at **≤2,500 tokens** (~1.25% of a 200k window), measured
from the served payload, not estimated. Over-budget payloads are
fixed by tightening descriptions/schemas or splitting the server.
Record the measured number in the server's EFLO record (Rule 9) and
in the conformance loop's handshake report.

### Rule 2 — Design the session surface; ~40-tool planning ceiling

Design for the naive client: several servers loaded at once, every
definition resident on every turn, no deferred loading or tool
search. Plan multi-server sessions at **roughly 40 simultaneously
loaded tools** even though no protocol rule imposes it. Names and
descriptions are written for a crowd: follow the server's prefix
convention, keep verb and object visible in the name, and write each
description to separate the tool from its nearest neighbours.

**Verify:** sum the tool counts of the surfaces a realistic session
loads together and check the total against ~40; read the combined
name list for collisions or near-duplicates a model could confuse.

### Rule 3 — Every schema is a compatibility surface; `properties` always

Every tool publishes a JSON Schema object `inputSchema` with
`type: "object"` and an **explicit `properties` key** — `"properties":
{}` for a no-argument tool. Absent is never acceptable. This is the
estate's known defect class **D1**: in the 2026-10-20 night
validation, lumen's `style_list` omitted `properties`, rose rejected
the schema, and the *entire request* failed before selection or
execution. Fix the generator, not just the emitted field. Prefer the
simplest schema that validates; where a type union is genuinely
necessary, record the Inspector portability warning and its
disposition at the gate. Publish `outputSchema` where the result
shape is stable and consumed — and then enforce and test it; never
publish a decorative schema. Keep descriptions lean: what the tool
does, material side effects, caller-relevant distinctions.

**Verify:** strict schema validation over the live surface passes;
inspect every `inputSchema` for the `properties` key (zero misses);
portability warnings each carry a recorded disposition.

### Rule 4 — Bound every list and every result

Paginate every list that can grow — protocol pagination for
`tools/list`, an explicit bounded page or cursor contract for
list-shaped results. Declare `listChanged` only when the server
actually emits tool-list change notifications. Put default and
maximum result sizes in the schema, description, or program
document. Never truncate silently: a partial result says it is
partial and how to continue. Counts, totals, and enumeration
summaries are computed by deterministic server code — never by asking
the calling model to count a returned list (three of six estate
models missed an exact count over a 16-item list; code has no such
variance).

**Verify:** exercise a list past one page and confirm the contract;
read the code path behind every reported count and confirm it is
computed from server data.

### Rule 5 — Annotate every tool from birth

Every tool declares the applicable `readOnlyHint`, `destructiveHint`,
and `idempotentHint` in its first release — annotations are optional
under MCP and mandatory here, with no ship-now-annotate-later.
Annotations are declarations, not enforcement: the server still
enforces authorization and access control itself, and a read-only
declaration never substitutes for a read-only implementation path.
Declared access must match detected access in both directions: a
writing tool declared read-only is a critical failure; a read-only
tool declared as writing still teaches callers the wrong safety
model. (The 2026-10-20 Inspector sweep: fathom, twilight, vongola
annotated everything; lupin, phaedrus, phlow, periscope, lumen none.
New builds do not inherit that gap.)

**Verify:** the live `tools/list` shows annotations on 100% of tools,
and the contract gate's declared-versus-detected access comparison is
clean.

### Rule 6 — Explicit errors, timeouts, and security posture

Execution failure and protocol failure are different categories: a
failed execution of a valid call returns a tool result with
`isError`; protocol errors are reserved for protocol faults. Ordinary
downstream failure, unavailable state, or a rejected operation is
never dressed up as a malformed-protocol event. Every tool documents
its timeout behaviour: what is bounded, what the caller sees when the
bound is exceeded, and whether cancellation or partial results are
supported — no nominally quick tool may wait without limit. The
server implements the specification's security duties itself:
validate all inputs, enforce access controls, rate-limit as the
operation warrants, sanitize outputs. None of that is delegated to
client confirmation, model judgement, or transport obscurity.

**Verify:** fault-injection probes return `isError` results (not
protocol errors) for execution failures; the per-tool timeout
contract is written down; input validation, access control, rate
limiting, and output sanitization are present in the server's own
code paths. Credentials never ride in URLs: no credential, token, or
signed-URL material in a server URL's path segments, userinfo, or
query parameters, in any config file, server definition, or example
— URLs surface in frontend events, message histories, and logs
(CVE-2026-142788 is the pattern of record). Credentials travel by
header or by the registered connection's credential flow, and config
files reference them by environment variable or surrogate, never by
value.

**Verify (credentials-in-URL):** a shape census over the server's
config surfaces finds no credential-shaped segment, userinfo, or
query parameter in any URL; planted-control URLs carrying each shape
are caught by the same census.

### Rule 7 — Prove client tolerance; never assume it

Gate every release against the **estate client matrix: the official
MCP Inspector, rose, and phlow**, via the contract-testing skill —
live probe, strict schema validation, declared-versus-live diff,
declared-versus-detected access. Assume clients differ in tolerance:
never depend on a client repairing a malformed schema, accepting a
non-preferred shape, or promoting fenced JSON in message content
into a structured tool call (the estate has observed that exact
failure). Record the matrix result *per release*; a pass on one path
is evidence about that path only, and a path not run is named as not
run.

**Verify:** the release record carries an Inspector / rose / phlow
result for this release — or names the path not run.

### Rule 8 — Build ready for trigger-scoped loading

Organize tools into coherent role-shaped groupings and document them
in the program document — the work each group serves and its tools —
so a grouping is loadable without dragging in unrelated surface.
Keep tool identity (server identity, name, advertised schema shape)
stable enough to scope: a silent schema change is drift, surfaced
through the contract gate before scoped manifests or client configs
are expected to track it. Loading is not permission: trigger-scoped
loading decides what a session *holds*; phlowgard and the existing
permission decisions still decide what may be *called*, and remain
final.

**Verify:** the program document lists the groupings; the contract
gate shows no unrecorded schema drift since the last gated release.

### Rule 9 — Build the record the Elson S. Floyd Standard presents

Build EFLO evidence as part of the tool surface: for every release,
preserve tool names, schemas, declared access, negotiated protocol
era(s), conformance result, and the basis of each claim. Grades
attach to *releases*, never to a server in the abstract, and the
basis is stated — `live-probed`, `source-read`, or `declared-only` —
with the claim kept inside that basis. A server built under Rules
1–8 is presentable under EFLO without renaming tools, inventing
access declarations, estimating a tool count, or upgrading a basis
after the fact; if presentation needs rework, the missing build
evidence is the defect.

**Verify:** populate the release's EFLO record from the gate
evidence alone; any field that requires memory, estimation, or a
basis upgrade fails the check.

## Output Contract

An MCP surface built or reviewed under this skill must: state its
single domain and tool count in the program document; stay within
the 25-tool soft budget or carry a written exception (Rule 1) and a
session plan within the ~40-tool ceiling (Rule 2); publish complete
`inputSchema`s with explicit `properties` on every tool (Rule 3);
bound every list and result with counts from deterministic code
(Rule 4); annotate every tool from its first release, with declared
access matching detected access (Rule 5); return honest `isError`
execution failures under documented timeouts, with server-side
input validation, access control, rate limiting, and output
sanitization (Rule 6); carry a per-release Inspector + rose + phlow
matrix record (Rule 7); document role-shaped groupings ready for
trigger-scoped loading (Rule 8); and ship an EFLO evidence record
whose every claim stays inside its stated basis (Rule 9).

## Review Checklist

- [ ] Rust estate server built on rmcp and serving the modern era only
      (2026-07-28); no dual-era/legacy surface (D-113).
- [ ] Program document states the single domain, tool count,
      role-shaped groupings, and any written reason for exceeding 25
      tools.
- [ ] Live `tools/list` matches the declared surface; names and
      counts come from the contract-gate diff, not a model's reading.
- [ ] Strict schema validation passes; every `inputSchema` carries an
      explicit `properties` key; portability warnings have recorded
      dispositions.
- [ ] Every tool carries behaviour annotations, and declared access
      matches detected access.
- [ ] List growth, result bounds, timeout behaviour, input
      validation, access control, rate limiting, and output
      sanitization are explicit.
- [ ] Inspector, rose, and phlow matrix results are recorded for this
      release, including any path not run.
- [ ] The EFLO record populates from the release evidence without
      upgrading its stated basis.
