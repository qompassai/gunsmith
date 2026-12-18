# State matrix

One matrix per screen:

| State | Trigger | What changes | Actions available |
|---|---|---|---|
| Default | screen opens | — | primary task actions |
| Loading | async fetch starts | skeleton/progress named | none (or cancel, if real) |
| Empty | zero results | empty message + first action offered | create/import |
| Error | failure class named | message + recovery path | retry / back |
| Success | task completes | confirmation + next step | continue |
| Disabled | precondition unmet | control visibly inert, reason reachable | — |
| Focus | keyboard/touch traversal | focus indicator, order stated | all |

Flow-level rows, mandatory for any screen inside a mode (wizard,
queue walk, guided pass): where each exit lands; what an outside
event does mid-mode (new message, another item opened) and what the
user sees next; how the user re-enters and whether progress is kept.

Minimum set by screen type: forms add invalid + submitting +
partial-save; lists add loading + empty + error + stale; destructive
actions add confirm + undo-or-irreversible-stated. A state that
cannot happen on this screen is struck with the reason, not silently
omitted.
