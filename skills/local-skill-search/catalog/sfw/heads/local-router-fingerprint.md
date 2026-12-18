---
name: local-router-fingerprint
description: "Route estate skills by project fingerprint: declare a project's engine, languages, pipeline stages and Bloch lane in a project-fingerprint.toml (schema estate-project-fingerprint/1), scope the 250+ skill corpus to the candidates that can apply to that project before ranking, and fall back to the unscoped ranking when the scoped signal is weak. Use when starting work in a project tree and choosing which skills apply, when a lane brief needs its fingerprint admission block, when authoring or amending a project fingerprint, or when skill search returns skills that cannot apply to the project in front of you (Neovim skills inside a game title, RE skills inside an editor config). The router fingerprint is a deterministic pre-filter in front of skill search + skill-trust, never a replacement ranker."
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-router-fingerprint/SKILL.md (~1960 est. tokens)
- references/SPEC.md — 9213 bytes
- references/examples/diver.project-fingerprint.toml — 278 bytes
- references/examples/light-show.project-fingerprint.toml — 1001 bytes
- scripts/__pycache__/route.cpython-312.pyc — 14457 bytes
- scripts/__pycache__/run_probes.cpython-312.pyc — 7776 bytes
- scripts/probes.json — 1812 bytes
- scripts/route.py — 11168 bytes
- scripts/run_probes.py — 5951 bytes
