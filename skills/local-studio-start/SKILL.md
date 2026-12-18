---
name: local-studio-start
description: Detect where a game project stands in the studio pipeline and onboard it if it is not set up yet. Reads the project's pipeline catalog, resolved project config, gate registry, and state file, verifies the artifacts on disk against the catalog, and reports the current phase, what exists, what is missing, and the next step. Use when starting or resuming studio work on a game ("where are we on Strobe", "start the studio workflow", "resume the game project"), after a context reset or compaction, or before running any other studio skill on an unfamiliar project. Do NOT use for day-to-day story work on a project whose stage was detected this session.
metadata:
  content_label: sfw
---

# Studio Start — stage detection and onboarding

## Purpose

One job: answer "where is this project, and what happens next" from
files, not from conversation memory. The state file is the memory; the
disk is the truth. This skill reconciles the two and never trusts a
stage claim it has not verified against artifacts.

## Inputs

- The goal workspace for the game project.
- The pipeline catalog (phases, steps, skill per step, artifact check
  per step), the resolved project config (shared config plus the
  per-operator local override, resolved once), the gate registry, and
  the project state file.
- If any of those four are absent, this is an onboarding run, not a
  detection run.
- The four artefacts' names, homes, formats, and minimal schemas are
  defined once in `references/artefact-schemas.md` (this skill's
  reference file). Every studio skill cites that definition and
  invents none of its own.

## Procedure

1. **Resolve config once.** Load the project config with its local
   override layer; read the process weight (default: **lean** —
   deterministic checks plus phase gates). Skills downstream consume
   these resolved values; nobody re-derives them mid-run.
2. **Read the state file first.** It holds the recorded phase, story
   status, and decision log. Treat every claim in it as a hypothesis
   to verify in step 3.
3. **Census the artifacts.** For each phase in the catalog — `concept`,
   `systems-design`, `technical-setup`, `pre-production`, `production`,
   `polish`, `release` — run the step artifact checks
   (`artifact-exists`, `artifact-parses`) against the workspace. Helpers
   and checks emit observations, never verdicts; the census is a fact
   list, not a grade.
4. **Determine the current phase.** The current phase is the earliest
   phase with a required artifact missing or incomplete. Note artifacts
   that exist ahead of their phase; they do not advance the stage.
5. **Run `registry-intact`** on the gate registry (ids present, unique,
   definitions reachable, nothing silently renumbered). A broken
   registry invalidates every gate downstream — report it first.
6. **Report.** Current phase; per-phase exists/missing list; any
   state-file-vs-disk discrepancies (disk wins; record the correction);
   blockers; and exactly one recommended next step, naming the skill
   that performs it and the gates that would run at the next phase
   transition under the current process weight.
7. **Stamp the state file** with the detection result (phase, date,
   census summary). This is the only write a detection run makes.

## Onboarding branch (catalog, config, registry, or state file missing)

- Ask one decision at a time, each with options, costs, and a
  recommendation: engine, pilot scope, process weight.
- Create the minimal set: pipeline catalog, project config, gate
  registry, state file — each in the name, home, and format
  `references/artefact-schemas.md` defines. Nothing else. Do not scaffold design documents,
  epic folders, or templates that no later stage has asked for yet —
  artifacts only where a later stage consumes them.
- End with the detection report for the new project (phase: `concept`).

## Outputs

- A stage report (in chat; persisted via the state-file stamp).
- An updated state file carrying the verified phase.

## Failure behavior

- Artifact fails `artifact-parses`: name the file and the parse
  failure; the phase counts as not reached. Do not repair it here —
  route the repair to the skill that owns the artifact.
- State file missing but artifacts exist: reconstruct the state file
  from the census, marked as reconstructed, and say so in the report.
- Catalog and state file disagree about phase order or step names:
  stop and surface the conflict to the Owner; do not guess a mapping.
