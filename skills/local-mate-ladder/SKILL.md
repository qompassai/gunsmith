---
name: local-mate-ladder
description: >
  Govern the stepwise promotion of the MATE automation (primo focus
  registry + deterministic shadow scorer) toward a local-model digest that
  eventually owns the reading/watch role: stage gates D0-D4, the failure
  taxonomy F1-F5, promotion/demotion rules, and the remediation ladder
  (deterministic hooks first, then agent cards, then skills, retraining
  last). Use when assessing MATE shadow annotations, building or reviewing
  the local-model digest, responding to a mate-ladder-watch hook event,
  deciding a stage promotion/demotion, or routing a digest failure to its
  fix. Trigger keywords: MATE, shadow score, digest, graduation window,
  holder-inversion, stale break, focus registry.
license: Apache-2.0
compatibility: >
  Primo-side artifacts: ~/.claude/focus/ (registry, events.jsonl,
  shadow.jsonl, runs/, digest-state.json), ~/.local/bin/pax-shadow-score,
  systemd user units mate-shadow-score.{service,path,timer}. Sandbox-side:
  runtime hook mate-ladder-watch (~/hooks/scripts/mate-ladder-watch.sh).
  Spec: primo phlow inbox 2026-10-15-mate-local-model-digest-spec.md.
metadata:
    project: mate
    surface: primo-focus-registry
    content_label: sfw
allowed-tools: Read Edit Bash
---

# MATE Automation Ladder

## Purpose

Automation A (the MATE shadow scorer) starts deterministic and model-free.
A local model earns the reading role one stage at a time, only by not
failing, and loses it the moment it does. This skill is the ladder: stage
definitions, gates, failure classes, and the order in which failures are
fixed. Priority order: **safety of dispatch > quality of evidence >
convenience**. The digest is a reader, never an operator.

## Hard boundaries (no stage relaxes these)

- The file protocol (~/.claude/focus) is the only dispatch authority.
  The scorer and the digest never write to the registry, never gate a
  dispatch, and never graduate a MATE stage.
- Stage graduation (MATE Stage 2/3) is the Owner's call, informed by the
  ladder's evidence — never the model's, never automatic.
- A missing digest is a loud failure. A fabricated digest is the worst
  outcome this system can produce; the whole ladder exists to make it
  structurally impossible to ship one unnoticed.
- Fixture traffic (worker names starting with `test`) never counts as a
  real incident anywhere in this ladder.

## State of record (2026-12-01)

Supersedes the 2026-10-15 snapshot (37 events / 7 annotations), which
predated two growth epochs of the registry it described.

- **D0 is live.** Scorer automated: `mate-shadow-score.path` and
  `mate-shadow-score.timer` both enabled on primo,
  `~/.local/bin/pax-shadow-score` present. Registry state verified by
  fresh primo light-read 2026-12-01: `~/.claude/focus/events.jsonl` =
  **859 events**, `shadow.jsonl` = **112 shadow annotations**, runs/
  populated (latest .done files Nov 28).
- Digest: specced, still not built. `digest-state.json` is **absent**
  on primo — digest stage none, ladder still D0.
- Runtime hook `mate-ladder-watch` is live (enabled, hourly poll) and
  wakes Pax on: new real stale-break, new real contention, graduation
  inputs newly complete, digest failure, digest stage change. Hook
  state of record: `stale_real=2`, `contention_real=64`,
  `digest_stage=none`, `grad_reported=1`.
