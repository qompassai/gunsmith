# skill-card: local-pose-grid-builder

Builds a measured-position pose grid from keyframe PNGs: registers keyframes to the first frame by FFT phase correlation on the body, measures each frame's head position by normalised cross-correlation template matching, picks grid columns by measured head position rather than time, blends the selected frames onto one median plate with a feathered mask, and emits a debug contact sheet with a sidecar annotation JSON. Use when building a pose grid, a cursor rig, or a 2D companion rig or portrait rig whose keyframe grid must be spaced by measured head position, or when keyframes for a pose grid need body registration before compositing.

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
    "skill_md_sha256": "c2b771c6cc1b90b08b27e4c6257d271deb0b6ac273e07fbf14202d5db5f1255e"
  },
  "files": [
    {
      "digest": "sha256:c2b771c6cc1b90b08b27e4c6257d271deb0b6ac273e07fbf14202d5db5f1255e",
      "size": 4510,
      "uri": "skill://local-pose-grid-builder/SKILL.md"
    },
    {
      "digest": "sha256:d30c920e84e3b6539705885d4a34a6e6b14856cebff3b1e99edee8b7c5fc697b",
      "size": 2763,
      "uri": "skill://local-pose-grid-builder/fixtures/make_fixture.py"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-pose-grid-builder/flake.lock"
    },
    {
      "digest": "sha256:8bbcccd7a2d030b7bb64f56d5275e6dea61e05d0caf7b1d1d0df7cb464334a64",
      "size": 1165,
      "uri": "skill://local-pose-grid-builder/flake.nix"
    },
    {
      "digest": "sha256:85c92c16c4d742b9fae2412e9e3cccc5fe732ef7a26c0d131a6226dcf1cabca2",
      "size": 3531,
      "uri": "skill://local-pose-grid-builder/references/cursor-rig-technique.md"
    },
    {
      "digest": "sha256:77d57fabda330826f18a9e3bf654c541f7ebb38515576b189b00cd08c04af9c5",
      "size": 11838,
      "uri": "skill://local-pose-grid-builder/scripts/pose_grid.py"
    }
  ],
  "frontmatter": {
    "description": "Builds a measured-position pose grid from keyframe PNGs: registers keyframes to the first frame by FFT phase correlation on the body, measures each frame's head position by normalised cross-correlation template matching, picks grid columns by measured head position rather than time, blends the selected frames onto one median plate with a feathered mask, and emits a debug contact sheet with a sidecar annotation JSON. Use when building a pose grid, a cursor rig, or a 2D companion rig or portrait rig whose keyframe grid must be spaced by measured head position, or when keyframes for a pose grid need body registration before compositing.",
    "license": "MIT",
    "name": "local-pose-grid-builder"
  },
  "uri": "skill://local-pose-grid-builder/SKILL.md"
}
```
