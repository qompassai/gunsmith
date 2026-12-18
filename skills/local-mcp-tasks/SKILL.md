---
name: local-mcp-tasks
description: >-
  Author MCP Tasks surfaces (the io.modelcontextprotocol/tasks
  extension, SEP-2663, Stable 2026-07-28) on estate MCP servers:
  task-augmented tools/call returning CreateTaskResult with
  resultType "task", server-sole-decider negotiation, the -32021
  missing-capability refusal, the five-state lifecycle driven by
  tasks/get, tasks/update and tasks/cancel, ttlMs and
  pollIntervalMs discipline, and status notifications. Conversion
  of an existing synchronous call to task-shape is never a
  default: it requires the standing rule's recorded
  trial-and-compare on the same workload first. Use when adding,
  reviewing, or ruling fit for a Tasks surface on any fleet MCP
  server, or when a call's duration or approval-wait shape is
  being considered for task conversion. Trigger keywords: MCP
  Tasks, SEP-2663, io.modelcontextprotocol/tasks, CreateTaskResult,
  task-augmented, tasks/get, long-running tool call.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# MCP Tasks — the estate authoring discipline (SEP-2663)

One job: every task-shaped surface in this estate is built the
same way — a task is an augmentation of an ordinary `tools/call`,
decided by the server per request, visible only to clients that
declared the extension on that request, and driven through one
five-state lifecycle — and no existing synchronous call is
converted to task-shape without the recorded trial-and-compare
of §6 first.

**Fleet state (corrected 2026-12-12, MCP Tasks wiring lane;
record: `~/workspace/mcp-tasks-wiring-20261212/RECORD.md`).**
The paragraph this replaces claimed no estate server was
task-shaped; a firsthand census disproved it. Task-shaped and
advertised: **fathom** (37 extraction-class tools; no approval
hold — its policy engine gates before any task exists),
**phlow** (`flow_run`; operator-approval hold via
`input_required`), **ardor** (localization jobs; the fleet's
one DURABLE store), **netorare** (finetune-class tools). The
wannier template (rmcp/mcp-app-repo cell) ships the mechanism
wired over rmcp 3.8.0's native `TaskManager` with a
no-augmentation shipped policy and the two-shape comparison
harness as gate tooling. One fleet-wide defect was found and
cured the same day: all four hand-rolled stores minted
sequential task ids, contrary to SEP-2663's unguessable-id
requirement; ids are now `task-` + 128-bit random hex
everywhere. Torogao's named heavy tools are fit but unwired
(blocked on its MCP-features landing); model-gate/gguf-radar
have no MCP server (CLIs) — no-fit; bunker is last (HTTP).

Sources of record: the primary-source review of
`modelcontextprotocol/ext-tasks` in the sibling Apps skill
(`~/workspace/custom-skills/local-mcp-apps/references/primary-sources.md`
§6) — SEP-2663, Stable schema/spec revision 2026-07-28,
`specification/2026-07-28/tasks.md` (911 lines), the 350-line
schema per revision, and the TypeScript package
`@modelcontextprotocol/ext-tasks` (requester/receiver halves,
read for shape only; the estate is Rust/rmcp). Licence:
Apache-2.0; this skill's text is re-derived into estate wording,
never copied, except for protocol identifiers, method names,
and field names (facts, not expression). Where this skill and
the Stable spec ever disagree, the spec governs and the
disagreement is named, not silently resolved.

## References index

Load this body first; open references on demand.

- `references/task-lifecycle.md` — the lifecycle in depth: the
  negotiation sequence, the `CreateTaskResult` shape, each of
  `tasks/get` / `tasks/update` / `tasks/cancel` and the status
  notifications, the five statuses and their transitions, the
  TTL/poll discipline, and the error-handling chapter's estate
  reading (including `-32021` and the HTTP routing headers).
- `references/conformance-tasks.md` — the acceptance mapping in
  depth: the TEN dedicated conformance scenarios named one by
  one, what each asserts, their `not_scored` status under
  SEP-1730, and the estate proof that substitutes until a suite
  run against a task-shaped estate server exists.

## 1. The fit test — when a call is task-shaped

A call is a Tasks candidate when **all** of these hold:

1. The work is **long or waiting-shaped**: its duration is
   dominated by computation the client cannot usefully block
   on, or by an external wait (a human approval, a queue, a
   remote job) — the call-now / fetch-later shape.
