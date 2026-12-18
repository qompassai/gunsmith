---
name: local-md-table-format
description: "Align GitHub-flavoured markdown tables by display width in plain-text contexts: find table blocks, validate them, recompute column widths by display width (markup stripped, code-span contents kept, East-Asian wide characters counted double), and re-pad cells honouring the separator row's alignment. Stdlib-only Python, no state. Use when records or reports need aligned markdown tables, or a table renders ragged in a monospace context. Explicitly NOT an MCP tool: no state, no enforcement, no daemon."
content_label: sfw
---


# Markdown Table Format

## Purpose

One job: make GitHub-flavoured markdown tables line up in plain-text
contexts (records, reports, lane files) by re-padding every cell to its
column's display width. Invalid blocks pass through unchanged — the
formatter never mangles prose or a ragged table it cannot validate.

Clean-room mechanism (2026-12-07 opencode plugin intake, proposal P5):
re-derived from the *behaviour* of `opencode-md-table-formatter` 0.0.6,
no plugin code copied. Promoted into this skill 2026-12-08 (decision
walk items #18/#19). This is a text utility, not a service: it holds no
state and makes no decisions a caller could not recompute, so it is a
skill — **explicitly not an MCP tool** (estate skill-first doctrine: no
state, no enforcement, no daemon, no multi-client reach).


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-md-table-format/SKILL.md (~605 est. tokens)
- scripts/__pycache__/md_table_format.cpython-312.pyc — 9207 bytes
- scripts/md_table_format.py — 5023 bytes
- skill.yaml — 413 bytes
- tests/__pycache__/test_md_table_format.cpython-312.pyc — 3043 bytes
- tests/test_md_table_format.py — 2033 bytes
