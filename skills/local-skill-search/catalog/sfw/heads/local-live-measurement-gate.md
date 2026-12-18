---
name: local-live-measurement-gate
description: "Measure a risky change against the live system before it ships, then re-measure after. Use when shipping a config flip, a gate or threshold change, a rule or verdict-logic change, a filter, a migration, or a new default — any change whose failure mode is probabilistic rather than binary, where tests can pass while the change is wrong on real data. Assemble 10 to 20 real cases from the live surface, run the change in shadow or dry mode, record occurrence rates per failure class, ship only with the measured rates in the report, and re-measure on the same case set within a day of shipping. The live-measurement half of D-713."
content_label: sfw
---


# Live Measurement Gate

**Adopted 2026-11-10** (Owner ruling D-1158; folded from
davidondrej's `risky-changes` skill — see Credit. Not imported
whole: the estate-shaped mechanism lives here, the source's
research-first and SaaS material does not.)

## Purpose

One job: stop changes that pass every test and are still wrong on
the live system.

Tests check code correctness. They do not check whether the new
behaviour *occurs at the right rate* on real data. The source
skill's founding case is a filter that passed every test and
silently disabled ~99% of the feature on live data. The estate's
own case is worker-watch v2: its verdict logic was internally
consistent, and on the night of 2026-11-09 it still cried wolf
four times — two live drivers declared DEAD, two waiting drivers
declared STALLED — because nothing had measured its verdicts
against the live fleet it watches.

D-713 (provenance-first number checking) governs how numbers are
*reported*: every number cites its run artifact, and an
unverifiable number routes to REVIEW. This skill is the half
D-713 lacks — how the numbers are *produced before a ship*: a
risky change earns its rates by measurement against the live
surface, in dry mode, before anyone is asked to accept it.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-live-measurement-gate/SKILL.md (~2301 est. tokens)
- references/gate-record-template.md — 2458 bytes
- references/worked-example-worker-watch-v3.md — 5648 bytes
