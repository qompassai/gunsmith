---
name: local-model-route-ladder
description: "Reach a pinned model and effort exactly, or report the pin unserved: an ordered route ladder with a written failure definition per route, proof from the model id echoed in the actual response, and no silent downgrade. Use when a task pins a specific model plus parameters (a reviewer that must be one named model, a coder contract pinned to a named local model, a phlow role, a school shard model), when a pinned lane dies or errors, or when a report must prove which model actually served. Do NOT use for unpinned work where any competent model serves."
content_label: sfw
---


# Model Route Ladder

## Purpose

One job: when a task pins a specific model and parameter set, either that
exact pin serves the task — proven from the response itself — or the task
reports PIN UNSERVED and stops. Never a quiet substitution.

A pin is a contract, not a preference. Pins exist because the result's
meaning depends on which model produced it: a reviewer's verdict is
evidence about *that* reviewer, a coder contract's gate numbers are
evidence about *that* coder, a benchmark run is evidence about *that*
model. A different model answering is not a degraded success; it is a
different experiment wearing the first one's name.

Origin: the pattern was mined from davidondrej's `kimi-review` (evaluated
2026-11-10, D-1158 adaptation 7), which pins one model at one effort and
falls back across five routes rather than ever changing the model. The
estate generalizes it here: any pin, any route family. The proof step
exists because of an estate failure class — the theodolite bridge law
(2026-11-09): a pin in a config file (`expect_version = "1"` against a
five-line version string) can be wired and broken at once, and is
indistinguishable from no wiring until a session is actually probed.
Config is a claim. Only a response is proof.

> The same shape governs serving comparisons: a UUID in an env var is a config claim; residency + throughput are the response — see `local-serve-preflight` for the baseline-validity rule.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-model-route-ladder/SKILL.md (~1885 est. tokens)
- references/ATTEMPT-LOG.md — 2572 bytes
- references/ESTATE-ROUTES.md — 7897 bytes
