# skill-card: local-f3d-verdict-render

Render cheap, deterministic verdict-pack stills of a mesh with F3D (BSD-3-Clause, upstream binary, hash-pinned via the seat flake): named content-free camera presets (front, three-quarter, profiles, back, top), an 8-frame turntable set, and debug views (edges, normals-as-colour, normal glyphs, depth, armature) — headlessly, with every output PNG pixel-verified before it counts, because raw f3d can exit 0 having written nothing. Use when a torogao/lumen/meister mesh or rig needs a look-check, a verdict pack needs stills, or the Owner wants a fast by-hand viewer for a GLB/glTF/FBX/OBJ/STL/USD asset. This is the cheap first-look rung only: it does NOT replace Blender or the A10.1/A10.2 gates, does no rig/weight/bend analysis, and edits or exports nothing.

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
    "skill_md_sha256": "1c6687ff895e40d07df78992399bd6c015f29c9aa63e3a506d6f5c6222168f07"
  },
  "files": [
    {
      "digest": "sha256:1c6687ff895e40d07df78992399bd6c015f29c9aa63e3a506d6f5c6222168f07",
      "size": 11694,
      "uri": "skill://local-f3d-verdict-render/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-f3d-verdict-render/flake.lock"
    },
    {
      "digest": "sha256:d72719fa254826e8b45fdec655c6bb21b053c348be018ef7c51f1732931068c1",
      "size": 1598,
      "uri": "skill://local-f3d-verdict-render/flake.nix"
    },
    {
      "digest": "sha256:a04c4c40a17db90bdb43dc492a5c8253b859c1ed427ed3cd856044f12b1c69e1",
      "size": 1030,
      "uri": "skill://local-f3d-verdict-render/references/MODEL-VIEWER-ATTRIBUTION.md"
    },
    {
      "digest": "sha256:cfc7749b96f63bd31c3c42b5c471bf756814053e847c10f3eb003417bc523d30",
      "size": 11358,
      "uri": "skill://local-f3d-verdict-render/references/MODEL-VIEWER-LICENCE.txt"
    },
    {
      "digest": "sha256:8923739c8c1b4a02dd9c8cf66da5c2a448235cb5e49e439dd7bbba944ba4fbe1",
      "size": 935194,
      "uri": "skill://local-f3d-verdict-render/references/model-viewer.min.js"
    },
    {
      "digest": "sha256:ab79145a64963f59c7f5cce13f41f1d73beba7ae03f9ff917522c4cae33a7508",
      "size": 5809,
      "uri": "skill://local-f3d-verdict-render/references/verdict-pack-template.html"
    },
    {
      "digest": "sha256:ad635d1f1d6794531d7c77ed08c074b0ba382398e40db564f460333b556d3031",
      "size": 3963,
      "uri": "skill://local-f3d-verdict-render/scripts/f3d-verdict.sh"
    },
    {
      "digest": "sha256:79763393939bf9f7f091e494acbaa12ecd3162b74d45a554e5420ba3996814e3",
      "size": 5068,
      "uri": "skill://local-f3d-verdict-render/scripts/pngcheck.py"
    }
  ],
  "frontmatter": {
    "description": "Render cheap, deterministic verdict-pack stills of a mesh with F3D (BSD-3-Clause, upstream binary, hash-pinned via the seat flake): named content-free camera presets (front, three-quarter, profiles, back, top), an 8-frame turntable set, and debug views (edges, normals-as-colour, normal glyphs, depth, armature) — headlessly, with every output PNG pixel-verified before it counts, because raw f3d can exit 0 having written nothing. Use when a torogao/lumen/meister mesh or rig needs a look-check, a verdict pack needs stills, or the Owner wants a fast by-hand viewer for a GLB/glTF/FBX/OBJ/STL/USD asset. This is the cheap first-look rung only: it does NOT replace Blender or the A10.1/A10.2 gates, does no rig/weight/bend analysis, and edits or exports nothing.",
    "name": "local-f3d-verdict-render"
  },
  "uri": "skill://local-f3d-verdict-render/SKILL.md"
}
```
