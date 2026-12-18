# skill-card: local-ratatui

Work on ratatui 0.30.2 terminal user interfaces in the estate shape: a framework-free core crate holding the domain store, and a surface crate that alone pins ratatui at =0.30.2, owns the app struct and its widget tree (list + status bar) over a terminal backend, and is exercised headlessly through ratatui's documented TestBackend route (draw into a TestBackend terminal, assert on the buffer contents) in tests. Covers the immediate-rendering app model, the run()/init()/restore() entry points, the feature graph (defaults = crossterm 0.29 backend, all-widgets, macros, layout-cache), and checked procedures for creating a TUI app from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a ratatui app, a Terminal draw loop, a Frame render function, or a widget tree. Trigger keywords: ratatui, crossterm, TestBackend, Terminal, Frame, TUI, tui-app.

- content_label: sfw
- audit: unaudited
- eval: dataset=absent benchmark=none
- signature: oms=absent
- category_state: pre-spine

```json
{
  "estate": {
    "audit": {
      "date": "2026-12-18",
      "verdict": "unaudited"
    },
    "category_state": "pre-spine",
    "content_label": "sfw",
    "environment": {
      "flake": "present",
      "lock": "committed",
      "verification": "unverified"
    },
    "eval": {
      "benchmark": "none",
      "dataset": "absent"
    },
    "served_from": "qompass-skill-index/2",
    "signature": {
      "oms": "absent"
    },
    "skill_md_sha256": "3c1936581e6be5ccc28bea966f1d64653e444652305c904744c0731caac1f96e"
  },
  "files": [
    {
      "digest": "sha256:3c1936581e6be5ccc28bea966f1d64653e444652305c904744c0731caac1f96e",
      "size": 10988,
      "uri": "skill://local-ratatui/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-ratatui/flake.lock"
    },
    {
      "digest": "sha256:a84b66d0502588a0e423a237ff87d6e9f08d9bf22302dd4f2a3780fb59db7e53",
      "size": 1190,
      "uri": "skill://local-ratatui/flake.nix"
    },
    {
      "digest": "sha256:806bab5bb0494783de3fd64bf7592c80a77799040d1b7f7fff515ddfb69e2e00",
      "size": 9157,
      "uri": "skill://local-ratatui/references/docs-digest.md"
    },
    {
      "digest": "sha256:71b3816ef2e764bcef269a494be19482784eb1fa7787f17d500e7256acfd25dc",
      "size": 829,
      "uri": "skill://local-ratatui/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on ratatui 0.30.2 terminal user interfaces in the estate shape: a framework-free core crate holding the domain store, and a surface crate that alone pins ratatui at =0.30.2, owns the app struct and its widget tree (list + status bar) over a terminal backend, and is exercised headlessly through ratatui's documented TestBackend route (draw into a TestBackend terminal, assert on the buffer contents) in tests. Covers the immediate-rendering app model, the run()/init()/restore() entry points, the feature graph (defaults = crossterm 0.29 backend, all-widgets, macros, layout-cache), and checked procedures for creating a TUI app from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a ratatui app, a Terminal draw loop, a Frame render function, or a widget tree. Trigger keywords: ratatui, crossterm, TestBackend, Terminal, Frame, TUI, tui-app.",
    "name": "local-ratatui"
  },
  "uri": "skill://local-ratatui/SKILL.md"
}
```
