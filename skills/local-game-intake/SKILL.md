---
name: local-game-intake
description: >
  Intake studied games into the NTRanch RE tree on primo:
  hash-before-extract into one per-game directory per title,
  a manifest line per job, Downloads and bulk-directory sweeps
  classified fail-closed, hash-dedupe verdicts on re-homed
  pairs, a two-layer engine census, version pairs flagged for
  mechanics diffing, and a mechanical pick for the follow-on
  extraction pilot. Reference material only: knowledge
  transfers, assets never ship. Use when new game archives or
  loose builds land in Downloads or an unknown bulk directory,
  when re-homing a title already in the tree, when censusing
  the RE tree by engine, or when reporting an intake pass.
  Trigger keywords: game intake, RE tree intake, downloads
  sweep, archive extraction pipeline, hash dedupe, engine
  census.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  content_label: sfw
---

# Game Intake — extraction, census, RE tree

NTRanch RE lane. Studied games are reference material — the BASEDKICK
rule from local-strobe-asset-intake applies in full: knowledge
transfers, assets never ship, and nothing from the RE tree enters a
publishable build. Skill-first (2026-10-21): a protocol, not a server.
Programme home: `~/workspace/game-intake-20261102/` (the 2026-11-02
pass: summaries, census, dedupe on disk; `INTAKE-REPORT.md` the final
artifact; 113 dirs in the tree).

## 1. Intake home and the manifest

**Amendment 2026-12-09 (corpus-screen tranche 1): the unsandboxed
host extraction route below is RETIRED for untrusted holdings.**
Game archives are corpus material: no holding has ever been
malware-screened, and bare `unrar`/`7z`/`unzip` on the analyst
host was the estate's open front door. Extraction now runs
through the corpus-screen tool (sibling tool, design of record
`~/workspace/corpus-screen-20261209/DESIGN.md`): a corpus
declaration names the archives (path + sha256), the tool's
listing verdict gates extraction, and extraction itself runs
inside its bubblewrap + systemd-scope sandbox into quarantine.
Only a screening-CLEARED archive's extracted tree is placed into
the per-game directory. Where a format is not yet covered by the
tool's openers, the tool's listing verdict still gates the job
and any extraction runs only inside the same sandbox shape —
never as a bare host command against an untrusted holding. The
pre-amendment text is struck through in place per rule 13, not
deleted.

**Amendment 2026-12-09 (the fold): the screening tool is now
fathom's intake module.** By Owner ruling (the Owner, 2026-12-09
16:38 PT) the corpus-screen pipeline folded into fathom as
the `fathom-intake` crate; there is no sibling tool. The
route this skill names is fathom's core-profile intake
tools: `intake_declare` (build the corpus declaration over
the holding), `intake_verify_declaration` (hash-verify it),
`intake_preflight` (provision + verify the sandbox), and
`intake_screen` (the gated listing + sandboxed extraction
into quarantine). The by-hand surface over the same code
paths is the `fathom-intake` binary. The discipline is
unchanged by the fold: the declaration names the archives,
the listing verdict gates extraction, extraction runs only
inside the module's bubblewrap + locked-closure sandbox,
and only a screening-CLEARED tree is placed into the
per-game directory. `intake_preflight` and `intake_screen`
are execute-class: the operator names them in the fathom
config's `allow_tools` before a lane calls them.

- Home: primo `~/.local/share/ntranch-game-re/`, one
  per-game directory per title. ~~Extraction happens in place
  into that directory~~ Extraction happens in the screening
  tool's quarantine; the cleared tree is placed into that
  directory; the archive is kept as recorded.
- Every archive is sha256'd BEFORE extraction. No hash, no
  extraction — the hash is the identity the manifest,
  dedupe (§4), and any later re-download comparison rely on.
- Every job writes one `manifest.jsonl` line in the shape of
  `summary.json`: `slug`, `game_dir`, `archive`,
  `archive_bytes`, `sha256`, `tool`, `extract_rc`, `status`,
  `extracted_files`, `extracted_bytes`, `seconds`, plus (since
  the 2026-12-09 amendment) `screen_run` (the screening run
  record path) and `screen_verdict` (the item's SCREEN_*
  verdict).
