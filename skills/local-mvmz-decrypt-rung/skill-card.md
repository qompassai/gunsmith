# skill-card: local-mvmz-decrypt-rung

Decrypt RPG Maker MV/MZ encrypted images (.rpgmvp to PNG) with fathom under never-record discipline: the key is read from the title's own data/System.json (encryptionKey) at runtime, held in memory only, and never written to any log, manifest, error, fixture, or commit. The lane is the images half of the MV/MZ encrypted-media story; the audio half (.rpgmvo/.rpgmvm) predates it in audio_re.rs and shares one decrypt core. Commissioned by D-1651 (2026-11-16) to close audit item B-03 in the D-1563 remake programme. Trigger keywords: rpgmvp, rpg maker mv, rpg maker mz, mv/mz decrypt, encryptionKey, never-record, fake header, RPGMV, extract_rpgmaker_mv_images.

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
    "skill_md_sha256": "aadb42dfab459e826356c36e07f615746f18ce24e979f58ef9622c1cc0354c26"
  },
  "files": [
    {
      "digest": "sha256:aadb42dfab459e826356c36e07f615746f18ce24e979f58ef9622c1cc0354c26",
      "size": 8936,
      "uri": "skill://local-mvmz-decrypt-rung/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-mvmz-decrypt-rung/flake.lock"
    },
    {
      "digest": "sha256:acec230881d38f96450ee746b239cdc9d54fa71604328b4d3531478f4251673b",
      "size": 1166,
      "uri": "skill://local-mvmz-decrypt-rung/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Decrypt RPG Maker MV/MZ encrypted images (.rpgmvp to PNG) with fathom under never-record discipline: the key is read from the title's own data/System.json (encryptionKey) at runtime, held in memory only, and never written to any log, manifest, error, fixture, or commit. The lane is the images half of the MV/MZ encrypted-media story; the audio half (.rpgmvo/.rpgmvm) predates it in audio_re.rs and shares one decrypt core. Commissioned by D-1651 (2026-11-16) to close audit item B-03 in the D-1563 remake programme. Trigger keywords: rpgmvp, rpg maker mv, rpg maker mz, mv/mz decrypt, encryptionKey, never-record, fake header, RPGMV, extract_rpgmaker_mv_images.",
    "name": "local-mvmz-decrypt-rung"
  },
  "uri": "skill://local-mvmz-decrypt-rung/SKILL.md"
}
```
