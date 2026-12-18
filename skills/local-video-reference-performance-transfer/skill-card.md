# skill-card: local-video-reference-performance-transfer

Transfer a dance/performance from a reference video onto an estate character rig as a frozen torogao-motion-clip/2: BlazePose stage extraction + guarded leg patch, RTMW/DWPose donor for hands and face (MediaPipe is a measured zero on stylized footage), rig extension-to-parity with its census gates, cleanup/retarget, VRMC-discipline spring secondary motion for hair/cloth, the estate face-binding map (mocapface -> Fac_), epsilon-decimation for the 16 MiB envelope, twin-run freeze, the F_b-law Blender bake, a hoyo_toon presentation build, and the hand-finishing op set (torso/root instruments first). All scripts parameterized by a per-character config. Use when asked to mocap a video onto a character, close fidelity gaps in an existing transfer, hand-finish a frozen clip, or run this route for a new character. For code-authored (not extracted) animation see local-animate-a-character.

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
    "skill_md_sha256": "ce9488f64ea1ff6bd462435a9fde70c44ea3491be07e36355f5a8cd8b83903f9"
  },
  "files": [
    {
      "digest": "sha256:ce9488f64ea1ff6bd462435a9fde70c44ea3491be07e36355f5a8cd8b83903f9",
      "size": 12539,
      "uri": "skill://local-video-reference-performance-transfer/SKILL.md"
    },
    {
      "digest": "sha256:7bc4ac98007d27d6ee6fa51da6ab51405d81770f7ce9d27ec9d722cad9e90b72",
      "size": 2197,
      "uri": "skill://local-video-reference-performance-transfer/examples/char_wrenna.json"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-video-reference-performance-transfer/flake.lock"
    },
    {
      "digest": "sha256:0ce8d49bf98a299bf658314599487859a84fd73004483a3af3b57780796c7cbd",
      "size": 1627,
      "uri": "skill://local-video-reference-performance-transfer/flake.nix"
    },
    {
      "digest": "sha256:bf8863160bfba27ecc9a16b3a0311490baef063f801f6f8031787268521102b0",
      "size": 10419,
      "uri": "skill://local-video-reference-performance-transfer/scripts/assemble_v2.py"
    },
    {
      "digest": "sha256:d4635d33d9dcfef2c30624321e06c34dd714f84508833ae2af98ca08b467c675",
      "size": 9925,
      "uri": "skill://local-video-reference-performance-transfer/scripts/bake_compute3.py"
    },
    {
      "digest": "sha256:b27d4ed5005f567aa8eadcb98cd3eb5d9089ce4123304f71c181fbeb6d289287",
      "size": 25425,
      "uri": "skill://local-video-reference-performance-transfer/scripts/bake_render2.py"
    },
    {
      "digest": "sha256:474a33af45b17bb963904fd034117ee9f635ffc6a832557f9b09666dcedc4c7a",
      "size": 3730,
      "uri": "skill://local-video-reference-performance-transfer/scripts/build_extended_rig.py"
    },
    {
      "digest": "sha256:165ad4b81d6c847885a59a8df83f24d7960a4bdec427901c3a82d76c3a4b5f4e",
      "size": 10926,
      "uri": "skill://local-video-reference-performance-transfer/scripts/donor_rtmw.py"
    },
    {
      "digest": "sha256:4de7fd5f427fc546f733d4d90757d9361ac69ba5c938525af7352ab5f572e19e",
      "size": 12450,
      "uri": "skill://local-video-reference-performance-transfer/scripts/extract_v2.py"
    },
    {
      "digest": "sha256:1e535704a878542654cb3904ddceebe919c5dd699498f1804f48b3e4d331d9cb",
      "size": 4597,
      "uri": "skill://local-video-reference-performance-transfer/scripts/facebind.py"
    },
    {
      "digest": "sha256:a26c1b98472875e21928793f23a392ec265336a7a27af9a77d5062f265c1b751",
      "size": 22862,
      "uri": "skill://local-video-reference-performance-transfer/scripts/finish_v3.py"
    },
    {
      "digest": "sha256:06aa942fe1ba8bc4d0ee1562984e9c94a5a4f1434682570a85730bd907a2c1a3",
      "size": 14605,
      "uri": "skill://local-video-reference-performance-transfer/scripts/secondary.py"
    }
  ],
  "frontmatter": {
    "description": "Transfer a dance/performance from a reference video onto an estate character rig as a frozen torogao-motion-clip/2: BlazePose stage extraction + guarded leg patch, RTMW/DWPose donor for hands and face (MediaPipe is a measured zero on stylized footage), rig extension-to-parity with its census gates, cleanup/retarget, VRMC-discipline spring secondary motion for hair/cloth, the estate face-binding map (mocapface -> Fac_), epsilon-decimation for the 16 MiB envelope, twin-run freeze, the F_b-law Blender bake, a hoyo_toon presentation build, and the hand-finishing op set (torso/root instruments first). All scripts parameterized by a per-character config. Use when asked to mocap a video onto a character, close fidelity gaps in an existing transfer, hand-finish a frozen clip, or run this route for a new character. For code-authored (not extracted) animation see local-animate-a-character.",
    "name": "local-video-reference-performance-transfer"
  },
  "uri": "skill://local-video-reference-performance-transfer/SKILL.md"
}
```
