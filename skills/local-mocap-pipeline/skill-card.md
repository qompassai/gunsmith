# skill-card: local-mocap-pipeline

End-to-end estate character pipeline from an admitted concept to a gated, mocap-animated GLB: concept confirmation gate, mesh intake and clean-up, binding to the 66-bone humanoid rig of record, Mixamo-class FBX retargeting with T-pose to A-pose compensation, weapon-hand mirroring, off-axis yaw re-zeroing, per-clip loop/death handling and size-scaled walk tuning, Verlet secondary-motion baking for cloth and tails, a socket-transform tuner pattern, and a deterministic GLB contract gate (required clips, bones, active rotation channels, clean action names) before any character ships. Use when taking a new character from concept or raw mesh to a rigged, retargeted, contract-gated GLB, or when a retargeted clip clips the torso, swings the wrong hand, faces off-axis, or collapses wrongly on death. Trigger keywords: mocap pipeline, retarget, Mixamo, 66-bone rig, GLB contract, cloth bake, weapon socket, T-pose A-pose compensation.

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
    "skill_md_sha256": "398b65b5c77b037e0819ccb41b35793419d4094c68e1c5d35fd1715f03a9ee25"
  },
  "files": [
    {
      "digest": "sha256:398b65b5c77b037e0819ccb41b35793419d4094c68e1c5d35fd1715f03a9ee25",
      "size": 13710,
      "uri": "skill://local-mocap-pipeline/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-mocap-pipeline/flake.lock"
    },
    {
      "digest": "sha256:39356bc27f2c42359eea389c444a1d9bd80cda4065d6144ca761e57daec4eaa7",
      "size": 809,
      "uri": "skill://local-mocap-pipeline/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "End-to-end estate character pipeline from an admitted concept to a gated, mocap-animated GLB: concept confirmation gate, mesh intake and clean-up, binding to the 66-bone humanoid rig of record, Mixamo-class FBX retargeting with T-pose to A-pose compensation, weapon-hand mirroring, off-axis yaw re-zeroing, per-clip loop/death handling and size-scaled walk tuning, Verlet secondary-motion baking for cloth and tails, a socket-transform tuner pattern, and a deterministic GLB contract gate (required clips, bones, active rotation channels, clean action names) before any character ships. Use when taking a new character from concept or raw mesh to a rigged, retargeted, contract-gated GLB, or when a retargeted clip clips the torso, swings the wrong hand, faces off-axis, or collapses wrongly on death. Trigger keywords: mocap pipeline, retarget, Mixamo, 66-bone rig, GLB contract, cloth bake, weapon socket, T-pose A-pose compensation.",
    "name": "local-mocap-pipeline"
  },
  "uri": "skill://local-mocap-pipeline/SKILL.md"
}
```
