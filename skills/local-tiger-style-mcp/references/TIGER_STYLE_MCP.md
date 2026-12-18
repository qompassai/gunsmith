# Tiger Style MCP — Full Guide

The estate's build rules for Model Context Protocol (MCP) servers and
tools. Graduated 2026-10-22 from the build-rules addendum ratified as
estate law (`~/workspace/tiger-style-mcp-20261021/RULES.md`, 2026-10-21);
the operational core is the parent skill's `SKILL.md`. This guide is
the full text and wins when the two disagree.

## Status and scope

**Purpose.** Set the estate's build rules for Model Context Protocol
(MCP) servers and tools. The protocol leaves tool count and client
presentation unusually open; these rules supply the missing discipline
from client economics, measured model behaviour, and the estate's own
conformance record.

**Status.** This guide is an addendum to the estate's Tiger Style
family and a build-side companion to the MCP contract-testing skill
(`~/workspace/custom-skills/local-mcp-contract-testing/SKILL.md`). It
applies to:

- every new estate MCP server and tool;
- every material change to an existing server's tool surface; and
- the release gate at which an existing server's surface is called
  conforming.

It does not retroactively make an existing server conforming. Existing
servers are measured at their gates against the same rules, with their
current state stated honestly.

**Normative language.** **MUST** and **MUST NOT** are release-blocking.
**SHOULD** is the default; a departure needs a written reason in the
server's program document. **MAY** names an allowed option. A protocol
feature that is optional under MCP can still be mandatory under this
addendum.

**Client-shape rule.** Do not design for a terminal user interface as
though it were the protocol. MCP does not mandate a specific user
interaction model, and tools are model-controlled. A TUI is one client
shape among desktop, IDE, web, embedded, and headless clients. Build
the server contract so any conforming client can present and call it.
[spec]

## Rule 1 — Keep one server to one domain

**Keep one server to one coherent domain.** If a proposed tool belongs
to a second domain, split the server or do not build the tool there.
If the capability is a workflow or playbook and does not need server
state, enforcement, a daemon, or multi-client reach, make it a skill
instead of widening a server.

**Use 25 tools as the soft per-server budget.** The number is an estate
design budget, not an MCP limit: the specification sets no numeric cap
on tools per server. Exceeding 25 requires a written reason in the
server's program document before the release is gated.

*Mechanism.* A domain boundary keeps names, descriptions, permissions,
and failure modes intelligible. It also keeps a server replaceable: one
server can be narrowed, omitted, or replaced without taking unrelated
work with it. Fathom, the estate's largest current server, sits at the
25-tool edge of the proven envelope; the rest run from 3 to 16 tools.
[spec] [estate]

## Rule 2 — Design the session surface, not just the server

**Design for the naive client.** Assume a client may load several
servers at once, expose every loaded definition to the model on every
turn, and provide no deferred loading or tool search. Use roughly 40
simultaneously loaded tools as the practical planning ceiling for a
multi-server session, even though neither the protocol nor every client
imposes that as a hard cap.

**Write names and descriptions for a crowd.** A tool name MUST remain
distinguishable when the whole estate surface is loaded. Follow the
server's established prefix convention where one exists, keep the verb
and object visible in the name, and write the description to separate
the tool from its nearest neighbours. Do not rely on the model's having
seen only this server's list.

*Mechanism.* Tool definitions are resident context in naive clients, and
selection quality is a property of the whole loaded set, not of one
server in isolation. Field measurements report that about 58 loaded
tools can consume about 55K tokens of definitions in naive clients and
that tool-selection accuracy degrades materially beyond roughly 30–50
simultaneously loaded tools. Client caps and mitigations vary and
change; the design therefore targets the unfavourable case rather than
one client's current behaviour. [field] [estate]

## Rule 3 — Treat every schema as a compatibility surface

**Publish a full object `inputSchema` for every tool.** The schema MUST
be a JSON Schema object with `type: "object"` and an explicit
`properties` key. A tool that takes no arguments uses
`"properties": {}`. Absent is never acceptable: a missing `properties`
key is a known estate defect class, not a harmless abbreviation.

