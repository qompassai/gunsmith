# skill-card: local-mhy1-payload-rung

Read miHoYo mhy1 .blk containers end-to-end via fathom tools: inspect_mhy1_container (index census, accounting verdicts), decode_mhy1_payload (payload stage: Oodle Kraken / Mermaid-Selkie / Leviathan decompressors in crates/fathom-native/src/kraken.rs, no oracle in the loop), and the seam handing decoded bundles to census_unityfs_clips as in-memory sources. Covers container anatomy (concatenated sub-containers, AES-128 + RC4-variant header transform, Oodle-coded index segment, entry tiling over uncompressed space, independent 128 KiB payload blocks with self-describing headers), per-block accounting, named-refusal discipline, and differential-gate method (ooz: oracle of record, never a dependency). Use when meeting a .blk / mhy0 / mhy1 artefact, needing bundle payloads from a container, or extending the mhy1 reader/codecs. Trigger keywords: mhy1, mhy0, blk container, decode_mhy1_payload, inspect_mhy1_container, kraken, mermaid, selkie, leviathan, oodle, mihoyo container, zzz blocks.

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
    "skill_md_sha256": "4bb9edc58fe36c3415ed0d635ad2e850641d7304f82b6f6fe2c959e95c475394"
  },
  "files": [
    {
      "digest": "sha256:4bb9edc58fe36c3415ed0d635ad2e850641d7304f82b6f6fe2c959e95c475394",
      "size": 17739,
      "uri": "skill://local-mhy1-payload-rung/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-mhy1-payload-rung/flake.lock"
    },
    {
      "digest": "sha256:726967fce146ae1e916e6ff4074ba44a89355c058b1ce778db91bc4e1df5a80a",
      "size": 935,
      "uri": "skill://local-mhy1-payload-rung/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Read miHoYo mhy1 .blk containers end-to-end via fathom tools: inspect_mhy1_container (index census, accounting verdicts), decode_mhy1_payload (payload stage: Oodle Kraken / Mermaid-Selkie / Leviathan decompressors in crates/fathom-native/src/kraken.rs, no oracle in the loop), and the seam handing decoded bundles to census_unityfs_clips as in-memory sources. Covers container anatomy (concatenated sub-containers, AES-128 + RC4-variant header transform, Oodle-coded index segment, entry tiling over uncompressed space, independent 128 KiB payload blocks with self-describing headers), per-block accounting, named-refusal discipline, and differential-gate method (ooz: oracle of record, never a dependency). Use when meeting a .blk / mhy0 / mhy1 artefact, needing bundle payloads from a container, or extending the mhy1 reader/codecs. Trigger keywords: mhy1, mhy0, blk container, decode_mhy1_payload, inspect_mhy1_container, kraken, mermaid, selkie, leviathan, oodle, mihoyo container, zzz blocks.",
    "name": "local-mhy1-payload-rung"
  },
  "uri": "skill://local-mhy1-payload-rung/SKILL.md"
}
```
