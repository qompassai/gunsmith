---
name: local-mcp-extensions
description: >-
  The umbrella discipline for the MCP extension domains that do
  not stand alone as skills: Server Cards (SEP-2127,
  experimental), Events in poll mode, the ext-auth shapes
  (Enterprise-Managed Authorization and OAuth Client Credentials
  with JWT-assertion shape, Stable 2026-07-28; experimental DPoP
  and Workload Identity Federation), MCPB packaging (.mcpb zip +
  manifest.json, server.type "binary" for estate Rust servers),
  and the experimental vocabulary notes (trust/action annotations
  converging with verification.tool_classes, interceptors
  SEP-2624, variants SEP-2053 track-only). Carries the family
  standing rule (adoption additive; conversion only after a
  recorded trial-and-compare) and the family map across
  local-mcp-apps, local-mcp-tasks and local-mcp-skills. Use when
  a lane meets one of these domains or rules whether a domain
  graduates to its own skill. Trigger keywords: MCP extensions,
  Server Card, SEP-2127, MCPB, ext-auth, tool annotations,
  interceptors, variants, events poll mode.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# MCP Extensions — the umbrella discipline for the smaller domains

One job: the extension domains whose discipline does not stand
alone get one governed home — named, sourced, and bounded — so
no lane rediscovers them from scratch, mistakes a note for a
spec, or adopts an experimental shape because it was lying
around unlabelled. The domains that DO stand alone have their
own skills (Apps: `local-mcp-apps`; Tasks: `local-mcp-tasks`;
Skills over MCP: `local-mcp-skills`); this skill covers the
rest, each at the weight the evidence gives it.

**Why this shape (the family shape decision, 2026-12-09).** The
primary-source review measured each domain's content volume
firsthand. Tasks (911-line Stable spec, own negotiation,
polymorphic results, five-state lifecycle, dedicated methods
plus notifications, own error code, ten dedicated conformance
scenarios) and Skills (966-line spec plus machine schema plus
dedicated conformance scenarios, and a commissioned consumer —
the registry T2 serving build) each carry a discipline larger
than a reference section can hold, so each stands alone, as
Apps already did. Server Cards are one schema; MCPB is a
~500-line packaging manifest; the auth extensions are a
four-spec reference set whose builds are separate commissioned
lanes; the annotations/interceptors/variants material is
vocabulary- and tracking-size. Those five live here as
per-domain references. **Graduation rule:** a domain leaves
this umbrella for its own skill when a commissioned estate
build adopts its discipline (the auth shapes graduate when the
EMA / OAuth CC lanes build, on their records' evidence) — not
when its spec merely grows.

Sources of record: the primary-source review of the twelve
`modelcontextprotocol` repositories in the Apps skill
(`~/workspace/custom-skills/local-mcp-apps/references/primary-sources.md`,
lane B2, 2026-12-09, firsthand per-repo: licence / taken /
not-taken / drift / volume). Licences per domain are recorded
in each reference; this skill's text is re-derived into estate
wording, never copied, except for protocol identifiers, method
names, and field names (facts, not expression). Where this
skill and an upstream source ever disagree, the upstream source
governs and the disagreement is named, not silently resolved.

## References index

Load this body first; open references on demand.

- `references/server-cards.md` — Server Cards (SEP-2127,
  experimental): what a card carries, what it deliberately
  omits, why estate stdio servers are the case cards do not
  cover, and the note's boundary with the registry family's
  `server.json`.
- `references/events.md` — Events, poll-mode only: the estate
  posture that event-shaped information is pulled on the
  client's cadence, never pushed as a second channel, and what
  a future push proposal would have to prove under §4.
- `references/auth-shapes.md` — the ext-auth reference set:
  Enterprise-Managed Authorization and OAuth Client Credentials
  (Stable, 2026-07-28; the JWT-assertion shape), the
  experimental DPoP profile and Workload Identity Federation,
  the framing fact that core authorization lives in the base
  spec, and the disambiguation that `modelcontextprotocol/access`
  is not an auth source.
- `references/mcpb-packaging.md` — MCPB packaging: the `.mcpb`
  zip + `manifest.json` shape, `server.type: "binary"` for
  estate Rust servers, `mcpb init` / `mcpb pack`, and the rule
  that runtime-served surfaces are never bundle assets.
- `references/experimental-vocabulary.md` — the tracked
  vocabulary: trust-annotations and action-metadata
  (ex-SEP-1913 / SEP-2061) and their convergence with the
  registry RATINGS ruling's reserved
  `verification.tool_classes`; interceptors (SEP-2624) as
  phlowgard's neighbouring concept; variants (SEP-2053)
  track-only, with the trigger that reopens it.

## 1. The family map

| Domain | Home | Status of record |
|---|---|---|
| Apps (SEP-1865) | `local-mcp-apps` | Stable 2026-01-26; pilot landed |
| Tasks (SEP-2663) | `local-mcp-tasks` | Stable 2026-07-28; no estate build yet |
| Skills (SEP-2640) | `local-mcp-skills` | Final SEP, Beta stage; T2 build commissioned |
| Server Cards (SEP-2127) | here, reference | Experimental; note-size |
| Events (poll mode) | here, reference | Estate posture, not an adopted extension |
| Auth extensions | here, reference set | 2 Stable + 2 experimental; builds are separate lanes |
| MCPB packaging | here, reference | ~500-line manifest spec; packaging reference |
| Annotations vocabulary | here, note | Draft-skeleton extensions; convergence tracked |
| Interceptors (SEP-2624) | here, note | Experimental; vocabulary only |
| Variants (SEP-2053) | here, note | Track-only; no implementations exist |

Conformance is the family's shared acceptance discipline, not
a domain: the conformance repo's mapping method (name the
scored core scenarios a proof rides on; under SEP-1730
extensions are `not_scored` in the frozen requirement sets, so
each domain names the estate proof that substitutes) is applied
per skill — Apps §6, Tasks §5, Skills §5, and §3 below for the
domains homed here.

