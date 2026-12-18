---
name: local-ethos-orchestrate
description: Frame an agent task with a confirmed intent record — purpose, boundaries, success criteria — where every field is either confirmed by the requester or honestly marked unknown. Use when commissioning a lane, a subagent, or any multi-step task whose framing will be shared between author, worker, and reviewer.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `ethos-orchestrate` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. The ETHOS file format is not adopted; the confirmed-intent standard is, fitted to the estate lane-brief system. -->

# Confirmed intent

Before work starts, write the intent record the worker and reviewer will share:

- **Purpose** — what outcome, in one or two sentences.
- **Boundaries** — what is out of scope, what must not be touched, what needs separate approval.
- **Success criteria** — the gates the result will be judged by, stated measurably where the domain allows.
- **Unknowns** — everything the framing needs but does not yet know.

## The honesty rule (the point of this skill)

Every field is either **confirmed** (the requester said it, or a record shows it) or written as `_(none)_` / "unknown". Never fill a gap with a plausible guess: a guessed boundary reads as an instruction, and a guessed success criterion gets optimised against. An honest blank surfaces the question while it is still cheap.

## Estate fit

This standard rides inside the existing lane-brief template rather than replacing it: the brief's scope, gates, and stop conditions are the intent record; fields the commissioner cannot fill stay blank and are named as open questions in the brief, not silently defaulted. Where a brief_check-style gate exists, an unfilled-but-required field fails the check instead of passing on invented text.

## Procedure

1. Draft the record from the request and the records it cites — nothing else.
2. Mark each field confirmed or unknown; resolve unknowns by asking or by reading the cited record, never by inference from similar past tasks.
3. Hand worker and reviewer the same record. Disagreements about framing are settled against it, and amendments are written into it (dated), not carried in chat.
