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
metadata:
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

## TOC v8 layout (measured, byte-exact on the corpus)

All header fields little-endian u32 unless noted. The section
arithmetic closes exactly to EOF on both corpus containers.

- **Header, 144 bytes:** 16-byte magic `-==--==--==--==-`, version
  (@16), header size (@20), chunk entry count (@24), compressed block
  entry count (@28), block entry size (@32, =12), compression method
  name count (@36), method name length (@40, =32), compression block
  size (@44), directory index size (@48), partition count (@52),
  container id (@56, 8 B), encryption key GUID (@64, 16 B), container
  flags (@80; 1=Compressed, 2=Encrypted, 4=Signed, 8=Indexed),
  hash-lookup entry count (@84).
- **Chunk ids:** 12 bytes each — 8-byte hash, 3 bytes, chunk-type
  byte. Chunk id strings are the 24 hex digits of these 12 bytes.
- **Chunk records:** 10 bytes each — two **big-endian u40** fields:
  offset and length in the container's *uncompressed* space, each
  chunk aligned to the compression block size. Records are parallel
  to the chunk id array (same index = same chunk); the pairing is
  proven by the per-chunk hash check on extraction.
- **Hash-lookup table:** `count` u32 words. Recorded by count, **not
  interpreted** (a perfect-hash directory lookup).
- **Compression block entries:** 12 bytes each — serialized offset
  (5 B LE), compressed size (3 B LE), uncompressed size (3 B LE),
  compression method index (1 B). Index 0 = stored; index `k ≥ 1`
  names `compression_methods[k − 1]`. Blocks tile the `.ucas` in
  order; inter-block padding belongs to no block.
- **Compression method names:** fixed-length NUL-padded ASCII.
- **Directory index:** `directory index size` bytes. Only the
  mount-point FString at its head is decoded; entries are hashed and
  **not interpreted**.
- **Chunk metas:** 24 bytes each — the chunk's FIoHash (20 bytes:
  **BLAKE3 of the uncompressed payload, truncated**) and a flags
  word; bit 0 is set exactly when the chunk has at least one
  compressed block (verified on all 3,871 corpus chunks).

A chunk's blocks are the consecutive blocks (in `.ucas` order) whose
uncompressed sizes sum **exactly** to the chunk's declared length,
taking chunks in uncompressed-offset order. On the corpus this
assignment closes exactly: 20,110/20,110 blocks (game), 39/39
(global).

## Compression routes and the Oodle/ooz pin

