# skill-card: local-relm4

Work on Relm4 0.11.0 desktop apps in the estate shape: a framework-free core crate holding the domain store, and a surface crate that alone pins relm4 at =0.11.0, owns the model, the message enum, and a manual SimpleComponent implementation presenting the core store's items, exercised headlessly by driving the component's message logic directly (GTK widget construction is compile-gated only — Relm4 documents no in-process test route). Covers the Elm-style component model, the RelmApp entry point, the error-as-model-state discipline, the feature graph (default features only), and checked procedures for creating a desktop app from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a Relm4 app, a SimpleComponent or Component implementation, a RelmApp bootstrap, or a GTK4 desktop surface. Trigger keywords: relm4, SimpleComponent, Component, RelmApp, ComponentSender, view!, desktop-app, GTK4.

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
    "skill_md_sha256": "209d8bb3050d4fb6f75cb4295c1d93a88203fcf54f8745a020a9dfda01da6a7b"
  },
  "files": [
    {
      "digest": "sha256:209d8bb3050d4fb6f75cb4295c1d93a88203fcf54f8745a020a9dfda01da6a7b",
      "size": 10674,
      "uri": "skill://local-relm4/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-relm4/flake.lock"
    },
    {
      "digest": "sha256:6e1ed0c366ddbaf40b0bf03b2baaf84dfa85ac49f8f59ac513d159deb155a0a3",
      "size": 1187,
      "uri": "skill://local-relm4/flake.nix"
    },
    {
      "digest": "sha256:43bb5ec673ba53769a418e6649dc621903509d8b44d99ba54a48d19cbe9e98ca",
      "size": 11714,
      "uri": "skill://local-relm4/references/docs-digest.md"
    },
    {
      "digest": "sha256:399e26813ab1b13663036e0fc982705fed3e5a7b7e80cd37235ac5c60d351676",
      "size": 836,
      "uri": "skill://local-relm4/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on Relm4 0.11.0 desktop apps in the estate shape: a framework-free core crate holding the domain store, and a surface crate that alone pins relm4 at =0.11.0, owns the model, the message enum, and a manual SimpleComponent implementation presenting the core store's items, exercised headlessly by driving the component's message logic directly (GTK widget construction is compile-gated only — Relm4 documents no in-process test route). Covers the Elm-style component model, the RelmApp entry point, the error-as-model-state discipline, the feature graph (default features only), and checked procedures for creating a desktop app from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a Relm4 app, a SimpleComponent or Component implementation, a RelmApp bootstrap, or a GTK4 desktop surface. Trigger keywords: relm4, SimpleComponent, Component, RelmApp, ComponentSender, view!, desktop-app, GTK4.",
    "name": "local-relm4"
  },
  "uri": "skill://local-relm4/SKILL.md"
}
```
