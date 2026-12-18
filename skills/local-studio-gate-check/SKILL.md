---
name: local-studio-gate-check
description: Run one named gate from the studio gate registry against an artifact, story, or phase transition. Always runs the deterministic layer first (existence, parsing, required sections, registry integrity, tests, evidence, domain grant, build) and only then the judgment layer, where a seated reviewer role reads the gate definition in its own context and returns a verdict in the fixed vocabulary. Use whenever any studio skill or the Owner calls for a gate by id ("run the pillars gate", "gate-check the phase transition", "is this story ready"), or at a phase transition under the project's process weight. Do NOT use to invent ad-hoc reviews — a review that matters becomes a registry gate first.
metadata:
  content_label: sfw
---

# Studio Gate Check — run a named gate

## Purpose

One runner for every gate, so verdicts mean the same thing whoever
asks. Gates are referenced by id from the registry, never re-embedded
in the calling skill — a review prompt copied into five places is five
reviews drifting apart.

## The two layers

**Deterministic layer (code, no model).** The gate definition names
which of these checks apply: `artifact-exists`, `artifact-parses`,
`required-sections`, `registry-intact`, `tests-pass`,
`evidence-present`, `domain-grant`, `build-clean`. Helpers emit
observations, never verdicts. A deterministic failure ends the run
immediately with FAIL and a reason string — no reviewer is spent
judging a missing file.

**Judgment layer (a seated role).** The reviewer reads the gate
definition file *in its own context*; the caller passes the definition
path plus only the context fields the gate contract names — never the
definition text, never the caller's whole conversation. Judgment
verdicts are **advisory to the Owner**, who always decides.

## Gate registry (ids and reviewer seats)

| Gate id | Reviewer seat | Applies to |
|---|---|---|
| `pillars` | `design-authority` | concept doc, after brainstorm |
| `gdd-alignment` | `design-authority` | one system's GDD |
| `architecture` | `technical-lead` | architecture doc, disputed system boundary |
| `scope` | `producer` | epic batch, milestone, feature request |
| `epic-readiness` | `producer` | epics before story-writing |
| `story-ready` | `producer` | a story before dev work |
| `code-review` | `technical-lead` | a story's code change |
| `test-coverage` | `qa-lead` | a story at closure |
| `art-direction` | `art-director` | visual stories, art bible changes |
| `phase-gate` | panel (see below) | phase transitions |

Phase-gate panel by process weight: lean → `producer` plus the lead
of the phase being entered; full → `design-authority`,
`technical-lead`, `producer`, and the entering phase's lead.

The table above is the canonical seed. A project's registry
artefact — the index plus one definition file per gate — takes its
name, home, and format from the single definition in
`local-studio-start` (`~/workspace/custom-skills/local-studio-start/references/artefact-schemas.md`); onboarding
copies this seed into it, and no skill defines a registry shape of
its own.

## Verdict vocabulary (exact, no synonyms)

- Judgment gates: **APPROVE** / **CONCERNS** / **REJECT**, each
  CONCERNS or REJECT naming the specific risks or blockers.
- `phase-gate`: **PASS** / **CONCERNS** / **NOT ASSESSED** / **FAIL**,
  with required artifacts and blockers named.
- **NOT ASSESSED** is the honest verdict when context is insufficient,
  the reviewer seat is unavailable, or the process weight skips the
  judgment layer. Never upgrade it silently, never average it away.

## Process weight

- `solo` — deterministic layer only; judgment recorded NOT ASSESSED.
- `lean` (default) — deterministic layer plus `phase-gate` at
  transitions; other judgment gates when a skill or the Owner calls.
- `full` — every gate the registry attaches to the workflow moment.

Width never softens a verdict: a smaller panel reports the same
standard with fewer reviewers.

## Procedure

1. Resolve the gate id in the registry; run `registry-intact` first.
2. Run the gate's deterministic checks; report each observation.
3. On any deterministic failure: stop, verdict FAIL (or REJECT for a
   judgment gate whose checks are prerequisites), reason strings
   recorded. Proceeding past it is an Owner risk-acceptance, logged —
   never a quiet skip by this skill.
4. Seat the reviewer with the contract context; collect the verdict.
5. Record the full result — gate id, target, layer results, verdict,
   named concerns, date — in the state file, and any resulting
   decision in the decision log.

## Failure behavior

- Unknown gate id: list the registry ids and stop. Do not approximate
  a gate from memory.
- Definition file missing or unparseable: a `registry-intact` failure;
  the gate cannot run and is reported NOT ASSESSED with that reason.
- Reviewer returns free prose instead of the vocabulary: re-ask once
  for the verdict form; if it still fails, record NOT ASSESSED and
  attach the prose as evidence, unedited.
