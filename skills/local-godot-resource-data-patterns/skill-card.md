# skill-card: local-godot-resource-data-patterns

Read and lower Godot Resource data in estate terms: shared (flyweight) definitions versus per-instance copies, local-to-scene duplication, nested resource serialisation in .tres files, typed collections, and the string-ID / path discipline that census_godot_project surfaces and the estate-scene-spec/1 lowering must preserve. Use when reading a studied Godot project's data, designing data containers for an ardor title, or deciding whether a value is a shared definition, a copy, or runtime-only state. Trigger keywords: Resource, RefCounted, .tres, local_to_scene, duplicate, flyweight, nested resource, item database.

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
    "skill_md_sha256": "e4cb42c3991ece659df7c7775771af40dce324f412706285dbb550474f038934"
  },
  "files": [
    {
      "digest": "sha256:e4cb42c3991ece659df7c7775771af40dce324f412706285dbb550474f038934",
      "size": 5425,
      "uri": "skill://local-godot-resource-data-patterns/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-godot-resource-data-patterns/flake.lock"
    },
    {
      "digest": "sha256:f340c190075ff1c69325d0255f22fffdef70a7cb24d099b1259271460b5f3840",
      "size": 861,
      "uri": "skill://local-godot-resource-data-patterns/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Read and lower Godot Resource data in estate terms: shared (flyweight) definitions versus per-instance copies, local-to-scene duplication, nested resource serialisation in .tres files, typed collections, and the string-ID / path discipline that census_godot_project surfaces and the estate-scene-spec/1 lowering must preserve. Use when reading a studied Godot project's data, designing data containers for an ardor title, or deciding whether a value is a shared definition, a copy, or runtime-only state. Trigger keywords: Resource, RefCounted, .tres, local_to_scene, duplicate, flyweight, nested resource, item database.",
    "license": "Apache-2.0",
    "name": "local-godot-resource-data-patterns"
  },
  "uri": "skill://local-godot-resource-data-patterns/SKILL.md"
}
```
