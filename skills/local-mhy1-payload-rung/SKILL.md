---
name: local-mhy1-payload-rung
description: >
  Read miHoYo mhy1 .blk containers end-to-end via fathom tools:
  inspect_mhy1_container (index census, accounting verdicts),
  decode_mhy1_payload (payload stage: Oodle Kraken / Mermaid-Selkie /
  Leviathan decompressors in crates/fathom-native/src/kraken.rs, no oracle in
  the loop), and the seam handing decoded bundles to census_unityfs_clips as
  in-memory sources. Covers container anatomy (concatenated sub-containers,
  AES-128 + RC4-variant header transform, Oodle-coded index segment, entry
  tiling over uncompressed space, independent 128 KiB payload blocks with
  self-describing headers), per-block accounting, named-refusal discipline,
  and differential-gate method (ooz: oracle of record, never a dependency).
  Use when meeting a .blk / mhy0 / mhy1 artefact, needing bundle payloads from
  a container, or extending the mhy1 reader/codecs. Trigger keywords: mhy1,
  mhy0, blk container, decode_mhy1_payload, inspect_mhy1_container, kraken,
  mermaid, selkie, leviathan, oodle, mihoyo container, zzz blocks.
metadata:
  origin_lane: qompassai
  evidence:
    strength: independent
    supporting-families: 3
    maturity: corroborated
  content_label: sfw
---

# mhy1 Payload Rung — the estate .blk reader

## Purpose

miHoYo titles (ZZZ is the proven population) ship their Unity
bundles inside `.blk` containers whose headers and index segments
are cipher-transformed and whose payload blocks are Oodle-coded.
Until this rung landed, that protection blocked every downstream
estate reader: no index, no bundles, no clips. The rung is three
landed stages on fathom main, each gated differentially before the
next was commissioned:

| Stage | Tool | What it proves |
| --- | --- | --- |
| D1 index decode | `inspect_mhy1_container` | header transform + index segment fully derived; whole-file accounting verdicts |
| RE2 payload, Kraken | `decode_mhy1_payload` | estate Kraken decompressor; per-block accounting; the oracle removed from the decode path |
| RE2b payload, all codecs | (same tool) | estate Mermaid/Selkie + Leviathan; every block in the gate populations byte-identical to the oracle |

Records of record: D1
`~/workspace/fathom-mhy1-rung-20261215/RECORD.md` (seal `2f706e6c…`)
plus the programme record
`~/workspace/zzz-re-programme-20261215/d1-mhy1-payload/RECORD.md`;
the flag cure
`~/workspace/fathom-mhy1-flag-cure-20261215/RECORD.md` (seal
`ae05ef44…`); RE2
`~/workspace/fathom-mhy1-payload-20261216/RECORD.md` (seal
`c08b0c6a…`); RE2b
`~/workspace/fathom-mhy1-codecs-20261216/RECORD.md` (seal
`3f365730…`). All of it is landed: fathom main `579f016`, full
profile **290 tools** (doctor: 289 available + 1 not_implemented),
verified on the /opt install 2026-12-16 (see local-fathom for the
handshake discipline — protocol `2026-07-28`, `_meta` on every
request; re-probe before citing any count).

## The tools

- **`inspect_mhy1_container`** (Read, category `unity`) — the
  census stage. Walks the whole file sub-container by sub-container,
  decodes each index segment, and reports document-level aggregates
  (`blocks`, `entries`, `entries_tiled`, `blocks_match_entries`,
  `blocks_match_payload`, `stored_block_bytes`,
  `uncompressed_bytes`, the true whole-file `payload_bytes`) plus a
  per-sub-container array (file offset, header/separator/payload
  byte counts, blocks, entries, its own `blocks_match_payload`).
  Verdict semantics are exact, per the flag cure:
  `blocks_match_payload` is **true** only when headers + separators
  + declared blocks tile the file exactly; **false** when accounting
  closes and disagrees (blocks overrunning the file, or unaccounted
  residue with no sub-container starting there), with
  `payload_accounting_note` naming the offset and sizes; **null** —
  a refusal, not a boolean — when a later sub-container's header is
  present but its index cannot be read, the note naming the
  sub-container, its offset, and the read error. A first
  sub-container read error propagates as a tool error. Never read a
  `false` from this tool as "payload corrupt" without the note: the
  pre-cure tool reported false by construction on every
  multi-sub-container file, and that defect class is why the
  reshaped semantics exist.
