# skill-card: local-godot-shaders-basics

Portable shader-effect recipes rewritten for the estate's WGSL/GLSL surfaces: alpha-scissor and alpha-hash dissolve, per-instance hit-flash without breaking batching, triplanar projection for UV-less geometry, wind sway in the vertex stage, depth-based screen-space effects, and the cost rules behind them (branchless selection, vertex-before-fragment work, no macro toggles). Use when porting an effect seen in a Godot project, or authoring one of these effects for torogao/lumen. Extends local-vfx-* and local-particle-dissolve. Trigger keywords: dissolve, hit-flash, instance uniform, triplanar, alpha scissor, alpha hash, wind sway, screen-space effect, depth reconstruction.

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
    "skill_md_sha256": "f69b8b7662f712c95052b86267007536e7f57f6a1c523571204e130354b50ff5"
  },
  "files": [
    {
      "digest": "sha256:f69b8b7662f712c95052b86267007536e7f57f6a1c523571204e130354b50ff5",
      "size": 4796,
      "uri": "skill://local-godot-shaders-basics/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-godot-shaders-basics/flake.lock"
    },
    {
      "digest": "sha256:46a4c612fdd932bcfe9bdeca0922adadf9f2d217bba104d36b3ede089904c193",
      "size": 827,
      "uri": "skill://local-godot-shaders-basics/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Portable shader-effect recipes rewritten for the estate's WGSL/GLSL surfaces: alpha-scissor and alpha-hash dissolve, per-instance hit-flash without breaking batching, triplanar projection for UV-less geometry, wind sway in the vertex stage, depth-based screen-space effects, and the cost rules behind them (branchless selection, vertex-before-fragment work, no macro toggles). Use when porting an effect seen in a Godot project, or authoring one of these effects for torogao/lumen. Extends local-vfx-* and local-particle-dissolve. Trigger keywords: dissolve, hit-flash, instance uniform, triplanar, alpha scissor, alpha hash, wind sway, screen-space effect, depth reconstruction.",
    "license": "Apache-2.0",
    "name": "local-godot-shaders-basics"
  },
  "uri": "skill://local-godot-shaders-basics/SKILL.md"
}
```
