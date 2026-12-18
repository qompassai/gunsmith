# skill-card: local-bevy

Work on Bevy 0.20.1 game scenes in the estate shape: a framework-free core crate holding the domain store, and a surface crate that alone pins bevy at =0.20.1 with a minimal headless feature set (default-features off, default_app collection), owns the Plugin, the Resource wrapping the core store, and systems that spawn/sync item entities, exercised headlessly through MinimalPlugins plus counted App::update() calls asserting on ECS world state. Covers ECS model (Component / Resource / system / schedule), Plugin app shape, error model (systems return nothing — validation lives in the core), feature graph the headless set is chosen against, and procedures for creating a scene from the ardor scaffold / wannier cell, adding a surface system, and upgrading the pinned version. Use when writing or reviewing a Bevy App, Plugin, system, Resource, or headless ECS test. Trigger keywords: bevy, ECS, App, Plugin, MinimalPlugins, Resource, Component, system, schedule, game-scene, headless.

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
    "skill_md_sha256": "1f527d9dbf1e26547b1381572fd2b5255fce10617cfdcebde039e152ca1b7407"
  },
  "files": [
    {
      "digest": "sha256:1f527d9dbf1e26547b1381572fd2b5255fce10617cfdcebde039e152ca1b7407",
      "size": 9882,
      "uri": "skill://local-bevy/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-bevy/flake.lock"
    },
    {
      "digest": "sha256:5a35d7481ccb60ed63f167aa9ad8a29313566ea883f8c6b052dc7eaa583c08df",
      "size": 1181,
      "uri": "skill://local-bevy/flake.nix"
    },
    {
      "digest": "sha256:48a8e360c5b0ca063a0b263b599da765f58de52156decaec08134e4ee4371058",
      "size": 9432,
      "uri": "skill://local-bevy/references/docs-digest.md"
    },
    {
      "digest": "sha256:35c8bb8f8772f0c2675c4f37a72c3d9aae9f3982cb0c17e090aa392b9754ee46",
      "size": 857,
      "uri": "skill://local-bevy/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on Bevy 0.20.1 game scenes in the estate shape: a framework-free core crate holding the domain store, and a surface crate that alone pins bevy at =0.20.1 with a minimal headless feature set (default-features off, default_app collection), owns the Plugin, the Resource wrapping the core store, and systems that spawn/sync item entities, exercised headlessly through MinimalPlugins plus counted App::update() calls asserting on ECS world state. Covers ECS model (Component / Resource / system / schedule), Plugin app shape, error model (systems return nothing — validation lives in the core), feature graph the headless set is chosen against, and procedures for creating a scene from the ardor scaffold / wannier cell, adding a surface system, and upgrading the pinned version. Use when writing or reviewing a Bevy App, Plugin, system, Resource, or headless ECS test. Trigger keywords: bevy, ECS, App, Plugin, MinimalPlugins, Resource, Component, system, schedule, game-scene, headless.",
    "name": "local-bevy"
  },
  "uri": "skill://local-bevy/SKILL.md"
}
```
