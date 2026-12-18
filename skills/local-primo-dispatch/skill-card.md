# skill-card: local-primo-dispatch

Dispatch one primo Claude worker at a time with preflight uptake, phase signalling, drift checks and checkpoint handover so chained build work does not die silently or burn the session limit.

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
    "skill_md_sha256": "f4d558cd8547936f617dea1c4578c10c2c127bcb30bf79e809bdc2062da0c162"
  },
  "files": [
    {
      "digest": "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
      "size": 0,
      "uri": "skill://local-primo-dispatch/.write-lock"
    },
    {
      "digest": "sha256:f4d558cd8547936f617dea1c4578c10c2c127bcb30bf79e809bdc2062da0c162",
      "size": 14872,
      "uri": "skill://local-primo-dispatch/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-primo-dispatch/flake.lock"
    },
    {
      "digest": "sha256:eb4d3d4c1baaf9eb6216a4fb5ee0b02665c322d913b1e74daa2ad596d70c79b2",
      "size": 1289,
      "uri": "skill://local-primo-dispatch/flake.nix"
    },
    {
      "digest": "sha256:d1f433bb1a3ac079bdfe5afac5a51cd96349304e4eeda263b877f901d56ee19a",
      "size": 2685,
      "uri": "skill://local-primo-dispatch/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Dispatch one primo Claude worker at a time with preflight uptake, phase signalling, drift checks and checkpoint handover so chained build work does not die silently or burn the session limit.",
    "name": "local-primo-dispatch"
  },
  "uri": "skill://local-primo-dispatch/SKILL.md"
}
```