## 2. Shared estate disciplines (the whole family)

These bind every domain in this skill and are stated once here
rather than repeated per reference:

- **Modern-era-only.** The fleet serves the modern era only
  (D-113, protocol 2026-07-28). No domain here is implemented
  in a pre-2026 handshake or negotiation shape.
- **Structural graceful degradation.** An extension is layered
  beside the existing surface, never the only path to the data:
  a client that negotiates nothing receives the complete
  pre-extension behaviour. Each standalone skill states its own
  form (Apps §3, Tasks §3, Skills §3); a domain homed here
  inherits the rule unchanged.
- **Licence / re-derive posture.** Upstream text is re-derived
  into estate wording; only protocol identifiers, method names,
  and field names carry over. Each reference records its
  domain's licence as found (including the MIT → Apache-2.0
  transition licence where it applies).
- **Per-server record shape.** Any lane acting on a domain here
  lands the same record entry shape the family uses: fit
  verdict with reason, base commit and branch (primo mirror,
  local commits only), gate numbers as run on the machine they
  ran on, and the degradation evidence actually performed.
- **The standing rule (§4).** Adoption is additive; conversion
  is trial-and-compare. It is stated in full in every family
  skill, this one included.

## 3. Conformance posture for the domains homed here

None of the domains in this umbrella carries scored conformance
scenarios of its own in the frozen requirement sets — under
SEP-1730 extensions are `not_scored`, and these domains have
no dedicated scenario trees of the kind Tasks and Skills have.
**That is stated per domain, not glossed:** Server Cards, the
auth shapes, and MCPB each say so in their reference, and each
names the estate proof that substitutes — respectively: schema
validation of a produced card against the repo's generated
schema; the auth lanes' own protocol proofs when commissioned
(until then, no estate proof exists and none is claimed); and a
pack-and-load check that a produced `.mcpb` unpacks to the
manifest-declared shape. Events (poll mode) and the vocabulary
notes adopt nothing, so they have nothing to conformance-test;
their records say that too.

## 4. Standing rule — extension adoption is additive; conversion is trial-and-compare

(Owner discipline addendum, 2026-12-09 21:07 PT: "if it
makes sense to change tool calls to extensions/tasks/etc with
the mcp app please trial and compare first." This rule binds
the whole extensions-skill family, not only this skill; every
family skill carries it.)

- **Additive by default.** Adopting an extension (Apps, Tasks,
  Skills, or any domain homed here) ADDS a mechanism beside the
  existing one. An existing tool call, surface, or workflow
  keeps its current shape unless a conversion decision (below)
  replaces it.
- **Conversion requires a trial-and-compare, first.** Before
  any existing tool call is CONVERTED to an extension mechanism
  — a plain `tools/call` becoming a Task (`resultType: "task"`,
  SEP-2663), a text result becoming App-only, a synchronous
  flow becoming task-shaped, a poll loop becoming a pushed
  event channel — the two shapes are run on the SAME workload
  and compared on, at minimum: **correctness** (same result, or
  the difference named), **latency and round-trips** (wall time
  and message count for each shape), **client-visible
  behaviour** (what a client that negotiates the extension sees
  vs one that does not — including the §2 degradation
  property), and **failure modes** (what each shape does on
  error, timeout, and disconnect).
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
  table shape and the record says so.

## 5. What this skill is not

- Not a licence to adopt an experimental domain: every
  reference here states its domain's adoption state, and
  "tracked" means tracked — nothing in this skill implements,
  enables, or pre-approves the experimental shapes it names.
- Not the registry skill: Server Cards and `server.json`
  authoring belong to the registry family's lanes; this skill
  carries only the boundary note those lanes cite.
- Not a substitute for the standalone skills: where a lane's
  work is Apps, Tasks, or Skills, that skill governs; this
  umbrella governs only the domains in its table.
