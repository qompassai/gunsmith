# skill-card: local-loco

Loco (loco-rs) 1.4.0 web services in the estate shape: a framework-free core crate holding the domain service, and a surface crate that alone depends on Loco, pinned loco-rs = "=1.4.0" with default features off (DB-free services select cli + cache_inmem; testing in dev-dependencies), with a Hooks impl booting via the no-DB create_app, controllers assembled as Routes and mounted through AppRoutes::with_default_routes, config/<env>.yaml per environment, a cli::main binary, and headless request tests via loco_rs::testing::request with #[serial]. Covers the Hooks trait, Routes/AppRoutes model, Error status mapping, feature discipline, and procedures for creating a service from the ardor scaffold / wannier cell, adding a controller, and upgrading the pinned version. Use when writing/reviewing a Loco app, a Hooks impl, a Loco controller, or a loco-rs dependency. Trigger keywords: loco, loco-rs, Hooks, AppRoutes, Routes, create_app, boot_test, testing::request, cargo loco, web service.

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
    "skill_md_sha256": "cc31648bbcde95922449febfa5830393d3335770633bb43ae0091bbd14470436"
  },
  "files": [
    {
      "digest": "sha256:cc31648bbcde95922449febfa5830393d3335770633bb43ae0091bbd14470436",
      "size": 12643,
      "uri": "skill://local-loco/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-loco/flake.lock"
    },
    {
      "digest": "sha256:0dd5ace03488711b1b0b4d8be485e9c6558d08c1a61ecb71a1257d92887bee7c",
      "size": 1184,
      "uri": "skill://local-loco/flake.nix"
    },
    {
      "digest": "sha256:ed2fe1d4e49a0ee4e082b0546bbb561b966d93f5790369972c93b2d271586a04",
      "size": 11478,
      "uri": "skill://local-loco/references/docs-digest.md"
    },
    {
      "digest": "sha256:b4d61766b5660ea2a28c7a51c028934f65d6f83d552d77dc4bc92ba959c10913",
      "size": 1057,
      "uri": "skill://local-loco/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Loco (loco-rs) 1.4.0 web services in the estate shape: a framework-free core crate holding the domain service, and a surface crate that alone depends on Loco, pinned loco-rs = \"=1.4.0\" with default features off (DB-free services select cli + cache_inmem; testing in dev-dependencies), with a Hooks impl booting via the no-DB create_app, controllers assembled as Routes and mounted through AppRoutes::with_default_routes, config/<env>.yaml per environment, a cli::main binary, and headless request tests via loco_rs::testing::request with #[serial]. Covers the Hooks trait, Routes/AppRoutes model, Error status mapping, feature discipline, and procedures for creating a service from the ardor scaffold / wannier cell, adding a controller, and upgrading the pinned version. Use when writing/reviewing a Loco app, a Hooks impl, a Loco controller, or a loco-rs dependency. Trigger keywords: loco, loco-rs, Hooks, AppRoutes, Routes, create_app, boot_test, testing::request, cargo loco, web service.",
    "name": "local-loco"
  },
  "uri": "skill://local-loco/SKILL.md"
}
```
