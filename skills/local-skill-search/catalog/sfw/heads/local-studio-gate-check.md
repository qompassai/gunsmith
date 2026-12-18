---
name: local-studio-gate-check
description: Run one named gate from the studio gate registry against an artifact, story, or phase transition. Always runs the deterministic layer first (existence, parsing, required sections, registry integrity, tests, evidence, domain grant, build) and only then the judgment layer, where a seated reviewer role reads the gate definition in its own context and returns a verdict in the fixed vocabulary. Use whenever any studio skill or the Owner calls for a gate by id ("run the pillars gate", "gate-check the phase transition", "is this story ready"), or at a phase transition under the project's process weight. Do NOT use to invent ad-hoc reviews — a review that matters becomes a registry gate first.
content_label: sfw
---


# Studio Gate Check — run a named gate

## Purpose

One runner for every gate, so verdicts mean the same thing whoever
asks. Gates are referenced by id from the registry, never re-embedded
in the calling skill — a review prompt copied into five places is five
reviews drifting apart.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-studio-gate-check/SKILL.md (~1260 est. tokens)
