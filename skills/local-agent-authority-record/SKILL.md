---
name: local-agent-authority-record
description: >-
  Write down what an agent may do without asking: one act, one target, who
  approved it, until when, how often, on what evidence, and how it is taken
  back. Ships a record format and a checker that answers allow or refuse.
  Use when an agent needs a standing or one-time permission, when deciding
  whether it has earned more freedom, or when reviewing who may do what. Not
  for choosing the safety layers around agents (local-agent-guardrails), the
  visible boundary an agent shows (local-boundary-card) or past performance
  (local-skill-trust).
license: Apache-2.0
metadata:
  author: Qompass AI
  category: agent-ops
  content_label: sfw
---

# Agent Authority Record

"You can push this time" is easy to say and easy to stretch. Next week the agent
pushes again, to another branch. A written grant keeps its edges.

## Keep the record

Start from `templates/authority.json`. Each grant names:

| Field | Rule |
|---|---|
| `agent`, `action`, `target` | Exactly one each. No wildcards |
| `approver` | A person from the `people` list, never the agent or another agent |
| `granted`, `expires` | At most 90 days apart |
| `uses`, `used` | A one-time approval has `uses: 1` and is spent after that |
| `evidence` | What the approver looked at |
| `revoke` | How to take it back, written before it is needed |

```
python3 scripts/authority.py check record.json
python3 scripts/authority.py decide record.json --agent A --action B --target C
```

`decide` says ALLOW only for an exact match that is in date, unspent and not
revoked. Anything else is REFUSE with the reason, and a broken record refuses
everything. After an allowed act, raise `used` in the same change as the act.

## Some things are never granted

No agent gets to approve, to grant, to edit this record, to change the guard
rails or gates that judge it, to delete the audit log, or to disable the stop
switch. The checker refuses those names outright. A person makes such a change.

## Earning more freedom

1. Start at "asks every time" for each kind of act, not for the whole agent.
2. Widen one act at a time, and only on checked results for that same act. Ten
   good summaries say nothing about deleting files.
3. Set beforehand what narrows it again: a missed check, a surprise, a new
   model, a new tool. Narrowing needs no meeting.
4. Let a grant run out. Renewing is a fresh decision with fresh evidence.

Cost and reversibility set the ceiling. An act that cannot be undone, such as a
payment, a public post or a deletion, stays one-time however good the history is.

## Compare the record with reality

Once a month, list the agents that really run and the keys they really hold, and
hold that list against this record. A key with no grant is the finding that
matters most. So is a grant nobody used.

## Limits

The record decides nothing by itself. It is a file that a careful agent or gate
asks. Real limits come from the keys and permissions the agent holds, so give it
no key that is wider than its grants.

## Validation note

`python3 tests/test_authority.py` makes 21 requests: 9 about ordinary use,
such as the last valid day and a spent approval, and 12 that try to
stretch a grant, such as a longer branch name, an agent approving itself
and a wildcard.

## Provenance

Clean-room adaptation, written 2026-12-17 for Pax's instruction set 7. The
governance skill of one collection was read for topics; the estate's
one-time approval rule set the design. No source text, code or file was
copied, and no source code was run.

- https://github.com/magnus919/agent-skills (MIT, copyright Magnus
  Hedemark, read at commit 61f5575)

Each source skill was audited first with the skill-content audit: CLEAN,
every file used was read. Lane record: `references/CENSUS.md`. Where the
estate's rules differ from the sources, the estate's rules win:

- Approvals can be one-time and are then spent, which the source does not
  have.
- Standing grants end within 90 days, and some acts are never granted.
- The answer comes from a checker, not from the agent reading its own
  permission.
