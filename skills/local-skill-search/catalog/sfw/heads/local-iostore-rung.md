---
name: local-iostore-rung
description: >
  Read and extract Unreal IoStore containers (TOC version 8, UE 5.x) with
  fathom: full .utoc parse (chunk directory, compression blocks, chunk
  metas) and .ucas chunk extraction with per-chunk BLAKE3 verify-before-
  write. Native decode for stored/Zlib/Gzip/LZ4 blocks; Oodle blocks decode
  through the pinned external ooz decoder behind the ooz_decoder config
  key — absent decoder means decoder_unavailable, never faked. Commissioned
  by D-1638 (2026-11-16) to close the IoStore UNKNOWNs in the D-1563
  remake programme's disassembly rung. Trigger keywords: iostore, utoc,
  ucas, unreal container, TOC version 8, oodle, ooz, chunk extraction,
  iostore rung, extract_iostore_chunks, inspect_iostore_container.
content_label: sfw
---


# IoStore Rung

## Purpose

Fathom's `crates/fathom-native/src/iostore.rs` began (R5) as a header
census: version, block size, partition count, `.ucas` size — with the
chunk table, the directory index body, and extraction named as gaps.
The D-1638 rung closes them for **TOC version 8**: the full chunk
directory is parsed and retained, and chunk payloads extract from the
paired `.ucas` under the pak extractor's verify-before-write
discipline. Two tools:

| Tool | Class | What it does |
|---|---|---|
| `inspect_iostore_container` | Read | Header facts for any TOC version; for v8 the full census: chunk/block counts, per-type chunk counts, compression method table, directory-index mount point, retained chunk-list export digest |
| `extract_iostore_chunks` | Observe | Extracts every chunk (or the `chunk_ids` subset) into an output dir under a target root, plus a deterministic `manifest.json`; every chunk is BLAKE3-verified against its TOC meta hash **before** it is written |

Config: the `.utoc` read is bounded by `IOSTORE_TOC_BYTES_MAX`
(1 GiB, `fathom-core/src/limits.rs`); extraction writes are bounded by
`GAME_EXTRACT_BYTES_MAX`. The Oodle decoder path is the `ooz_decoder`
key in fathom-core config.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-iostore-rung/SKILL.md (~2528 est. tokens)
