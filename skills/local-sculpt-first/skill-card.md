# skill-card: local-sculpt-first

Sculpt-first hero character pipeline in Blender (the estate's local route for the industry ZBrush-class workflow): blockout -> high-res sculpt (primary/secondary/tertiary) -> manual retopology with authored loop clusters -> authored UV seams -> high-to-low bake (normal/AO/albedo) -> texture -> rig/skin -> estate gates. Use when a hero character needs sculpted form the parametric factory cannot author, when distilling a sculpt's lessons into factory spec (generative-first), or when diagnosing sculpt/bake/retopo failures. Proven end-to-end on Wrenna (industry-methods programme Lane 3, 2026-12-04); every rule below names the build moment and gate that proved it.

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
    "skill_md_sha256": "04c5fe5d7ab11ee8ff242c7ce8453a658db8566bbb763d78f8e6bd5419dfdca4"
  },
  "files": [
    {
      "digest": "sha256:04c5fe5d7ab11ee8ff242c7ce8453a658db8566bbb763d78f8e6bd5419dfdca4",
      "size": 6001,
      "uri": "skill://local-sculpt-first/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-sculpt-first/flake.lock"
    },
    {
      "digest": "sha256:b91a23de3bb01704cc4182ed5d08bf6dffb9222a9e353efc3ce374d74161f9c5",
      "size": 803,
      "uri": "skill://local-sculpt-first/flake.nix"
    },
    {
      "digest": "sha256:2a5a0e4c9223f7d243058d0eb4ad05299403e7e8e5f172b0ab2a697f6b155cc6",
      "size": 781,
      "uri": "skill://local-sculpt-first/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Sculpt-first hero character pipeline in Blender (the estate's local route for the industry ZBrush-class workflow): blockout -> high-res sculpt (primary/secondary/tertiary) -> manual retopology with authored loop clusters -> authored UV seams -> high-to-low bake (normal/AO/albedo) -> texture -> rig/skin -> estate gates. Use when a hero character needs sculpted form the parametric factory cannot author, when distilling a sculpt's lessons into factory spec (generative-first), or when diagnosing sculpt/bake/retopo failures. Proven end-to-end on Wrenna (industry-methods programme Lane 3, 2026-12-04); every rule below names the build moment and gate that proved it.",
    "name": "local-sculpt-first"
  },
  "uri": "skill://local-sculpt-first/SKILL.md"
}
```
