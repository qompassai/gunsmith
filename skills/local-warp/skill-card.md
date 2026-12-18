# skill-card: local-warp

Work on Warp 0.4.4 web services in the estate shape: every Warp surface follows the core/surface split — a framework-free core crate holding the domain logic (validated, bounded, in-memory), and a surface crate that alone depends on Warp, pins warp at =0.4.4 with the server and test features enabled, composes its routes as Filters, maps core errors to rejections/status codes at the boundary, and is exercised headlessly through warp::test (no server is started in tests). Covers the Filter composition model, the rejection error model, the idiomatic bootstrap on tokio, and the checked procedures for creating a web service from the ardor scaffold / wannier cell, adding a route, and upgrading the pinned version. Use when writing or reviewing a warp service, a Filter chain, a rejection handler, or a warp::test test. Trigger keywords: warp, Filter, rejection, warp::test, web service, hyper.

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
    "skill_md_sha256": "e80823281515783f5d117b81b8fc5cb294f5bf02d424d1b6970a22befb6571d8"
  },
  "files": [
    {
      "digest": "sha256:e80823281515783f5d117b81b8fc5cb294f5bf02d424d1b6970a22befb6571d8",
      "size": 10875,
      "uri": "skill://local-warp/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-warp/flake.lock"
    },
    {
      "digest": "sha256:ca0b9a8e43efaad5af3789f0f0081ab8cf0af8687e13d9c93ca3556a51918d4d",
      "size": 1181,
      "uri": "skill://local-warp/flake.nix"
    },
    {
      "digest": "sha256:10b6c33fac87f848445ba1e6a7c487d6cb81cab9f3a3ccc3e79b40f796cf12f6",
      "size": 8973,
      "uri": "skill://local-warp/references/docs-digest.md"
    },
    {
      "digest": "sha256:388888fb42023c50b3ffad64d82628d91fe0dd668a324952638595a1b56404ce",
      "size": 840,
      "uri": "skill://local-warp/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on Warp 0.4.4 web services in the estate shape: every Warp surface follows the core/surface split — a framework-free core crate holding the domain logic (validated, bounded, in-memory), and a surface crate that alone depends on Warp, pins warp at =0.4.4 with the server and test features enabled, composes its routes as Filters, maps core errors to rejections/status codes at the boundary, and is exercised headlessly through warp::test (no server is started in tests). Covers the Filter composition model, the rejection error model, the idiomatic bootstrap on tokio, and the checked procedures for creating a web service from the ardor scaffold / wannier cell, adding a route, and upgrading the pinned version. Use when writing or reviewing a warp service, a Filter chain, a rejection handler, or a warp::test test. Trigger keywords: warp, Filter, rejection, warp::test, web service, hyper.",
    "name": "local-warp"
  },
  "uri": "skill://local-warp/SKILL.md"
}
```
