# skill-card: local-scan-wrap

Carry a scanned subject into the estate's standard topology: local photogrammetry (Meshroom/AliceVision) from a photo set, then non-rigid wrapping of a factory standard-topology basemesh onto the scan (NICP with Laplacian-smoothed displacement field, shape-key field transfer), so the result keeps the basemesh's topology, UVs, weights, rig and expression panel while taking its form from the scan. Use when the Owner asks to scan-wrap a subject, fit a basemesh to a scan, build a digital double, or evaluate the MetaHuman/Wrap route locally. Local/free only; MetaHuman itself is grammar study, never a dependency (its licence bars AI training and it cannot carry estate titles).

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
    "skill_md_sha256": "827196defcb92b581c4c1baab0aa4dcaca5681fe4866b87fa194d817a1a6ae85"
  },
  "files": [
    {
      "digest": "sha256:827196defcb92b581c4c1baab0aa4dcaca5681fe4866b87fa194d817a1a6ae85",
      "size": 6701,
      "uri": "skill://local-scan-wrap/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-scan-wrap/flake.lock"
    },
    {
      "digest": "sha256:3765231122a19c8d50e98586996e6437c9c439fd0273886e31a6f9e611093c16",
      "size": 1315,
      "uri": "skill://local-scan-wrap/flake.nix"
    },
    {
      "digest": "sha256:00808a76252ec79f68ff90db5d981c46b635cf5d27c0d82d6321b965f54f6b83",
      "size": 3481,
      "uri": "skill://local-scan-wrap/scripts/bend_gate.py"
    },
    {
      "digest": "sha256:b3422df19720a9930efe44413b8143f5048a900ab053f4c5228cc9c93acd40a5",
      "size": 2529,
      "uri": "skill://local-scan-wrap/scripts/gt_chamfer.py"
    },
    {
      "digest": "sha256:264a4c87a0af25bf06ee006e89952c2e2d2d8eab0f4fd23e8f3a33b63114941a",
      "size": 5167,
      "uri": "skill://local-scan-wrap/scripts/render_photos.py"
    },
    {
      "digest": "sha256:c1245e32b1f244ac6bdd2cea34a12be859be05efe4bfe5d759da80437ca8d08b",
      "size": 2048,
      "uri": "skill://local-scan-wrap/scripts/render_still.py"
    },
    {
      "digest": "sha256:cc2a6f7e716ad99f86c29a025b6d2dd16e8f0c2211b8af7fcada4afdf610d70f",
      "size": 628,
      "uri": "skill://local-scan-wrap/scripts/run_recon.sh"
    },
    {
      "digest": "sha256:bbadc71a7a13189956cf89beb364011d045988e3af5164589e63a7563ebf7eb0",
      "size": 11315,
      "uri": "skill://local-scan-wrap/scripts/wrap.py"
    }
  ],
  "frontmatter": {
    "description": "Carry a scanned subject into the estate's standard topology: local photogrammetry (Meshroom/AliceVision) from a photo set, then non-rigid wrapping of a factory standard-topology basemesh onto the scan (NICP with Laplacian-smoothed displacement field, shape-key field transfer), so the result keeps the basemesh's topology, UVs, weights, rig and expression panel while taking its form from the scan. Use when the Owner asks to scan-wrap a subject, fit a basemesh to a scan, build a digital double, or evaluate the MetaHuman/Wrap route locally. Local/free only; MetaHuman itself is grammar study, never a dependency (its licence bars AI training and it cannot carry estate titles).",
    "name": "local-scan-wrap"
  },
  "uri": "skill://local-scan-wrap/SKILL.md"
}
```
