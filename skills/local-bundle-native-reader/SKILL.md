---
name: local-bundle-native-reader
description: >
  Read Unity asset bundles with the estate's clean-room Rust reader
  (bundle-native, D-1220; rung 2 D-1222): UnityFS container parsing,
  SerializedFile parsing, a deterministic census, TextAsset extraction,
  MonoBehaviour values via type trees, IL2CPP stripped-tree recovery
  (MonoScript identity joined to il2cpp-index field layouts, values decoded),
  and Mono serialized-values recovery (rung 3: field layouts synthesized from
  the shipped Managed assemblies' ECMA-335 metadata, values decoded) — proven
  on held titles. Since 2026-12-02 this crate is the estate's default Unity
  extraction and census path: mesh vertex-geometry export, and Cubism
  clip-curve export are landed on the rung 1–4 surface. Use when a Lane D
  title's serialized values are needed, when a bundle census is wanted, or
  when extending the reader. Trigger keywords: bundle-native, unityfs reader,
  serializedfile, monobehaviour values, il2cpp stripped tree recovery,
  monoscript join, mono serialized values, ecma-335 metadata layout,
  clip-export.
metadata:
  evidence:
    strength: independent
    supporting-families: 8
    maturity: established
  content_label: sfw
---

# Bundle-Native Reader (D-1220 rung 1, D-1222 rung 2)

## Clean-room law (the commission's core, permanent)

This reader is implemented ONLY from (a) publicly available format
documentation and (b) observed bytes of held titles. NEVER read,
fetch, or consult AssetRipper's source, UnityPy's source, or any
other implementation's source when working on it. Exported OUTPUTS
of other tools (censuses, exported assets) are legitimate fixtures —
data, not code. Anything docs + bytes cannot decide is REVIEW,
never guessed. The full law and every byte-derived rule are in the
crate's `DESIGN.md`.

## Location and shape

- Crate: primo `~/.local/share/pax/bundle-native-20261110/`
  (`bundle-native 0.1.0`, `#![forbid(unsafe_code)]`, pure-Rust deps
  `lz4_flex` + `lzma-rs`). Local mirror:
  `~/workspace/bundle-native-20261110/mirror/`.
- Rung reports: `~/workspace/bundle-native-20261110/REPORT.md`
  (rung 1) and `~/workspace/bundle-native-20261110/RUNG2-REPORT.md`
  (rung 2, with REVIEW list and payload index). Rung-2 workdir:
  primo `~/.local/share/pax/bundle-native-rung2-20261110/`
  (layouts, fixtures, evidence, tools).
- CLI: `target/release/bundle-native`. Verb list as of
  2026-12-02 (read from the crate's `src/main.rs` on primo that
  day; the remake-corpus RE programme is in flight and may add
  more — re-read `main.rs` before citing the list as current):
  `census <path>...`, `stream-tally <file> [--out <file>]
  [--spill-dir <dir>]` (bounded-memory streamed census),
  `read <file> <path-id>`, `text <file> <path-id>`,
  `extract <file> <out-dir>` (TextAssets out by name),
  `objdump <file> <path-id>` (raw word grid for deriving
  native/manager shapes), the rung-2 join verbs
  `join-census <root> --layout <file> --metadata <file>` and
  `join-values <root> --layout <file> --metadata <file>
  --out <file>` (JSONL values), the rung-3 Mono verbs
  `mono-layout <managed-dir> --out <file>` and
  `mono-values <root> --layout <file> --managed <dir>
  --out <file>`, the rung-4 native verbs
  `native-layout [--out <file>]` (the stamped derived-layout
  document) and `native-values <root> --layout <file>
  --out <file>` (JSONL values for the derived native classes;
  review records for the other effector classes),
  `audio-extract <root> --layout <file> --out <dir>`,
  `mesh-export <file> --out <dir>` (vertex geometry, incl.
  streamed meshes), `clip-payloads <root> --out <file>`, and
  `clip-export <root> --path-map <file> --moc-ranges <file>
  --out <file> [--clips <id,...>]` (Cubism clip-curve export),
  with `tree-probe <root>` / `native-probe <root>` as derivation
  diagnostics and the `skin-export`, `skin-head`, `skin-tail`,
  `skin-probe`, `skin-dump`, `skin-dump-at` verbs as skinning
  diagnostics. Note: the binary's own usage string (printed on
  no args / `--help`) does not list `mesh-export` or the
  `skin-*` verbs even though `main.rs` dispatches them —
  verified live 2026-12-02; trust `main.rs`, not the usage
  string, for the full list.

