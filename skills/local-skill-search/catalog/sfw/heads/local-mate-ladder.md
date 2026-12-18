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
content_label: sfw
metadata:
    project: mate
    surface: primo-focus-registry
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-mate-ladder/SKILL.md (~3030 est. tokens)
