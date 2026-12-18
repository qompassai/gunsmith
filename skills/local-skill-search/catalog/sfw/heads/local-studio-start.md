---
name: local-studio-start
description: Detect where a game project stands in the studio pipeline and onboard it if it is not set up yet. Reads the project's pipeline catalog, resolved project config, gate registry, and state file, verifies the artifacts on disk against the catalog, and reports the current phase, what exists, what is missing, and the next step. Use when starting or resuming studio work on a game ("where are we on Strobe", "start the studio workflow", "resume the game project"), after a context reset or compaction, or before running any other studio skill on an unfamiliar project. Do NOT use for day-to-day story work on a project whose stage was detected this session.
content_label: sfw
---


# Studio Start — stage detection and onboarding

## Purpose

One job: answer "where is this project, and what happens next" from
files, not from conversation memory. The state file is the memory; the
disk is the truth. This skill reconciles the two and never trusts a
stage claim it has not verified against artifacts.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-studio-start/SKILL.md (~1129 est. tokens)
- references/artefact-schemas.md — 8074 bytes
