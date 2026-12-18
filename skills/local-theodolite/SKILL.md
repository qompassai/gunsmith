---
name: local-theodolite
description: >-
  Use theodolite, the estate's headless LSP bridge MCP: pinned
  language-server sessions exposed as 13 closed read tools
  (session_status, diagnostics, hover, definition, references,
  document_symbols, workspace_symbols, code_actions listing-only,
  rename_preview, session_restart) for editor-free contexts —
  primo workers, gates, sandbox agents. Use when a lane needs real
  LSP diagnostics or semantics without an editor, when choosing
  between theodolite and periscope, or when a zero-diagnostics
  result must be verified. Trigger keywords: theodolite, LSP
  bridge, bridge.toml, headless diagnostics, bacon-ls locations,
  copy-route, session_status.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: qompass
  content_label: sfw
---

# Theodolite — headless LSP bridge

Source of record: primo `~/.GH/Qompass/theodolite` (main
`55e9906d`, version 0.3.0, verified 2026-12-02). Census:
`~/workspace/mcp-conformance-20261019/SERVERS.md` §theodolite.
Charter in tree: `docs/CHARTER.md` (routing vs periscope / SCIP /
phlow checks). Where this skill and the tree disagree, the tree wins.

## Posture — closed read surface, by construction

- 13 tools, read class only. There is **no** generic LSP-method
  tool, no `edit_file`, no formatting tool, no
  `workspace/executeCommand` passthrough. `code_actions` lists
  only — payloads are never returned and never executed.
  `rename_preview` previews; it never applies.
- Theodolite owns its own pinned server sessions and never
  touches an editor. Periscope is the opposite (answers through
  the human's live Neovim). Need the human's actual editor
  state → periscope. Need editor-free, reproducible gates →
  theodolite.
- Launch: `theodolite --config <bridge.toml>`; servers are
  config data, not code (bacon-ls = diagnostics owner,
  rust-analyzer = semantics, lua-language-server, serve-d).

## The zero-diagnostics trap (estate-proven, do not relearn)

- A zero count is VERIFIED only with a same-session-shape
  positive control: plant a known error (e.g. E0308), see it
  reported, restore byte-identical, see zero again. A clean
  result without its control is UNVERIFIED, not PASS
  (verifier clause).
- Rust route: the locations file must exist and be current
  **when the session starts** — mid-session creation is not
  picked up. Producer first (`bacon --headless -j bacon-ls` or
  editor bacon), then theodolite. bacon-ls ≥0.23 engages its
  Bacon backend only via `initialization_options
  { useBaconBackend = true }`; single-line `line_format` only.
  Full record: `~/workspace/theodolite-rust-route-review-20261110/REVIEW.md`.
- `session_status` printing `not_started` is not a failure signal.
- Treesitter/LSP caches lag buffer edits: after a rewrite,
  verify extracted ranges against fresh parses before trusting
  positions (AGENTS.md treesitter staleness note).

## Gates

- Before citing diagnostics in a gate: positive control in the
  same session (above), `session_status` recorded, config path
  named. Record gates TRIPPED / HELD-UNTESTED / NOT RUN.
- Suite baseline at census: theodolite main `55e9906d` stated
  152/0 in the programme brief — re-measure before quoting;
  SERVERS.md's last cut record (0.2.1) was 91/0, so counts are
  version-stamped, never floated.

## Bloch

SFW mechanism only; this server and skill are qompassai-side.
