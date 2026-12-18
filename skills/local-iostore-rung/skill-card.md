# skill-card: local-iostore-rung

Read and extract Unreal IoStore containers (TOC version 8, UE 5.x) with fathom: full .utoc parse (chunk directory, compression blocks, chunk metas) and .ucas chunk extraction with per-chunk BLAKE3 verify-before- write. Native decode for stored/Zlib/Gzip/LZ4 blocks; Oodle blocks decode through the pinned external ooz decoder behind the ooz_decoder config key — absent decoder means decoder_unavailable, never faked. Commissioned by D-1638 (2026-11-16) to close the IoStore UNKNOWNs in the D-1563 remake programme's disassembly rung. Trigger keywords: iostore, utoc, ucas, unreal container, TOC version 8, oodle, ooz, chunk extraction, iostore rung, extract_iostore_chunks, inspect_iostore_container.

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
    "skill_md_sha256": "45885f54022fba29eba4c3e281897bf0c46fc43453d89f5c4d69127699f6e1d9"
  },
  "files": [
    {
      "digest": "sha256:45885f54022fba29eba4c3e281897bf0c46fc43453d89f5c4d69127699f6e1d9",
      "size": 10165,
      "uri": "skill://local-iostore-rung/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-iostore-rung/flake.lock"
    },
    {
      "digest": "sha256:67f30f0aec86765f454d44be82d67d8cee2447ab8c45d99d9758d8378d7cd19d",
      "size": 1099,
      "uri": "skill://local-iostore-rung/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Read and extract Unreal IoStore containers (TOC version 8, UE 5.x) with fathom: full .utoc parse (chunk directory, compression blocks, chunk metas) and .ucas chunk extraction with per-chunk BLAKE3 verify-before- write. Native decode for stored/Zlib/Gzip/LZ4 blocks; Oodle blocks decode through the pinned external ooz decoder behind the ooz_decoder config key — absent decoder means decoder_unavailable, never faked. Commissioned by D-1638 (2026-11-16) to close the IoStore UNKNOWNs in the D-1563 remake programme's disassembly rung. Trigger keywords: iostore, utoc, ucas, unreal container, TOC version 8, oodle, ooz, chunk extraction, iostore rung, extract_iostore_chunks, inspect_iostore_container.",
    "name": "local-iostore-rung"
  },
  "uri": "skill://local-iostore-rung/SKILL.md"
}
```
