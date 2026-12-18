---
name: local-mcp-tool-annotations
description: >-
  Profile and cure MCP tool annotations on estate MCP servers: the
  four hints (readOnlyHint, destructiveHint, idempotentHint,
  openWorldHint) with their spec meanings and defaults when omitted
  (readOnly false, destructive true, idempotent false, openWorld
  true — so an unannotated pure read presents as a destructive
  open-world write), deriving each tool's true profile from its
  handler (filesystem writes and overwrites, network reach,
  repeat-call effects), the fleet failure shapes (blanket write
  profiles marking deletes non-destructive, posture formulas whose
  idempotent rule degenerates, read-only tools that write), and the
  standing caveat that annotations are hints, never guarantees.
  Use when annotating MCP tools, auditing or curing a server's
  annotation profile, writing a capability doc's §3 table, or
  reviewing tools/list annotation output. Trigger keywords:
  annotate MCP tools, tool annotations, readOnlyHint,
  destructiveHint, idempotentHint, openWorldHint, ToolAnnotations,
  annotation profile, spec defaults.
license: Apache-2.0
metadata:
  evidence:
    strength: independent
    supporting-families: 3
    maturity: corroborated
  content_label: sfw
---

# MCP Tool Annotations — the profiling method

One job: every tool on an estate server carries all four annotation
hints, set explicitly, and each hint's value is **derived from what
the handler actually does** — never inherited from a blanket
profile, a naming guess, or a posture formula nobody checked
against the code.

## References index

Load this body first; open references on demand.

- `references/fleet-failure-shapes.md` — the failure catalogue from
  the 2026-12-11 fleet capability-doc rollout (~40 servers probed
  live): each failure shape with its named instances (bloch,
  slipway, torogao-session, fathom, blender-gate, duenna, pratique,
  tackle, spina, meister, and the no-annotation cohort). Read it
  when auditing a server — match the server against the catalogue
  before profiling tool by tool.

