# skill-card: local-gpui

Work on GPUI 0.3.0 desktop apps in the estate dual-surface shape: a framework-free core crate holding the domain logic, and TWO surface crates over it — a GPUI surface that alone pins gpui/gpui_platform at =0.3.0 and owns the root view, and a ratatui TUI surface with the same factored operations over the same core — both exercised headlessly (GPUI through the TestAppContext route, the TUI through ratatui's TestBackend) and held to a parity battery. Covers the entity/context model, the gpui_platform bootstrap, the div builder and listener discipline, the feature graph, and checked procedures for creating a dual-surface app from the ardor scaffold / wannier cell, adding a surface unit to both surfaces, and upgrading the pinned version. Use when writing or reviewing a GPUI app, a root view, an Entity, a Render impl, or a dual-surface template. Trigger keywords: gpui, gpui_platform, Entity, TestAppContext, VisualTestContext, Render, dual-surface, dual-app, parity.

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
    "skill_md_sha256": "9a69640e2d6ed4134f549fe7d70b605fc088f3eaed75dcb4f0a37b7ef7834b9b"
  },
  "files": [
    {
      "digest": "sha256:9a69640e2d6ed4134f549fe7d70b605fc088f3eaed75dcb4f0a37b7ef7834b9b",
      "size": 15153,
      "uri": "skill://local-gpui/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-gpui/flake.lock"
    },
    {
      "digest": "sha256:1ad92a2bc359fb749ef2541bdd10dcca508155a51d2ecca651ba73d7f6c6ea94",
      "size": 1238,
      "uri": "skill://local-gpui/flake.nix"
    },
    {
      "digest": "sha256:0c8738ef09535ff9b3b9e223ae97249ac83990959274f9359198b76f40b00ac7",
      "size": 7284,
      "uri": "skill://local-gpui/references/docs-digest.md"
    },
    {
      "digest": "sha256:cdbf18dd1f969a15237afa430f1aacafb4a502a895f48e5acf710f4c31f93caf",
      "size": 943,
      "uri": "skill://local-gpui/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on GPUI 0.3.0 desktop apps in the estate dual-surface shape: a framework-free core crate holding the domain logic, and TWO surface crates over it — a GPUI surface that alone pins gpui/gpui_platform at =0.3.0 and owns the root view, and a ratatui TUI surface with the same factored operations over the same core — both exercised headlessly (GPUI through the TestAppContext route, the TUI through ratatui's TestBackend) and held to a parity battery. Covers the entity/context model, the gpui_platform bootstrap, the div builder and listener discipline, the feature graph, and checked procedures for creating a dual-surface app from the ardor scaffold / wannier cell, adding a surface unit to both surfaces, and upgrading the pinned version. Use when writing or reviewing a GPUI app, a root view, an Entity, a Render impl, or a dual-surface template. Trigger keywords: gpui, gpui_platform, Entity, TestAppContext, VisualTestContext, Render, dual-surface, dual-app, parity.",
    "license": "Apache-2.0",
    "name": "local-gpui"
  },
  "uri": "skill://local-gpui/SKILL.md"
}
```
