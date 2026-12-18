# skill-card: local-fyrox

Work on Fyrox 1.0.1 game scenes in the estate shape: a framework-free core crate holding the domain store, and a surface crate that alone pins fyrox at =1.0.1, owns a Fyrox Scene whose node graph mirrors the core store, and carries a plugin-shaped controller implementing the documented Plugin trait over the store, exercised headlessly at scene-graph level (Scene::new, builders, Scene::update — no engine window) in tests. Covers the Scene/Graph model, the Plugin trait shape and its derive bounds, the Executor bootstrap, the feature graph (default fyrox-impl route; dylib not used), and checked procedures for creating a game scene from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a Fyrox scene, a Graph, a Plugin, or a scene node builder. Trigger keywords: fyrox, Scene, Graph, Plugin, PivotBuilder, BaseBuilder, game-scene, Executor.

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
    "skill_md_sha256": "e180683ba104342e127a102e28e0808ccfbaf5ddd6ca15eec8973a1fab52f3af"
  },
  "files": [
    {
      "digest": "sha256:e180683ba104342e127a102e28e0808ccfbaf5ddd6ca15eec8973a1fab52f3af",
      "size": 10930,
      "uri": "skill://local-fyrox/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-fyrox/flake.lock"
    },
    {
      "digest": "sha256:704da0f33b2febb339111407bb35b13849ee514a0fe0928c98e6dd5e02dcaf29",
      "size": 1184,
      "uri": "skill://local-fyrox/flake.nix"
    },
    {
      "digest": "sha256:38680b51e1229a2d7266fa2bc261e16ca7ada3f7c59537ceeac5d6f203a20a12",
      "size": 10477,
      "uri": "skill://local-fyrox/references/docs-digest.md"
    },
    {
      "digest": "sha256:16c329e0b4bd1d9f661f5970e0dd78d18d0ca14446cab55cff2a15f83fa402de",
      "size": 834,
      "uri": "skill://local-fyrox/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on Fyrox 1.0.1 game scenes in the estate shape: a framework-free core crate holding the domain store, and a surface crate that alone pins fyrox at =1.0.1, owns a Fyrox Scene whose node graph mirrors the core store, and carries a plugin-shaped controller implementing the documented Plugin trait over the store, exercised headlessly at scene-graph level (Scene::new, builders, Scene::update — no engine window) in tests. Covers the Scene/Graph model, the Plugin trait shape and its derive bounds, the Executor bootstrap, the feature graph (default fyrox-impl route; dylib not used), and checked procedures for creating a game scene from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a Fyrox scene, a Graph, a Plugin, or a scene node builder. Trigger keywords: fyrox, Scene, Graph, Plugin, PivotBuilder, BaseBuilder, game-scene, Executor.",
    "name": "local-fyrox"
  },
  "uri": "skill://local-fyrox/SKILL.md"
}
```
