# Studio Artefact Schemas — the single definition

**Authority:** Owner ruling, 2026-12-01 20:13 PT ("Commission
the schemas and run a gated trial on a real title"), executing the
C-3 Option A proposal in
`~/workspace/skill-library-audit-20261201/buildout/U-STUDIO.md`.

The studio chain presumes four shared artefacts — a pipeline
catalog, a resolved project config, a gate registry, and a state
file. This file is the one definition of their names, homes,
formats, and minimal schemas. Every studio skill cites this
definition; **no studio skill invents its own filename or format for
any of the four.** If a run needs an artefact shape this file does
not define, the gap is recorded and this file is amended — the skill
that hit the gap does not improvise one.

## Project home and layout

The artefacts live in the title's project directory (the goal
workspace for the game), under a single `studio/` directory:

```
<project>/
  studio/
    catalog.md            — pipeline catalog
    config.toml           — project config (shared)
    config.local.toml     — per-operator override (optional, never shared)
    gate-registry.md      — gate registry index
    gates/
      <gate-id>.md        — one definition file per gate
    state.md              — state file (holds the decision log)
  design/
    concept.md            — concept doc (brainstorm)
    systems-map.md        — systems map (design-system)
    gdd/<system>.md       — one GDD per system (design-system)
  epics/
    <epic-id>.md          — one file per epic (create-epics)
    index.md              — epics index, ordered
  stories/
    <epic-id>/
      <story-id>.md       — one file per story (create-stories)
      index.md            — that epic's story index
  qa/
    playtests/<date>-<slug>.md   — playtest reports (playtest-report)
    evidence/<story-id>/         — run-and-observe evidence (dev-story)
```

The `design/`, `epics/`, `stories/`, and `qa/` homes are the paths
the catalog's artifact checks cite; they are work products, not
shared artefacts, and each is owned by the skill named beside it.
Everything else in the project directory belongs to the title, not
to the suite.

## Closed vocabularies (defined in `local-studio-gate-check`)

- **Phases (7):** `concept`, `systems-design`, `technical-setup`,
  `pre-production`, `production`, `polish`, `release`.
- **Process weights (3):** `solo`, `lean`, `full`. No other weight
  exists; a skill naming one is defective.
- **Judgment verdicts:** APPROVE / CONCERNS / REJECT.
  **Phase-gate verdicts:** PASS / CONCERNS / NOT ASSESSED / FAIL.
  **Deterministic results:** pass / FAIL with a reason string.
- **Story statuses (5):** `ready`, `in-progress`, `done`,
  `deferred`, `blocked`.

## 1. Pipeline catalog — `studio/catalog.md`

Markdown. One table, one row per step, columns:

| Phase | Step | Owning skill | Required artifacts | Transition gate out |
|---|---|---|---|---|

Rules:

- Rows cover all seven phases in pipeline order. A phase the family
  does not own names its real executor instead of a studio skill
  (today: `technical-setup` — engine-specific lanes;
  `release` — the title's publish skills). An unowned phase is
  labelled, never silently omitted.
- "Required artifacts" cites paths from the layout above;
  `local-studio-start`'s census runs `artifact-exists` /
  `artifact-parses` against exactly these paths.
- Created by `local-studio-start`'s onboarding branch; amended only
  as a recorded decision in the state file. The catalog is the
  phase → skill map: a skill's "next step" answer is read from it,
  never from memory.

## 2. Project config — `studio/config.toml` (+ `config.local.toml`)

TOML. The shared file is the project's committed truth; the local
file holds per-operator overrides only.

Shared keys (all in `config.toml` unless noted):

| Key | Type | Required | Meaning |
|---|---|---|---|
| `title` | string | yes | The game's title. |
| `slug` | string | yes | Kebab-case id; names artefact paths and ids. |
| `engine` | string | yes | The engine of record (e.g. `torogao`, `lumen`, `unity`, `godot`), from the onboarding decision. Seat and tooling choices key on this value. |
| `process_weight` | string | no (default `lean`) | One of `solo` / `lean` / `full`. |
| `launch_route` | string | no | The project's own launch route, named for dev-story's run-and-observe step. Absent = no launchable build yet; visual stories then hand off with `evidence-present` failed and the reason named. |
| `milestone_budget` | integer | no | Epics per milestone; absent = unset (the `scope` gate's budget trigger is inert). |

Resolution rule: `local-studio-start` resolves the config **once**
per session — shared keys, overridden key-by-key by any key present
in `config.local.toml`. Downstream skills consume the resolved
values; nobody re-derives them mid-run. `config.local.toml` is
never shared, committed, or cited as project truth.

## 3. Gate registry — `studio/gate-registry.md` + `studio/gates/<gate-id>.md`

The registry is an index plus one definition file per gate.

**Index** (`gate-registry.md`): Markdown table, columns
`Gate id | Reviewer seat | Applies to | Deterministic checks | Definition`.

- Seeded at onboarding from the canonical registry in
  `local-studio-gate-check`: `pillars`, `gdd-alignment`,
  `architecture`, `scope`, `epic-readiness`, `story-ready`,
  `code-review`, `test-coverage`, `art-direction`, `phase-gate`,
  with the seats that skill names.
- A project may add a gate (a review that matters becomes a
  registry gate first) by adding an index row **and** its
  definition file in the same act. Ids are never renumbered,
  reused, or silently removed — `registry-intact` fails on any of
  those, and a broken registry invalidates every gate downstream.

**Definition file** (`gates/<gate-id>.md`): Markdown with exactly
these required sections:

- **Applies to** — the artefact, story class, or transition the
  gate judges.
- **Deterministic checks** — the subset of gate-check's eight
  checks (`artifact-exists`, `artifact-parses`,
  `required-sections`, `registry-intact`, `tests-pass`,
  `evidence-present`, `domain-grant`, `build-clean`) that run
  before judgment, by id.
- **Judgment contract** — the reviewer seat, and the context fields
  the caller passes (the caller passes the definition path plus
  these fields only — never the definition text).
- **Standard** — what APPROVE / CONCERNS / REJECT mean for this
  gate: the bar, and what a CONCERNS must name.

## 4. State file — `studio/state.md`

Markdown, the project's memory; the disk is the truth and this file
is reconciled against it by `local-studio-start`. Required
sections, in this order:

- **Phase** — current phase, the date it was last detected, and by
  which detection run. Updated only by a detection stamp or a
  recorded phase transition.
- **Story status** — one table: `Story id | Epic id | Status |
  Date`, status from the closed set above. Written by
  create-stories (ready / deferred / blocked), dev-story
  (in-progress), and story-done (done).
- **Gate results** — one line per gate run: date, gate id, target,
  deterministic results, verdict in the fixed vocabulary, named
  concerns. Appended by `local-studio-gate-check` on every run,
  including FAIL and NOT ASSESSED.
- **Decision log** — one line per decision: date, the decision,
  why, who decided. Owner risk-acceptances are logged here, dated.
  Routine implementation detail is not a decision.
- **Open decisions** — undecided questions, one line each, with
  the decider named; a decision leaves this list by moving to the
  decision log.
- **Detection log** — one line per `local-studio-start` run: date,
  detected phase, census summary, and any state-vs-disk correction
  (disk wins; the correction is recorded, never silent).

A reconstructed state file (state file missing, artifacts present)
carries the word **reconstructed** in its Phase section, with the
date — per `local-studio-start`'s failure behaviour.