## What it reads (rung 1)

- UnityFS v6/7/8; block codecs stored/LZ4/LZ4HC (LZMA implemented
  pure-Rust but REVIEW — no held title exercises it).
- SerializedFile v13..=22 structurally; corpus-proven on v21
  (2019.4) and v22 (2021.3, 2022.1). Loose files AND bundle-contained
  CABs. A parse counts as closed only when metadata ends exactly at
  headerSize+metadataSize and max object end == fileSize.
- TextAsset by native layout (works in stripped files).
  MonoBehaviour by embedded type tree where present.

## Rung 2 — IL2CPP stripped-tree recovery (D-1222)

For an IL2CPP title whose MonoBehaviours are tree-stripped:

1. **Layout first.** Run the estate `il2cpp-index` tool's `layout`
   verb (primo `~/.local/share/pax/il2cpp-index-20261109/`,
   `LayoutBuilder.cs`) over the title's global-metadata.dat →
   an `il2cpp-layout 2` document stamped with the metadata
   version + byte size. The join verifies the stamp against the
   metadata file (magic/version/size) and refuses on mismatch.
   Per-field [SerializeField] ground truth requires the
   builder's attribute-analysis pass (already in the verb).
2. **Join.** `join-census <game-root> --layout <doc>
   --metadata <global-metadata.dat>` decodes each stripped
   MonoBehaviour: m_Script PPtr → MonoScript (layout B:
   name/exec-order/16-byte hash/class/namespace/assembly,
   exact-consumption) → class lookup (exact triple, else unique
   namespace+name across assemblies) → synthesized tree →
   rung-1 decoder. Preamble (MonoBehaviour vs ScriptableObject)
   is byte-verified against the embedded m_Script PPtr at
   offsets 0/16 — never trusted from the base chain alone.
3. **Proof bar (met on both titles):** census before/after,
   AssetRipper fixture diff with every mismatch class named,
   determinism (census twice byte-identical), cargo
   test/clippy/fmt, theodolite cured protocol. PES: 1,822
   exact / 0 partial / 1 review of 1,823. Natsuki: 17,535 /
   8 / 127 of 17,670, zero unexplained value mismatches.

## Rung 3 — Mono serialized values (2026-11-18)

For a Mono title (every SerializedFile tree-stripped, but the
Managed assemblies ship):

1. **Layout from metadata.** `mono-layout <managed-dir>` reads
   the ECMA-335 metadata of every shipped DLL with the crate's
   bounded, fail-closed reader (`src/ecma335.rs`: full 45-table
   schema; a parse counts only when the tables stream closes
   exactly) and emits a `mono-layout 1` document stamped with
   (assembly count, FNV-1a-64 over the sorted DLL set).
   Facade assemblies (netstandard) resolve only by following
   ExportedType forwards — depth-capped, fail-closed.
2. **Values.** `mono-values <data-dir> --layout <doc>
   --managed <dir>` verifies the stamp against the live
   Managed tree before reading anything, then runs the rung-2
   join (shared synthesis + decoder) and appends the manager
   records (TimeManager exact; PhysicsManager and
   BuildSettings partial by design — underived tails stay
   opaque leaves). Review outcomes are emitted as
   `decode:"review"` JSONL records with reasons, so the values
   stream reconciles against the join totals exactly.
3. **Stage.** The fathom driver stage is
   `serialized-values.sh` + `tables.py`, staged at primo
   `~/.local/share/pax/serialized-values-rung-20261118/` (same
   env shape as `decompile.sh`: DC_MATCH/DC_TDIR/DC_SLUG; NOT
   yet installed into the live job dir — the fathom-ntr-repair
   lane owned it during this rung). It renders per-class TSV
   tables + INDEX (BLOCH-headed) under
   `$DC_TDIR/evidence/serialized-values/`.
4. **Proof bar (met):** synthetic ECMA-335 fixture suite
   (validation + adversarial, incl. the MethodSpec-43 /
   GenericParamConstraint-44 row-shape regression pin and a
   facade-forward cycle), corpus gate c5 over both titles,
   cargo test/clippy/fmt, theodolite cured protocol with a
   planted-error positive control. Format knowledge earned is
   recorded in `DESIGN.md`'s rung-3 section.

## Rung 4 — native shapes (2026-11-18)

For native Unity classes with no managed layout (the rung-3
boundary), derive the serialized layout itself, in
`src/native.rs`, under the same fail-closed discipline:

