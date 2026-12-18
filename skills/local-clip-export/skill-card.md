# skill-card: local-clip-export

Export a torogao-motion-clip/2 clip with a loss report that reconciles: the gated clip-export tool (torogao-format, branch pax/h4-exporters-g8-20261211) writes a glTF GLB or Unity Humanoid muscle-curve JSON (torogao-unity-humanoid/1), and every channel carries a predicted-vs-measured loss ledger — the gate refuses to write an artefact whose round-trip does not reconcile. Use when a clip must leave the estate format for an engine (glTF is the Bevy route), reviewing an export's fidelity, or interpreting a loss report. Trigger keywords: clip export, clip-export, loss report, H4, glTF export, unity humanoid, muscle curve, TG-EXPORT, reconciliation. Also carries video segment-list discipline: an edit over a media file is a list of (in, out, label, tags) segments, every export a pure function of that list, and stream-copy cuts declare their keyframe snap in the export record instead of hiding it. Trigger keywords: segment list, stream-copy, lossless cut, EDL, chapters, keyframe snap.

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
    "skill_md_sha256": "2070bcbc0684e1c93c9c5716f2799461c430e384857b200630f41a2510d066e1"
  },
  "files": [
    {
      "digest": "sha256:2070bcbc0684e1c93c9c5716f2799461c430e384857b200630f41a2510d066e1",
      "size": 10024,
      "uri": "skill://local-clip-export/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-clip-export/flake.lock"
    },
    {
      "digest": "sha256:05c60eeb5f25439beec79f14fdca82d5db5aa0f3bfa3bbb26f4a0be05e7a7b7a",
      "size": 800,
      "uri": "skill://local-clip-export/flake.nix"
    },
    {
      "digest": "sha256:90cda89c699686ad934bd68454ff89ca0dd9fad5c5abf3234267dad9c058b116",
      "size": 3906,
      "uri": "skill://local-clip-export/references/loss-report-contract.md"
    }
  ],
  "frontmatter": {
    "description": "Export a torogao-motion-clip/2 clip with a loss report that reconciles: the gated clip-export tool (torogao-format, branch pax/h4-exporters-g8-20261211) writes a glTF GLB or Unity Humanoid muscle-curve JSON (torogao-unity-humanoid/1), and every channel carries a predicted-vs-measured loss ledger — the gate refuses to write an artefact whose round-trip does not reconcile. Use when a clip must leave the estate format for an engine (glTF is the Bevy route), reviewing an export's fidelity, or interpreting a loss report. Trigger keywords: clip export, clip-export, loss report, H4, glTF export, unity humanoid, muscle curve, TG-EXPORT, reconciliation. Also carries video segment-list discipline: an edit over a media file is a list of (in, out, label, tags) segments, every export a pure function of that list, and stream-copy cuts declare their keyframe snap in the export record instead of hiding it. Trigger keywords: segment list, stream-copy, lossless cut, EDL, chapters, keyframe snap.",
    "name": "local-clip-export"
  },
  "uri": "skill://local-clip-export/SKILL.md"
}
```
