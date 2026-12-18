---
name: local-verify-current-state
description: >-
  Verify current state before deciding: check the remote tip, the
  local checkout, and the live machine or service directly, rather
  than trusting an implementer log, a finish-up record, or an earlier
  session note.
content_label: sfw
metadata:
  evidence:
    strength: independent
    supporting-families: 1
    maturity: provisional
---


# Verify Current State Before Deciding

## Refresh the source of truth

- Check the remote tip directly for every repo a board item names, using a live remote read or a fresh fetch followed by a log of the fetched tip, before stating that work is open, landed or ready to land.

- Compare the local checkout HEAD and dirty state with that remote tip, and treat the primo checkout as the source of truth when a sandbox checkout and primo disagree.

- Check the live machine or live service state for deployed and installed claims rather than trusting an implementer log, a finish up record or an earlier session note.

- Re check any claim that rests on a checkout or log older than the current session, because both stale sources in the evidence produced confident and wrong boards.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-verify-current-state/SKILL.md (~1235 est. tokens)
- .write-lock — 0 bytes
- skill.yaml — 3079 bytes
