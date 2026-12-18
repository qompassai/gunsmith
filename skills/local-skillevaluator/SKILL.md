---
name: local-skillevaluator
description: Evaluate an estate agent skill before it lands or after it changes — validate its structure, benchmark agent performance with and without it on the same tasks, and gate on the delta. Use for the estate's custom-skills tree (400+ skills) whenever a skill is proposed, materially revised, or suspected of hurting performance.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `skillevaluator` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. Method re-authored; no vendor tooling is installed by this draft. -->

# Skill evaluation, three tiers

A skill is a claim: "an agent with this text does this task better." Test the claim like any other.

## Tier 1 — Validate (structure)

Frontmatter parses; name/description present and trigger-shaped (the description says when to use it, not just what it is); body length sane; no instructions to run installers, fetch remote code, or act outside a task's scope (flag verbatim if present); no trigger collision with an existing estate skill (search names/descriptions first — a collision means MERGE-or-SKIP, not a second skill).

## Tier 2 — Benchmark (with vs without)

1. Pick 4–8 representative tasks for the skill's claimed surface, half validation / half adversarial, fixed in writing before any run.
2. Run each task twice: agent with the skill, agent without. Same model, same environment, same task text.
3. Score both arms on correctness, security, discoverability, effectiveness, efficiency (the five dimensions NVIDIA's BENCHMARK.md uses). Report the delta per dimension, not a single blended number.
4. A skill that does not beat the no-skill arm on its own claimed surface does not land, however good it reads.

## Tier 3 — Gate (regression)

Re-run Tier 2 when the skill changes materially. A negative delta on any dimension versus the previous version blocks the change until the regression is understood. Record results beside the skill (an EVALUATION note in its record home), with task set, date, and both arms' scores.

## Estate notes

- Token cost is a real dimension: NVIDIA's own cards show skills adding ~+24% tokens for their gains. Report cost alongside quality; a skill that wins small and costs large is a REFERENCE, not a landing.
- A benchmark verdict is evidence for a ruling, not the ruling: the Owner's eye/ear gates and per-push discipline are untouched by a passing score.
