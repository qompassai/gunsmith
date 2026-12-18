---
name: local-domain-checker
description: "Check whether domain names are registered, in batches, using keyless public RDAP registry lookups (stdlib-only Python, no accounts, no API keys). Use when the user asks if a domain is taken or available, wants candidate names checked for a project (for example an NTRanch domain for the Ghost mail lane), or needs a registration snapshot before going to a registrar. Verdicts keep no-record separate from available — a registry with no record is reported as available-per-registry, never as confirmed purchasable."
content_label: sfw
---


# Domain Checker

## Purpose

One job: answer "is this domain registered?" from the registries' own
RDAP records — keyless, stdlib-only, no registrar shopping carts — and
report the answer honestly. The honesty rule is the skill: **no record
≠ available.** A registry 404 means the registry has no record; it does
not prove the name can be bought (reservations, registry policy, and
premium pricing can still block it). Unknown stays unknown.

Adapted 2026-11-10 (D-1158) from davidondrej's `domain-checker`, with
estate hardening: sequential polite pacing instead of parallel queries,
a named rate-limited verdict that stops the run, bounded batch and
response sizes, a run deadline, and a date-stamp on every result set.
Source script read in full before adaptation; see
[references/RDAP-NOTES.md](references/RDAP-NOTES.md) for the verdict
semantics and coverage limits.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-domain-checker/SKILL.md (~1306 est. tokens)
- references/RDAP-NOTES.md — 4470 bytes
- scripts/check_domains.py — 14950 bytes
- skill.yaml — 568 bytes
