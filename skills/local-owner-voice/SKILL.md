---
name: local-owner-voice
description: >-
  Draft or substantially revise text that will be read as the Owner's:
  cover letters, manuscripts, peer reviews, grant and report prose,
  public posts, and project documentation in his name, checked against
  his measured stylometric fingerprint.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  content_label: sfw
---

# The Owner's Writing Voice

> Formerly `local-matt-voice` — renamed 2026-12-10 by Owner ruling, so historical citations of the old name resolve to this skill.

## When this applies

- Draft or substantially revise text that will be read as the Owner's. Cover letters, manuscripts, peer reviews, grant and report prose, public posts, and project documentation in his name.

- Do not use this for code, commit messages, or internal notes.

## Load the profile first

- Read `references/voice-profile.md` in full before drafting. Study the measured fingerprint table, the per-genre section for the genre at hand, and the negative checklist.

- Skim two or three exemplar passages in that genre until the cadence is in ear.

## Pick the register by genre

- Treat letter, commentary, scholarly article, and project prose as near-mirror images. First person, question rate, and assertion density all flip between them, so follow the profile's per-genre sections and do not blend registers.

- Peer review is not profiled yet. No verified Owner-authored review is in the corpus, so say so and draft conservatively from the scholarly register.

## Draft structurally first

- Follow his argument shape. Open with the news or TLDR, then the frame (a distinction or a question), then the evidence, then the obligation.

- Keep the sentence rhythm bimodal, with long evidence sentences and short verdict sentences. If every sentence is the same length, the draft is already wrong.

## Check deterministically

- Run `python3 scripts/check_voice.py <draft-file>` on any draft of 200 words or more. Read the verdict and the top contributing features. The feature list is the revision brief.

- Fix the top features that are genuinely off, such as em-dash stacking, missing short sentences, filler transitions, or register bleed, then re-run.

- Deliver the draft with the final delta and verdict. CLOSE is necessary, not sufficient. The Owner's ear is the final gate, and a draft he has to re-voice has failed even at a good score.

## Hard rules

- Never pad the corpus with agent-written or co-authored text passed off as sole-authored. New corpus pieces enter through the manifest with authorship basis stated, and the fingerprint is rebuilt.

- Quote the Owner only from corpus pieces, verbatim, short, and attributed to the source piece.

- Treat the checker as a measuring instrument, not a target to game. Do not sprinkle semicolons or truncate sentences mechanically to move the delta. Revise the writing and let the score follow.

- Keep register discipline. Scholarly puts numbers first, uses "we" sparingly, and never uses "I". Project prose uses "we" throughout, with TLDR lines and values stated as decisions.

## Files

- Read the profile in `references/voice-profile.md` for the fingerprint, the reading, per-genre guidance, the negative checklist, and validation.

- Read `references/corpus-manifest.md` for every corpus piece with its source, authorship basis, tier, and status. Quarantine and gaps are listed there.

- Treat `references/fingerprint.json` as the numeric reference (feature means and standard deviations, calibrated verdict bands) consumed by the checker.

- Treat `references/stylometry-raw.json` as the raw measurement output.

- Run the measuring tool at `scripts/stylometry.py` (stdlib only) and the draft scorer at `scripts/check_voice.py` (deterministic, no LLM).

## Available connectors

- Use `muse.connector_search` to find other connectors and `muse.skill_search` to find related skills.

- If nothing here fits, look on the web for a maintained API or MCP server and set it up with [Custom Connectors and MCPs](/opt/muse/skills/custom-connector-setup/SKILL.md), or build a custom connector.

## Alternatives for better results

- When no profiled genre fits the piece, draft conservatively from the scholarly register and log the gap in the corpus manifest so the profile can grow.

- When the Owner's ear disagrees with a passing score, keep his reading and treat the miss as a profile or checker gap to record, not as a draft to defend.