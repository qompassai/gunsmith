---
name: local-assetripper-rung
description: >
  Extract and census a held Unity title for clean-room remake work. Since
  2026-12-02, the default extraction and census path is the estate-native
  bundle-native crate on primo; the AssetRipper rung (AssetRipper 2.0.0
  binary, headless, web-API driven) is retained as the differential oracle
  (payloads of record, texture-codec differential). The rung produces a
  deterministic census of every bundle/SerializedFile object (per-collection,
  per-class, script identities resolved), a UnityProject primary-content
  export, and the spec-registered payloads. The asset-side complement to the
  native IL2CPP rung (D-1202): this rung reads serialized data; that one reads
  native code. Gated batch job under the primo heavy-compute policy, not an
  MCP tool. AssetRipper is GPL-3.0: tool use against RE material only, never
  linked into or shipped with estate code. Trigger keywords: assetripper,
  bundle-native, unity bundle census, hypnosis card tables, gdbox xml tables,
  unity asset export rung.
metadata:
  evidence:
    strength: independent
    supporting-families: 3
    maturity: corroborated
  content_label: sfw
---

# AssetRipper Rung

## Purpose

Lane D specs measure dynamics from code (IL/native) and from
*serialized data* — and the serialized half was blocked: fathom's
census counts serialized files from the metadata walk but parses no
bundle contents, so tuning values inside bundles and scenes were
unreachable. This rung (D-1219, 2026-11-10) is the batch reader for
that half: AssetRipper 2.0.0 official linux-x64 binary (sha256
recorded in the rung's `downloads/`), driven headlessly over its web
API by one driver; design and route justification in the rung's
`DESIGN.md` at primo `~/.local/share/pax/assetripper-r1-20261110/`.

## Route of record — full extraction (Owner adoption, 2026-12-02)

The full-extraction trial (`~/workspace/bundle-native-full-extraction-20261202/RECORD.md`)
proved the estate-native path against the AssetRipper ground truth
class by class, and the Owner adopted its verdict on 2026-12-02
(RECORD §9):

- **The bundle-native crate** (primo
  `~/.local/share/pax/bundle-native-20261110/`; its DESIGN.md is
  its record of truth) **is the default extraction and census
  path**: census/stream-tally, serialized values, script
  identities and Mono source (via the local ILSpy route),
  textures within codec coverage, meshes — inventory/bind/Avatar
  and vertex geometry incl. streamed meshes (`mesh-export`,
  landed 2026-12-02) — clips (≤2022.1 exact; `clip-payloads` /
  `clip-export` for the Cubism-facing export), audio (class-83
  layout + FSB5 join), hierarchies, TextAssets.
- **AssetRipper is retained as the differential oracle only** —
  payloads of record, the texture-codec differential (next
  section), and comparison ground truth for new native verbs.
  It is no longer the extraction route; a native result is not
  provisional pending an AssetRipper run.
- **Named limits of the adopted route** (trial RECORD §9):
  FSB5 Vorbis samples carved-not-decoded (codec setup header
  absent from the shipped format); IMA ADPCM carved-not-decoded;
  Crunched/BC7 texture coverage gaps; Unity-6000.0 clip curves
  heads-only pending layout arbitration; obfuscated-metadata
  IL2CPP structure is recoverable offline (de-obfuscation lane
  2026-12-02: per-section XOR phase map over a stock layout;
  recovered metadata parses end-to-end) but game-code
  identifiers are scrambled by the protector and are not
  recovered by that route.

## Route of record (D-1653, 2026-11-16; updated 2026-12-01 — codec landed)

The Owner ruled this rung the **route of record for Unity
Texture2D pixels** in fathom's extraction path (tooling audit
B-04). That ruling predates the codec landing below; the
post-landing routing is:

- **Pixel decoding now routes to fathom's clean-room texture
  codec** (`decode_unity_textures` on fathom main — see the
  landing note below). Note the surface honestly:
  `extract_unity_bundle` output still carries
  `pixel_data: "not_decoded"` — decoding lives in the
  separate codec tool, not in the bundle extractor.
- **This rung now serves as fallback and as the codec's
  differential-test oracle** — the status its own successor
  terms named for the post-landing state. Runs for that
  purpose still go through this rung's driver
  (`assetripper-r1.sh`) with its gate records — census
  identity, the fail-closed suite, the evidence dir. The
  bare AssetRipper binary run ad hoc is not a route (the
  GDRE lesson: an unwrapped third-party binary is a tool
  someone used, not estate tooling).
- The GPL-3.0 discipline is unchanged and load-bearing:
  tool use against RE material only; nothing of AssetRipper
  is linked into or shipped with estate code.
