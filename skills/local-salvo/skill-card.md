# skill-card: local-salvo

Work on Salvo 1.3.0 web services in the estate shape: every Salvo service follows the core/surface split — a framework-free core crate holding the domain state, validation, and bounds, and a surface crate that alone depends on Salvo, pins salvo at =1.3.0, owns the Router tree and the handlers, maps core outcomes to StatusErrors, and is exercised headlessly through salvo::test::TestClient. Covers the handler model (#[handler] functions and stateful Handler structs), routing with {param} and {id:num} wisps, the StatusError error model, the Tokio bootstrap, and checked procedures for creating a web service from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a Salvo service, a Router, a #[handler] endpoint, or a web-service template. Trigger keywords: salvo, Router, #[handler], StatusError, TestClient, web service, hoop, Depot.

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
    "skill_md_sha256": "b2b9ead6802aaaa0f72b74814a4aca30c813acd66923d39fea5aac5d99424897"
  },
  "files": [
    {
      "digest": "sha256:b2b9ead6802aaaa0f72b74814a4aca30c813acd66923d39fea5aac5d99424897",
      "size": 10209,
      "uri": "skill://local-salvo/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-salvo/flake.lock"
    },
    {
      "digest": "sha256:8f7e5c7d76da9b86eef436ea1a5a212b86a6f96027c2f46d5a21d3d00a954d80",
      "size": 1187,
      "uri": "skill://local-salvo/flake.nix"
    },
    {
      "digest": "sha256:5168551fdde2ce2dcea96b7c94717ee22d5e874caf8b509ae98dfd99cb95ac0c",
      "size": 8714,
      "uri": "skill://local-salvo/references/docs-digest.md"
    },
    {
      "digest": "sha256:88848fde4784da05ea53c4c01a846942ec4fd7a464a87020421fbef77bc9f6ee",
      "size": 874,
      "uri": "skill://local-salvo/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on Salvo 1.3.0 web services in the estate shape: every Salvo service follows the core/surface split — a framework-free core crate holding the domain state, validation, and bounds, and a surface crate that alone depends on Salvo, pins salvo at =1.3.0, owns the Router tree and the handlers, maps core outcomes to StatusErrors, and is exercised headlessly through salvo::test::TestClient. Covers the handler model (#[handler] functions and stateful Handler structs), routing with {param} and {id:num} wisps, the StatusError error model, the Tokio bootstrap, and checked procedures for creating a web service from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a Salvo service, a Router, a #[handler] endpoint, or a web-service template. Trigger keywords: salvo, Router, #[handler], StatusError, TestClient, web service, hoop, Depot.",
    "name": "local-salvo"
  },
  "uri": "skill://local-salvo/SKILL.md"
}
```