1. **Derivation sources, in order:** the serialized files' own
   type information where any in-tree title ships an embedded
   tree for the class (AnimationClip: Hypnosis Card,
   2019.4.40f1, 52 files); the title's Unity version of record;
   cross-title arbitration by exact byte consumption (a layout
   is verified only when every object of the class in every
   arbitrating title decodes Exact). Where no tree exists
   (PlatformEffector2D), derive from the measured byte shape
   plus the class's documented members in declaration order,
   and state the residual uncertainty in the evidence note —
   never silently.
2. **Stamped document.** `native-layout` emits a
   `native-layout 1` document (FNV-1a-64 stamp over the
   canonical body). `native-values` verifies header, stamp,
   AND body against the in-code derivation before decoding,
   and gates each file on its Unity version being in the
   class's verified list (else review records). Stamp as of
   2026-12-02: `e309e5ef3b340b20` — the document now covers
   classes 74 (AnimationClip, verified 2019.4.40f1 /
   2020.1.8f1 / 2021.3.6f1 / 2021.3.16f1 / 2022.1.23f1),
   251 (PlatformEffector2D, 2020.1.8f1) and 83 (AudioClip,
   landed 2026-12-02 — see the post-rung-4 section below).
   Verified live 2026-12-02 by running `native-layout` on
   primo. The superseded rung-4 stamp and the per-landing
   stamp history are in the full-extraction trial RECORD
   (see the route-of-record section below).
3. **Emission.** Clips emit a summary projection (timing, curve
   counts by kind, representation shapes, binding totals, full
   event list); effectors emit the full decoded value; AudioClips
   (class 83, landed 2026-12-02) emit through `audio-extract`;
   sibling
   effector classes without a derived layout emit review
   records so totals reconcile against the census.
4. **Proof bar (met):** corpus gate c6 over Hachina + StopKing
   (677 + 342 records, all exact, reconciled in-test), unit
   validation/adversarial suites for the layout document
   (incl. forged-stamp rejection), cargo test/clippy/fmt,
   theodolite copy-route gate with a planted E0308 control.
   Format knowledge is recorded in `DESIGN.md`'s rung-4
   section; evidence in the Hachina workdir
   `evidence/native-shapes/`.

## Route of record + post-rung-4 landings (2026-12-02)

The full-extraction trial
(`~/workspace/bundle-native-full-extraction-20261202/RECORD.md`)
proved this crate against the AssetRipper ground truth class
by class, and the Owner adopted its verdict on 2026-12-02
(RECORD §9): **bundle-native is the default Unity extraction
and census path; AssetRipper is retained as differential
oracle + texture-codec oracle only** (see
`local-assetripper-rung`). Corrections of record for anything
this skill previously stated live in that trial RECORD — this
skill reads current; the RECORD is where superseded claims
are struck.

Landed after rung 4, all in the trial (suite 101 passed /
0 failed at the last landing):

- **Streamed census.** `stream-tally` — bounded-memory census
  with `--spill-dir`; the route for bundles too large for the
  in-memory verbs (the in-memory `read` path refuses streams
  over 4 GiB).
- **Class-74 admission +2022.1.23f1** and the ref-types
  grammar (RECORD §3): AnimationClips ≤2022.1 decode exact
  (Time Stop 87/87 against the oracle). Unity 6000.0 clips
  remain heads-only (names + curve presence) — no verified
  class-74 layout for 6000.0 yet.
- **Audio (RECORD §8).** Class-83 AudioClip layout derived
  and landed in the stamped native-layout document;
  `audio-extract` joins AudioClip → resource → FSB5 bank.
  Lengths bit-exact on 13,466 clips across 5 titles. PCM
  samples extract; FSB5 Vorbis and IMA ADPCM banks are carved
  byte-exact with the codec named, not decoded in-crate
  (the Vorbis setup header is absent from the shipped format
  — a format property, not a tooling gap; external decode via
  vgmstream on primo is the consumer of the carves).
- **Mesh geometry (RECORD §§10–11).** `mesh-export` writes
  vertex geometry (not just inventory/bind/Avatar), including
  streamed (StreamData) meshes via the streamed join: HC2
  42/42, Nisekaiju 4,547/4,547 meshes title-wide. Triangle
  soup identical to the AssetRipper GLBs on 154/158 meshes
  (the other 4 are AssetRipper dropping degenerate triangles;
  the native export is a superset), and skins export
  natively (42 GLBs vs the oracle's 0). One bundle exceeding
  the 4 GiB stream cap remains unenumerable.
- **Clips for Cubism.** `clip-payloads` / `clip-export`
  export clip curves in the Cubism-facing form.
- **Texture pixels are NOT this crate's surface:** they route
  to fathom's `decode_unity_textures` codec (BC1/BC3 +
  uncompressed landed; Crunched DXT1/DXT5 and BC7 are gaps —
  BC7 in flight under the remake-corpus RE programme as of
  2026-12-02, not landed).