- **Landing note (2026-12-01, per the skill-library audit
  A-RUNG D1):** the clean-room texture codec commissioned
  under D-1654 (2026-11-16; programme home
  `~/workspace/fathom-texture-codec-20261116/`) has **LANDED
  on fathom main** — `crates/fathom-native/src/texture_codec.rs`,
  `decode_unity_textures` registered (BC1/BC3; rung 2 added
  uncompressed formats); rung-1 commit `9bb2a08` verified
  an ancestor of fathom main by primo ancestry test;
  programme record states "LANDED and ls-remote verified",
  differential corpus bit-exact against this rung as oracle.
  The earlier "commissioned… until it lands" framing is
  superseded by this note. Any further change to
  route-of-record status is by a future Owner ruling. *(That
  ruling came on 2026-12-02: the adoption in the section above
  generalizes this texture-posture — native default, this rung
  as oracle — to full extraction.)*
- Coverage as ruled: proven on the three Mono proof titles
  in Gate state below; IL2CPP-title values remain REVIEW
  (see The honest ceiling) — the route covers IL2CPP titles
  by ruling, not yet by proof.

## The one command

**Default path (2026-12-02 adoption):** extraction and census run
through the bundle-native crate's verbs on primo (`stream-tally`,
`native-values`, `audio-extract`, `mesh-export`, `clip-payloads`,
`clip-export`, the mono/IL2CPP layout routes — full verb list as of
2026-12-02 in `local-bundle-native-reader`; the remake-corpus RE
programme is in flight and may add more) —
see the route-of-record section above and the crate's DESIGN.md.
The AssetRipper driver below is the **oracle** route: run it to
produce or refresh the payloads of record a native result is
checked against, not as the extraction path itself.

```bash
~/.local/share/pax/assetripper-r1-20261110/assetripper-r1.sh \
  run <time-stop|hypnosis-card-v1|hypnosis-card-v2> [--skip-export] [--skip-payloads]
```

Plus `census <title>` (census only), `payloads <title>` (refresh
payloads against an existing census walk), and `stop`. Stages are
fail-closed: preflight → server (tmux `pax-assetripper-r1`, niced,
port 18741) → load (any failed file aborts) → census (identity must
close) → export (staged, promoted on completion) → payloads →
teardown on every exit path.