**Keep descriptions lean.** State what the tool does, the material side
effects, and the distinctions a caller needs. Do not spend resident
context on tutorials, repeated caveats, or prose that belongs in the
program document.

**Prefer the simplest schema that validates.** Do not use a type union
where a simpler shape expresses the contract. Where a union is genuinely
necessary, record the Inspector portability warning and its disposition
at the release gate; do not wave the warning through merely because one
client accepted the schema.

**Publish `outputSchema` where the result shape is stable and another
program consumes it.** `outputSchema` is optional under MCP, but once
provided, structured results MUST conform to it. Do not publish a
decorative schema that the implementation does not enforce or test.

*Mechanism.* Schema shape is wire compatibility, not documentation
polish. In the 2026-10-20 estate validation, lumen's `style_list`
omitted `properties`; rose rejected the schema and the entire request
failed before selection or execution. Aligning the generator matters
for the same reason: fixing one emitted field while leaving the
generator free to omit it on the next no-argument tool only moves the
defect. [spec] [estate]

## Rule 4 — Bound every list and every result

**Paginate every list that can grow.** Use protocol pagination for
`tools/list`. For list-shaped tool results, expose an explicit bounded
page or cursor contract rather than returning an unbounded collection.
Where the changing list is the tool list itself, declare and honour
`listChanged` only when the server actually emits tool-list change
notifications.

**Put the cap in the contract.** State default and maximum result sizes
in the tool's schema, description, or program document, as appropriate
to the surface. Do not truncate silently: a partial result MUST say
that it is partial and how the caller continues.

**Return counts from deterministic code.** A server that reports a
count, total, or enumeration summary MUST compute it from its data. Do
not make the calling model count a long returned list and present that
count as server truth.

*Mechanism.* Bounded work is a server property, not a request for the
client to be careful. Pagination and explicit caps keep memory, context,
and latency proportional to the caller's request. The counting rule
comes from a measured failure class: three of six local models missed
an exact count over a real 16-item list, while deterministic code has
no such variance. [spec] [estate]

## Rule 5 — Annotate every tool from birth

**Attach behaviour annotations to every tool.** At minimum, declare the
applicable `readOnlyHint`, `destructiveHint`, and `idempotentHint`.
Annotations are optional under MCP; they are mandatory in estate
builds, including the first release. Do not ship an unannotated tool
and promise to add the declaration later.

**Treat annotations as declarations, not enforcement.** The server MUST
still enforce authorization and access control itself. A read-only
declaration never substitutes for a read-only implementation path.

**Make declared access match detected access.** The contract-testing
gate compares each tool's declared access with its observed behaviour.
A tool that writes while declaring read-only is a critical failure. A
tool that declares write access but behaves read-only is also a defect:
the caller is being taught the wrong safety model.

*Mechanism.* Annotations let clients and reviewers reason about risk
before a call. Their value disappears if they are decorative. The
estate's 2026-10-20 Inspector sweep found the current split exactly:
fathom, twilight, and vongola annotated every tool; lupin, phaedrus,
phlow, periscope, and lumen annotated none. New builds do not inherit
that gap. [spec] [estate]

## Rule 6 — Make errors, timeouts, and security behaviour explicit

**Separate execution failure from protocol failure.** Return a tool
result with `isError` for a failure in executing an otherwise valid
tool call. Reserve protocol errors for protocol faults. Do not encode
ordinary downstream failure, unavailable state, or a rejected operation
as a malformed-protocol event merely because it is convenient.

**Document timeout behaviour for every tool.** State what is bounded,
what the caller should expect when execution exceeds the bound, and
whether cancellation or partial results are supported. A server MUST
not leave a caller to discover that a nominally quick tool can wait
without limit.

**Implement the specification's server security duties.** A server MUST
validate all inputs, enforce access controls, rate-limit as appropriate
to the operation, and sanitize outputs. Do not delegate those duties to
client confirmation, model judgement, or the obscurity of a local
transport.

*Mechanism.* Callers can recover from an honest execution error; they
cannot build reliable behaviour on category confusion. Explicit timeout
and security contracts also keep the dangerous case visible: a tool
whose operation is bounded, authorized, and rate-limited by the server
remains bounded when a new or less careful client connects. [spec]
[estate]

