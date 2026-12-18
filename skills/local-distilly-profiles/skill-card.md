# skill-card: local-distilly-profiles

The transferable machinery behind generated agent profiles, stripped of any profiling product: a schema-validated profile writer as the only write path (versioned metadata schema, deterministic portable slugs, safe path segments with containment checks, a manifest built from the same metadata), a single host table as the one source of install locations, and per-host install tests that prove a generated profile lands where each host actually looks. Use when authoring or generating estate agent profiles or skill bundles that must be written once and installed, tested, and updated across several agent hosts without hand-edited files. Trigger keywords: profile writer, generated skill, schema-validated profile, per-host install, host table, skill manifest, portable slug.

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
    "skill_md_sha256": "55ba417f00f9b5e1a0798a0614a0f17d2db87f9a46dc191cc34eeef6c97a03f1"
  },
  "files": [
    {
      "digest": "sha256:55ba417f00f9b5e1a0798a0614a0f17d2db87f9a46dc191cc34eeef6c97a03f1",
      "size": 8259,
      "uri": "skill://local-distilly-profiles/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-distilly-profiles/flake.lock"
    },
    {
      "digest": "sha256:f6a9bd15e3d43124e19599099137c3be636bc6e183aeaa16c6f3413bbe91e94a",
      "size": 818,
      "uri": "skill://local-distilly-profiles/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "The transferable machinery behind generated agent profiles, stripped of any profiling product: a schema-validated profile writer as the only write path (versioned metadata schema, deterministic portable slugs, safe path segments with containment checks, a manifest built from the same metadata), a single host table as the one source of install locations, and per-host install tests that prove a generated profile lands where each host actually looks. Use when authoring or generating estate agent profiles or skill bundles that must be written once and installed, tested, and updated across several agent hosts without hand-edited files. Trigger keywords: profile writer, generated skill, schema-validated profile, per-host install, host table, skill manifest, portable slug.",
    "name": "local-distilly-profiles"
  },
  "uri": "skill://local-distilly-profiles/SKILL.md"
}
```
