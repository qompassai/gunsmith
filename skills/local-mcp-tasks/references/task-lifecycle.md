# Task lifecycle in depth (SEP-2663, Stable 2026-07-28)

Detail behind §2 of the body. Source: the primary-source review
of `modelcontextprotocol/ext-tasks` recorded in the Apps skill's
`references/primary-sources.md` §6 (spec
`specification/2026-07-28/tasks.md`, 911 lines; schema 350 lines
per revision; TS package `@modelcontextprotocol/ext-tasks`).
Re-derived estate wording; protocol identifiers, method names,
and field names are facts, not expression.

## Negotiation

- The extension id is `io.modelcontextprotocol/tasks`.
- Eligibility is declared by the client **on the request**. The
  server then decides, per request, whether that call runs as a
  task. There is no session-wide task mode to drift into.
- A server MUST NOT return `CreateTaskResult` to a client that
  did not declare the extension on that request.
- When the server cannot serve the request without the client
  capability, the refusal is `-32021` (Missing Required Client
  Capability) — the extension's own error code, from its
  error-handling chapter. Do not reuse a baseline code.

## The augmented call

- `tools/call` is currently the ONLY task-eligible method.
- A task-shaped response is a `CreateTaskResult` with
  `resultType: "task"` in place of the ordinary tool result.
  The polymorphic result type is the wire change; the tool's
  eventual result payload is unchanged in kind.

## Lifecycle methods and notifications

- `tasks/get` — read current state (status, plus the terminal
  result once reached). Must be sufficient on its own to
  reconstruct full state at any moment.
- `tasks/update` — client-to-server update; this is the channel
  the multi-round-trip input (MRTR) composition uses when a
  task pauses in `input_required`.
- `tasks/cancel` — request cancellation; a cooperative terminal
  transition to `cancelled`, not a transport disconnect.
- Status notifications — pushed on transitions so a listening
  client need not wait for its next poll; an enhancement over
  `tasks/get`, never a replacement for it.

## Statuses

Exactly five: `working`, `input_required`, `completed`,
`failed`, `cancelled`. The last three are terminal. A task that
reaches a terminal status stays readable until its TTL expires
— the client may be polling slowly, and the result must still
be there when it arrives.

## TTL and polling

- `ttlMs` — the server's retention bound for the task, stated
  at creation. Past it, the handle is gone and polling it is a
  typed refusal.
- `pollIntervalMs` — the server's stated polling cadence.
  Clients poll no faster; servers size retention knowing the
  cadence they published.

## HTTP routing headers

The spec's error/routing chapter defines HTTP routing headers
for task requests. Estate servers are stdio and era-guarded
today, so this binds no current build; the first HTTP-serving
Tasks lane implements it and names it in its record (the
conformance scenario `tasks-request-headers` is the mapping
point).

## Composition notes

- The completed task's result is the same tool result the
  synchronous call returns — Apps links, text payloads, and
  error shapes unchanged.
- Request-state removal (conformance:
  `tasks-request-state-removal`) is part of the discipline: when
  a task ends or its request context is withdrawn, the server
  does not retain per-request state beyond the task's own TTL.