- **Stored** blocks copy through; **Zlib**/**Gzip** inflate natively
  (flate2); **LZ4** decodes natively (lz4_flex block format).
- **Oodle** has no native Rust route in the estate. Extraction wraps
  **ooz v7.0** (upstream `powzix/ooz`, pinned commit
  `05038060aa68f9187ae9923b2388ca8db40e58d1`) as an observe-class
  external decoder: a bounded child process, one block per
  invocation, framed as `[u32 LE uncompressed size][block bytes]`
  (the ooz CLI container format), with exit-status **and**
  exact-length checks per block. On Linux it builds with shim
  headers for the MSVC-isms (`__forceinline`, `__declspec`,
  `__int64`); the build recipe of record is `build-ooz.sh` in the
  rung evidence dir.
- With **no `ooz_decoder` configured**, Oodle chunks are recorded
  `decoder_unavailable` — never faked, never silently skipped.
- `retoc` is **not** a route: it is not published on crates.io
  (checked 2026-11-16).
- **Encrypted** containers are recorded, never decrypted.

## Verifying a run (the gates)

1. **Parse counts against ground truth.** For the Detailed Cowgirl
   Simulator corpus (UE 5.5): game container **3,871 chunks / 20,110
   blocks / 1 partition** (type counts 1:1693, 2:852, 3:1, 6:1, 8:4,
   9:1320); global container **1 chunk / 39 blocks**.
2. **Full-length extraction check — no sampling.** Every extracted
   chunk's on-disk length equals its TOC-declared uncompressed
   length, the manifest's block counts sum to the container total,
   and the chunk-file set matches the manifest exactly
   (`verify_extraction.py` in the evidence dir does exactly this).
   Corpus: 1,118,939,913 payload bytes (game), 2,512,696 (global).
3. **Twin-run determinism.** Two extraction runs produce
   byte-identical manifests and an identical aggregate SHA-256 over
   all chunk files (corpus: `e1e97f84…`).
4. **Code gates.** `cargo test --workspace` (803 passed at landing),
   clippy `-D warnings`, `cargo fmt --check`, and the theodolite
   copy-route record with the planted-error control (0 → planted →
   0 on the changed files, byte-identical copy in its own git tree).
   Landing record: `theo-gate2-record.json` in the evidence dir,
   taken on the bridge's **rust-analyzer** read path — see the
   bacon-ls settling trap under Failure modes before reaching for
   the bacon-ls route on this tree.
5. **Adversarial suite** (in `iostore.rs` tests, all passing): bad
   magic refused, wrong version refused by the full parse, truncated
   block section errors, chunk-count overflow errors, block-sum
   mismatch errors, corrupt Zlib recorded-not-written, Oodle chunk
   without a decoder is unavailable, unknown chunk id refused,
   encrypted container never written, block range past the `.ucas`
   recorded.

## Failure modes and traps

- Malformed TOCs fail closed with typed errors at the section that
  doesn't close; nothing is guessed or partially emitted.
- A chunk whose decoded payload fails the BLAKE3 meta check is
  recorded, **not written** — a written chunk is a verified chunk.
- **Theodolite sessions on one copy tree are single-flight.** The
  2026-11-16 landing attempt wedged three concurrent bridge sessions
  on one tree (multiple bacon-ls supervisors, one `.bacon-locations`
  writer too many; diagnostics never settled). Kill stale
  gate/bridge/bacon processes **by exact PID**, remove the stale
  `.bacon.socket`, and run exactly one session. Silence inside the
  driver's designed budget is warm-up, not a wedge.
- **The bacon-ls session may never settle on a large copy tree.**
  On this tree, single-session bacon-ls diagnostics answered
  instantly with count 0 but `possibly_incomplete` stayed
  `"server_not_quiescent"` for ≥170 s of polling with the producer
  idle — no settled verdict is reachable on that route here. The
  landing record was therefore taken on the **rust-analyzer** read
  path (same copy tree, same control discipline; phase reached
  `ready`, all reads settled). Two driver traps from the same
  landing: read `possibly_incomplete` as a parsed JSON **value**,
  never as a substring of the payload; and a bridge server starts
  on first *use* — poll `session_status` for readiness only after
  a warmup diagnostics call, or the wait deadlocks on
  `not_started`.
- The `.ucas` may carry trailing bytes past the last block (corpus:
  8) — padding belongs to no block and is not an error.

## The honest ceiling

Directory-index entries and the hash-lookup table are recorded, not
interpreted — chunk *paths* come from scanning extracted package
name tables, not from the index. Cooked **values** (CDO scalar
defaults, `FRichCurve` key arrays) need a Zen-format export-data /
property-tag parser; that is the named follow-on rung, not this one.
String-table assets are settled negatively for the corpus (no
`UStringTable`/`DataTable` assets in either container), so subtitle
text lives in blueprint widget defaults or pak-side `.locres`.

## Record

- Landing: fathom branch `pax/iostore-rung-20261116` (D-1638),
  **merged to fathom main under D-1650** (main-side merge commit
  `8b9816d`; content commit `7552cb4` in main's log — added
  2026-12-01 per the skill-library audit A-RUNG D3). The rung's
  tools serve in the live full-profile catalog (**195 tools**)
  on fathom main `84e117a`; the V3 validation lane exercised
  `inspect_iostore_container` happy-path PASS against that live
  catalog.
- Evidence: primo `~/.local/share/pax/iostore-rung-20261116/`
  (inspect/extract logs, manifests, `verify_extraction.py`, ooz
  pin + build recipe, gate logs).
- Application: `DISASSEMBLY-ADDENDUM.md` in
  `~/workspace/ntr-games-rebuild-20261116/wave-new-20261116/detailed-cowgirl-simulator/`
  — what the rung closed, narrowed, and left UNKNOWN for that title.
