# skill-card: local-rtic

Work on RTIC 2.4.0 embedded applications in the estate shape: a framework-free, no_std core crate holding the domain store, and a surface crate that alone pins rtic at =2.4.0 (thumbv7-backend), owns the #[rtic::app] module for the book's lm3s6965 device class, and shares the core store as an RTIC resource between producer/consumer tasks using the documented .lock() pattern. Covers the core types and entry points (app, shared/local resources, Mutex, pend, spawn), the SRP model, the error model, the full feature graph (one backend feature, none by default), and checked procedures for creating an embedded app from the ardor scaffold / wannier cell, adding a task, and upgrading the pinned version. Use when writing or reviewing an RTIC app, a #[task], a shared resource, or an embedded build gate. Trigger keywords: rtic, #[rtic::app], SRP, shared resource, Mutex lock, dispatcher, lm3s6965, thumbv7m-none-eabi, embedded-task.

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
    "skill_md_sha256": "56c46b4f0356ec699b11b629efbbcba97bc8006610ee8c9a4e9ed5bd8e2624eb"
  },
  "files": [
    {
      "digest": "sha256:56c46b4f0356ec699b11b629efbbcba97bc8006610ee8c9a4e9ed5bd8e2624eb",
      "size": 11166,
      "uri": "skill://local-rtic/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-rtic/flake.lock"
    },
    {
      "digest": "sha256:21669a3981f7b7d6e11f1582f5255c4938b023ccff53ae8aed51e8985344b465",
      "size": 1266,
      "uri": "skill://local-rtic/flake.nix"
    },
    {
      "digest": "sha256:307838c355e64f2db711175a14ced0b7edfb8ff4bc26ec7ae43e3e650199ea0d",
      "size": 11731,
      "uri": "skill://local-rtic/references/docs-digest.md"
    },
    {
      "digest": "sha256:d67fba32f43ee1bd844f2f8fc31c7c2ef9b45816709b5576fc48463243c59ec2",
      "size": 865,
      "uri": "skill://local-rtic/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on RTIC 2.4.0 embedded applications in the estate shape: a framework-free, no_std core crate holding the domain store, and a surface crate that alone pins rtic at =2.4.0 (thumbv7-backend), owns the #[rtic::app] module for the book's lm3s6965 device class, and shares the core store as an RTIC resource between producer/consumer tasks using the documented .lock() pattern. Covers the core types and entry points (app, shared/local resources, Mutex, pend, spawn), the SRP model, the error model, the full feature graph (one backend feature, none by default), and checked procedures for creating an embedded app from the ardor scaffold / wannier cell, adding a task, and upgrading the pinned version. Use when writing or reviewing an RTIC app, a #[task], a shared resource, or an embedded build gate. Trigger keywords: rtic, #[rtic::app], SRP, shared resource, Mutex lock, dispatcher, lm3s6965, thumbv7m-none-eabi, embedded-task.",
    "name": "local-rtic"
  },
  "uri": "skill://local-rtic/SKILL.md"
}
```
