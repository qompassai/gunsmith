---
name: local-fathom-game-extract
description: >
  Call fathom's game-extract lane: the clean-room reverse-engineering MCP's census and
  extraction tools for shipped game trees — Unity bundles and SerializedFiles, Live2D
  Cubism moc3 models, Ren'Py RPA, RPG Maker RGSS and MV/MZ media, Unreal pak / uasset /
  IoStore, GameMaker data.win, KiriKiri XP3, cross-engine audio, meshes, rigs, dialogue,
  and UI structure — under default-deny allow_tools config, confined atomic outputs, and
  a manifest entry for every outcome. The tools exist server-side; this skill is the
  tool-calling reference: exact config, build and launch discipline, proof numbers, and
  the named gaps the reader declines to route around. Trigger keywords: fathom census,
  game tree census, extract unity bundle, census cubism model, moc3 census, engine
  fingerprint.
metadata:
  evidence:
    strength: independent
    supporting-families: 3
    maturity: corroborated
  content_label: sfw
---

# Fathom Game Extract

## Purpose

Fathom is a clean-room reverse-engineering MCP — Tiger Style, enterprise-grade,
security-conscious, methodologically in the Ghidra/NSA RE discipline. This skill teaches
precisely how to call its game-extract tools, with what config, and what they cannot do.
It invents no tool, argument, or schema: argument shapes come from the server's live
registry at call time, never from this file or from memory.

**Lane note.** Fathom is a qompassai-lane server used on NTRanch-lane study material.
Specs it emits are engine-neutral. Verbatim game text stays RE-side: a downstream spec
carries a hash plus a locator for dialogue or story text, never the text itself.

**Gate state (2026-11-02, as landed; push state superseded — see below).** The lane landed as 24 local commits on primo branch
`pax/game-extract-lane`, base `c930fb5`, tip `9ad3340`, in primo `~/.GH/Qompass/fathom` —
at that date LOCAL ONLY, not pushed. **That push state no longer stands:** fathom work
has since been pushed via the Git Data API route — the 2026-11-27 addendum below records
its branch landed @ `a5f8e88` "pushed byte-identical via the Git Data API" — so do not
cite this header as evidence fathom is unpushed. Programme gates at landing: workspace tests 589 passed / 0 failed; strict
clippy clean (`--all-targets -- -D warnings`, clippy 0.1.100) on the pinned
`nightly-2026-09-25`; Diver headless-nvim diagnostics 0 errors / 0 warnings on all 19 lane
files; `nix build` and `nix flake check` rc 0. Evidence: `GATE-REPORT.md` in
`~/workspace/fathom-game-extract-20261102/` and the primo work dir below.

## The two proof-lane tools

`extract_unity_bundle` and `census_cubism_model` are the D-565 proof pair. Both are
**observe-class** in the fathom registry and **default-deny until named in `allow_tools`** —
verified live: with a deny config both refuse with rc=1 and the house default-deny error
(proof outputs `out/deny-census.json`, `out/deny-extract.json` in the work dir). Never
assume a game-extract tool is callable because it appears in `tools/list`; loading is not
permission.

## Work config

Primo work dir: `~/.local/share/pax/fathom-game-extract-20261102/`. The proof config
`fathom.toml` there carries `allow_tools` = `extract_unity_bundle` and
`census_cubism_model` (both named, or neither runs) and `target_roots` = the rips tree +
the work dir + `~/.local/share/ntranch-game-re`. `fathom-deny.toml` sits alongside it for
the refusal proof — run the deny config first on any new setup and confirm rc=1 before
trusting the allow config. Per-rung configs follow the same shape:
`fathom-{game,rpa,rgss,pak,uasset,gm,audio,mesh,dialogue,ui}.toml`.

## Build and launch discipline (primo)

- **Profile:** the CLI's default profile is `core` — the full
  game-extract surface loads only with `--profile full` on the `fathom tool`
  invocation. A game-extract tool that appears
  missing is a profile problem before it is a registry problem. (V3 validation
  2026-12-01; exercised end-to-end in the F12 fixture lane, 2026-12-01.)
  Counts refreshed 2026-12-16 (live probe of the /opt binary): core is
  **17 tools** and the `full` catalog is **292 tools** — the 8-tool core
  and 195-tool catalog figures in the original bullet are superseded.
  Note a bare `serve` on primo currently answers full, because the
  operator XDG config sets `tool_profile = "full"`; name the profile.
