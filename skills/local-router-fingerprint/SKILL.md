---
name: local-router-fingerprint
description: "Route estate skills by project fingerprint: declare a project's engine, languages, pipeline stages and Bloch lane in a project-fingerprint.toml (schema estate-project-fingerprint/1), scope the 250+ skill corpus to the candidates that can apply to that project before ranking, and fall back to the unscoped ranking when the scoped signal is weak. Use when starting work in a project tree and choosing which skills apply, when a lane brief needs its fingerprint admission block, when authoring or amending a project fingerprint, or when skill search returns skills that cannot apply to the project in front of you (Neovim skills inside a game title, RE skills inside an editor config). The router fingerprint is a deterministic pre-filter in front of skill search + skill-trust, never a replacement ranker."
metadata:
  content_label: sfw
---

# Router Fingerprint — project-scoped skill routing

## Purpose

Estate skill selection is corpus-wide: keyword search over every
skill, re-ranked by skill-trust evidence. Every query competes against
skills that could not possibly apply to the project in front of the
agent. This skill is the missing per-project scoping step: a small
declaration carried by the project itself — its **fingerprint** —
narrows the candidate set *before* ranking runs.

The fingerprint shape was adapted (ADAPT-SHAPE-ONLY, the Owner's ruling
2026-12-06, awesome batch 6 rank 8) from the gamedev-agent-skills
router mechanism: fingerprint the project from marker files, pick
exactly one engine, add task categories additively, resolve to a
minimal set, fall back rather than strand a query. All format text,
vocabulary, mappings and code are estate-authored; zero skills and
zero catalogue data were imported. Design of record:
[references/SPEC.md](references/SPEC.md); measurement of record:
`~/workspace/router-fingerprint-20261206/RECORD.md` (original lane +
follow-on section).

## The fingerprint

One file at the project root: `project-fingerprint.toml`, schema
`estate-project-fingerprint/1`:

```toml
schema = "estate-project-fingerprint/1"
project = "light-show"
engine = "bevy"                    # exactly one, estate vocabulary
engine_version = "0.14"            # the project's own pinned version
languages = ["rust"]               # every language the project is worked in
stage = "production"               # primary pipeline stage
stages = ["animation", "release"]  # additional active stages (additive only)
lane = "sfw"                       # "sfw" (Qompass) or "nsfw" (NTRanch)
```

Engines: `bevy`, `torogao`, `lumen`, `ardor`, `meister`, `godot`,
`unity`, `unreal`, `diver`, `custom`, `none`. Stages: `concept`,
`production`, `animation`, `re`, `media`, `release`, `ops`, `ui`,
`platform`, `security`. Worked examples (light-show, diver):
[references/examples/](references/examples/).

The fingerprint is a *declaration*, checked against the tree by the
detector: a declared engine that contradicts the marker files is a
stale fingerprint — report it, never silently trust it. The stage
list is the project's own honest statement of what work happens
there; an omitted stage silently scopes out that stage's skills
(measured — see Failure 3 in the record). Author stages generously
and truthfully.

## Routing rule (summary; SPEC §4 is normative)

Selected categories = always-on (`process-craft`, `agent-ops`) ∪
engine map ∪ language map ∪ stage maps, taken solely from the
taxonomy facet (`skill-categories.json`, the single taxonomy of
record — this skill invents no parallel taxonomy). A skill is in
scope when its primary *or any secondary* category is selected, and
it survives the Bloch filter: **on the SFW lane, `nsfw-lane`-primary
skills are hard-excluded — not demoted, excluded.**

Two amendments, both measured in the follow-on probe run:

- **Relative-floor fallback (Amendment A).** Routing falls back to
  the unscoped ranking (flagged `fallback`) when the best in-scope
  candidate covers less than half the query's distinct tokens
  (coverage < 0.5). The original absolute zero-threshold let
  incidental score-1/2 matches suppress the rescue.
- **Language refinement (Amendment B).** A `tiger-style-languages`
  primary skill is in scope only when its name slug
  (`local-tiger-style-<slug>`) matches a declared language, or it
  enters via one of its own secondary categories. Unrefined, any
  language selected all 73 tiger-style guides; measured scoped sets
  (final admitted facet, 261 skills): light-show 185 → 117, diver
  125 → 54; tiger-style members in scope fall 73 → 5 (light-show:
  rust by slug, four more via their secondary categories) and
  73 → 2 (diver: lua by slug, mcp via secondary).

Ranking inside a set is unchanged in kind (lexical/BM25 first,
skill-trust re-ranking after). The fingerprint is a **pre-filter**,
not a replacement ranker — and not a sole router: the fallback exists
because scoping can be wrong.

## Procedure

1. **Find or draft the fingerprint.** If the project root has
   `project-fingerprint.toml`, load it. Otherwise draft one:
   `python3 scripts/route.py --detect <dir>` reads marker files
   (Cargo.toml/bevy, project.godot, *.uproject, Unity layout, diver
   lua tree) and drafts engine/version/languages. Detection drafts;
   a human or lane confirms stages + lane and commits the file.
   Detection never writes into the project.
2. **Route the query.**
   `python3 scripts/route.py --fingerprint <file> --query "..." [--json]`
   prints selected categories, scoped/unscoped counts, the fallback
   flag with its coverage measurement, and both top lists.
3. **Use the scoped set as the candidate pool** for skill search;
   when `fallback` is flagged, use the unscoped ranking and say so.
4. **Amend honestly.** If work crosses an axis the fingerprint
   didn't declare (the measured miss class), the cure is amending
   the fingerprint's stage list as an authoring act — see the
   light-show example's header for the worked `ui` amendment — not
   tuning the router to pass the query.

## Lane-brief admission

A lane working in a fingerprinted tree carries a fingerprint block
in its brief, and states it in its record:

```
Fingerprint: <project> (schema estate-project-fingerprint/1)
  engine=<engine> <engine_version>, languages=[...],
  stages=[<stage>, ...], lane=<sfw|nsfw>
  routed under: <fingerprint file path>
  fallback fired on: <queries, or "none">
```

A lane that routes *without* a fingerprint in a tree that has one
says why. A lane that finds the fingerprint stale (detector
contradicts the declaration) reports it instead of routing under it.

## Gates and limits (measured, follow-on probe run)

- Frozen probe set: the original 12 probes re-run verbatim plus one
  Amendment-B probe — full per-probe table in the record's follow-on
  section and `results-followon.json`. Failures are stated there as
  failures; the headline residuals:
  - the publish probe still fails on surfacing (in scope, ranked
    37th by the demonstrator's lexical ranker) — a ranker weakness,
    not a scoping failure; production ranking is BM25 + skill-trust.
  - the fallback probe's amended rule now *fires*, but the expected
    skill sits at unscoped rank 15, outside the effective top-5 —
    again the demonstrator ranker, not the fallback rule.
  - the stress miss class is reduced, not eliminated: a query whose
    axis the fingerprint omits *and* whose in-scope coverage is
    ≥ 0.5 still strands (measured pre-amendment: coverage 0.571, no
    rescue). Declaration hygiene is the mitigation.
- The demonstrator ranker is lexical and deliberately weak; this
  skill's claim is the pre-filter (exact exclusion, mechanical Bloch,
  measured scoping), never the ranking.
- Live skill machinery (`muse.skill_search` itself) is untouched;
  this skill composes in front of it.
