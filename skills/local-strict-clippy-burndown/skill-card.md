# skill-card: local-strict-clippy-burndown

Drive a Rust workspace to strict clippy green (`-D warnings`, all targets, all features) incrementally and reviewably — one full-workspace force-warn scan, a compact per-lint tracker, curative fixes by lint class, one lint per commit. Use when a workspace has accumulated clippy debt, when a repo's clippy gate is red or has named residual diagnostics, or when starting a new Rust workspace that should begin strict.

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
    "skill_md_sha256": "5b5821d0d01a2964c1c41cd1ea935f681860375d152a5957404de1289c9c4f18"
  },
  "files": [
    {
      "digest": "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
      "size": 0,
      "uri": "skill://local-strict-clippy-burndown/.write-lock"
    },
    {
      "digest": "sha256:5b5821d0d01a2964c1c41cd1ea935f681860375d152a5957404de1289c9c4f18",
      "size": 8118,
      "uri": "skill://local-strict-clippy-burndown/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-strict-clippy-burndown/flake.lock"
    },
    {
      "digest": "sha256:c40115019de80092afe7ffbd963a02e5717aa2599f768938dd4afc42030eff43",
      "size": 1563,
      "uri": "skill://local-strict-clippy-burndown/flake.nix"
    },
    {
      "digest": "sha256:7b640cb09e609f61e129c0abbf372bb1c7ee3eb4dc416ca62abbaba738cf244f",
      "size": 3026,
      "uri": "skill://local-strict-clippy-burndown/references/learnings-format.md"
    },
    {
      "digest": "sha256:6936992e8cfd76d5ca6ab85bc0b2298eea0065b5c47f33c8f26a638157a7746f",
      "size": 3286,
      "uri": "skill://local-strict-clippy-burndown/references/lint-policy.md"
    },
    {
      "digest": "sha256:b77c5270ebf00a244fa84876445737f7cb5815d462b97a6302fe16b1e5a2c357",
      "size": 3114,
      "uri": "skill://local-strict-clippy-burndown/scripts/clippy_tracker.py"
    },
    {
      "digest": "sha256:a449eb4493bf3da748753c699573c82369b6808c536adb7eba0d272e51d1ba27",
      "size": 775,
      "uri": "skill://local-strict-clippy-burndown/skill.yaml"
    },
    {
      "digest": "sha256:2ff2b2b0764fc0237c837d92915672557af877fedef289f9589b67db989cad14",
      "size": 273,
      "uri": "skill://local-strict-clippy-burndown/templates/LEARNINGS.md"
    }
  ],
  "frontmatter": {
    "description": "Drive a Rust workspace to strict clippy green (`-D warnings`, all targets, all features) incrementally and reviewably — one full-workspace force-warn scan, a compact per-lint tracker, curative fixes by lint class, one lint per commit. Use when a workspace has accumulated clippy debt, when a repo's clippy gate is red or has named residual diagnostics, or when starting a new Rust workspace that should begin strict.",
    "name": "local-strict-clippy-burndown"
  },
  "uri": "skill://local-strict-clippy-burndown/SKILL.md"
}
```