## Rule 7 — Prove client tolerance; never assume it

**Gate a release against the estate client matrix.** Before a release is
called gated, prove the surface with the official MCP Inspector, rose,
and phlow paths used by the estate. Follow the contract-testing skill:
probe the live server, validate schemas strictly, diff the live surface
against the declaration, and compare declared with detected access.

**Assume clients differ in tolerance.** Do not assume a client will
repair a malformed schema, accept a non-preferred schema shape, or
promote fenced JSON in message content into a structured tool call. A
server conforms to the contract; it does not depend on one client's
recovery behaviour.

**Record the matrix result per release.** A pass against one client is
evidence about that client path, not a universal compatibility claim.
When a client path is not run, name it as not run.

*Mechanism.* The estate has both halves of the evidence. One missing
`properties` key denied an entire multi-tool request, while another
estate model produced correct calls as fenced JSON that a structured-
only path did not promote. Neither failure was a wrong-tool selection;
both were compatibility failures at the boundary. The matrix exists to
find that class before callers do. [estate]

## Rule 8 — Build tools ready for trigger-scoped loading

**Organize each server's tools into coherent role-shaped groupings.**
Document the groupings in the server's program document: the work each
group serves and the tools it contains. A grouping SHOULD be loadable
without dragging in unrelated parts of the server.

**Keep tool identity stable enough to scope.** Tool selection by a host
depends on server identity, tool name, and advertised schema shape.
Treat a silent schema change as drift, not as an invisible improvement:
surface it through the contract gate before scoped manifests or client
configurations are expected to track it.

**Do not confuse loading with permission.** Trigger-scoped loading
decides what surface a session should hold; it does not grant authority
to call a loaded tool. Existing permission and phlowgard decisions
remain separate and final.

*Mechanism.* Deferred or scoped loading is the structural answer to the
loaded-tool context and accuracy cliff: load the role's surface, not the
fleet's whole surface. It also contains fragility. Under the estate's
trigger-scoped doctrine, the lumen schema defect would have affected
sessions that opted into lumen rather than every session forwarding an
unrelated server's tools. Scoped readiness must therefore be designed
into the server's groupings before the host is asked to select them.
[field] [estate]

## Rule 9 — Build the record the Elson S. Floyd Standard presents

**Build EFLO evidence as part of the tool surface.** For every release,
preserve the tool names, schemas, declared access, negotiated protocol
era or eras, conformance result, and the basis on which each claim is
made. Do not reconstruct that record from memory when the public page
or registry entry is written.

**Attach grades to releases, never to a server in the abstract.** State
whether the evidence is `live-probed`, `source-read`, or
`declared-only`, and keep the claim inside that basis. A source-read
surface is not a live probe; a declared-only surface is not a runtime
assessment.

**Make the build and the presentation one contract.** A server built
under Rules 1–8 should be presentable under the Elson S. Floyd Standard
without renaming tools, inventing access declarations, estimating a
tool count, or upgrading its basis after the fact. If presentation
requires rework, treat the missing build evidence as the defect.

*Mechanism.* EFLO alignment prevents a familiar split: the engineering
artifact says one thing, the public record says a broader thing, and no
one can tell which release earned the claim. Per-release evidence and a
stated basis make drift visible instead of letting a public page become
the least accurate copy of the server. [estate]

## Release-gate summary

A release is not gated until the responsible gate can answer yes to
each item from live evidence:

1. The program document states the server's single domain, tool count,
   role-shaped groupings, and any written reason for exceeding 25 tools.
2. The live `tools/list` matches the declared surface; names and counts
   come from the diff, not from a model's reading.
3. Strict schema validation passes; every `inputSchema` carries an
   explicit `properties` key; portability warnings have dispositions.
4. Every tool carries behaviour annotations, and declared access matches
   detected access.
5. List growth, result bounds, timeout behaviour, input validation,
   access control, rate limiting, and output sanitization are explicit.
6. The Inspector, rose, and phlow matrix results are recorded for that
   release, including any path not run.
