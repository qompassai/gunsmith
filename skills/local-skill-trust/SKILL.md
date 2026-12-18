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
metadata:
  evidence:
    strength: independent
    supporting-families: 4
    maturity: corroborated
  content_label: sfw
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

## The outcome log

One JSON object per line. Fields:

| field | contract |
|---|---|
| `ts` | ISO 8601 UTC timestamp of the use |
| `skill` | canonical id: directory name, lowercase, `_` folded to `-` |
| `outcome` | `success` \| `failure` \| `partial` \| `abandoned` |
| `verification` | `none` \| `self-reported` \| `reviewer` \| `independent` |
| `verifier` | who/what verified; **required** when verification is `reviewer` or `independent`, else null |
| `family` | task-attempt id; all retries of one attempt share it |
| `evidence` | pointer to the run/report artifact (D-713), or null |
| `seeded` | true only for records backfilled from existing reports; live records are false |

Counting rules (the scorer enforces them): a family's final record is
its outcome; only success/failure outcomes with `reviewer` or
`independent` verification count as supporting families and as *trials*;
partial, abandoned, and weakly verified records are kept as bookkeeping
(`excluded`) and move nothing.

## The statistics

- **Trust** = lower bound of the 95% Wilson score interval of the trial
  success rate. 1/1 → 0.2065; 2/2 → 0.3424; 48/50 → 0.8654; 0 trials → 0.
- **Search weight** = `(k·n/(n+1) + s) / (k + t)`, k = 2 (estate
  parameter: the prior is worth two trials), n = supporting families,
  s/t = trial successes/trials. Verified failures push it below the prior.
- **Ranking** = lexical score × search weight. Candidates with no strong
  evidence (unrated) keep the neutral weight 0.5 — today's outcome-blind
  order is the control and is preserved for them until evidence exists.

## Procedure

1. **After using a skill on a task**, the finishing agent records the
   outcome before reporting done:
   `skill-trust.py record --skill <id> --outcome <o> --verification <v>
   --family <task-id> [--verifier <who> --evidence <path>]
   [--friction <efficiency|friction|waste>]`. The optional friction
   tag (Owner ruling 2026-12-06) is bookkeeping only: it records
   "succeeded wastefully" for Pass 2 of the two-pass review and is
   never read by aggregation — it cannot affect trials, trust, or
   weight.
   Retries of the same task reuse the same `--family`. Claim
   `reviewer`/`independent` only when a named verifier actually checked
   the result, and point `--evidence` at the artifact.
2. **When choosing between skills**, run `muse.skill_search` as usual,
   save the candidate names in order to a JSON file
   (`[{"name": "..."}]` — or include numeric `"lexical"` scores if a
   future search exposes them), then `skill-trust.py rank --candidates
   <file>` and prefer the re-ranked order. Weights can reorder
   candidates; they never make an unlisted skill appear.
3. **Weekly**, the two-pass skill-review cycle (Pax-owned cron
   `skill-two-pass-review`, shape in `references/TWO-PASS-REVIEW.md`)
   runs `skill-trust.py audit`: it compares each declared evidence
   block against the log-computed tier and lists log-only skills. Act on DRIFT lines by editing the
   frontmatter (a promotion) or by recording the missing outcomes —
   never by editing the log's history.
4. **At admission of a new skill**, set its evidence block from the
   candidate record: strength from the admission evidence's verifier,
   supporting-families from the log, maturity `provisional` unless the
   computed tier already justifies more and the human gate agrees.

## Non-goals

No auto-admission, no auto-promotion, no vector retrieval, no change to
`muse.skill_search` itself (the re-ranker consumes its output). The
paper never measured this ranking; the estate adopts it on mechanism
fit, with the outcome-blind order retained as the control for unrated
skills (memo §2, item 9).
