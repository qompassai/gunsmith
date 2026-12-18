# skill-card: local-godot-composition

Entity composition discipline for ardor/torogao/lumen authoring: an entity is an orchestrator root plus single-responsibility components (health, velocity, hitbox, status, input, visual sync); components report up by events and receive work by calls down; dependencies are injected explicitly, never discovered by tree position; state lives as child state where that is the model. Use when designing an entity, splitting a god-object script, or reviewing component wiring in a scene spec. Trigger keywords: composition, orchestrator, has-a, component, health component, velocity component, signal up method down, dependency injection.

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
    "skill_md_sha256": "d451b0939dd52b5aff83f1b28c80bcc645c4029a5b1db3cf9d884c0172473403"
  },
  "files": [
    {
      "digest": "sha256:d451b0939dd52b5aff83f1b28c80bcc645c4029a5b1db3cf9d884c0172473403",
      "size": 4439,
      "uri": "skill://local-godot-composition/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-godot-composition/flake.lock"
    },
    {
      "digest": "sha256:22e5e97d2d46c799e69f9439174ab91467f006599a021b82f0d08ece135215da",
      "size": 818,
      "uri": "skill://local-godot-composition/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Entity composition discipline for ardor/torogao/lumen authoring: an entity is an orchestrator root plus single-responsibility components (health, velocity, hitbox, status, input, visual sync); components report up by events and receive work by calls down; dependencies are injected explicitly, never discovered by tree position; state lives as child state where that is the model. Use when designing an entity, splitting a god-object script, or reviewing component wiring in a scene spec. Trigger keywords: composition, orchestrator, has-a, component, health component, velocity component, signal up method down, dependency injection.",
    "license": "Apache-2.0",
    "name": "local-godot-composition"
  },
  "uri": "skill://local-godot-composition/SKILL.md"
}
```