7. The EFLO record can be populated from the release evidence without
   upgrading its stated basis.

## Evidence

### [spec] — MCP specification, primary text

Source: MCP specification, 2025-06-18, server/tools; read firsthand
2026-10-21. **Historical basis, superseded as the standing standard:**
the estate's current normative basis is rmcp as the fleet
implementation standard for Rust MCPs, serving the modern era ONLY
(protocol version 2026-07-28), dual-era/legacy dropped fleet-wide
(Owner ruled 2026-10-27, D-113; MEMORY.md). The 2025-06-18 citation
remains here as the record of the text the rules were first read from.

- The specification sets no numeric cap on the number of tools a server
  may expose.
- `tools/list` supports pagination.
- The protocol does not mandate a specific user interaction model.
  Tools are model-controlled, and clients may expose them through any
  interface.
- A tool has a unique name, a description, and an `inputSchema` expressed
  as JSON Schema.
- `outputSchema` is optional; when a server provides one, structured
  results MUST conform to it.
- Tool annotations are optional under the specification. Rule 5 is an
  estate elevation of an optional protocol feature to a build
  requirement.
- The specification's security considerations require servers to
  validate inputs, apply access controls, rate-limit, and sanitize
  outputs. Clients should confirm sensitive operations and implement
  timeouts.

### [field] — secondary field reports

These are reports about particular clients, versions, integrations, or
measurements. They inform the design posture; they are not protocol
facts and MUST not be quoted as permanent client limits.

- Client landscape reports describe wide variation: historical Cursor
  versions were reported with a hard 40-tool total cap, relaxed in
  current versions through dynamic context discovery; Windsurf has been
  reported around 100 tools; Claude Desktop, VS Code, and Zed are
  described as context-bound without the same hard cap.
- Zapier's documentation states no limit per server or per session.
- One client integration, Rootly, documents `tools/list` pagination
  handling up to 1,000 tools.
- Field measurements report about 58 tools consuming about 55K tokens
  of definitions in naive clients.
- The same body of field work reports materially worse tool-selection
  accuracy beyond roughly 30–50 simultaneously loaded tools, with
  deferred loading or tool search improving both context use and
  selection behaviour.

### [estate] — estate primary records

- Estate MCP conformance census,
  `~/workspace/mcp-conformance-20261019/SERVERS.md`: current estate
  servers run from 3 to 25 tools. Fathom is largest at 25, followed by
  periscope at 16; phlow and lumen have 7 each in the cited census.
- Night validation, 2026-10-20,
  `~/workspace/night-20261020/VALIDATION/RESULTS.md`: 138 local-model
  runs over eight runnable servers produced zero wrong-tool selections,
  zero schema-invalid argument sets, and zero wrong argument values
  after the transport defect was accounted for. Error-cause reading was
  41/41.
- Night validation defects,
  `~/workspace/night-20261020/VALIDATION/DEFECTS.md`: D1 records the
  lumen `style_list` schema without `properties` and the whole-request
  failures it caused. D2 records rose's all-or-nothing parser-generation
  behaviour. The same records establish the counting failure class and
  route exact counts to deterministic code.
- MCP Inspector sweep, 2026-10-20,
  `~/workspace/mcp-inspector-20261020/INSPECTOR-REPORT.md`: fathom,
  twilight, and vongola annotated every tool; lupin, phaedrus, phlow,
  periscope, and lumen annotated none. No estate server in that sweep
  published an `outputSchema`. The sweep also recorded four type-union
  portability warnings across lumen and twilight.
- MCP contract-testing skill,
  `~/workspace/custom-skills/local-mcp-contract-testing/SKILL.md`: the
  release gate is a live probe, strict schema validation, a declared-
  versus-live drift diff, declared-versus-detected access comparison,
  and a per-release grade on a stated basis.
- Trigger-scoped design,
  `~/workspace/trigger-scoped-tools-20261021/DESIGN.md`: deterministic
  configuration decides what tools can load, the triggered skill
  decides what should load, and phlowgard still decides permission.
  The design records scoped loading as containment for malformed or
  irrelevant surfaces, not as a substitute for fixing a defective
  server or an intolerant client.
