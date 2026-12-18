---
name: local-acp-diver
description: ACP in Diver — Agent Context Protocol structure. Use when resuming or extending a project that carries an agent/ context tree in diver, when working on diver's lua/ai/acp/ implementation, or when the Agent Context Protocol (prmichaelsen) must be kept distinct from the Agent Client Protocol.
content_label: sfw
---


# ACP in Diver — Agent Context Protocol structure

Codified 2026-11-30 (tutorial-adaptation lane D) from the
prmichaelsen/agent-context-protocol study (v7.2.1, 2026-09-22/23)
and diver's delivered implementation. Before this skill, the
knowledge lived only in diver's code; a future agent re-derived
it from the repo. Source of record for the study:
`~/workspace/tutorial-synthesis-20261127/SYNTHESIS.md` §1.13 / §4 G4.

## The two protocols — never conflate them

- **Agent Context Protocol (ACP, prmichaelsen)** — a
  documentation/planning harness: how an agent's project context
  is laid out on disk so any session can resume from files.
- **Agent Client Protocol (ACP, the editor protocol)** — the
  wire protocol between editors and agents. Same acronym,
  different thing. Diver implements both, in separate modules,
  on purpose: the context module is named `context.lua`, not
  `acp.lua`, precisely so the two are never confused (diver
  `lua/ai/README.md`).


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-acp-diver/SKILL.md (~680 est. tokens)
- skill.yaml — 492 bytes