2. The result is **the same tool result** when it arrives: a
   task changes the call's lifecycle, never its payload
   semantics. A design whose task result differs in kind from
   the synchronous result is a different tool, not a task.
3. **Polling is acceptable to the caller class**: the client
   can hold a task handle and poll `tasks/get` (or consume
   status notifications) at the server's `pollIntervalMs`.

**No-fit ruling:** a call that completes in interactive time, or
whose caller cannot poll, stays synchronous. Task-shaping it
buys a lifecycle, three methods, and a TTL discipline to return
the same answer slower. Record the no-fit verdict with its
reason in the server's record (§7); a no-fit ruling is a
result, not an omission.

**Conversion is not fit.** A call that is synchronous today and
passes this test is a *candidate for a §6 trial-and-compare*,
not a conversion. New task-shaped calls are additive; existing
calls convert only through §6.

## 2. The pattern, step by step

1. **Advertise the extension.** The server declares
   `io.modelcontextprotocol/tasks` support; the client declares
   the extension **on the request** it wants task-eligible.
   Negotiation is per-request, not per-session: the same client
   may task one call and not the next. Modern-era-only: the
   fleet is modern-era-only (D-113, protocol 2026-07-28); never
   implement a pre-2026 negotiation shape.
2. **The server is the sole decider, per request.** A
   task-augmented `tools/call` (currently the ONLY task-eligible
   method) either returns the ordinary tool result or returns a
   `CreateTaskResult` with `resultType: "task"`. The client
   requests eligibility; it never demands a task.
3. **Never leak task-shape to a non-declaring client.** A server
   MUST NOT return `CreateTaskResult` to a client that did not
   declare the extension on that request. This is the Tasks form
   of the family's structural degradation rule (§3): the
   unnegotiated path is the complete synchronous answer, exactly
   as before the extension existed.
4. **Refuse honestly when the capability is required.** When a
   server cannot serve a request without the client capability
   (the request genuinely cannot complete synchronously), it
   answers `-32021` (Missing Required Client Capability) rather
   than silently degrading or inventing a local error code.
   `-32021` is the extension's own code; do not substitute the
   baseline invalid-params code for it.
5. **Drive the lifecycle through the dedicated methods.**
   `tasks/get` reads state, `tasks/update` carries
   client-to-server updates (including multi-round-trip input,
   the MRTR composition), `tasks/cancel` requests cancellation.
   Statuses are exactly: `working`, `input_required`,
   `completed`, `failed`, `cancelled`. No estate-coined status
   values; a state that does not fit the five is a design error,
   not a sixth status.
6. **Carry the TTL/poll discipline on every task.** Each task
   states `ttlMs` (how long the server retains it) and
   `pollIntervalMs` (how often the client may poll). A task
   without a retention bound is an unbounded server-side state
   leak; a poll interval the server does not state invites
   client-chosen hammering. Both fields are part of the task
   from creation, not added when they become a problem.
7. **Emit status notifications** on transitions, so a listening
   client learns of `input_required` / terminal states without
   waiting for its next poll. Notifications are an enhancement
   over polling, never the only channel: `tasks/get` must be
   able to reconstruct full state at any moment (the same
   structural rule as the Apps bridge — the enhancement is never
   the only path to the data).
8. **Compose, don't collide.** Tasks compose with the sibling
   extensions: a task's RESULT, when it completes, is the same
   tool result the synchronous call returns — including an Apps
   link on the tool definition, unchanged. Nothing in Tasks
   changes a read-only surface, its CSP, or its degradation
   rule. HTTP transports additionally carry the spec's routing
   headers for task requests; estate servers are stdio today,
   so that part binds the first HTTP-serving lane, which names
   it in its record.

## 3. Structural degradation — the Tasks form

**A client that does not declare the extension on a request
receives the complete synchronous answer, byte-identical to the
answer it would have received before the server learned Tasks.**
The server never branches the *result* on negotiation; it
branches only the *lifecycle* (immediate result vs task handle),
and only for clients that opted in on that request. A design in
which data is reachable only through a task handle, or in which
the synchronous result shrinks once tasks exist, fails this
gate regardless of its other merits. (The one exception is
§2 step 4: a request that cannot be served synchronously at
all refuses with `-32021` — a typed refusal, not a degraded
answer, and the refusal itself is part of the §6 comparison's
failure-mode axis.)

## 4. Era-guard note

