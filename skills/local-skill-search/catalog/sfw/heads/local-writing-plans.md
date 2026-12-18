---
name: local-writing-plans
description: >-
  Write an implementation plan for an implementer with no context — a
  fresh lane worker, a future session after compaction, or the Owner himself
  working by hand — from a spec or requirements for a multi-step task,
  before touching code. Map the file structure first, right-size tasks
  to the smallest unit with its own test cycle and a reviewer's gate,
  give each task exact Files and Interfaces and checkbox steps with
  exact commands and expected outputs, name the Review Focus the spec
  implies but no task yet exercises, and self-review for coverage and
  proportion. Use whenever a spec, design, or commissioned multi-step
  task needs a plan or lane brief in this estate.
license: MIT
content_label: sfw
---


# Writing Plans

## Purpose

One job: make a plan carry every decision the implementer cannot make
alone, and nothing else. The implementer — a fresh lane, a future
session, or the Owner by hand, per the dual-usability doctrine — is assumed
to write idiomatic code in the project's language once they know the
exact interface and the exact test. What they cannot know is what was
decided: which files, which names and signatures, which values from
the spec, which tests prove each task. Document those.

This codifies the estate's lane-brief practice into one pick-up-able
format. It binds to standing law rather than replacing any of it:
Tiger Style bounds (safety > performance > developer experience,
explicit contracts, bounded work, no hidden behaviour), the verifier
clause, the canon pin where generation or editing is involved, the
bloch clause, and the D-1304 push boundary. Estate skills are
playbooks under law, not law themselves — nothing in this skill
creates an authorisation the task did not already carry.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-writing-plans/SKILL.md (~4526 est. tokens)
