---
name: local-skill-trust
description: >-
  Record and use skill outcome evidence: verification-strength labels,
  maturity tiers with Wilson-interval trust, and outcome-ranked skill
  retrieval (D-1068, from the Zep Agent Skills adaptation pass). Use when
  finishing a task that used a skill (record the outcome), when choosing
  between candidate skills (re-rank by verified outcomes), when a learned
  skill is admitted or promoted (set its evidence block), or when auditing
  whether frontmatter maturity still matches the recorded evidence.
license: Apache-2.0
content_label: sfw
metadata:
  evidence:
    strength: independent
    supporting-families: 4
    maturity: corroborated
---


# Skill Trust — outcome evidence, maturity, and ranking (D-1068)

One job: make the estate's skill catalog carry what Zep Agent Skills
(arXiv:2611.01386v1, §5.4) carries and ours did not — a recorded,
verification-labelled outcome history per skill, a trust number that
stays honest at small n, and retrieval ranking that uses those outcomes
instead of keyword relevance alone. Tool: `~/workspace/bin/skill-trust.py`
(stdlib Python 3.12+). Canonical outcome log: `outcomes.jsonl` beside
this file. Design record: `~/workspace/zep-deltas-20261107/REPORT.md`.

## The schema (for new skills, and existing skills at next revision)

Add one block under the existing `metadata:` mapping in SKILL.md
frontmatter. No other frontmatter change.

```yaml
metadata:
  evidence:
    strength: independent        # none | self-reported | reviewer | independent
    supporting-families: 1       # count of strongly verified attempt families
    maturity: provisional        # provisional | corroborated | established
```

Field contracts:

- **strength** — the verification strength of the evidence the skill's
  admission rests on, set from the *verifier's identity*, never from a
  claim: `independent` = a deterministic gate (test suite, clippy/lint
  gate, checksum/read-back) or the Owner's own verdict; `reviewer` = a
  separate reviewer (another agent/model, or Pax gating a worker's
  output); `self-reported` = the executing agent's own report, unchecked;
  `none` = asserted, no evidence. An agent recording its own work can
  claim at most `self-reported` for it.
- **Recording discipline (Owner ruling, 2026-11-22, decision walk #2 D3)** —
  rated weight comes only from `reviewer` or `independent` records. Lane
  briefs no longer ask a finishing agent to record its own outcomes as the
  default path: Pax records outcomes at gate time with `reviewer`
  verification (or `independent` where a deterministic gate or the Owner's
  verdict supplies it). A lane that does record its own work must label it
  `self-reported` at recording time — bookkeeping only, never presented as
  rated evidence at audit.
- **supporting-families** — how many distinct task attempts (families)
  with strongly verified decisive outcomes support this skill. Retries
  of one task are one family.
- **maturity** — the tier as of the last human promotion: `provisional`
  (1 family), `corroborated` (≥2 families), `established` (Wilson trust
  ≥ 0.60). This field is *declared state*: it changes only by a human
  (Pax/Owner) editing the file after an audit proposes the change.
  Admission and promotion stay human-gated — no auto-admission (D-1068
  keeps the memo's reject of Zep's auto default).

Skills without the block are not defective; they are *unrated*, and the
outcome log carries their state until their next revision adds it.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-skill-trust/SKILL.md (~1802 est. tokens)
- outcomes.jsonl — 879112 bytes
- outcomes.jsonl.bak-20261108-pre-reattribution — 12562 bytes
- outcomes.jsonl.bak-20261115 — 98303 bytes
- outcomes.jsonl.bak-20261117-union — 143553 bytes
- references/TWO-PASS-REVIEW.md — 5537 bytes
- references/category-facet.md — 1623 bytes
- references/skill-categories.json — 27311 bytes
- tests/__pycache__/test_skill_trust.cpython-312.pyc — 18526 bytes
- tests/test_skill_trust.py — 11023 bytes
