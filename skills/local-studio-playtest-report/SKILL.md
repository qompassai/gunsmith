---
name: local-studio-playtest-report
description: "Turn a playtest session into a structured findings report for a studio game project. Normalizes raw session notes into findings — each an observation with reproduction steps, frequency, evidence, affected system, and an observed-impact severity — and keeps verdicts out of the findings: impressions go in a marked annex, and readiness judgments belong to gates and the Owner. Use after any playtest session, when the Owner says \"write up the playtest\", \"playtest report\", or during the polish phase when a build needs structured findings to feed the phase gate. Do NOT use for automated test results (those are checks, reported by the skills that run them) or for a ship/no-ship recommendation."
metadata:
  content_label: sfw
---

# Studio Playtest Report — observations, not verdicts

## Purpose

Playtests produce the most valuable and the most perishable evidence
in game development: what actually happened when someone played.
This skill preserves that evidence in a form production can act on,
under one strict rule — **the report states what was observed;
verdicts live elsewhere.** A report that editorializes buries its
facts under conclusions nobody can re-check later.

## Inputs

- Session facts: build/version played, platform, tester (the
  `qa-tester` seat, a recruited player, or the Owner), duration,
  what content was in scope.
- Raw material: session notes, recordings, screenshots, crash logs —
  in whatever state the session left them.
- The pillar list and the current phase (from the state file), so
  findings can name the phase/gate they feed. Artefact names, homes,
  and formats — including the QA evidence area the report files
  into — per the single definition in `local-studio-start`
  (`~/workspace/custom-skills/local-studio-start/references/artefact-schemas.md`).

## Finding shape (every finding, no exceptions)

- **Id and title.**
- **Observation** — what happened, in factual language: what the
  player did, what the game did, what was on screen. No causes, no
  fixes, no quality words.
- **Reproduction** — the steps to make it happen again, and the
  frequency: n of N attempts, or "once, not reproduced."
- **Evidence** — paths to screenshots, recordings, or logs. A finding
  without evidence or reproduction is stamped *unverified
  observation*: kept, flagged, never silently upgraded.
- **Affected** — system, epic, and story ids where known; the phase
  and the gate this finding feeds (`phase-gate`, `pillars`,
  `art-direction`, `scope`) where relevant.
- **Severity, by observed impact only:**
  - S1 — blocks progress or ends the session.
  - S2 — a core-loop or pillar moment observably fails in play.
  - S3 — degraded: the content works, the experience suffers.
  - S4 — cosmetic.
  Severity classifies what was seen. It is not a priority order and
  not a ship judgment; triage is the `producer`'s work, with the
  Owner.

## Procedure

1. **Normalize the raw material into findings.** Split compound
   notes ("the boss was unfair and the door bugged") into separate
   observations. Merge duplicates that describe the same root
   observation, preserving every source note's reference.
2. **Quarantine verdict language.** Anything of the form "the game is
   ready / not ready," "this pillar works," "players will hate this"
   is moved, verbatim, into a clearly marked **tester impressions**
   annex. Impressions are data about the tester; they are not
   findings and they never anchor a severity.
3. **Aggregate counts** by severity and by affected system —
   counts are observations and may be stated plainly.
4. **File and route.** The report lands in the project's QA evidence
   area; findings are summarized into the state file, and the report
   is handed to the `producer` for triage into stories. At the
   `polish` → `release` transition, this report (or its successors)
   is named context for the `phase-gate`.
5. **A zero-finding session still gets a report.** "Nothing observed"
   across a stated build, duration, and scope is a fact future gates
   deserve to have on record.

## Outputs

- The report: session facts, findings in the shape above, counts,
  impressions annex, unverified observations flagged as such.
- A state-file record pointing at the report.

## Failure behavior

- Raw material is missing or unrecoverable: write the report from
  what exists and state the gap at the top — which sessions, which
  evidence classes are absent. Never reconstruct observations from
  memory of how the game usually behaves.
- The tester cannot be identified or the build is unknown: the
  findings are stamped unverified as a class; anonymous impressions
  do not become findings.
- Pressure to conclude ("so can we ship?"): decline inside the
  report. Readiness is a `phase-gate` verdict and, above it, the
  Owner's decision. This skill's job ends at evidence someone else
  can judge.
