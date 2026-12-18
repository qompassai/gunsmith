# skill-card: local-uniffi

Work on UniFFI 0.33.0 bindings in the estate shape: a framework-free core crate holding the domain store, and a surface crate that alone pins uniffi at =0.33.0, owns the proc-macro FFI surface (setup_scaffolding!, #[uniffi::export], Record/Error/Object derives), builds as a cdylib, and generates foreign-language bindings with the documented uniffi-bindgen library-mode route (Python is the language of record). Covers the proc-macro model, the feature graph (default features + cli only for bindgen), the error model, and checked procedures for creating a bindings crate from the ardor scaffold / wannier cell, adding an exported unit, and upgrading the pinned version. Use when writing or reviewing a UniFFI surface, an exported function/object, or a generated binding. Trigger keywords: uniffi, setup_scaffolding, uniffi::export, uniffi-bindgen, FFI bindings, cdylib, bindings.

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
    "skill_md_sha256": "4f897869d9f18b7a5d74a3f88b9a6f562969cd10b02a05c839d06986ad39d293"
  },
  "files": [
    {
      "digest": "sha256:4f897869d9f18b7a5d74a3f88b9a6f562969cd10b02a05c839d06986ad39d293",
      "size": 11805,
      "uri": "skill://local-uniffi/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-uniffi/flake.lock"
    },
    {
      "digest": "sha256:287cded8feb0e1f4b5e1fa1845613ec6e8860e8f076d9ea3db1e048657d7afb1",
      "size": 1190,
      "uri": "skill://local-uniffi/flake.nix"
    },
    {
      "digest": "sha256:934e36b65b5b465dab6187e47ab5a8a1c4e4028f25f6373425cb8e30b30b9f32",
      "size": 9360,
      "uri": "skill://local-uniffi/references/docs-digest.md"
    },
    {
      "digest": "sha256:9f4b72797200f5da12536761b5316852b3ef7fcf7fd3493596f8b35914884783",
      "size": 899,
      "uri": "skill://local-uniffi/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on UniFFI 0.33.0 bindings in the estate shape: a framework-free core crate holding the domain store, and a surface crate that alone pins uniffi at =0.33.0, owns the proc-macro FFI surface (setup_scaffolding!, #[uniffi::export], Record/Error/Object derives), builds as a cdylib, and generates foreign-language bindings with the documented uniffi-bindgen library-mode route (Python is the language of record). Covers the proc-macro model, the feature graph (default features + cli only for bindgen), the error model, and checked procedures for creating a bindings crate from the ardor scaffold / wannier cell, adding an exported unit, and upgrading the pinned version. Use when writing or reviewing a UniFFI surface, an exported function/object, or a generated binding. Trigger keywords: uniffi, setup_scaffolding, uniffi::export, uniffi-bindgen, FFI bindings, cdylib, bindings.",
    "name": "local-uniffi"
  },
  "uri": "skill://local-uniffi/SKILL.md"
}
```
