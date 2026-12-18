# skill-card: local-tauri

Tauri 2.13.1 desktop apps in the estate shape: a framework-free core crate owning domain logic/typed errors, and a surface crate that alone depends on Tauri, pins tauri at =2.13.1 and tauri-build at =2.8.1, follows the documented src-tauri app shape (build.rs, tauri.conf.json, capabilities/), exposes the core through #[tauri::command] handlers over managed state, and is tested headlessly through the tauri::test mock-runtime route. Covers the command/IPC model, managed-state model, command error model, the feature graph the scaffold's feature set is chosen against, the idiomatic bootstrap, and procedures for creating a desktop app from the ardor scaffold / wannier cell, adding a command, and upgrading the pinned version. Use when writing/reviewing a Tauri app, tauri commands, tauri.conf.json, capabilities, or a Rust desktop frontend/backend. Trigger keywords: tauri, command, invoke, generate_handler, generate_context, capabilities, MockRuntime, tauri::test, desktop app, src-tauri.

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
    "skill_md_sha256": "88fa7af01edc7bad0c4aea536d4a26153ad4536992e92b293125929ff106c45c"
  },
  "files": [
    {
      "digest": "sha256:88fa7af01edc7bad0c4aea536d4a26153ad4536992e92b293125929ff106c45c",
      "size": 13994,
      "uri": "skill://local-tauri/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tauri/flake.lock"
    },
    {
      "digest": "sha256:041732970d2eddc829636f6dac7aac9e791a7b5771498ed7954ce6a1f6299c94",
      "size": 1187,
      "uri": "skill://local-tauri/flake.nix"
    },
    {
      "digest": "sha256:7d34174896a3c37793d817f8f2da466954d51cd22e5be877d0fdeb50bad0670b",
      "size": 16721,
      "uri": "skill://local-tauri/references/docs-digest.md"
    },
    {
      "digest": "sha256:324479e943b878d52d994d491e1c5a2f1d974fd04f3a5ee7b66b1990e9346d0c",
      "size": 1031,
      "uri": "skill://local-tauri/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Tauri 2.13.1 desktop apps in the estate shape: a framework-free core crate owning domain logic/typed errors, and a surface crate that alone depends on Tauri, pins tauri at =2.13.1 and tauri-build at =2.8.1, follows the documented src-tauri app shape (build.rs, tauri.conf.json, capabilities/), exposes the core through #[tauri::command] handlers over managed state, and is tested headlessly through the tauri::test mock-runtime route. Covers the command/IPC model, managed-state model, command error model, the feature graph the scaffold's feature set is chosen against, the idiomatic bootstrap, and procedures for creating a desktop app from the ardor scaffold / wannier cell, adding a command, and upgrading the pinned version. Use when writing/reviewing a Tauri app, tauri commands, tauri.conf.json, capabilities, or a Rust desktop frontend/backend. Trigger keywords: tauri, command, invoke, generate_handler, generate_context, capabilities, MockRuntime, tauri::test, desktop app, src-tauri.",
    "name": "local-tauri"
  },
  "uri": "skill://local-tauri/SKILL.md"
}
```