## Operating rules

- Census before reading: run `census` over the title's _Data dir
  (top-level files) and its bundle dir; the census is deterministic
  (byte-identical across runs) and is the accounting record —
  cite it, don't paraphrase it.
- Decode outcomes are exact / partial / review. `partial` means the
  structure closed with some leaves preserved as opaque bytes
  (underived common-string types). Never relabel opaque leaves.
- New format knowledge enters ONLY as: observe bytes → state the
  rule → prove it by closure over the corpus → record it in
  `DESIGN.md` with its evidence. The derived common-string table
  (`src/strings.rs`) admits entries only on decisive structural
  evidence (occurrence counts, byte-size agreement, root-type
  agreement), each cited per entry.
- Diagnostics: `BN_TRACE=1` prints per-node decode spans
  (name, type, byte range) per object. It found the
  SerializeReference shapes; use it before theorizing. (The
  rung-1/2 scratch examples were deleted at cleanup.)
- Gates before calling any change done: `cargo test` (suite split:
  validation / adversarial / corpus — keep the split), clippy
  `--all-targets -- -D warnings`, `cargo fmt`, and the theodolite
  cured protocol for Rust (producer-first `.bacon-locations` +
  same-session planted positive control for any zero-diagnostics
  claim).

## Known boundaries (post-rung-2 REVIEW list, summary)

Full list with per-item reasons: `RUNG2-REPORT.md`. Headlines:

- **Native-backed classes with no derivable shape** route REVIEW:
  UnityEngine.GUIStyle (both titles' GUISkin — AssetRipper fails
  it too), UnityEngine.RenderingLayerMask (112 Natsuki objects;
  fixture exports emit empty structures there as well),
  RenderPipelineGraphicsSettingsCollection, VisualTreeAsset.
- **Cyclic type graphs** route REVIEW: SerializedDictionary`2
  cycles (11, ProbeVolumeBakingSet) and recursive inline classes
  (ScriptCommand) — Unity depth-caps such trees and the cap is
  not derivable from metadata alone.
- **Editor-assembly MonoScripts** (246 of PES's 1,252) are absent
  from player metadata; a MonoBehaviour referencing one routes
  REVIEW with that reason.
- **Legacy Gradient shape** (163 B) is a single-data-point gate —
  PES has zero Gradient fields; the Modern 164 B form is
  byte-proven.
- **ref_pad ambiguity:** Unity 6000.3 reference-type entries are
  39 B vs the documented 35; the pad position inside an all-zero
  region is unidentifiable — parser accepts both, ambiguity
  recorded in DESIGN.md.
- LZMA still unproven on real bytes (absent from all 9,357 held
  UnityFS files); SerializeReference payloads not joined to rids;
  several common-string offsets still underived (leaves stay
  opaque). The HC2 census delta (ours 11,516 vs Fathom 11,517
  MonoBehaviours) is **resolved** (trial RECORD §2.1): the −1
  is a census-verb artefact — this crate's own `mono-values`
  accounts for all 11,517 (same signature on Time Stop,
  1,278 vs 1,279).
- **Post-2026-12-02 limits of the adopted route** (trial
  RECORD §9): Unity 6000.0 clip curves heads-only; Crunched /
  BC7 texture coverage gaps (texture surface is fathom's codec,
  not this crate's); FSB5 Vorbis and IMA ADPCM carved-not-decoded
  in-crate; obfuscated-metadata IL2CPP is a hard blocker with
  zero reach; the 4 GiB stream cap leaves one known bundle
  unenumerable; RectTransforms are counted in census but not
  projected by `skin-export`; classes 21/48 (Material/Shader)
  have no native layout route — parsed-form only, compiled
  blob opaque by design.
- **Rung 3:** `[SerializeReference]` fields route their
  containing type to review by design (MasterSequence: 3
  StopKing instances). (Native classes were out of scope for
  rung 3; rung 4 derives AnimationClip (74) and
  PlatformEffector2D (251), and the 2026-12-02 audio landing
  derives AudioClip (83) — other native classes remain
  underived until a rung takes them.)
  PhysicsManager's 68-byte tail and BuildSettings' post-scene
  tail stay opaque leaves (records partial, never exact).