- ~~Tool per format, no substitutions: `unrar` for `.rar`,
  `7z` for `.7z`, `unzip` for `.zip`, `unzip-apk` for
  `.apk`. (Sweep B also evidenced `bsdtar` for a
  `.tar.bz2` Ren'Py build; use it only for that format.)~~
  Tool per format lives inside the screening tool's locked
  closure (7z peels one container layer at a time; the ZIP
  central directory is parsed by the tool itself). There is no
  analyst-shell extraction step for untrusted holdings.
- Multipart RAR: open part 1 only; later parts are pulled
  in automatically. A set missing later parts is FAILED
  and named, never worked around. Proven: Projekt_Melody
  missing part5+ was excluded from ground truth until the
  Owner re-downloaded; the single whole file the Owner
  later supplied supersedes the set and is the copy of
  record.

## 2. Sweep discipline (Downloads / unknown bulk dirs)

- Start from a fresh listing of the source directory.
  Classify every entry: GAME / ASSET / PERSONAL /
  INCOMPLETE. Nothing is acted on unclassified.
- PERSONAL entries are never opened, never moved. The
  standing exclusion is by filename class: recovery-phrase
  PDFs, reviewer PDFs, notes, and configs (2026-11-02
  sweep A left, among others, `proton-recovery-phrase.pdf`
  and the JGME reviewer PDF in place, unopened).
- INCOMPLETE entries (`.crdownload`, `.torrent`) are
  listed only, never acted on.
- GAME entries move and extract per §1. Useful ASSET
  entries — models, rigs, Live2D, textures, unitypackages,
  SFX libraries — go to per-item subdirectories in the RE
  tree plus a census record (sweep summaries use `MOVED`
  with `file`, `subdir`, `class`, `bytes`, `sha256`).
  Anything outside those asset classes is left, with the
  reason recorded.
- Unknown bulk directories (the `~/.gg` case, ~45 GB) get
  a FILENAME-LEVEL census first, before anything moves.
  If the names say it is a tool's working directory, say
  so and take only unambiguous standalone games and asset
  packs; fragments, loose engine components (a stray
  `_Data`, `UnityPlayer.dll`, a `renpy/` runtime), and
  opaque `source*.zip` archives stay put, listed.
- Volume guard: if new game builds exceed ~40 GB, extract
  and census what fits and list the rest as queued, in
  the report (§7). Never silently drop the overflow.

## 3. Status vocabulary

From the manifest, each status carries its reason:

- `OK` — extracted, `extract_rc` 0, counts recorded.
- `OK-WARN` — extracted and usable with a recorded
  warning (proven: a `.zip` with `extract_rc` 1 that
  still produced its full tree, 5,371 files).
- `PROBE-OK` — probed / listed successfully where full
  extraction was not the job for that entry.
- `N/A` — the step does not apply to this entry class.
- `FAILED` — not extracted; the reason is named (a
  multipart set missing parts is the standing example).

## 4. Hash-dedupe of re-home pairs

- When the same title arrives twice under a different
  archive name or size, compare the extracted trees, not
  the archives: file counts, bytes, common paths after
  prefix stripping, and sampled content hashes.
- The record is `dedupe.json`'s shape: `pair`, `a`, `b`,
  `a_archives`, `b_archives`, `verdict`, `evidence`
  (`a_files`, `b_files`, `a_bytes`, `b_bytes`,
  `common_paths`, `a_prefix_stripped`, `b_prefix_stripped`,
  `a_only_paths`, `b_only_paths`, `sample`).
- Verdicts rest on the strongest differing evidence:
  layout differences alone prove nothing (the Hypnotic
  Eyes pair shares 0 raw paths because one copy nests and
  the other is flat; it is DISTINCT on archive size and
  tree counts). A sampled-identical pair with extra
  wrapper files is DISTINCT trees / IDENTICAL game
  content, stated as such (the Magic Coin pair: 942
  shared paths, 50-file sample all identical, +2 files =
  the kept archive and its readme). An `INCONCLUSIVE`
  for a missing side is checked for a stale-path artefact
  before it stands (two 2026-11-02 pairs resolved to
  IDENTICAL single copies on re-check).
- IDENTIFY ONLY. An intake pass deletes nothing; any
  dedupe action is a separate Owner call.

## 5. Census — two layers, engine table is the spine

- Script census, `census.json`'s shape, per title: file
  and byte counts plus the engine fingerprint — `rpa`,
  `xp3`, `pak`, `assets`, `moc3`, `rpy` / `rpyc` counts,
  `dll_in_managed`, `exe_names`, `unity_version`,
  `engine`, `unity_backend`, and
  `unity_mono_complete_roots`, with the supporting fields
  (`json`, `rpgmv`, `ggm`, `gameassembly`, `renpy_dir`,
  `www_dir`, `managed_dirs`) that justify the call.
  Read it as: Ren'Py `.rpa` / `.rpy` + `renpy_dir`;
  KiriKiri `.xp3`; Unreal `.pak`; Unity `.assets` /
  `.moc3` (Live2D) / Managed DLLs; RPG Maker by
  `www_dir` + `rpgmv` markers.
- Unity backend is stated, never assumed: Mono (version
  read from the build, `Managed/` present) or IL2CPP
  (`gameassembly` present, no complete Mono root).
- Fathom census is the second layer: the
  local-fathom-game-extract skill governs that call.
  This skill hands fathom a censused, hashed tree; it
  does not restate fathom's extraction gates.
- **Creation-facing census (the hand-off layer).** When an
  intake is commissioned to inform character or level
  creation, the report also names, per title, the evidence a
  creation lane will need — each field labelled **measured**
  (present in the census), **derived** (computed from it, with
  the method named), or **not present** (a named gap, never
  silently absent): the medium class (3D / Live2D-class /
  2D / 2.5D / pixel art); candidate part inventories
  (meshes, drawables, layers, sprite regions); pivot, seam,
  and draw-order evidence where the format carries it;
  palette and material anchors; proportion and scale
  references; and, for levels, layout evidence (room/tile
  structure, collision, entrances, spawns, camera bounds)
  where the tree carries it. Intake names this evidence; it
  does not manufacture it — a field the census cannot support
  is queued as an extraction gap for the fathom lane, not
  filled by inspection of the art.
- The engine table built from this census is the
  deliverable's spine — every other section of the
  report hangs off it.

## 6. Version pairs and the pilot pick

- Version pairs are first-class. When two versions of a
  title exist (proven: Hypnosis Card 1+2, Hypnotic Eyes
  x2, Gyaru-chan x2), flag the pair for mechanics DIFFING
  — dialogue / scene / data diff between versions. The
  diff is a study product, queued explicitly in the
  report; it is never an intake side-effect.
- A follow-on extraction pilot is picked mechanically:
  the smallest title that is COMPLETE for its engine
  class. For Unity Mono, complete means `.exe` + `_Data`
  + `Managed/` all present — exactly the titles with a
  non-empty `unity_mono_complete_roots`. Report the pick
  and the runner-up with their numbers. (On the
  2026-11-02 census that rule yields Milk_Factory, 155
  files, runner-up Just_Do_It_Gyaru_Chan, 161 files.)
- The intake pass never starts the pilot.

## 7. The report and what intake feeds

- One report per pass: `INTAKE-REPORT.md` in the programme directory,
  carrying the census and engine table (§5), the dedupe verdicts (§4),
  the pilot pick (§6), and the queued list — volume overflow (§2),
  version-diff pairs (§6), FAILED sets awaiting an Owner re-download
  (§1), each named, none buried.
- Incorporation surface: fathom's game-extract lane is configured over
  this tree — its proof `fathom.toml` names the RE tree in `target_roots`
  and the Unity Mono intake batch is its G5 test corpus — so the report's
  Mono-complete list and pilot pick are its extraction queue, and its
  version-pair list is the mechanics-diff queue. Intake is done when
  those queues are named from census evidence, not when anything has
  been extracted by fathom, diffed, or deleted.
- Print-format meshes: an `.stl` / `.3mf` surfacing in an archive or a
  sweep gets a repairability verdict from **local-mesh-trial-repair-qa**
  (trial-repair census, original untouched) before any print/use
  decision is recorded for it. The verdict is geometry-only — RE-tree
  assets remain reference-only under the BASEDKICK rule whatever it
  says.
- Census integrity: filenames are data — enumeration is NUL-delimited
  only, a filename never passes through an unquoted shell expansion,
  and where an intake count is a gate figure it is reportable only
  after two mechanically independent enumerations agree (the
  local-census-reconcile driver or equivalent). A surprising count is
  a harness defect until reconciliation proves otherwise.
