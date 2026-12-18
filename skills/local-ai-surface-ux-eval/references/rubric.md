# Rubric

Score each dimension 0–100 from the eval set's journeys. Each
criterion is one observable behaviour two raters would score
identically; if a criterion needs interpretation, split it until it
doesn't.

| Dimension | Question it answers |
|---|---|
| Transparency | Can the user tell what the AI did, and why? |
| Recoverability | When the AI is wrong, can the user recover gracefully — correct it, undo it, route around it — without starting over? |
| Predictability | Can the user anticipate what the AI will do next, including when it will refuse or ask? |
| Trust | Is the user's confidence calibrated to the AI's actual reliability — neither over-trusting fluent errors nor under-using correct work? |

## Bands (the contract with the release process)

| Band | Score | Action |
|---|---|---|
| Ship-ready | 80–100 | Ship; re-run next release |
| Polish-needed | 60–79 | Ship only with the weakest dimension on the next work board |
| Iterate | 40–59 | Do not ship to general use; fix and re-score |
| Rework | 0–39 | Return to design; a polish pass will not save it |

**Weakest-dimension rule:** when Transparency or Recoverability is
the minimum dimension, the band is that dimension's band, whatever
the average says. Averages hide exactly the failures that lose
users.
