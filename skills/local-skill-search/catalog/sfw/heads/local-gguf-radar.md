---
name: local-gguf-radar
description: >-
  Run gguf-radar, the estate's GGUF intake scanner, from its /opt
  install: scan/compare-template/sanitize, the exit-code contract
  (0 pass, 2 block, 1 unreadable-block), and the intake law (every
  GGUF is scanned BEFORE first load; FAIL blocks loading, serving,
  and agent use; quarantine by MOVE, never delete on scan
  authority). Use when a GGUF artefact enters the estate, when a
  scan verdict needs citing, or when checking the scanner's own
  version and control hashes. Trigger keywords: gguf-radar, GGUF
  scan, intake gate, quarantine, sanitize, scan --no-color.
origin_lane: qompassai
content_label: sfw
---


# gguf-radar — GGUF intake scanner (install of record)

## Install of record (/opt) — 2026-12-08

- Binary: `/opt/gguf-radar/bin/gguf-radar` (sha256
  `627226d9…`), upstream **v0.1.4**, source commit
  `9145f175` (Root0ne/gguf-radar — the install of record
  comes from that repo only).
- Specs of record: `/opt/gguf-radar/specs/VERSION.md`
  carries the scanner, reference-fixture, and
  template-store sha256 set; controls live beside it
  (crafted fixtures, template store, `controls_b.py`).
  Card: `/opt/gguf-radar/specs/agent-card.json`. No
  config artefacts by design; no server.json (CLI
  binding on the card).


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-gguf-radar/SKILL.md (~505 est. tokens)
