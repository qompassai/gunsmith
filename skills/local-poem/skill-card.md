# skill-card: local-poem

Work on Poem 3.1.12 web services in the estate shape: every Poem surface follows the core/surface split — a framework-free core crate (domain model, validated in-memory store, typed errors, serde DTOs) and a surface crate that alone depends on Poem, pins poem at =3.1.12, assembles one Route table, shares state through Data + EndpointExt::data, maps core errors to HTTP statuses at the handler boundary, and exercises its routes headlessly through poem::test::TestClient (feature "test"). Covers the handler / extractor / routing model, the error model, the documented test route, and the checked procedures for creating a web service from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a Poem service, a #[handler] function, a Route table, or a Rust web-service backend. Trigger keywords: poem, #[handler], Route, TestClient, extractor, web-service, poem-web-service.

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
    "skill_md_sha256": "4ae5f5e6dda9a8abfdde9fe59fe39ce62f978ce54a834fbc92b78fb75de0c91e"
  },
  "files": [
    {
      "digest": "sha256:4ae5f5e6dda9a8abfdde9fe59fe39ce62f978ce54a834fbc92b78fb75de0c91e",
      "size": 10861,
      "uri": "skill://local-poem/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-poem/flake.lock"
    },
    {
      "digest": "sha256:880ab5f5b9c0a557c6fc1d1ac7608313bd5b942f41e9b40bc26b99479f7aa7b0",
      "size": 1184,
      "uri": "skill://local-poem/flake.nix"
    },
    {
      "digest": "sha256:ad0be1093fbc7eb84a83289b9d36e83074cb1e7f7dae8775c8b9d9c6dc215240",
      "size": 9363,
      "uri": "skill://local-poem/references/docs-digest.md"
    },
    {
      "digest": "sha256:72008df91f2803875ba376878c957928659c4e8f87f173a73107b9aa2c14e74f",
      "size": 877,
      "uri": "skill://local-poem/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on Poem 3.1.12 web services in the estate shape: every Poem surface follows the core/surface split — a framework-free core crate (domain model, validated in-memory store, typed errors, serde DTOs) and a surface crate that alone depends on Poem, pins poem at =3.1.12, assembles one Route table, shares state through Data + EndpointExt::data, maps core errors to HTTP statuses at the handler boundary, and exercises its routes headlessly through poem::test::TestClient (feature \"test\"). Covers the handler / extractor / routing model, the error model, the documented test route, and the checked procedures for creating a web service from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a Poem service, a #[handler] function, a Route table, or a Rust web-service backend. Trigger keywords: poem, #[handler], Route, TestClient, extractor, web-service, poem-web-service.",
    "name": "local-poem"
  },
  "uri": "skill://local-poem/SKILL.md"
}
```
