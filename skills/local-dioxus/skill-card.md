# skill-card: local-dioxus

Work on Dioxus 0.7.10 web apps in the estate shape: every Dioxus app follows the core/surface split — a framework-free core crate owning the domain logic and its typed errors, and a surface crate that alone depends on Dioxus, pins dioxus at =0.7.10 and dioxus-ssr at =0.7.10, declares the component tree with rsx!, takes core data in as component props, and is tested headlessly through the documented SSR route (VirtualDom + dioxus_ssr::render). Covers the component / render model, the signals state model, the CapturedError error model, the feature graph the scaffold's feature set is chosen against, the idiomatic bootstrap, and checked procedures for creating a web app from the ardor scaffold / wannier cell, adding a component, and upgrading the pinned version. Use when writing or reviewing a Dioxus app, rsx! components, VirtualDom rendering, or a Rust web frontend. Trigger keywords: dioxus, rsx, component, VirtualDom, use_signal, dioxus-ssr, SSR, web app, launch.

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
    "skill_md_sha256": "489c26aace5fbefd4315f2f1a5490ae653431762c408e77f891cc53155d4ba09"
  },
  "files": [
    {
      "digest": "sha256:489c26aace5fbefd4315f2f1a5490ae653431762c408e77f891cc53155d4ba09",
      "size": 10529,
      "uri": "skill://local-dioxus/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-dioxus/flake.lock"
    },
    {
      "digest": "sha256:d278c842687cb2f6d4d696308bb411af43da149d612a42f2126a76c14ed940a2",
      "size": 1190,
      "uri": "skill://local-dioxus/flake.nix"
    },
    {
      "digest": "sha256:c5aeaef18bbd4abc534fba8d9233b18b26af9c9393900b61b483df93db1ca61f",
      "size": 10914,
      "uri": "skill://local-dioxus/references/docs-digest.md"
    },
    {
      "digest": "sha256:dc1b0cfc7cbcd8ea0be7276becee1be2d774da6472c306f4e5e4a5bd3684a6af",
      "size": 930,
      "uri": "skill://local-dioxus/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on Dioxus 0.7.10 web apps in the estate shape: every Dioxus app follows the core/surface split — a framework-free core crate owning the domain logic and its typed errors, and a surface crate that alone depends on Dioxus, pins dioxus at =0.7.10 and dioxus-ssr at =0.7.10, declares the component tree with rsx!, takes core data in as component props, and is tested headlessly through the documented SSR route (VirtualDom + dioxus_ssr::render). Covers the component / render model, the signals state model, the CapturedError error model, the feature graph the scaffold's feature set is chosen against, the idiomatic bootstrap, and checked procedures for creating a web app from the ardor scaffold / wannier cell, adding a component, and upgrading the pinned version. Use when writing or reviewing a Dioxus app, rsx! components, VirtualDom rendering, or a Rust web frontend. Trigger keywords: dioxus, rsx, component, VirtualDom, use_signal, dioxus-ssr, SSR, web app, launch.",
    "name": "local-dioxus"
  },
  "uri": "skill://local-dioxus/SKILL.md"
}
```
