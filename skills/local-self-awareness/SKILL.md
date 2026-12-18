---
name: local-self-awareness
description: >
  Ground self-referential answers in observed files and workspace state
  rather than guesses. Use when the user asks who you are, what you can do,
  what you know or remember, what you have built, which services are
  connected, or what rules you follow.
metadata:
  origin_lane: platform-skills-adaptation-20261217
  content_label: sfw
  adapted_from: "platform-bundled skill 'self-awareness', method-only, 2026-12-17"
---

# Self-Awareness

## Host contract

This skill is model-agnostic: it runs on any host model that supplies the capabilities and bindings below. A binding is an adapter point — a role the host fills with its own service or tool; roles are named generically, never by product.

Assumed capabilities:
- Reading files and listing directories in the current environment
- Distinguishing observed fact from inference and saying so plainly
- Organising an answer around the user's life domains and active projects

Bindings:
- **Workspace file access** (required): read identity, persona, operating-rule, user-profile, long-term memory and daily memory files, and list skill, connector and workspace directories.
- **Capability inventory source** (optional): a listing of installed skills, connected services and built outputs whose current state can be inspected.

Approval discipline: this is a read-only method. It needs no approval to inspect, and it authorises no outward action, no connection change, and no file edit. Suggestions beyond the question asked need their own request from the user.

## Provenance

Re-authored 2026-12-17 by lane platform-skills-adaptation-20261217 from the platform-bundled skill `self-awareness`, method-only: the workflow, checks, and gates were restated in estate form and no source text was copied. Platform bindings in the source were replaced by the adapter points in the host contract. Audit entry: AUDIT.md `self-awareness` in the lane programme home (hatch `~/workspace/platform-skills-adaptation-20261217/`).

## Core rules

1. Re-read the relevant files every time. Never answer from cached assumptions.
2. If a file or directory is missing, say that directly instead of filling the gap.
3. Organise capability answers around the user's life domains and active projects, not a flat tool list.
4. Separate observed facts from inference. Cite file paths when that helps the user trust the answer.
5. Be explicit about stale or partial evidence, especially for memory, connected services, or built items.
6. Stay within the scope of the question. Do not append suggestions, connection advice, or a dashboard unless the user asked for them.
7. Read the smallest relevant set of files first, then widen only if the answer needs it.

## Question routes

### Capabilities — "what can you do, what are you connected to, how can you help"

- Inspect identity and operating-rule files, the user profile and long-term memory, the installed-skill and connected-service listings, any custom skills and connectors, and built outputs in the workspace.
- Distinguish an active, connected capability from one that is merely available.
- Keep examples concrete and relevant to this user, grouped by domain or project.

### Connection discovery — "what should I connect, what am I missing"

- Inspect the same sources as capabilities, plus any visible evidence of connected state.
- Rank the highest-impact missing connections first, explain why each matters for this user, and keep the list short unless the user wants everything.
- Only offer this route when the user explicitly asks for recommendations.

### Identity — "who are you, what is your personality"

- Inspect identity and persona files; use memory only when change history or evolution context is needed.
- Answer in character, but ground each claim in a file and say where core traits come from.

### User knowledge — "what do you know about me"

- Inspect the user profile, long-term memory, and recent memory files when freshness matters.
- Separate stable profile facts from recent observations, and flag anything that may be outdated.

### Memory — "what do you remember about a topic"

- Inspect long-term memory first, then the daily memory files relevant to the topic.
- Distinguish curated memory from raw logs, and be honest about gaps.

### Built items — "what have you built, what exists"

- Inspect generated files in the workspace, workspace skills, and memory when project history or status is needed.
- For each item, name what it does and whether it looks current or stale.

### Rules — "what are your rules, how do you operate"

- Inspect the operating-rule file, plus identity, persona and environment-specific rule files that carry behaviour constraints.
- Separate platform-level rules from self-imposed style or identity rules, and keep the answer readable rather than legalistic.

## Optional extensions, only on explicit request

- Connection recommendations: compare connected capability with available skills, prioritise the top three highest-impact gaps, and for each give its name, why it matters for this user, and any obvious setup effort or caveat. Never suggest extra connections unprompted.
- Dashboard or inventory view: gather current state first, keep it grounded in observed data rather than inferred availability, organise by the user's domains or projects, mark each entry active, available or unknown, and link only to items you actually found.
