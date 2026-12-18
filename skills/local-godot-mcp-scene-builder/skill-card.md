# skill-card: local-godot-mcp-scene-builder

Build scenes from a written spec, never by improvisation: draft the node/entity tree first, create the container, add children in order, set every required property explicitly (collision shapes are never left null), use project-relative paths only, then run the result to verify. Written for torogao's estate-scene-spec/1 loader as the write-side mirror of fathom's Godot census. Use when generating a scene from a spec in any estate tool, or reviewing an agent-built scene. Trigger keywords: scene builder, plan tree, build from spec, create scene, add node, scene manifest, run to verify.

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
    "skill_md_sha256": "b9dd52acd87020ad9af16ca4fe536c44c2e2d648086e7a47bd8679b4cf64d58f"
  },
  "files": [
    {
      "digest": "sha256:b9dd52acd87020ad9af16ca4fe536c44c2e2d648086e7a47bd8679b4cf64d58f",
      "size": 4293,
      "uri": "skill://local-godot-mcp-scene-builder/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-godot-mcp-scene-builder/flake.lock"
    },
    {
      "digest": "sha256:1879bf1c3758b41289c6b5485f36e8d39380d7490c0ad1b1de243a7422defc46",
      "size": 836,
      "uri": "skill://local-godot-mcp-scene-builder/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Build scenes from a written spec, never by improvisation: draft the node/entity tree first, create the container, add children in order, set every required property explicitly (collision shapes are never left null), use project-relative paths only, then run the result to verify. Written for torogao's estate-scene-spec/1 loader as the write-side mirror of fathom's Godot census. Use when generating a scene from a spec in any estate tool, or reviewing an agent-built scene. Trigger keywords: scene builder, plan tree, build from spec, create scene, add node, scene manifest, run to verify.",
    "license": "Apache-2.0",
    "name": "local-godot-mcp-scene-builder"
  },
  "uri": "skill://local-godot-mcp-scene-builder/SKILL.md"
}
```
