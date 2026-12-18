# MISSION.md Format

`MISSION.md` lives at the root of a topic's learning workspace
(`~/workspace/goals/<goal-slug>/learning/`). It captures the _reason_
The Owner is learning this topic. Every teaching decision — what to teach
next, which resources to surface, which exercises to design — traces
back to this document.

Adapted from the format in Matt Pocock's `teach` skill (see
`ATTRIBUTION.md` in this directory), with an estate addition: the
current-level section. The Owner is an expert in adjacent domains learning
as a beginner in this one; a mission that does not state both halves
honestly will pitch lessons at the wrong level.

## Template

```md
# Mission: {Topic}

## Why
{1-3 sentences. The concrete real-world goal. What changes in the Owner's
work or life when he has this skill? Avoid abstract framings like "to
understand X" — push for the underlying outcome.}

## Success looks like
- {A specific, observable thing he will be able to do}
- {Another specific thing}
- {…}

## Current level
{Stated honestly, in his own terms where possible. What he already
knows of this topic, and the adjacent expertise he brings that
transfers — e.g. "no Rust, but reads C, deep systems background from
infrastructure work." This section sets the floor the first lessons
build from, and is revised by learning records as the floor rises.}

## Constraints
- {Time, prior commitments, learning preferences, anything that
  bounds the approach}

## Out of scope
- {Adjacent topics he explicitly does not want to chase right now —
  protects the zone of proximal development}
```

## Rules

- **One mission per workspace.** Two unrelated topics are two
  workspaces, in two goals (or two learning directories in one goal
  only if the goal genuinely owns both).
- **Concrete over abstract.** "Ship a Rust CLI his tools depend on"
  beats "learn Rust." "Review a JWT implementation and find the flaw"
  beats "learn security."
- **Push back on vagueness.** If the Owner cannot articulate why,
  interview him before writing anything. A bad mission is worse than
  no mission.
- **Current level is evidence, not modesty.** Record claimed prior
  knowledge at the depth claimed; learning records will confirm or
  correct it. Do not soften it down or inflate it up.
- **Revise when reality shifts.** Missions change. When the goal
  moves, update this file — with the Owner's confirmation, and a learning
  record capturing the change. Never leave a stale mission steering
  future sessions.
- **Keep it short.** If `MISSION.md` runs past a screen, it has
  stopped being a compass and started being a plan.
