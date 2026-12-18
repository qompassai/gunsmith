# skill-card: local-depth-mapped-layers

Image-to-scene: build a camera-projected 2.5D scene from one still plus REGISTERED passes — decoded depth, normals, object-ID mattes, authored roughness — all sharing the reference camera's UV rectangle, split into layers wherever depth jumps, inpainted behind occluders out to the declared camera move, so the still gains occlusion-correct parallax and camera-matched material response. Includes the manifest form (layer record with ranges in scene units), the registration discipline (decode before resize, nearest for categorical IDs, soft coverage kept separate from binary labels), and the relight stage (one raking-key event shown in full material and in clay from the same camera). Use beside scene-3d/1 authoring when a composition exists as a picture and needs depth, a camera move, or relighting. Trigger keywords: depth-mapped layers, image-to-scene, 2.5D projection, registered passes, disocclusion, camera projection, relight layers.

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
    "skill_md_sha256": "719085f5f9c4d00187c9ad8d26cc0a9ad1bf91ecbae783138fadd98ee1184ff3"
  },
  "files": [
    {
      "digest": "sha256:719085f5f9c4d00187c9ad8d26cc0a9ad1bf91ecbae783138fadd98ee1184ff3",
      "size": 8302,
      "uri": "skill://local-depth-mapped-layers/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-depth-mapped-layers/flake.lock"
    },
    {
      "digest": "sha256:5430441af6325224f9b1312a52f01560ad5bd92de0632441b9abf08ee179896a",
      "size": 824,
      "uri": "skill://local-depth-mapped-layers/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Image-to-scene: build a camera-projected 2.5D scene from one still plus REGISTERED passes — decoded depth, normals, object-ID mattes, authored roughness — all sharing the reference camera's UV rectangle, split into layers wherever depth jumps, inpainted behind occluders out to the declared camera move, so the still gains occlusion-correct parallax and camera-matched material response. Includes the manifest form (layer record with ranges in scene units), the registration discipline (decode before resize, nearest for categorical IDs, soft coverage kept separate from binary labels), and the relight stage (one raking-key event shown in full material and in clay from the same camera). Use beside scene-3d/1 authoring when a composition exists as a picture and needs depth, a camera move, or relighting. Trigger keywords: depth-mapped layers, image-to-scene, 2.5D projection, registered passes, disocclusion, camera projection, relight layers.",
    "name": "local-depth-mapped-layers"
  },
  "uri": "skill://local-depth-mapped-layers/SKILL.md"
}
```
