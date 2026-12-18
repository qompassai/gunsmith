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
origin_lane: qompass
content_label: sfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-theodolite/SKILL.md (~859 est. tokens)
