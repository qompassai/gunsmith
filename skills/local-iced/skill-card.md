# skill-card: local-iced

Work on Iced 0.14.0 desktop applications in the estate shape: a framework-free core crate holding the domain store, and a surface crate that alone pins iced at =0.14.0, owns the Elm-style new/update/view triplet wired through the documented iced::application builder, and is exercised headlessly by driving update directly and through the documented iced_test Simulator. Covers the core types and entry points, the Task/Subscription model, the iced::Error startup-error model, the full feature graph (default features only), and checked procedures for creating a desktop app from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing an Iced app, a Message enum, an update/view pair, or a headless GUI test. Trigger keywords: iced, Element, Message, Task, Subscription, iced_test, Simulator, desktop-app, Elm architecture.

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
    "skill_md_sha256": "850f6cecc1986695c079edbf9ebe72557379c48623255f30af65c12cf522ba6e"
  },
  "files": [
    {
      "digest": "sha256:850f6cecc1986695c079edbf9ebe72557379c48623255f30af65c12cf522ba6e",
      "size": 10814,
      "uri": "skill://local-iced/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-iced/flake.lock"
    },
    {
      "digest": "sha256:6d174abec43682e99939a92b279c14a52225f49ba404915dac0fb8a985c70fe9",
      "size": 1181,
      "uri": "skill://local-iced/flake.nix"
    },
    {
      "digest": "sha256:211aa22600b26cfd61e7da7390f490ad661de95be18600972d95327384ddd982",
      "size": 12417,
      "uri": "skill://local-iced/references/docs-digest.md"
    },
    {
      "digest": "sha256:d68f94f9749d08513d30cd1a5b7f6a9c42f70ecda3edd7251fea9254d1cf9c89",
      "size": 900,
      "uri": "skill://local-iced/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on Iced 0.14.0 desktop applications in the estate shape: a framework-free core crate holding the domain store, and a surface crate that alone pins iced at =0.14.0, owns the Elm-style new/update/view triplet wired through the documented iced::application builder, and is exercised headlessly by driving update directly and through the documented iced_test Simulator. Covers the core types and entry points, the Task/Subscription model, the iced::Error startup-error model, the full feature graph (default features only), and checked procedures for creating a desktop app from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing an Iced app, a Message enum, an update/view pair, or a headless GUI test. Trigger keywords: iced, Element, Message, Task, Subscription, iced_test, Simulator, desktop-app, Elm architecture.",
    "name": "local-iced"
  },
  "uri": "skill://local-iced/SKILL.md"
}
```
