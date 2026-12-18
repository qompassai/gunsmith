---
name: local-writing-skills
description: >-
  Writing, creating, or editing an estate skill — a new custom skill under
  ~/workspace/custom-skills/, a material revision to an existing one, or a
  wording change meant to change agent behaviour — or verifying that a skill
  works before it is deployed or relied on. Use when a skill is about to be
  authored, revised, or shipped on review alone, without observed agent
  behaviour with and without it.
license: MIT
content_label: sfw
---


# Writing Skills

## Purpose

One job: make skill authoring a behavioural test, not a review exercise.
A skill is process documentation aimed at a future agent. If you did not
watch an agent fail without it, you do not know whether it teaches the
right thing; if you did not watch an agent comply with it, you do not know
whether it teaches anything at all.

This skill adds the missing testing stage to estate authoring. It does
not replace the mechanics around it:

- **Mechanics** — the `skill_creator` system skill: how a skill is built,
  its `SKILL.md` core and `references/` for bulky material.
- **Homes** — custom skills live in `~/workspace/custom-skills/` with the
  `local-` prefix, in a flat searchable namespace. Verify a landed skill
  resolves with `muse.skill_search`.
- **Outcome recording** — `local-skill-trust` and
  `~/workspace/bin/skill-trust.py`: what happened when the skill was used,
  labelled by verification strength.

Neither of those covers pre-deployment behavioural testing. This skill
does, and it binds to estate discipline rather than replacing it: the
verifier clause (a clean result without its control is UNVERIFIED, not
PASS), investigate-and-reproduce first (observed failures, not imagined
ones, drive the text), and surgical changes (see Boundaries).


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-writing-skills/SKILL.md (~5007 est. tokens)
- references/testing-skills-with-subagents.md — 18797 bytes
