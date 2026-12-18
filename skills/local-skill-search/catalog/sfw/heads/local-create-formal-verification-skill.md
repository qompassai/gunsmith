---
name: local-create-formal-verification-skill
description: "Generate a project-local skill that formally verifies the code where a bug costs the most and tests reach the least, in any language, with whichever verification tool fits. Use when asked to model-check a race, prove an invariant, formally verify a state machine, parser, retry/concurrency logic, or unsafe code, or when tests cannot reach the case that breaks a promise the code makes."
license: Apache-2.0
content_label: sfw
---


# Create a Formal Verification Skill

**Provenance:** Adapted 2026-11-23 from `cursor/plugins` —
`pstack/skills/create-formal-verification-skill/SKILL.md`
(https://github.com/cursor/plugins/blob/main/pstack/skills/create-formal-verification-skill/SKILL.md),
fetched and reviewed by Pax's lane at the Owner's request. The
operational core below is upstream's, kept close to the original
wording where it was already estate-shaped. Estate adaptations are
listed under "What changed in adaptation" at the end — read that
section before assuming upstream behaviour.

A test checks the cases that someone thought to write. Formal
verification checks every case in a stated scope: every order of
steps in a model, every input up to a bound, or every input. This
skill finds the part of the repo where that matters most, verifies
one property of it, and leaves a project-local skill that lets the
next agent check a change against that property. Write that skill
for an agent who reads it cold, mid-change, and has never seen your
work. The user must be able to trust the result and act on it
without learning the verification language.

## Choose the target from the code

Answer from the codebase, and ask the user only what you cannot
observe. If the user named an area or a bug, start there. Use `rg`,
never `grep`, when searching the tree.

A good target is a promise the code makes, where a break harms
users and tests rarely reach the case that breaks it. Choose the
strongest such target in the repo, not the one that is easiest to
verify.

Typical estate targets: a `decide()`-class gate that must never
admit what it should deny, an MCP server's session/revocation
state machine, a parser that must never panic or mis-split on any
input, a retry/admission lock where two workers must not both
proceed, `unsafe` blocks and overflow-prone arithmetic.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-create-formal-verification-skill/SKILL.md (~2804 est. tokens)
- references/tool-selection.md — 2916 bytes
