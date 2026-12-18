---
name: local-nanolize-run
description: "Run a nano-freeze/1 rewrite: a repository rewritten from scratch into a compact implementation whose selected behavior is proven against checks frozen on the original, under a deterministic verifier neither the author nor the test designer can move. Covers the capability census and Owner feature selection, check strengthening with the per-capability knock-out census, the hash-bound freeze, blind author / blind test-designer roles, sentinel-pair verification with the paper's three-status delivery, and the refusal gates R-1 to R-7. Use when asked to nanolize a repo, shrink or rewrite a codebase while preserving behavior, freeze behavior checks before a rewrite, run a knock-out census on a test suite, or design a verified-compact rewrite of an estate tree."
content_label: sfw
---


# Nanolize Run — verified-compact rewrites under nano-freeze/1

## Purpose

One job: rewrite a repository from scratch into a compact
implementation that provably preserves the behavior the Owner
selected — where "provably" is a property of the tooling, not of any
worker's honesty. The author never sees the checks, the test designer
never sees the new code, the checks freeze under the verifier's sole
control before any new code is tested, and every verdict is bound to
content hashes.

Origin: adapted 2026-12-08 (Owner ruling) from Chen, Mao, Ge, Ren et
al., "nanolize Code with Agents" (NVIDIA Research, arXiv:2612.10354v1).
The estate imports the paper's verification mechanisms — frozen checks,
the knock-out census, the sentinel pair, hash-bound passes — and keeps
its own stronger law where the paper has none: provenance and licence
discipline, and the Owner's eye as the final quality gate. Review and
design of record: `~/workspace/nanolize-review-20261208/REVIEW.md`.
Protocol detail: `references/protocol.md`. What was and was not
consulted: `references/provenance.md`.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-nanolize-run/SKILL.md (~2823 est. tokens)
- references/protocol.md — 3816 bytes
- references/provenance.md — 1719 bytes
- scripts/__pycache__/nano_common.cpython-312.pyc — 10843 bytes
- scripts/freeze.py — 5203 bytes
- scripts/knockout.py — 3501 bytes
- scripts/nano_common.py — 6837 bytes
- scripts/sizecensus.py — 1867 bytes
- scripts/verify.py — 8018 bytes
