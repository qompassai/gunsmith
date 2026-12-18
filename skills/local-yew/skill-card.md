# skill-card: local-yew

Work on Yew 0.23.0 web frontends in the estate shape: a framework-free core crate owning a validated in-memory item store and its typed error, and a surface crate that alone pins yew at =0.23.0 with the ssr feature, renders the store through #[component] function components and the html! macro, and is tested headlessly via the documented ServerRenderer SSR route. Covers the component/render model, the feature graph (csr/ssr/hydration), the idiomatic bootstrap, and checked procedures for creating a web app from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a Yew app, a function component, html! markup, or an SSR render. Trigger keywords: yew, function component, html!, ServerRenderer, SSR, hydration, wasm frontend.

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
    "skill_md_sha256": "75249b5b7e7a28d3d072822e0b0314755fe0ce0204bb0a3f5ccd56b2c4348041"
  },
  "files": [
    {
      "digest": "sha256:75249b5b7e7a28d3d072822e0b0314755fe0ce0204bb0a3f5ccd56b2c4348041",
      "size": 7486,
      "uri": "skill://local-yew/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-yew/flake.lock"
    },
    {
      "digest": "sha256:16b0ac9995480f350c339d18c4eea8733bf6c83f592e50feecbfda33a42f6dd1",
      "size": 1178,
      "uri": "skill://local-yew/flake.nix"
    },
    {
      "digest": "sha256:7e095d5e2c86297674afe23f4fbad11ad7abe77829a5c4e210c9b93bd9e5cc3e",
      "size": 9298,
      "uri": "skill://local-yew/references/docs-digest.md"
    },
    {
      "digest": "sha256:7be3914dd15d2924d62870d32eda05f94760ca205ef7e4d95231ad6c2d7956a7",
      "size": 886,
      "uri": "skill://local-yew/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on Yew 0.23.0 web frontends in the estate shape: a framework-free core crate owning a validated in-memory item store and its typed error, and a surface crate that alone pins yew at =0.23.0 with the ssr feature, renders the store through #[component] function components and the html! macro, and is tested headlessly via the documented ServerRenderer SSR route. Covers the component/render model, the feature graph (csr/ssr/hydration), the idiomatic bootstrap, and checked procedures for creating a web app from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a Yew app, a function component, html! markup, or an SSR render. Trigger keywords: yew, function component, html!, ServerRenderer, SSR, hydration, wasm frontend.",
    "name": "local-yew"
  },
  "uri": "skill://local-yew/SKILL.md"
}
```
