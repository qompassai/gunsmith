# skill-card: local-rocket

Work on Rocket 0.5.4 web services in the estate shape: a framework-free core crate holding the domain service and its typed errors, and a surface crate that alone depends on Rocket, pins rocket at =0.5.4, owns the Rocket builder, managed state, route handlers, guards, and responder mapping, and is exercised headlessly through Rocket's documented local client (rocket::local::blocking). Covers core types and entry points, the idiomatic bootstrap, the routing/handler and forwarding model, managed State, the Responder/Option/Result error model and catchers, and the checked procedures for creating a web service from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a Rocket service, route handlers, request guards, or a Rocket scaffold. Trigger keywords: rocket, rocket.rs, routes!, launch, FromRequest, Responder, managed state, local client, web service.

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
    "skill_md_sha256": "c9c0583ae13c700a8a0193685cc4090f131ed2cc7aba8b07e34d501aae14df5a"
  },
  "files": [
    {
      "digest": "sha256:c9c0583ae13c700a8a0193685cc4090f131ed2cc7aba8b07e34d501aae14df5a",
      "size": 9272,
      "uri": "skill://local-rocket/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-rocket/flake.lock"
    },
    {
      "digest": "sha256:f73aeec19567f6d50b8bfb21d95a0507ce40477249050df11589b01921c0439f",
      "size": 1187,
      "uri": "skill://local-rocket/flake.nix"
    },
    {
      "digest": "sha256:8b7808e8a65029924bc1ebf68dde0e2e99d480cae161af1ef694c9b2461353de",
      "size": 7443,
      "uri": "skill://local-rocket/references/docs-digest.md"
    },
    {
      "digest": "sha256:52ae1cd6c4a897982eae2fd55732bbff310f866123f3c88f701b8c094621f066",
      "size": 829,
      "uri": "skill://local-rocket/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on Rocket 0.5.4 web services in the estate shape: a framework-free core crate holding the domain service and its typed errors, and a surface crate that alone depends on Rocket, pins rocket at =0.5.4, owns the Rocket builder, managed state, route handlers, guards, and responder mapping, and is exercised headlessly through Rocket's documented local client (rocket::local::blocking). Covers core types and entry points, the idiomatic bootstrap, the routing/handler and forwarding model, managed State, the Responder/Option/Result error model and catchers, and the checked procedures for creating a web service from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a Rocket service, route handlers, request guards, or a Rocket scaffold. Trigger keywords: rocket, rocket.rs, routes!, launch, FromRequest, Responder, managed state, local client, web service.",
    "name": "local-rocket"
  },
  "uri": "skill://local-rocket/SKILL.md"
}
```