- Primo tree: `~/.GH/Qompass/fathom`. All cargo runs under `bash -lc` or via explicit
  `rustup run` with the pinned `nightly-2026-09-25` (clippy resolves 0.1.100); a verdict
  from a non-login primo shell is not evidence.
- Task-end cleanup deleted the repo `target/`, CLI binary included. The game-intake pass
  rebuilds it with `cargo build -p fathom-cli` (pinned nightly, `bash -lc`) and keeps
  `target/` as a named follow-on input. Rebuild before any further proof run.
- Long runs use the file-mediated detach pattern: output to a `<name>.log`, exit code to
  a `<name>.done`, read both with foreground calls. Background-exec handoffs are not
  evidence.

## The R2–R10 census / extraction surface

All tools are delivered default-deny; name each one in `allow_tools` for the rung you are
running. Read-class `inspect_*` tools census only; observe-class `extract_*` / `census_*`
tools write only under the confinement law in the next section.

| Rung | Surface as landed |
|---|---|
| R2 — game-tree census | `census_game_tree`: engine fingerprint + one unified manifest per tree. Corpus: 120 top-level entries — unity 49, rpgmaker 16, renpy 14, unreal 3, godot 3, gamemaker 3, electron 2, nwjs 2, unknown 28, each unknown evidenced, not guessed. |
| R3 — Ren'Py | `extract_renpy_archive` extracts `.rpa` on the census reader's own factored-out parse, so extraction cannot disagree with the census; `.rpyc` is censused as data. |
| R4 — RPG Maker | `inspect_rgss_archive` / `extract_rgss_archive` (RGSS archive census + extraction) over one factored parse; the MV/MZ loose-tree census reports encrypted media (`.rpgmvp` / `.rpgmvo` counts, header validity, System.json encryption flags) and never records the encryption key value. |
| R5 — Unreal | `extract_unreal_pak` (pak to v12; writes only after the census's full SHA-1 verification chain; encrypted never decrypted, Oodle recorded never written), `inspect_uasset_package` (package-summary census), `inspect_iostore_container` (`.utoc` header census). |
| R6 — GameMaker + KiriKiri | `inspect_gamemaker_datawin` (data.win census) + `extract_gamemaker_audio`; `inspect_xp3_archive` + `extract_xp3_archive` (XP3 census + extraction; protected entries recorded, never written). |
| R7 — audio header census | `census_audio_tree`: header-only census (codec, channels, sample rate, duration with its derivation basis), categorised from the game's own path vocabulary. Census only under the audio-silence rule: nothing is ever played. |
| R8 — meshes / rigs / expressions / physics as data | `inspect_gltf_model`, `inspect_fbx_binary`, `census_blend_file` (Execute-class; operator-configured Blender backend, headless, autoexec disabled), plus the Cubism content census: exp3 expressions carry parameter values, motion3 carries duration / fps / curve-target histograms, physics3 ships as per-setting summaries AND the raw document verbatim. |
| R9 — dialogue and story as data | `extract_rpgmaker_dialogue` (MV/MZ event dialogue to `dialogue.jsonl`) + `census_dialogue_tree` (Ren'Py labels / menus / graph edges, Tyrano, Naninovel, Yarn / Ink at container level, `.rpyc` at strings level only). Extraction stays RE-side; downstream specs reference it by hash + locator. |
| R10 — UI structure census | `census_ui_tree`: Ren'Py screens with widget structure, the RPG Maker plugin list plus Window_* / Sprite_* class census, and the Electron / NW.js HTML/CSS/JS census with framework fingerprints. |

Full delivered tool list (all default-deny): `census_audio_tree`, `census_blend_file`,
`census_cubism_model`, `census_dialogue_tree`, `census_game_tree`, `census_ui_tree`,
`extract_gamemaker_audio`, `extract_renpy_archive`, `extract_rgss_archive`,
`extract_rpgmaker_dialogue`, `extract_unity_bundle`, `extract_unreal_pak`,
`extract_xp3_archive`, `inspect_fbx_binary`, `inspect_gamemaker_datawin`,
`inspect_gltf_model`, `inspect_iostore_container`, `inspect_rgss_archive`,
`inspect_uasset_package`, `inspect_xp3_archive`, `recover_cubism_models`.

## Cubism model recovery — `recover_cubism_models` (landed 2026-12-07)

Observe-class; name it in `allow_tools`. Recovers complete Live2D Cubism model
sets — moc3, textures decoded to PNG, model3/cdi3, motion3 clips — from Unity
bundles, loose trees, and ZIP archives, under the same output confinement law
below. Landed on fathom main `c698e32` (registry 252 → 253) as the composed
train's follow-up; gate record
`~/workspace/fathom-cubism-reconstruct-20261129/GATE-REPORT.md`, landing record
`~/workspace/extraction-creation-skills-20261206/C3-LANDING.md`.

Proof of record: aria-succubism 57/57 models recovered from Unity bundles
(1,053 clips reconciled: 990 Cubism-bound + 24 not-bound + 39 parse-failed,
each listed); Yukie ZIP 5/5 models, 214/214 motion3; loose-path recoveries
sha256-identical to the source moc3s; determinism twin-run 2,524 files
byte-identical.

Named limits (from the gate report — limits of the tool, not defects to route
around):

- **F1 — mid-payload moc3 corruption is undetectable on the loose/ZIP path.**
  The moc3 is an opaque blob by design; the loose path checks magic + version +
  the bytes present, and with no external hash a flipped payload byte is
  indistinguishable from a valid model. The Unity path is unaffected (exact
  array consumption).
- **F3 — verdicts are manifest-status; files are still written.** A model
  demoted to `status:"review"` has its (partial) set written under the output
  dir. A consumer that ignores manifest `status` receives defective bytes —
  always read the manifest verdict, never treat file presence as recovery.
- **cdi3 Groups do not survive Unity import.** Recovered model3 Groups are
  empty for Unity-sourced models — a declared conversion loss in the manifest,
  matching the source data, not a recovery defect.
- **Structural validation is v5-scoped.** Truncation / dangling-offset
  detection (`cubism::check_moc3_structure`, the F2 cure) applies to moc3 v5;
  other versions proceed on magic+version with a manifest note that the
  structural check is unavailable — no false declines.
- **Census cross-check limit (G-B):** `census_cubism_model` reads moc3 v5
  only. Recovered v3 moc3s are valid recovery output, but the census refuses
  them (`unsupported_target`) — do not read a census refusal as a recovery
  failure.

## Output confinement law

Every extraction write obeys all four rules; a call that cannot is refused, not worked
around:

1. Outputs go through `paths::validate_output_dir` — no `..`, canonicalised ancestor plus
   root-prefix check against `target_roots`.
2. Writes are atomic: temp file, then rename.
3. Extraction is budgeted by `UNITY_EXTRACT_BYTES_MAX`; the pak reader additionally
   carries its documented `PAK_TARGET_BYTES_MAX` (64 GiB) because it streams bounded
   ranges only.
4. EVERY outcome is a manifest entry — extracted / carved / skipped-budget /
   not-extracted. `manifest.json` lands in the output dir and is retained as proof. No
   silent skips, ever.

## Proof numbers (the credibility anchors)

- **Census vs hand-made ground truth: 113/113 checks MATCH** across 9 Live2D models —
  moc3 sha256 / version / bytes, ordered parameter ids + ranges (min/max/default,
  cross-checked by an independent struct-level probe), drawables, parts, and model3
  groups, including honestly-empty EyeBlink/LipSync Ids.
- **Extraction vs UnityPy 1.25.2:** SerializedFile per-class object counts agree on all 8
  containers; **114/114 Texture2D metadata records agree on every field** (name, width,
  height, format, mip count, complete image size).
- **moc3 carving: 8/8 byte-identical.** The proof titles' moc3s are not TextAssets — they
  are byte arrays inside MonoBehaviour payloads, recovered by MOC3 magic scan + int32
  length-prefix carving, sha256-matching ground truth.
- Corpus-scale rung proofs exist per rung (RPA 88,394 entries / 0 refused; RGSS 15,726
  entries agreeing exactly with an independent Python walk; pak and dialogue counts in
  the gate report). Quote the gate report, not this summary, for those.

## Named gaps — refusals, not workarounds

The reader DECLINES each of these. Do not route around a gap with an outside tool, a
guess, or a silent downgrade; record it as the gap it is and name it in the run's output.
(G1's entry records the estate's texture route as it stands after the codec
landing and the 2026-12-02 adoption — a record of landed state, not a
route-around. No other gap carries one.)

- **G1 — Texture2D PIXELS never decoded by `extract_unity_bundle`.** Metadata
  always; its output still carries `pixel_data: "not_decoded"`. The pixel surface
  itself has **landed** (state as of 2026-12-02): fathom's clean-room texture codec
  is the separate tool `decode_unity_textures` on fathom main
  (`crates/fathom-native/src/texture_codec.rs`; rung 1 BC1/BC3, rung-1 commit
  `9bb2a08` ancestry-verified on main; rung 2 added uncompressed formats) —
  differential corpus 1,381 textures bit-exact against the AssetRipper oracle
  across 8 titles. Coverage is format-bounded, and the bounds moved on
  2026-12-02: rung 3 added BC7 (fathom main `0d79165`; 25/25 Nisekaiju BC7
  bit-exact) and rung 4 added the Crunched wrappers DXT1Crunched/DXT5Crunched
  (fathom main `1f616e6`; 67 real crunched streams bit-exact on every mip
  level against the compiled pre-chunk crnd reference + texture2ddecoder —
  the grammar is the pre-chunk crnd variant Unity's encoder emits, not the
  chunk-era grammar; record `~/workspace/remake-re-gaps-20261202/CRUNCHED-RECORD.md`).
  Texture coverage in the programme's census terms: Nisekaiju 99.93%
  (5,559/5,563), HypnosisApp2 98.61% (1,347/1,366). Still open: the
  BC6H/BC4/BC5 family and the ETC/ASTC tail. Since the Owner adoption of
  2026-12-02 the default Unity extraction path overall is the bundle-native
  crate, with AssetRipper retained as differential oracle (see
  `local-bundle-native-reader` / `local-assetripper-rung`); the earlier
  D-1653/D-1654 routing (pixels via AssetRipper, codec as a future successor
  track) is superseded by that landing + adoption. Currency caveat, verified
  2026-12-02: the deployed primo fathom binary predates the codec in its
  catalog (`--profile full` lists 193 tools and answers "unknown tool" for
  `decode_unity_textures`, while the tool is present in the primo source
  tree) — a deployment-currency gap, not a capability gap; rebuild from
  fathom main before calling the codec. Verified working invocation
  (2026-12-02, rung 4 lane): `cargo run -p fathom-cli -- --config <cfg>
  --profile full tool decode_unity_textures '{"target": "<.assets file or
  dir>", "output_dir": "<abs path under a target root>"}'` where the config
  names the target's root in `target_roots` and the tool in `allow_tools`
  (observe-class is default-deny without it); the run decoded HA2's
  `bootLoading` (DXT1Crunched) bit-exact on all 8 levels.
- **G2 — LZMA blocks-info bundles** are censused with `blocks_info_decoded=false` and not
  extracted. Untriggered by the proof titles (loose SerializedFiles); no extraction claim
  exists.
- **G3 — moc3 GEOMETRY + draw order (CLOSED on branch `pax/fathom-moc3-geometry-20261206`,
  census v3).** The census now carries per-drawable geometry — vertex counts, UV pairs,
  position indices, clipping-mask indices, texture numbers, drawable flags, parent
  deformer/part indices, and per-keyform vertex positions / opacities / draw orders — and
  the draw-order group table, read from the moc3 offset table's geometry entries (the
  OpenL2D section map as layout-verified by the estate's lumen moc3 parser; moc3 version 5
  only). Geometry publishes only when every count identity reconciles and the entry-39
  parent table agrees with the scan-attributed parent table; a file that fails validation
  records `drawable geometry` / `draw order` as unknowns instead. Corpus caveat: the
  extension is proven by real-layout fixtures plus an independent Python diff harness with
  planted controls (C2 record, `~/workspace/extraction-creation-skills-20261206/C2.md`);
  re-running the 9-model / 113-check ground-truth corpus against the new fields is
  HELD-UNTESTED: the corpus was genuinely unlocated on primo after an exhaustive search
  (2026-12-07) and this extension landed on main (`4bf0aa1`, composed trio landing) by
  Owner ruling without that gate — the gate stands as an open verification, not a pass,
  and closes in one run if the corpus is recovered. Lumen's importer remains the route for
  a full rig import; the census now supplies the assemblable part set (geometry + draw
  order) that G3 previously withheld.
- **G4 — pre-blob type-tree skip is unverified.** Retained as previously modelled, with a
  code comment that no real pre-blob file has been verified against it.
- **G5 — MonoBehaviour typetree semantics are out of scope for fathom's own
  reader** (raw bytes + carves only). That scoping is fathom-local, not
  estate-wide: MonoBehaviour serialized values are proven estate-side by the
  bundle-native crate's mono-values / IL2CPP join routes (see
  `local-bundle-native-reader`). The 2026-11-02 Unity Mono intake batch is its
  test corpus. Recorded blocker, not a workaround target: primo's UnityPy
  1.25.2 typetree reader segfaults on Unity 6000 MonoBehaviour typetrees.
  Unity uGUI hierarchy census is likewise G5-bound and is not claimed from
  raw bytes.

