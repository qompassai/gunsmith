---
name: local-agent-guardrails
description: "Deterministic pre-execution guard for catastrophic shell commands, built from one ERE denylist of estate incident patterns covering destructive git, recursive deletes of root or home, disk and device writes, credential store reads and exfiltration shapes, self-matching process kills, and fork bombs. The guard fails closed when its patterns file is missing or invalid. Use when asked to guard this command, when asked whether a command is safe to run, when writing worker briefs that include destructive or destructive-adjacent steps, and alongside local-git-wip-guard as its deterministic complement."
content_label: sfw
---


# Agent Guardrails — deterministic catastrophic-command guard

## Purpose

One job: stop catastrophic shell commands *before* they run, with a
deterministic checker instead of an agent's in-the-moment judgment.

Origin: adapted 2026-11-10 (Owner ruling D-1158) from davidondrej's
`global-agent-guardrails` — one patterns file feeding a pre-execution
hook across harnesses. The mechanism is his; the patterns are ours,
written from this estate's incident history (the 2026-09-25 WIP wipe
that created `local-git-wip-guard`, the primo waiter-loop pgrep
self-match trap, the pass-store discipline). His patterns file was
never published, so nothing of his list could be imported anyway.

**The one design decision reversed, stated plainly:** the source
guard fails *open* — if its patterns file (or `jq`) is missing, it
allows everything, so a broken install is indistinguishable from
protection. The estate guard fails **closed** for the catastrophic
subset: patterns file missing, unreadable, empty, or invalid →
the checker denies and names the failure (`guard-unavailable` /
`guard-invalid-pattern`). A guard that cannot inspect does not wave
commands through.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-agent-guardrails/SKILL.md (~3145 est. tokens)
- references/__pycache__/guard_check.cpython-312.pyc — 18327 bytes
- references/__pycache__/test_guard.cpython-312.pyc — 18992 bytes
- references/guard_check.py — 15674 bytes
- references/patterns-tainted.txt — 3616 bytes
- references/patterns.txt — 3631 bytes
- references/test_guard.py — 18171 bytes
- references/wiring.md — 8259 bytes