Sources of record: the capability-doc format spec §3
(`~/workspace/user/files/format-bulleted.md` — the four hints' spec
wording, defaults-when-omitted, and the hints-are-not-guarantees
caveat, each with its MCP schema citation) and the rollout record
(`~/workspace/mcp-capability-docs-rollout-20261211/RECORD.md`).
Spec citations: [MCP schema —
`ToolAnnotations`](https://modelcontextprotocol.io/specification/2026-07-28/schema)
and [MCP —
Tools](https://modelcontextprotocol.io/specification/2026-07-28/server/tools).
Companion skills: `local-tiger-style-mcp` Rule 5 states the
estate's annotate-from-birth mandate and the declared-vs-detected
gate; this skill owns the per-tool profiling method that produces
values satisfying it.

## The four hints — spec meanings and defaults

| Hint | Spec meaning | Default when omitted |
|---|---|---|
| `readOnlyHint` | If true, the tool does not modify its environment. | **false** |
| `destructiveHint` | If true, the tool may perform destructive updates to its environment; if false, the tool performs only additive updates. Meaningful only when `readOnlyHint` is false. | **true** |
| `idempotentHint` | If true, calling the tool repeatedly with the same arguments will have no additional effect on its environment. Meaningful only when `readOnlyHint` is false. | **false** |
| `openWorldHint` | If true, the tool may interact with an "open world" of external entities; if false, the tool's domain of interaction is closed. (The schema's own example: a web search tool's world is open; a memory tool's is not.) | **true** |

**The consequence that makes this skill necessary:** the defaults
are the worst-case reading. An unannotated tool presents as
readOnly **F** / destructive **T** / idempotent **F** / openWorld
**T** — a destructive, non-idempotent, open-world write. A server
that annotates nothing presents **every pure read it serves** as
exactly that, indistinguishable from its most dangerous write.
The 2026-12-11 rollout found this on server after server: lupin,
gunsmith, boudoir, netorare, qonfig, phaedrus, broadside,
theodolite, eigenstyle, and ardor (138 tools) carried no
annotations at all, so e.g. `broadside_status` (a pure read) was
indistinguishable from `broadside_deploy` (an `rsync --delete` to
the production target), and `config_parse` from `config_apply`
(which deletes directory trees and can execute shell entries).

**Standing caveat (the schema's own note):** all annotation
properties are *hints* — they are not guaranteed to faithfully
describe tool behaviour, and **clients should never make tool-use
decisions based on annotations received from untrusted servers**.
Annotations steer presentation, confirmation prompts, and
auto-approval heuristics in clients; they are never an enforcement
mechanism, and the server still enforces its own authorization
and access control regardless of what it declares.

## The profiling method — derive the profile from the handler

Profile **per tool, from the handler's code path** (or a live
probe where the behaviour is observable), answering four questions
in order. The tool's name, description, and family are leads, not
evidence: the rollout's worst defects were tools whose names and
descriptions said one thing and whose handlers did another.

### 1. readOnly — does any reachable path modify the environment?

Trace the handler and everything it calls for: filesystem writes
(creates, appends, atomic-replace writes), state mutation
(session state, caches that later calls observe, audit/receipt
appends), database/store inserts or updates, and outbound acts.
Any one of them → **F**. Traps the rollout caught:

- A "verify" that appends a receipt on every call — and whose
  failed-verify receipt marks a hash ineligible for signing — is
  a write (slipway_verify, annotated read-only: the fleet's most
  dangerous single misannotation, because a client auto-approving
  read-only tools waves a state-changing call through on a
  certification gate).
- A "classify" that stores its batch as session state is a write
  (duenna classify_batch).
- An "export" that atomically overwrites a project file is a
  write even though it "reads the scene" (blender-gate
  scene_spec_export).
- A read whose handler *also* appends a timestamped audit record
  has a pure verdict and an impure trail — the profile follows
  the trail (pratique's check tools).

A pure read over server-held state is **T** — and then set
destructive **F** / idempotent **T** (a repeat read has no
additional effect by construction), and decide openWorld on its
own evidence.

### 2. destructive (writes only) — additive, or does it delete/overwrite?

**T** if the tool may delete data or overwrite/replace existing
data: deletes, truncating or fixed-filename overwrites, replaces,
`--delete` syncs, tree removals. **F** only when every write is
additive: appends, inserts under fresh never-reused ids, creates
that refuse when the target exists. The spec's own contrast is
"deleting or overwriting data" vs additive-only updates. Traps:

- **Fixed output filenames are overwrites.** A transcode/codegen
  that `fs::write`s the same filenames under an outdir on every
  run is destructive (spina transcode; meister_emit re-emitting
  its own generated files), however pure its inputs are.
- **Refuses-to-overwrite is additive.** A keygen or enrol that
  refuses when the target exists performs only additive updates
  (ghost_dkim_keygen, recommended T→F): read the error path
  before ruling.
- **A repeat that refuses is information.** Destructive ruling
  and idempotent ruling are independent — see below.

### 3. idempotent (writes only) — does a repeat call with the same arguments have no additional effect?

**T** only when the repeat converges silently to the same state:
re-applying the same replacement and landing on the same record
(bloch editrecord_replace — creation stamp preserved, no error,
no additional effect). **F** when the repeat does anything more:

- registers/files a second artefact under a fresh id (bloch
  idea_register, memory_propose — a retry is a second entry);
- appends another record, receipt, or audit line;
- or **fails where the first call succeeded**. A repeat that
  returns a named refusal (`editrecord_not_found` on a second
  delete) is *not* idempotent under the spec wording — the
  refusal is information the caller must see, not a silent no-op
  (bloch editrecord_remove stays F).
- A mechanism can *earn* T: a server-side idempotency store keyed
  by caller-supplied keys makes repeat calls genuinely effect-free
  (tackle's 12 writes, mechanism-verified). The mechanism is the
  evidence; the claim without it is a guess.

### 4. openWorld — is the domain of interaction closed?

**F** when the tool interacts only with the server's own
configured, enumerable domain: its repos, stores, devices,
sessions, loaded pack. **T** when it may reach an open set of
external entities: arbitrary URLs, web search, remote hosts,
third-party APIs, fetching caller-supplied addresses (eigenstyle
ingest_sample can fetch an arbitrary URL — open). Borderline cases
are decided by reach, not by where the code runs: ache's arm path
is openWorld T because it makes wire contact with a device, while
its disarm path was justified the other way in its doc — record
the reasoning either way; the rollout accepted per-tool reasoned
splits and rejected only unreasoned blanket values.

## Profiles, helpers, and the blanket trap

Named profiles as code helpers are the estate's working shape —
bloch's `read()` = T/F/T/F and `write()` = F/F/F/F — and they are
also the fleet's most productive defect source. The rules:

1. **A blanket profile is a hypothesis per tool, not a verdict.**
   Every tool assigned a helper profile is individually checked
   against the four questions. bloch's blanket `write()` was
   right for five of seven writes — and wrong for the two that
   mattered most: editrecord_remove (deletes) and
   editrecord_replace (overwrites) both carried destructive F.
2. **When one tool breaks the profile, add the profile it needs**
   (bloch's cure: a third, destructive-write profile F/T/·/F) or
   a per-tool override. Never stretch the blanket to cover it.
3. **A formula is a blanket with better PR.** Posture formulas
   that compute hints from a tool's class/posture degenerate
   where a class is missing: torogao-session's formula, with no
   export posture in its registry, reduced its idempotent rule to
   always-T and annotated the server's one mutation path
   (session_apply_op) idempotent T + destructive F. Any computed
   profile is re-derived per tool by the method above before it
   ships; a formula whose rule cannot fire on this server's
   registry is a defect, not a default.
4. **Partial annotation is not half credit.** Setting only some
   hints leaves the rest at their defaults: lumen set
   readOnly+openWorld on 20 tools and nothing on 11 (only
   hf_dataset_upload carried the full correct set); tackle
   declared destructiveHint on only 3 of 12 writes, leaving 4
   additive writes inheriting default T; fathom never set
   idempotentHint on any of 272 tools. Set **all four, on every
   tool, explicitly** — "spec default" should never appear in a
   finished profile.
5. **Class-derived annotation inherits the class's blindness.**
   Deriving hints from a tool's declared class cannot express a
   tool that crosses classes (blender-gate: "reads the scene,
   writes a file" — its class derivation annotated a pure read as
   a write and a writing export as read-only, in the same server).
   The handler is the only source that sees both halves.

## Procedure (audit or cure)

1. Get the surface: live `tools/list` (or source-derived, labelled
   as such) with current annotations, defaults expanded — write
   "unset → default X", never just "unset".
2. For each tool, read the handler; answer the four questions in
   order, one justification sentence per tool citing the code
   behaviour (the capability-doc §3 table's shape: tool, four
   values, justification).
3. Match the server against `references/fleet-failure-shapes.md`
   before concluding — the shapes repeat.
4. Cure in code: explicit four-hint annotation per tool; helpers
   only where the per-tool check passed for every member.
5. Re-probe live and diff served annotations against the profiled
   table; run gunsmith/bespoke verify where the wave's discipline
   calls for it. Declared-vs-detected disagreement in either
   direction fails: a writing tool declared read-only is critical;
   a read declared as a write still teaches callers the wrong
   safety model (tiger-style Rule 5).
6. Record the counts and every changed value (old → new) in the
   server's capability doc §3 / lane record — a cure without the
   per-tool justifications is unverifiable later.