## Ground-truth discipline

Any new format claim is proven by a diff harness against INDEPENDENT ground truth — a
hand census or a second implementation — before it is believed. Fixtures must be built
from real layouts. The SerializedFile lesson (gate correction C2): the first reader was
wrong on every real v22 file because its synthetic fixtures encoded the same wrong model
as the reader — five divergences (header size, per-type hash, dependencies, tree-blob
node form, object-row alignment), fixed only against file bytes + UnityPy source, with
fixtures rebuilt to the real layouts. A fixture that mirrors the implementation proves
nothing.

## Pairing and follow-on

- **Upstream:** intake (`local-game-intake`) produces the game trees plus a script
  census; this lane produces the fathom census and extraction manifests over those trees.
- **Downstream:** lumen consumes the census at the rig seam — Cubism parameter ranges
  satisfy Torogao's ScalarParameter min/max/default requirement from census alone, and
  physics3 raw is the jiggle-parameter source. The named rig blocker is G1 (pixels via
  `extract_unity_bundle` itself); G3 is closed at census level by the geometry + draw-order
  extension above, subject to its corpus caveat. G1 remains open in `extract_unity_bundle` itself, but pixels are served
  estate-side by fathom's landed `decode_unity_textures` codec (BC1/BC3 +
  uncompressed + BC7 + Crunched DXT1/DXT5, all landed 2026-12-02) — see G1 above.
