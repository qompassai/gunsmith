---
name: "local-gumroad-census-tools"
description: "Pure-Rust structural censuses for the three container formats the extraction programme meets in third-party/asset-pack material: .blend (incl. gzip-compressed), binary FBX (all field-width generations), and .unitypackage. Use when triaging a .blend, .fbx, or .unitypackage before deciding which extraction rung opens it — counts and structure only, no Blender, no FBX SDK, no Unity, payloads never parsed."
metadata:
  evidence:
    strength: firsthand
    supporting-families: 1
    maturity: new
  content_label: sfw
---

# Gumroad Census Tools — .blend / FBX / .unitypackage structure

Built 2026-12-08 (record: `~/workspace/gumroad-extraction-assist-20261208/RECORD.md`)
from the Gumroad extraction-assist review: the fleet could not inventory
these containers without heavyweight runtimes (fathom's blend census needs
a configured Blender on primo; FBX had no reader at all; .unitypackage had
only a lane-seat Python script). These three zero-/near-zero-dependency
Rust tools close that triage gap on any host.

## Tools (homes of record)

| Tool | Home | Deps | Reads |
|---|---|---|---|
| `blend-census` | `~/workspace/gumroad-extraction-assist-20261208/tools/blend-census/` | flate2 + ruzstd | .blend header (version, pointer size, endianness), BHead block inventory by code, SDNA schema (names/types/structs) + per-struct instance totals (Object, Mesh, Bone, FCurve, …), ID-block counts (objects/meshes/armatures/actions/shape keys/images…). Both header generations are read: the legacy 12-byte header (Blender ≤ 4.5) and the 17-byte format-version-1 header (Blender 5.0+, 32-byte LargeBHead8 block heads). Compressed .blend (Blender "Compress File") is detected and decompressed in-process: gzip (≤ 2.x) and zstd (3.0+; multi-frame streams with skippable frames included). |
| `fbx-census` | `~/workspace/gumroad-extraction-assist-20261208/tools/fbx-census/` | none | Binary FBX v<7500 (32-bit records) and ≥7500 (64-bit): full node-name inventory + counts of the direct children of `Objects` (= FBX object classes: Model, Geometry, Deformer, Material, AnimationStack/Curve, Pose…). Properties are walked by recorded lengths, never interpreted. |
| `unitypackage-census` | `~/workspace/gumroad-extraction-assist-20261208/tools/unitypackage-census/` | flate2 + tar | .unitypackage GUID-dir inventory joined to pathnames: asset counts + payload bytes by extension, mechanism classes (fbx/anim/controller/prefab/asset/mat/unity…), folder/orphan/meta/preview counts, sample pathnames per class. Nothing extracted to disk; asset payloads never parsed. |

## Contract (all three)

`tool <path>` → one JSON document on stdout. Success: `"status":"ok"`.
Refusal: `"status":"refused"` with a named `"refusal"` (e.g.
`not_a_blend_file`, `not_a_binary_fbx`, `truncated`, `dna_block_missing`,
`entry_count_over_bound`) and exit code 2. Usage errors exit 64. All
inputs are bounded (2 GiB input cap; named count/depth bounds); malformed
files refuse, never panic. Output is deterministic — twin runs are
byte-identical (gate-verified).

## When to use

- **Before** dispatching an extraction rung on asset-pack / third-party
  material: census first, then choose the rung (fathom bundle-native for
  `.unity3d`/SerializedFile payloads inside packages, the mesh pipeline
  for GLB/FBX geometry, tranche-style Blender mechanism RE for rigs).
- Cross-checking a seller's or a dossier's claims about a file's
  contents (the maroc a8/a9/a14 case: the censuses exposed that the
  .blend and .fbx in one zip are *different* characters).
- Version/format triage: Blender version + compression state, FBX
  generation (7300/7400/7500/7700 all gate-verified), package shape.

## Gates of record (2026-12-08)

- blend-census: 5/5 unit tests (incl. gzip round-trip + synthetic SDNA);
  real-file runs over 14 .blend payloads, Blender 2.92–4.04, plain +
  gzip; internal cross-check OB block count == Object struct instances
  on every rig file; twin-run byte-identical.
- blend-census 0.2.0 cure (2026-12-10, record §5 of the build
  RECORD.md): Blender 5.0 format-version-1 header + LargeBHead8 +
  multi-frame zstd. 11/11 unit tests; all ten run-2 Blender 5.0
  files (Blocks, L-Systems, LimbKit, OMNIKIT, six TextPro presets)
  census OK with the OB == Object cross-check holding; regression —
  six legacy controls (2.90–4.05) + one gzip control byte-identical
  to the pre-cure tool.
- fbx-census: 3/3 unit tests; real runs over FBX 7300/7400/7500/7700
  (mocap takes, a 39-clip action pack, skinned characters); twin-run
  byte-identical.
- unitypackage-census: 2/2 unit tests; all six Raiden packages + the
  Hollow Tool's nested package; **two-implementation agreement** with
  tranche 1's Python census on Ellen Joe (assets 230, bytes 92,875,282,
  every per-class count identical).
- Negative controls (all three): truncated files and cross-format
  files refuse with named refusals, exit 2.
- Sentinel pair: NOT RUN — these harnesses have no verifier-hidden
  injection point (standing environmental shortfall, recorded, not
  fabricated).

## Boundaries

- Census ≠ extraction. These tools count and inventory; they do not
  decode meshes, weights, curves, or textures. Deeper reading stays
  with fathom's rungs and the Blender bench.
- Clean-room: built from the public format documentation of each
  container; no code, assets, or text from any studied product was
  copied. The Gumroad payloads served as gate fixtures only.
