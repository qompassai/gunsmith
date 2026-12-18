# skill-card: local-actix

Work on Actix Web 4.23.0 services in the estate shape: every Actix service follows the core/surface split — a framework-free core crate holding the domain service (validation, storage, invariants), and a surface crate that alone depends on actix-web, pins it at =4.23.0, owns the App, routing, extractors, shared-state registration, and the ResponseError mapping, and is exercised headlessly through actix_web::test. Covers the handler/extractor model, the idiomatic bootstrap, the error model, the documented headless test route, and the checked procedures for creating a web service from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing an actix-web service, an App, a handler, or web extractors. Trigger keywords: actix, actix-web, web service, HttpServer, App, handler, extractor, Responder, ResponseError, init_service.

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
    "skill_md_sha256": "c63c78d5274620d4eeb061d5398d6346efbb586d87891dc6152a04cb7b0ed13e"
  },
  "files": [
    {
      "digest": "sha256:c63c78d5274620d4eeb061d5398d6346efbb586d87891dc6152a04cb7b0ed13e",
      "size": 10914,
      "uri": "skill://local-actix/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-actix/flake.lock"
    },
    {
      "digest": "sha256:c8a709a3d25bbece5bacb4be819af009e7af40b40f623d28898328f00a2f6ca7",
      "size": 1187,
      "uri": "skill://local-actix/flake.nix"
    },
    {
      "digest": "sha256:f904cb66dbb837af1fd8e196d2ccd395124ea7415acdade8c49f59c3d1c90f04",
      "size": 10969,
      "uri": "skill://local-actix/references/docs-digest.md"
    },
    {
      "digest": "sha256:0030b964aeb375c5bfe785a71e41cf2b4568bd477edff9a3a39e9108cba3fae7",
      "size": 848,
      "uri": "skill://local-actix/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on Actix Web 4.23.0 services in the estate shape: every Actix service follows the core/surface split — a framework-free core crate holding the domain service (validation, storage, invariants), and a surface crate that alone depends on actix-web, pins it at =4.23.0, owns the App, routing, extractors, shared-state registration, and the ResponseError mapping, and is exercised headlessly through actix_web::test. Covers the handler/extractor model, the idiomatic bootstrap, the error model, the documented headless test route, and the checked procedures for creating a web service from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing an actix-web service, an App, a handler, or web extractors. Trigger keywords: actix, actix-web, web service, HttpServer, App, handler, extractor, Responder, ResponseError, init_service.",
    "name": "local-actix"
  },
  "uri": "skill://local-actix/SKILL.md"
}
```
