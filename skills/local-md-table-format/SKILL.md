---
name: local-md-table-format
description: "Align GitHub-flavoured markdown tables by display width in plain-text contexts: find table blocks, validate them, recompute column widths by display width (markup stripped, code-span contents kept, East-Asian wide characters counted double), and re-pad cells honouring the separator row's alignment. Stdlib-only Python, no state. Use when records or reports need aligned markdown tables, or a table renders ragged in a monospace context. Explicitly NOT an MCP tool: no state, no enforcement, no daemon."
metadata:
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

## Workflow

1. **Run the bundled formatter**, resolved relative to this SKILL.md:

   ```sh
   python3 <skill-dir>/scripts/md_table_format.py [FILE ...]
   ```

   With no files it reads stdin and writes stdout. Exit codes: 0 ok,
   2 usage/IO error.
2. **Check the diff.** Only table blocks change; prose and invalid
   (ragged or separator-less) blocks pass through byte-identical.
3. **Run the tests after any edit** to the script:

   ```sh
   cd <skill-dir>/tests && PYTHONPATH=<skill-dir>/scripts python3 -m unittest test_md_table_format -v
   ```

   The expected outputs are written out in full, so a pass cannot be a
   pass-through accident.

## Rules

- A block is a table only when every row has the same number of cells
  and one row is a separator (`---`, `:--`, `--:`, `:-:`).
- Display width strips markdown markup and link targets, keeps
  code-span contents verbatim, and counts East-Asian wide/fullwidth
  characters as 2.
- Minimum column width is 3; alignment comes from the separator row
  (left default, right, center).