**Chunked census (format 2, 2026-12-02)** — for titles whose
collections are too large to View whole (`/Collections/View`
renders a collection into one server-side string and throws
`OutOfMemoryException`; Nisekaiju's largest is 5,852,979 objects):

```bash
~/.local/share/pax/assetripper-r1-20261110/assetripper-r1.sh \
  census-chunked <title> <input-dir>
```

`census_chunked.py` chunks on both axes: bounded bundle-group
sessions View-walk the ordinary collections (stage-0 session
accounts generated/root/fileless-bundle collections from a
Count-only whole-title pass; a resolve pass fills cross-bundle
script identities from single-asset views), and collections over
the 1,000,000-object ceiling are tallied by `bundle-native
stream-tally`, a bounded-window streaming reader (the giant CAB
tallied at 70.6 MB peak RSS). Under the 2026-12-02 adoption this
hybrid stands as the census **comparison** route: a title's
census of record is the native tally, and the chunked run is how
an AssetRipper-side identity is produced to check it against —
the format-2 identity below is the terms of that check. The format-2 identity — per
collection, Count == tally == class-sum — is defined in the
rung's `DESIGN.md`; the combiner fails by name
(`error[ChunkIdentity]`). Proven: HypnosisApp2's format-1 census
reproduces exactly through the chunked path, and Nisekaiju
closes AGREE over 3,528 collections / 9,209,882 objects with
its clips payload run (6,811 animation clips, 6,776 with
curves, 0 fetch errors).

| Artifact (under the rung dir) | What it is |
|---|---|
| `census/<title>.census.txt` | `assetripper-r1-census 1`: per-collection/per-class object counts; identity footer must say AGREE |
| `census/<title>.walk.json` | the deterministic walk the census and payloads are computed from |
| `exports/<title>/` | UnityProject primary-content export (scripts decompiled, scenes, prefabs, media) |
| `payloads/<title>/tables/` | Hypnosis Card: each table TextAsset's exact bytes + decoded JSON + `INDEX.txt` (pathID, bytes, sha256, row count) |
| `payloads/<title>/clips.json` | Time Stop: audio/animation clip inventory with measured durations |
| `payloads/<title>/scene-values/` | Time Stop: watched classes' serialized structures + flattened `values.json` |

## Reading the results honestly

- **Accounting closes or it didn't work.** Per collection, the object
  table's row count must equal the server's own count endpoint; the
  census footer is the identity `rows == counts == class-sums`. The
  export is bounded by what the free edition marks primary: the
  rung report enumerates the non-primary classes from the server
  export log; nothing unexported is claimed exported.
- **Bundle PathIDs are signed.** CAB collections inside bundles use
  negative 64-bit PathIDs; the census keeps them verbatim.
- **AssetRipper-generated collections are named as such** (prefab
  hierarchies, generated prefabs, scene roots) — objects the tool
  synthesised during processing, counted separately from file
  collections when comparing against another tool's census.
- **Hypnosis Card's tables are TextAssets, not MonoBehaviours.**
  The DLL `*Table` classes are parsers; the data is GDBox
  "Unity Style Xml" in `resources.assets`, loaded at runtime via
  `UniXML.Load`. The payload is the bytes + a generic XML→JSON
  decode (numeric/bool values coerced, noted in the report).
  The `/Assets/Binary` endpoint returns zero bytes for TextAssets —
  bytes come from `m_Script` via `/Assets/Json`; an empty payload
  is a hard fetch failure in the fetcher.
- **Cross-checks are definitional.** Against fathom's Hypnosis
  Card 2 census row: MonoBehaviour and MonoScript *instance* counts
  agree exactly; distinct-class counts agree only under the same
  set definition (MonoBehaviour-instance classes here) — the rung
  report carries both counts and the delta's mechanism.
- **Serialized values live under `m_Structure`.** In
  `/Assets/Json`, a MonoBehaviour's script fields are the
  `m_Structure` subtree; a dump without it shows only the engine
  shell. AnimationClip duration = clip settings stop−start when
  present, else the max keyframe/event `m_Time`.

## Fail-closed behaviour

One typed `error[<Class>]:` line, exit 2, no partial artifacts:
missing input, non-Unity input, load failure or any failed file,
census identity mismatch, incomplete/stale export, payload fetch
failure. The suite (`tests/run-tests.sh` in the rung dir) proves the
four adversarial fixtures (corrupt bundle, truncated SerializedFile,
non-Unity file, empty directory) plus determinism (two censuses
byte-identical), independent identity recounts, and the fathom
cross-check; results land in the rung's `evidence/`.

## The honest ceiling

- **IL2CPP titles: REVIEW.** A title that is IL2CPP (not Mono) may
  load in AssetRipper while its MonoBehaviour structures resolve
  weakly; a script class that resolves is not proof its *values*
  were read. ~~No IL2CPP title has run this rung~~ — Nisekaiju
  ran the chunked census 2026-12-02 with script identities
  resolved title-wide (71,165 of 71,179 chunk-session nulls
  filled by the resolve pass); its *census* is proven, but
  serialized-value fidelity on IL2CPP titles remains REVIEW as
  stated. **Correction (trial RECORD §0, 2026-12-02):** the
  earlier labelling of Nisekaiju as IL2CPP was wrong — its
  shipped tree is **Mono** (Managed/ + MonoBleedingEdge, no
  GameAssembly.dll); the trial's IL2CPP title is HypnosisApp2,
  whose global-metadata is **obfuscated**. (Trial RECORD §9
  named this a hard blocker; that verdict was struck 2026-12-02
  by the de-obfuscation lane — RECORD §11: the metadata
  structure is recoverable offline and parses end-to-end; the
  surviving limit is scrambled game-code identifiers.)
- **Free edition.** Primary-content export only; anything outside
  the primary set exists in the census but is not exported.
- **Prefab internals.** Objects AssetRipper surfaces only inside
  generated prefab collections are counted there; their components
  do not join file-collection class counts.

## Gate state

Proof titles: Time Stop (QUEUE #8) and Hypnosis Card v1.02 + v2
Happy Life (rebuild queue 002), all Mono — see `RUNG-REPORT.md` in
`~/workspace/assetripper-r1-20261110/` for the census/accounting
numbers with artifact paths, the suite result, and the theodolite
transcript (Python route for `census.py`/`payloads.py`; the bash
driver has no theodolite route and is named not-LSP-validated
there — theodolite's bridge has no bash server).

**Wider differential base (2026-12-02 trial).** The three Mono
proof titles above are this rung's own gate base; the
full-extraction trial
(`~/workspace/bundle-native-full-extraction-20261202/RECORD.md`)
then used this rung's outputs as the differential oracle across
a wider corpus — HC2 values 11,517/11,517 accounted, field
oracle 2,806/2,806 leaves MATCH, Time Stop clips 87/87 exact,
audio lengths bit-exact on 13,466 clips across 5 titles, mesh
triangle soup identical on 154/158 meshes vs this rung's GLBs —
so the oracle role is now proven well beyond the original three
titles.