- **`decode_mhy1_payload`** — the payload stage. Same container
  walk; the index segment and every payload block are decompressed
  by the estate decoders in-process, entries are reassembled and
  verified, and the document carries a full per-block record (block
  index, payload offset, stored and uncompressed sizes, stream
  lead, codec, status, and the decoded SHA-256 or the failure
  reason). Every block is accounted — decoded, or
  failed-with-reason; never a silent partial. This is the tool to
  run when you need the bundles themselves.
- **`decode_mhy1_container`** — the D1-era tool, still on main: the
  same decode with the payload stage routed through the pinned ooz
  build (config `ooz_decoder`, default `/opt/fathom/tools/ooz`,
  reusing iostore's `decode_oodle_block` frame protocol). It is
  retained as the differential reference — its document is the
  oracle-side shape the estate tool is gated against — not as the
  extraction route. A new lane reaches for `decode_mhy1_payload`.
- **`route_intake_artifact`** routes both `mhy0` and `mhy1` magics
  to `inspect_mhy1_container` (and names `decode_mhy1_container` as
  the oracle route). The derived anatomy of record below is
  mhy1's; no separate mhy0 anatomy has been derived — do not invent
  one.

## Container anatomy (as derived, D1)

- **A `.blk` file is a concatenation of sub-containers** — up to
  796 in one file in the proven population — separated by optional
  NUL separators. Any reader that accounts only the first
  sub-container is wrong by construction (the flag cure's defect).
- **Header transform.** Each sub-container opens with an 8-byte
  prefix carrying the `mhy1` magic; the header block is
  descrambled by a cipher chain measured byte-exact from the
  shipped binary (tables in `crates/fathom-native/src/mhy1_tables.rs`:
  GF_POW, SBOX_T, BIGTAB, the round permutations, KEY1/KEY8, the
  RC4 seed):
  - an **AES-128 step** — exactly standard AES-128 (11 AddRoundKey /
    10 SubBytes / 10 ShiftRows / 9 MixColumns) evaluated in the
    transposed state layout, permutation
    P = [0,4,8,12,1,5,9,13,2,6,10,14,3,7,11,15]. **The S-box is the
    standard one.** The disguised table in the binary's file image
    deviates from it at exactly 32 entries (indices 48..79) and is
    not a permutation — it cannot be the cipher's S-box, and the
    lane that trusted it read incoherent table lengths. This is the
    rung's named trap: when a measured table and a standard disagree,
    prove which one the code path actually uses before building on
    either.
  - an **RC4 variant** — KSA `j += b + key3[i&7]` with b₀ = 0x29 and
    `b ← S[i+1]`; PRGA op select `key4[(n+1)&7] % 3` → add/sub/xor;
    keystream index taken post-swap.
  - Parse-cursor semantics matter: the cursor starts at pos 0 and
    the seek is **relative** (`pos += n`), so the table-length read
    lands at offset 48 and **the index segment starts at offset
    55**.
  - A descrambled header (and each descrambled payload-block
    header, below) carries the `mhynewec` EC marker at bytes
    4..20; non-EC blocks are refused by name.
- **Index segment.** The segment is itself an Oodle stream — its
  header `8C 06` names decoder type 6 (Kraken) — and decompresses
  to **exactly S bytes**, S the table length read at offset 48.
  The success oracle for the derivation was exactly that: segment
  decompresses to S bytes AND the entry table parses with ASCII
  bundle names and exact consumption.
- **Entry table.** Entries are (name, offset, size); names are
  Unity CAB identifiers (`CAB-<md5>`) and BuildPlayer asset names.
  (offset, size) addresses the bundles' **uncompressed space**, and
  the entries tile that space cumulatively.
- **Block records.** Trailing the table, (stored size,
  uncompressed size) pairs over the payload: stored sizes sum to
  the payload length exactly, uncompressed sizes sum to the
  entries' total, and full blocks carry **131,072 uncompressed
  bytes**. Worked check of record (2491017639.blk, 15,158,379 B):
  421 blocks, 55,082,892 uncompressed bytes, all three arithmetic
  checks true.
- **Payload blocks are independent streams**, each with its own
  descrambled header (same transform: AES step over bytes 20..36
  keyed by bytes 0..16, first four bytes XORed with the AES
  output, RC4 variant over bytes 36..min(stored, 128)). The
  compressed stream starts at **offset 28** of the descrambled
  block and is self-describing: lead byte `0x8C` = compressed
  Oodle stream, `0xCC` = **stored** Oodle block (payload follows
  the 2-byte header literally; stored-form blocks in the
  population carry stored == uncompressed + 30 exactly). The
  **second byte is the Oodle decoder type** — see the codec table.
  A block leading with neither `0x8C` nor `0xCC` is reported by
  name as an undecoded sibling registry codec, never silently
  passed over. No LZ4- or LZMA-coded payload block has been
  observed in the population; that is an observation, not a proof
  of absence.

## The codecs (estate, `crates/fathom-native/src/kraken.rs`)

One framing, three decompressors, dispatched on the stream's
decoder-type byte. Types are the **Oodle stream header's** type
byte — the numbering the records of record use throughout.

| Type | Codec | State |
| --- | --- | --- |
| 6 | Kraken | estate-implemented (RE2): stream/quantum headers, stored + memset quanta, raw/RLE/Huffman (old + new code-length forms)/tANS entropy sub-chunks, Recursive + MultiArray chunk splits, the LZ sub-chunk path |
| 10 | Mermaid/Selkie | estate-implemented (RE2b): one decoder for both names — one on-disk format. Far offsets with the 0xC00000 four-byte extension, per-half bounds; the length stream is the chunk's raw tail and must be consumed exactly; the two 64 KiB halves share literal/offset/length state |
| 12 | Leviathan | estate-implemented (RE2b): five literal modes (Raw, Sub, LamSub, SubAnd3, SubAndF) plus order-1; long match lengths pop the BACK of the length stream, literal lengths the front; chunk-relative array selection |
| 5 | LZNA | **not implemented** — recognised by header, refused with a named not-implemented error |

Shared semantics a lane extending the codecs must preserve:

- **Chunked copies.** Both RE2b formats admit matches with
  distance < 8, so copies are 8-byte chunked copies on the whole
  output buffer with absolute positions: a load before the buffer
  start fails the decode, a load past the end reads zero (the
  poison model), a store past the end is discarded.
- **Multi-array entropy decode** is generalised to 2/4/8/16 arrays
  (sequential and interval forms, combined-nibble Q form included)
  beside the single-array specialisation, which is untouched.
- **Bounded work is the contract**: per-block uncompressed cap
  16 MiB and per-sub-container accumulated cap 512 MiB (named
  constants; a violation fails the block with the cap as the
  stated reason), recursion depth cap 32 on chunk splits, and the
  oracle's own scratch budgets modelled as the estate's avail
  accounting (Leviathan `min(3·dst + 32 + 0xD000, 0x6C000)`,
  Mermaid `min(2·dst + 32, 0x40000)`). The decoder is linear in
  the capped sizes, so the caps are also the time bound.
  Truncation, lying size headers, out-of-range match offsets,
  unknown codec ids, and unimplemented codec types are all
  rejected with named errors — every failure is a named refusal,
  never a panic, never a silent partial.

### Cautions — where the estate deliberately models stricter than the oracle

Each is reachable only on streams the differential population does
not contain (23,385 real blocks arbitrate them with zero
divergences); on adversarial streams the estate refuses where the
oracle would read on:

1. **Mermaid far-offset exhaustion** is checked at the true array
   end; the oracle's end-pointer arithmetic (`+ size * 4` on a
   `uint32*`) lets over-consumption read the 32 dummy bytes and
   beyond. The estate refuses instead.
2. **Mermaid raw off16 array** is bounds-checked against the chunk
   end; the oracle reads it in place unchecked.
3. **Multi-array output capacity** is modelled from the estate's
   avail counter, not the oracle's scratch-pointer geometry; only
   near-limit adversarial streams could tell them apart.
4. **Leviathan array selection** (SubAnd3/SubAndF, multi-command)
   is modelled chunk-relative, which equals the oracle's pointer
   arithmetic whenever the output base is 16-aligned modulo the
   chunk grid (sub-chunk starts are multiples of 0x20000).

Two oracle quirks the estate *replicates* rather than cures,
because the gate arbitrates byte-identity on valid streams: a
single-symbol Huffman table yields a non-positive consumed count
in the oracle and is rejected by its caller — the estate
reproduces the rejection (fixture-verified); and raw entropy
sub-chunks inside multi-sub-chunk quanta are written out by the
estate decoder (the format's meaning) where the oracle's
`DecodeBytes` aliases the destination without copying — the class
is unreachable in a single-sub-chunk quantum, where both reject.

## The differential-gate method (how this rung is proven, and how to re-prove it)

**ooz is the oracle, never a dependency.** The pinned ooz build
(D3-curated; GPL-3.0+, oracle use only) is the semantic reference
and the differential counterparty. Nothing in the estate build
links, shells to, or reads ooz at runtime in the payload path;
the only oracle executions are `ooz -c` on framed streams, the
oracle's own designed use. A change to the codecs is not done
until it re-passes this gate:

- **Sample discipline.** The gate sample is the D1 sample, fixed:
  the 8 staged `.blk` files plus a seeded random 25
  (`random.Random(20261215)`) from the real Blocks population
  (11,124 `.blk` files) — 33 files, **4,606 blocks**, the same
  block total at every stage, so stage results are comparable.
  Wider assurance comes from a *second, separately seeded* sample
  (RE2b's Sample B: seed 20261216, 100 files, 18,779 blocks),
  never from quietly enlarging the gate sample.
- **Comparison standard.** The oracle document carries no
  per-block records, so byte identity is carried **transitively**:
  entry lists (name, size, SHA-256, verified),
  `all_entries_verified`, block counts, and undecoded-block
  identity sets must agree file-for-file, and the per-sub codec
  census must agree; the estate document's per-block records
  supply the per-codec accounting. A gate that joins on records
  one side doesn't carry manufactures divergences (RE2b's first
  gate draft did exactly that and was invalidated in its record —
  the redesign to the transitive standard is the lesson).
- **Gate hygiene.** Build the gate binary from the branch tree
  *inside the gate job* and log its SHA-256 with the branch HEAD;
  RE2b's gate-a3 measured a stale baseline binary left in a shared
  `CARGO_TARGET_DIR` and was invalidated in full. Per-suite fresh
  TMPDIRs; baseline and branch suites in one brokered job, same
  script shape; a battery delta reconciles test-by-test or the
  gate has not run.
- **Results of record.** Sample A: 33/33 files agree, 4,606/4,606
  blocks, 0 failed — Kraken 1,863 + stored 75 = 1,938, Mermaid/
  Selkie 935, Leviathan 1,733, all byte-identical. Sample B:
  100/100, 18,779 blocks, 0 failed (Kraken 6,695 + stored 387,
  Leviathan 7,034, Mermaid/Selkie 4,663). Combined: **23,385
  blocks, zero divergences, zero failures.** Codec appearances in
  the D1 gate (sub-containers): Kraken 1316, Leviathan 663,
  Mermaid/Selkie 373, Kraken (stored) 52. Battery pairs: D1
  1853 → 1858, flag cure 1865 → 1871, RE2 1871 → 1894, RE2b
  1894 → 1901, every delta reconciled to named tests.

## The seam downstream — decoded bundles into the clip census

`census_unityfs_clips` (Observe; RE3, landed on the same main)
takes its input as a **source set, not a container**: a producer
hands its `census_sources` a `&[MediaSource]` plus its own
failed-rows list, and `SfSource::Memory(Rc<Vec<u8>>)` — an
in-memory buffer a caller already holds — is the variant the
payload rung's output plugs into: wrap each decoded container
payload (one SerializedFile each) as a Memory source, `display`
naming the container member. No stage below the source walk
changes; parsing, curve accounting, and the coverage ledger are
container-blind. That seam is the route from a `.blk` file to the
UnityFS → SerializedFile → AnimationClip census (2,403 clips /
2,437,737 curves on the Phase 08 population) without writing
decoded bundles to disk as an intermediate format.

## Operating rules

- Census before decoding: `inspect_mhy1_container` first (it is
  the accounting record — cite it, don't paraphrase it), then
  `decode_mhy1_payload` for the payloads themselves.
- Held binaries are read as bytes only, never executed; oracle
  executions are `ooz -c` on framed streams and nothing else.
- Every block accounted: a decode result that does not enumerate
  its failures by name (codec, sub-container, block, reason) is
  not a result — treat it as a defect in the run, not a property
  of the file.
- New codec or format knowledge enters only as: observe bytes →
  state the rule → prove it by the differential gate over the
  fixed sample → record it in the rung's record and this skill.
  Anything bytes + gate cannot decide is a named unknown (LZNA
  type 5 is the standing example), never a guessed decode.
