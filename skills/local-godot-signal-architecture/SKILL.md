---
name: local-godot-signal-architecture
description: >-
  Typed-event discipline for Godot-shaped systems and for the estate's
  shared event-graph work (G5): signals travel up, calls travel down,
  events are past-tense facts, buses are scoped by reach, one-shot and
  deferred connections are explicit, and dynamic connections are always
  disconnected. Use when reading decompiled GDScript event flow,
  designing an event schema for ardor/torogao/lumen, or reviewing a
  signal-heavy scene. Trigger keywords: signal up call down, typed
  signal, event bus, CONNECT_ONE_SHOT, CONNECT_DEFERRED, ghost
  connection, Callable bind unbind.
license: Apache-2.0
metadata:
  origin_lane: skills-adaptation-20261216/tranche2-godot
  content_label: sfw
---

# Godot Signal Architecture — typed events, estate form

## Source

Adapted in the estate's own words from the `godot-signal-architecture`
skill in the primo Godot skills pack (`/home/phaedrus/.godot/skills` on
primo, a primo path), reviewed in hatch
`~/workspace/godot-skills-review-20261216/` (CENSUS.md, verdict
ADAPT-AS-SKILL, rank (b)4 — design input for the G5 maker-engine
event-graph semantics). Licence: none found anywhere in the source
pack; treated as most permissive under the estate NO-LICENCE standard
(Owner ruling 2026-12-16); the terms ledger records "licence: none
found". Mechanisms only; no source prose or code copied.

## Purpose

Most decompiled Godot game logic is event flow: who emits, who
listens, in what order, with what lifetime. The same discipline is
what the estate's G5 event-graph schema has to capture. One vocabulary
serves both: read a studied project with it, and author estate events
with it.

## Operating rules

- **Direction is the architecture.** Children report facts upward by
  emitting; parents and orchestrators issue commands downward by
  calling. An upward call or a downward "signal" is a design smell in
  a studied project and a defect in estate work.
- **Events are past-tense facts, commands are imperative verbs.**
  `health_changed`, `died`, `item_collected` are events;
  `take_damage`, `kill` are commands. A schema that mixes the two
  cannot be replayed or logged honestly.
- **Type every payload.** An untyped event forces every listener to
  guess. Signal arguments carry declared types; where decompiled code
  emits untyped dictionaries, the census records the observed keys as
  evidence, not as a schema.
- **Scope the bus by reach.** Local wiring for scene-internal flow; a
  shared bus only for genuinely cross-scene facts (run started, save
  requested). A global bus used for local data destroys traceability
  — in RE reading it is also a finding: it marks where the original
  authors lost the thread.
- **One-shot and deferred are different promises.** One-shot: fire
  once, then the connection removes itself. Deferred: run at a safe
  point after the current physics/callback step. Record which one a
  connection uses; substituting one for the other changes ordering.
- **Dynamic connections carry a disconnection duty.** Anything
  connected at runtime to a target that can change (a tracked enemy,
  a focused item) must be disconnected when the target changes or the
  owner leaves the tree. A connection outliving its target is a ghost
  connection and a crash class.
- **Extra context rides the binding, not globals.** Attaching fixed
  context to a callback (the `bind` pattern) and dropping unneeded
  arguments (the `unbind` pattern) keep listener signatures honest;
  reaching for shared mutable state instead is a defect.
- **No cycles.** Two objects signalling each other directly is a loop
  waiting for a re-entrancy bug. Break it with a mediator — parent,
  orchestrator, or bus — and name the mediator in the schema.
- **Events are not a data bus.** High-frequency streams (per-frame
  positions, per-particle updates) travel as shared state read on
  demand, never as events. An event per frame per entity is a
  performance and legibility failure in either engine.
- **Emit before self-destruction.** An emitter that frees itself in
  the same breath as emitting can strand its listeners; the event
  goes out first, teardown follows.

## G5 schema notes (estate)

For each event in a schema record: name (past tense), payload types,
emitter role, listener roles, connection kind (static / one-shot /
deferred / dynamic-with-disconnect), bus scope (local / shared), and
the mediator if the flow is not parent–child. That record is exactly
what a decompiled project's event census should produce.

## Review checklist

- [ ] Every flow classified event-up or command-down; no upward calls.
- [ ] Payloads typed, or observed keys recorded as census evidence.
- [ ] Bus scope named per event; no local data on a shared bus.
- [ ] One-shot vs deferred recorded per connection.
- [ ] Every dynamic connection names its disconnection point.
- [ ] No direct signal cycles; mediators named.
- [ ] No per-frame event streams.