Modern-era-only estate servers sit behind an era guard that
answers non-forwarded methods itself (see the Apps skill §5 for
the guard's history). A Tasks build adds three methods plus
notifications to the surface: audit the guard's forward list
*first* — `tasks/get`, `tasks/update`, and `tasks/cancel` must
reach the handler, with the same shape-validation posture the
guard already applies to `tools/call`. Wholesale refusal of the
tasks methods is never the correct end state for a server that
advertises the extension, and an advertisement the guard makes
unreachable is a silent failure of exactly the class the Apps
pilot's guard fix cured.

## 5. Conformance acceptance

Under SEP-1730, protocol extensions are `not_scored` in the
frozen requirement sets, and Tasks is no exception: all ten of
its dedicated conformance scenarios sit `not_scored`/extension
in the 2026-07-28 requirement set, pending against the reference
fixture. `not_scored` does not mean unproven — it means the
estate proof substitutes, and the substitution is named.

A Tasks surface is done when **all** of these pass, with the
numbers recorded (§7):

1. **The ten dedicated conformance scenarios, named and mapped**
   (full mapping in `references/conformance-tasks.md`):
   `tasks-lifecycle`, `tasks-capability-negotiation`,
   `tasks-wire-fields`, `tasks-request-state-removal`,
   `tasks-mrtr-input`, `tasks-request-headers`,
   `tasks-dispatch-and-envelope`, `tasks-status-notifications`,
   `tasks-required-task-error`, `tasks-mrtr-composition`. The
   lane's record states, per scenario, whether it was run
   against the official harness (a separate harness act — the
   suite speaks HTTP to a URL endpoint; estate servers are
   stdio and era-guarded) or covered by the estate proof below,
   and never claims a suite run that did not happen.
2. **The estate two-shape protocol proof** — a scripted stdio
   client driving the real binary, in the Apps proof's shape:
   a *negotiated session* (declares the extension: the call
   returns `CreateTaskResult`, the lifecycle walks
   `working` → terminal through `tasks/get`, cancellation lands
   in `cancelled`, an `input_required` round-trip completes via
   `tasks/update`) and an *unnegotiated session* (withholds the
   extension: every result byte-identical to the pre-Tasks
   server, §3), plus the adversarial half — a task-required
   request from a non-declaring client draws `-32021`, and a
   task handle polled past its `ttlMs` is a typed refusal, not
   a hang or a leak.
3. **The server's full battery** green — or set-compared against
   a documented pre-existing failure baseline with the delta
   named — and clippy `-D warnings` clean, `cargo fmt --check`
   clean, where the server is Rust.

## 6. Standing rule — extension adoption is additive; conversion is trial-and-compare

(Owner discipline addendum, 2026-12-09 21:07 PT: "if it
makes sense to change tool calls to extensions/tasks/etc with
the mcp app please trial and compare first." This rule binds
the whole extensions-skill family, not only this skill; every
family skill carries it. **Converting a synchronous call to
task-shape is this rule's canonical worked example** — it is
the conversion the addendum's "tasks/etc" names first.)

- **Additive by default.** Adopting an extension (Tasks, Apps,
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
  round-trips** (wall time and message count for each shape —
  for Tasks this axis is where polling cost is counted honestly
  against blocked-call cost), **client-visible behaviour**
  (what a client that negotiates the extension sees vs one that
  does not — including the §3 degradation property), and
  **failure modes** (what each shape does on error, timeout,
  and disconnect; for Tasks this includes the `-32021`
  missing-capability path and task TTL / polling behaviour).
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

## 7. The per-server record shape

Every Tasks lane — fit or no-fit — lands one entry in its
commissioning record carrying:

- **Fit verdict** — FIT or NO-FIT, with the §1 reason either
  way.
- **Task-eligible calls** — the calls made task-eligible, and
  for each, whether it is new (additive) or a conversion (with
  the §6 comparison cited by name).
- **Base commit** and **branch** — in the server's primo mirror
  (local commits only; no pushes, no /opt refreshes — those are
  separate acts).
- **Gate numbers** — the §5 proof results and battery counts,
  the conformance mapping's per-scenario disposition, and the
  clippy/fmt verdicts, as run, on the machine they ran on.
- **Degradation proof** — the two-shape result: negotiated
  session's lifecycle checks passed, unnegotiated results
  byte-identical (the comparison actually performed, not
  asserted by design).
- The **template/skill state built from** — this skill and the
  family templates where they exist; a lane that predates them
  says so.
