# skill-card: local-axum

Work on Axum 0.8.9 web services in the estate shape: every Axum service follows the core/surface split — a framework-free core crate owning the domain logic and its typed errors, and a surface crate that alone depends on Axum, pins axum at =0.8.9 and tokio at =1.54.2, builds the Router, maps core errors to responses through IntoResponse, shares state through the State extractor as Arc<Mutex<Core>>, and is tested headlessly through the documented tower oneshot route. Covers the Router/handler/extractor model, the Infallible error model, the idiomatic bootstrap, and checked procedures for creating a web service from the ardor scaffold / wannier cell, adding a route, and upgrading the pinned version. Use when writing or reviewing an Axum service, a Router, handlers or extractors, or a Rust web-service backend. Trigger keywords: axum, Router, handler, extractor, IntoResponse, web service, oneshot, tokio serve.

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
    "skill_md_sha256": "e1dc502a319681dc6d0591cf6e0330774c6170489ff92bf38c0e20bf387a0e8e"
  },
  "files": [
    {
      "digest": "sha256:e1dc502a319681dc6d0591cf6e0330774c6170489ff92bf38c0e20bf387a0e8e",
      "size": 10670,
      "uri": "skill://local-axum/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-axum/flake.lock"
    },
    {
      "digest": "sha256:472d98c07d89cc4ee094206ab26e9309b3e1928db9fca83c342f96f6e30c3b67",
      "size": 1184,
      "uri": "skill://local-axum/flake.nix"
    },
    {
      "digest": "sha256:bc6df839b2464721637a1b0632eb5b10545de6d7acc21461af76deeef0997404",
      "size": 10027,
      "uri": "skill://local-axum/references/docs-digest.md"
    },
    {
      "digest": "sha256:27288820c80fb23f4aed166b57c73b0a39294ad02dd184572151bb0d120538f0",
      "size": 932,
      "uri": "skill://local-axum/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on Axum 0.8.9 web services in the estate shape: every Axum service follows the core/surface split — a framework-free core crate owning the domain logic and its typed errors, and a surface crate that alone depends on Axum, pins axum at =0.8.9 and tokio at =1.54.2, builds the Router, maps core errors to responses through IntoResponse, shares state through the State extractor as Arc<Mutex<Core>>, and is tested headlessly through the documented tower oneshot route. Covers the Router/handler/extractor model, the Infallible error model, the idiomatic bootstrap, and checked procedures for creating a web service from the ardor scaffold / wannier cell, adding a route, and upgrading the pinned version. Use when writing or reviewing an Axum service, a Router, handlers or extractors, or a Rust web-service backend. Trigger keywords: axum, Router, handler, extractor, IntoResponse, web service, oneshot, tokio serve.",
    "name": "local-axum"
  },
  "uri": "skill://local-axum/SKILL.md"
}
```
