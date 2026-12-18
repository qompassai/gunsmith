---
name: local-hyperfine-bench
description: "The estate bench convention: any timing or peak-memory number cited as gate evidence (model trials, gate timings, ingest/census timings, before/after comparisons) is a hyperfine 2.0.0 run — warmup, ≥10 runs, JSON export with per-run peak memory — never a single-sample `time` reading. Covers the pinned install (Nix flake, primo seat), the wrapper invocation, and the exact shape of a compliant citation in a lane record. Use when a lane measures how long or how much memory a command takes and intends to cite the number, or when reviewing a record whose timing claims need checking."
content_label: sfw
---


# Hyperfine Bench — the convention for cited timings

## Purpose

One job: make every number the estate cites as timing evidence mean
the same thing — a distribution, not a sample. Hyperfine
(sharkdp/hyperfine, dual MIT OR Apache-2.0) is adopted as-is and
wrapped, never forked: this skill is the convention, the wrapper, and
the citation shape around it.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-hyperfine-bench/SKILL.md (~1570 est. tokens)
- scripts/hf-bench.sh — 1434 bytes
