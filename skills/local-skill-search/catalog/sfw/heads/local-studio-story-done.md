---
name: local-studio-story-done
description: Close a completed studio story. Runs the closure checks (artifacts-out exist and parse, tests and build results on record, evidence present for visual stories, writes stayed inside the domain grant), collects any outstanding gate verdicts, stamps the story record with its evidence, updates the state file, and writes the decision log entries. Use when a dev-story run hands off for closure, or when the Owner says "close story <id>" or "is this story done". Do NOT use to close a story whose work is incomplete or whose deterministic checks fail — those return to local-studio-dev-story, and this skill will say so.
content_label: sfw
---


# Studio Story Done — closure with evidence

## Purpose

"Done" is a claim, and this skill makes the claim cost something: the
artifacts exist, the checks ran, the evidence is attached, the
verdicts are on record, and the state file says so. A story closed
without its stamp is how projects end up with sixteen "finished"
features nobody can find.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-studio-story-done/SKILL.md (~1103 est. tokens)