- **Graduation window NOT complete — MATE Stage 2 is explicitly NOT
  proposable.** Per the 2026-11-22 record: all 46 real contention
  annotations at that date *disagree* with the scorer
  (`snapshot_mismatch` — "foci sit in different frames; the registry
  still serializes globally"); the one real stale break is annotated
  liveness-gap agree:false; holder-inversion stands at 4 real
  annotations, 0 agree (a Focus pair carries no arrival order, so
  incumbency is unrepresentable in the crate). Scorer agreement and
  the holder-inversion class resolution are both still missing.

## The ladder

### D0 — Deterministic watch (current)
Scorer runs itself (path + timer). Pax reads annotations at rung reports
and graduation reviews. No model reads anything.
**Exit:** digest built per spec, with the F1 fact-checker guard (below)
passing on synthetic windows, including adversarial ones (a digest with
a planted invented fact must be caught by the guard, not by Pax).

### D1 — Digest shadow
Nightly digest written by the local model; Pax verifies EVERY digest
against the raw window before anyone relies on it. Streak counting
starts. Verified (window -> digest) pairs are kept — they are the
future training corpus; do not discard them.
**Promotion to D2:** 14 consecutive nights, zero factual failures
(classes F1/F3/F5 count; F2 counts if it changes a class verdict;
F4 blocks the streak without resetting it).
**Demotion:** n/a (floor).

### D2 — Trusted first read
Digest is the first read. Pax spot-checks 2 nights/week plus every
night the digest flags a divergence, and every night containing a real
incident.
**Promotion to D3:** 14 further consecutive clean nights AND at least
one real incident night handled correctly inside the window.
**Demotion:** any factual failure -> D1 + remediation before the
streak restarts.

### D3 — Model owns the watch
Digest + the deterministic graduation checker run nightly; Pax is
woken only by the mate-ladder-watch hook (real incident, graduation
inputs complete, digest failure, stage change) and reads a weekly
rollup instead of nightly digests.
**Promotion to D4:** 30 consecutive clean nights at D3, zero unresolved
failure classes, and at least 2 real incident nights handled correctly.
**Demotion:** any factual failure -> D2 + remediation; a second
failure of the same class within the stage -> D1.

### D4 — Full handoff of the reading role
The model writes the digest AND drafts graduation assessments from the
accumulated annotations. Pax reviews drafts; the Owner decides graduations.
This is "fully taken over": monitoring, first reading, and assessment
drafting are the model's; authority never transfers.
**Demotion:** any factual failure in a draft that reaches Pax -> D3 +
remediation. A fabricated fact in a graduation draft -> D1, and the
class is closed by a deterministic hook before any re-promotion
attempt (see remediation order).

## Failure taxonomy

- **F1 Invented fact** — an event, count, timestamp, or worker in the
  digest that is not in the window's records. Detection: deterministic
  fact-checker extracts every checkable claim from the digest and
  verifies it against the window JSONL.
- **F2 Misclassification** — real facts, wrong annotation class (e.g. a
  liveness-gap read as contention). Detection: Pax verification (D1/D2),
  hook-wake review (D3+); class verdicts are compared against the
  scorer's deterministic classes, which are ground truth for classing.
- **F3 Omission** — a real incident in the window absent from the
  digest. Detection: deterministic checklist pre-pass enumerates the
  window's annotatable events; the digest must account for each line.
- **F4 Missing/stale output** — endpoint down, empty digest, timer
  missed. Detection: digest-state.json last_ok flag + the watch hook.
  An infrastructure failure, not a model lie: blocks promotion, does
  not reset the factual streak, never counts toward retraining.
- **F5 Format drift** — digest violates the fixed output contract.
  Detection: parser gate; malformed digests are rejected, one retry
  with the agent card restated, second failure = F5 for the night.

## Remediation ladder (apply in this order; stop at the first that closes the class)

1. **Hooks (deterministic guards) — always first.** If a failure class
   can be made structurally impossible, do that and the class is closed
   permanently: F1 -> fact-checker post-pass must pass before a digest
   is filed; F3 -> checklist pre-pass; F5 -> parser gate. A class
   closed by a hook can never fail the streak again.
2. **Agent cards.** The digest agent works from a versioned card:
   role, inputs, output contract, forbidden moves, escalation rules.
   Judgment and emphasis failures (borderline F2) -> revise the card.
   Card changes are diffed and reviewed like code; the version is
   recorded in digest-state.json.
3. **Skills.** This skill carries the class definitions and the
   failure museum (every failure, its window, its cure). Contrastive
   examples (the two classes a failure confused, side by side) are
   added here and to the digest's own craft notes. Recurring F2 after
   card revision lands here.
4. **Retraining — last resort only.** Trigger: the same class fails
   >=3 times after routes 1-3, or an F1 reaches a graduation draft.
   Corpus: the accumulated (window -> Pax-verified digest) pairs from
   D1/D2 — split into train + a held-out eval of >=20 windows.
   Method: LoRA adapter on the serving model (rides the rose LoRA
   work). Gate: 100% factual pass on the held-out eval, then the
   retrained model re-enters at D1 for 3 shadow nights regardless of
   the stage it replaces.
After ANY remediation (routes 2-4): 3 shadow-verification nights
before the promotion streak resumes counting.

## Bookkeeping

- `~/.claude/focus/digest-state.json` (primo) is the ladder's ledger:
  stage, streak, last_ok, last failure class, agent-card version,
  model id. Written ONLY by the deterministic checker/runner scripts —
  never by the model, never by hand.
- Promotions, demotions, and remediation actions are logged to the
  phlow .agents/memory inbox (dated note) and the daily log.
- The mate-ladder-watch hook is the only wake path; its state file
  (~/hooks/state/mate-ladder-watch.state) is a watermark, not evidence.

## Operating procedure

**On a hook wake:** verify primo state firsthand (events, shadow,
digest-state); classify the change (real incident / graduation inputs /
digest failure / stage change); apply this skill (route failures,
assess graduation inputs); report to the Owner only what changes his
picture: what happened, current stage, graduation-window status, the
prescribed next step.
**Graduation-window status** (report exactly): real contention >=1?
real stale break >=1? both matched by the scorer? holder-inversion
class resolved in the crate? All four are required before proposing
MATE Stage 2 to the Owner.
**Weekly (D3+):** produce the rollup from the digests + annotations;
do not re-read raw logs unless a digest and the annotations disagree.

## Requirement lock

Every brief written under this ladder carries a written LOCK block
inside the brief file itself — never held in context or in
conversation memory. The taxonomy (adopted 2026-10-21 from the AI
Requirement Lock pattern, estate-inverted from in-context to file):

- **MUST DO** — actions, outputs, conditions, or acceptance
  criteria explicitly required by the commissioning instruction.
- **MUST NOT DO** — explicit prohibitions, exclusions, boundaries,
  or unwanted changes.
- **PRESERVE EXACTLY** — text, facts, names, values, structures,
  or assets the instruction says must remain unchanged.
- **UNKNOWN / ASK FIRST** — missing information that prevents
  faithful execution or creates a material ambiguity. A populated
  UNKNOWN / ASK FIRST item blocks dispatch of the affected stage
  until the Owner answers; it is never resolved by inference.

Classification rules (adopted verbatim in substance): do not invent
requirements; do not turn preferences into mandatory requirements;
do not merge separate statements into a new fact; do not infer
containment, ownership, causation, priority, or permission merely
because facts appear near each other; a later broad instruction
does not silently cancel an earlier specific constraint; prefer an
explicit later revision only when it clearly changes the earlier
requirement.

At each gate, Pax re-reads the LOCK block from the brief file. The
closing audit classifies every locked item **PASS** (clearly
satisfied), **FAIL** (violated or omitted), or **UNVERIFIED**
(cannot be confirmed from available information) and writes the
audit into the run's ledger entry. A mandatory requirement that
cannot be satisfied is disclosed as an exception, never silently
ignored.
