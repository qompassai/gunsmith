# skill-card: local-sycamore

Work on Sycamore 0.9.4 web frontends in the estate shape: a framework-free core crate holding the domain store, and a surface crate that alone pins sycamore at =0.9.4, owns the #[component] tree and view! markup, and is exercised headlessly through Sycamore's documented render_to_string SSR route in native tests (the web backend selects SSR on non-wasm targets). Covers the Reactivity v3 signal model, the component/render model, the feature graph (default features only), and checked procedures for creating a web app from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a Sycamore app, a view! tree, a signal, or an SSR render. Trigger keywords: sycamore, view!, create_signal, render_to_string, SSR, web-app, fine-grained reactivity.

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
    "skill_md_sha256": "a3de80587a8dfe904928245663aec22e4b691a3730947da7d532301476a2147e"
  },
  "files": [
    {
      "digest": "sha256:a3de80587a8dfe904928245663aec22e4b691a3730947da7d532301476a2147e",
      "size": 9700,
      "uri": "skill://local-sycamore/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-sycamore/flake.lock"
    },
    {
      "digest": "sha256:0f8040273fd1fdd504c9404637d50191bab83ad6c890dda4f11602d7491e85b2",
      "size": 1190,
      "uri": "skill://local-sycamore/flake.nix"
    },
    {
      "digest": "sha256:2d4bb24a6efc62ce6409a4f7a5008c87b1067ad125efca78d70d4a99aeedd61d",
      "size": 10423,
      "uri": "skill://local-sycamore/references/docs-digest.md"
    },
    {
      "digest": "sha256:649255b3991a00d85a0d72c380d9b3bcaf18fdab25a4fa40657fd903b6989da9",
      "size": 776,
      "uri": "skill://local-sycamore/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on Sycamore 0.9.4 web frontends in the estate shape: a framework-free core crate holding the domain store, and a surface crate that alone pins sycamore at =0.9.4, owns the #[component] tree and view! markup, and is exercised headlessly through Sycamore's documented render_to_string SSR route in native tests (the web backend selects SSR on non-wasm targets). Covers the Reactivity v3 signal model, the component/render model, the feature graph (default features only), and checked procedures for creating a web app from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a Sycamore app, a view! tree, a signal, or an SSR render. Trigger keywords: sycamore, view!, create_signal, render_to_string, SSR, web-app, fine-grained reactivity.",
    "name": "local-sycamore"
  },
  "uri": "skill://local-sycamore/SKILL.md"
}
```