- **Downstream — adaptation maps (routine, 2026-12-01).** Extraction is now a routine
  upstream to adaptation: fathom extract → per-mechanism **ADOPT / ADAPT / AVOID**
  verdicts → a **named first buildable tranche**. Pattern of record: Aura2
  (`~/workspace/aura2-fathom-20261201/` — RECORD.md intake/§3 screen/census,
  ADAPTATION.md: 17 verdicts and first tranche **A2-1 "Telegraphed Sequence +
  Authored Objectives"**, named, not built in that lane). When an extraction is
  commissioned to inform another title, deliver the adaptation map and the named
  tranche alongside the census, not the census alone.
- **Downstream — the creation hand-off packet.** When an extraction is
  commissioned to feed character or level *creation* (not only study), the
  run's report carries, beside the census and any adaptation map, a
  hand-off packet per subject. Every field is labelled **measured**
  (in the census/extraction output), **derived** (computed from it, method
  named), or **not extracted** (the named gap that blocks or bounds the
  creation route — G1/G3 are the standing Live2D examples). For a
  character: the part inventory the format supports (meshes/drawables,
  parts, layers, sprite regions), pivot and seam evidence, draw order
  where carried, palette/material anchors, proportion and scale
  references, and the parameter/expression/physics data R8 already
  ships as data. For a level: layout structure (rooms, tiles, bands),
  collision/blocking, entrances and spawns, camera bounds, interactive
  props, and scale references — each only where the tree actually
  carries it. The packet is a report discipline, not a new tool: it
  restates census evidence in the shape a creation skill consumes, and
  a creation lane that receives a packet with a load-bearing field
  marked *not extracted* treats that field as a blocker to name, not a
  detail to improvise.
- **Pending, do not invent:** spec writing (`fathom-spec/1`) and the R11+ rungs are the
  follow-on programme, gated on the charter adoption — the Owner's word. Mark them
  pending; do not design, name, or call R11 tool shapes that do not exist yet.

## Pre-call checklist

- [ ] Deny config run first on this setup: both proof tools refused with rc=1 and the
      house default-deny error.
- [ ] Allow config names exactly the tools this rung needs; `target_roots` covers the
      tree, the output, and nothing wider.
- [ ] CLI rebuilt if `target/` was cleaned: `cargo build -p fathom-cli`, pinned
      `nightly-2026-09-25`, `bash -lc`.
- [ ] Output dir passes `paths::validate_output_dir`; budget headroom checked against
      `UNITY_EXTRACT_BYTES_MAX`.
- [ ] After the run: `manifest.json` present in the output dir, and every outcome —
      extracted / carved / skipped-budget / not-extracted — appears as a manifest entry.
- [ ] Every format claim in the report traces to a diff against independent ground
      truth, or is labelled unverified.
- [ ] Any G1–G5 hit is recorded as a named gap, not routed around.

## Addendum — media-discernment tools (2026-11-27)

Owner commission, 2026-11-27: fathom can now discern how to
hand-animate an individual media file. Two Read-class tools in
the **art provider** (`crates/fathom-art`, SPEC §9.5) — these
are media tools, NOT R11 game-extract rungs, and the "Pending,
do not invent" note above is untouched by them:

- `census_media_file` — one image file (PNG/JPEG/GIF; format
  sniffed from bytes, never the name; WebP and anything else
  refuses by name) → structured census: dimensions, sha-256,
  unique colours + mean gradient at the Sloane determination's
  standard 256 px box downscale, median-cut palette anchors,
  tonal steps (shadow/highlight), colour-zone register
  evidence. Deterministic: same bytes in, byte-identical
  envelope out.
- `discern_hand_animation` — a census envelope (or a file,
  chaining the census) → the four-state register reading
  (neutral_warm / flustered / overwhelmed / spent, or
  undetermined with the gap named), implied accent tracks
  (blink / breath / hair_strands / expression_travel /
  specular_tear, each basis measured or doctrine), the
  reproduction shading depth against the determination's G3
  family floor (≥ 12,000 colours, gradient ≥ 6.0), and the
  motion-only gaps as named unknowns. It discerns and reports;
  it generates nothing.

Landed on branch `pax/fathom-media-tools-20261127` @ a5f8e88
(catalog census of record 193 → 195), pushed byte-identical
via the Git Data API. Witness run over the Sloane banked
references + pass-1 frame:
`~/workspace/fathom-media-tools-20261127/WITNESS.md` — the
tool reproduces the determination's rich-vs-flat gap from the
files alone (references 32.7k–41.0k colours, all reading
overwhelmed; pass 1 at 2,572 colours, register undetermined).
Thresholds are the determination's own numbers, encoded once
in `crates/fathom-art/src/census.rs`; the witness set is the
calibration set of record until a wider corpus re-derives
them.

## Census integrity

Filenames are data: enumeration is NUL-delimited only; a filename
never passes through an unquoted shell expansion; where a count is
a gate figure, it is reportable only after two mechanically
independent enumerations agree (the local-census-reconcile driver
or equivalent), and a surprising count is treated as a harness
defect until reconciliation proves otherwise.
