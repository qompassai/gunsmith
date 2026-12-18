# Tiger Style Godot — full guide

Version basis: **Godot 4.7.2.stable**: Arch package `godot 4.7.2-2`,
binary `/usr/bin/godot` (182,015,704 bytes), confirmed by run
2026-11-02: `--version` prints `4.7.2.stable.arch_linux.ed1daf0bf`
and exits 0; a headless census printed
`Engine.get_version_info()["string"]` as `4.7.2-stable (arch_linux)`.
Every section rests on that version unless it names another source.
Machine-state claims are as of 2026-11-02 — recheck before use.

`../SKILL.md` is the operational core; when it and this guide
disagree, this guide wins. Detail lives in "Detail Files" below.

## Evidence legend

Same legend in every file of this package, strongest evidence first:

- **B**: in the full `godot --help` capture from `/usr/bin/godot`
  4.7.2.stable on 2026-11-02 (129 lines, 95 unique long flags).
- **R**: run-verified 2026-11-02 by a bounded headless probe on a
  scratch copy of a project, under `timeout`.
- **S**: statically verified 2026-11-02 by reading an installed,
  generated, or staged estate file, named at each use. Nothing run.
- **D**: stated in official Godot documentation or a staged estate
  source named at use. Not confirmed by **B**, **R**, or **S**.
- **U**: UNVERIFIED. No source settles it. A **U** claim never carries
  load in a pipeline without a probe run first.

**Execution status.** The **R** probes were small and bounded (one
scratch project, a few SceneTree scripts, one PNG/WAV fixture, one
export preset): they settle CLI behaviour, exit codes, import/pack
routes, and code-level animation/blend/skeleton primitives — not
editor/GUI behaviour, runnable exports, XR, or rendering quality
(**D**/**U**).

## Agent use

Agent Godot work is a terminal command or a small headless GDScript
program. Agents never click in the editor.

**Broker reality (checked 2026-11-02).** No custom Godot connector
exists (only `custom.blender`/`custom.unity` are named) and no MCP
server or estate broker fronts Godot; none is proposed here.
**Seahawk** fronts Unreal 5.8's MCP only; its `gui.observe` /
`gui.ground` / `gui.act_verified` tools have no Godot target.
**Tackle (IDEA-0003)** is Unity backend first, Godot later; until its
Godot backend lands and is gated, use the routes here (a backend
changes transport, not contracts). The editor's `--lsp-port`/
`--dap-port` (**B**) are the Owner's diver tooling, not an agent API;
live-session behaviour is **U**.

**Run record.** Godot has no op log, so every agent run appends one
record to the task report: `argv`, `converter` (name/version when
one ran), `exit_code` (124 when `timeout` killed it),
`godot_version` (parsed from this session's `--version`, never
assumed), `inputs`/`outputs` (path, SHA-256, output shape),
`project` (absolute `--path`), `sentinel` (`OK <job>` or `absent`),
`stderr_excerpt` (first 2 KiB), `timeout_s`. Success requires all
of: exit 0, sentinel present for script runs, no `SCRIPT ERROR` or
`ERROR:` on stderr, every promised output present with promised
shape. The stderr clause is load-bearing: a runtime error in a
SceneTree `_init()` prints `SCRIPT ERROR` and **hangs** (**R**), so
a deadline kill can mask a failed run.

**Route preference:** (1) CLI-NATIVE flags; (2) SCRIPTABLE-HEADLESS
GDScript (`--headless --script`, resource/object API, not editor
state); (3) GUI-ONLY work to the Owner, named plainly, never clicked
through. Owner-authorized GUI work covers that task only and is
still verified headlessly; screenshots are not the record. Full
census: `godot-census.md`.

## CLI headlines

Classes: **CLI-NATIVE** (flags do the whole job), **GUI-ONLY** (no
terminal route — an honest negative), **SCRIPTABLE-HEADLESS** (needs
a GDScript script). Per-operation classes and evidence:
`godot-census.md`. Flag spellings: `godot-cli.md`. Verified API
members: `godot-gdscript-api.md`.

- Parse errors and export failures exit 1; script `quit(n)`
  propagates `n` exactly; runtime errors in a SceneTree `_init()`
  hang until the deadline; headless `--write-movie` crashes on this
  build (**R**).
- GUI-ONLY: animation authoring by hand, editor sessions, project
  manager, profiling/GPU debug views, visual/screenshot verification
  (headless rendering is the dummy driver — no image), XR face
  tracking (no runtime/device on primo), movie capture on this build.
- Verified routes include `--import` (PNG → `.ctex`, WAV →
  `.sample`, `.import` sidecars), `--check-only` (0/1),
  `--export-pack` (no templates; runs via `--main-pack`),
  `--doctool` (6.8 MB; nonexistent target exits 1),
  `--dump-extension-api` (6,965,061 bytes, 1,036 classes), headless
  smoke runs, and code construction of scenes/animation/blend
  shapes/skeletons.
- `--convert-3to4` rewrites a project **in place** (**B**): copies
  only; `--validate-conversion-3to4` reports only.
- Runnable exports need export templates, absent on primo as of
  2026-11-02: the verified behaviour is the exit-1 template error.

## Diver surface

Read from live `~/.config/nvim/` on 2026-11-02, read-only (**S**).
Nothing here edits diver.

- **DAP:** `lua/dap/godot.lua` connects to the editor's debug adapter
  over TCP, `DEFAULT_DAP_PORT = 6006`, matching
  `network/debug_adapter/remote_port`.
- **LSP:** `lsp/gdscript_ls.lua` — the editor's built-in language
  server on port 6005.
- **Formatter/linter gates are absent:** `gdformat`
  (`lua/formatters/gdformat.lua`) and `gdlint`
  (`lua/linters/gdlint.lua`, `lua/linters/gdscript-linter.lua`) are
  catalogued but neither binary was installed on primo (**S**;
  absent until the godot-gdscript-toolkit is installed). The
  available gate is the engine's own
  `godot --headless --check-only --script` (**R**) — the floor, with
  LSP diagnostics added when an editor with the LSP port is running.

## Facial and rigging

Full detail: `godot-facial-rigging.md` (folds in Leg 0's
FACIAL-RIGGING.md; Godot was not a Leg 0 engine). **Prima avatar rig
v2 is not an approved reference** (Owner, 2026-11-02, "still
wrong"); never cite it.

- **ARKit-52 is an estate naming convention, not a feature:** no
  facial framework or channel standard; `eyeBlinkLeft`,
  `eyeLookDownLeft`, `jawOpen`, `ARKit` occur zero times in the API
  dump (**S**, 1,036 classes). Blend shapes are free-form
  `StringName`s on `ArrayMesh`; author names exactly and lint the
  mesh (all expected, no extras) via `get_blend_shape_count` /
  `get_blend_shape_name` (**R**). No remapping layer — a typo is a
  silent no-op without the lint.
- **Blink** = weight 0 → 1 → 0, fully closed hold. Verified routes:
  TYPE_VALUE track on `blend_shapes/<name>` via
  `AnimationPlayer.advance()` (= 1.0, **R**),
  `blend_shape_track_interpolate` (= 1.0, **R**), direct
  `set_blend_shape_value` by index (**R**). TYPE_BLEND_SHAPE through
  a player failed code-built probes (mixer name resolution, three
  variants) — **U** editor-authored. Timing discipline from
  FACIAL-RIGGING.md.
- **Bones code-buildable** (`add_bone`/`set_bone_parent`, **R**);
  jaw/eye/lid bones ordinary; `BoneAttachment3D` (**R**) is the
  eye-anchored lid. `SkeletonIK3D`/`SkeletonModifier3D`/
  `SpringBoneSimulator3D` exist (**R**), evaluation **U** — probe
  before depending on them.
- **Eye layering has no structural guarantee** (2D draw/z; 3D mesh/
  transparency): tuning unless FACIAL-RIGGING.md's structural forms
  are built. Gates run on real renders, never dummy; lid
  under-travel = visible iris at blink 1 must be 0.
- **Gaze is −Z** (`Transform3D.looking_at` `(0,0,2)`→origin gives
  `basis.z = (0,0,1)`, **R**; `Node3D.look_at` **D**). Iris-in-socket
  has no first-party feature (**D** pattern, **U** feature).
- **Morphs:** one blend array per name per surface, engine-enforced
  (**R**); `NORMALIZED` (**R**) vs `RELATIVE` (**D**) is a mesh
  property converters must carry; values per-instance by index,
  mirrored by `blend_shapes/<name>` (**R**); out-of-range **U**.

## Owner use

Plain language and seven bounded first commands with checks:
`godot-owner-use.md`. Mechanism in brief: a project is a folder
marked by `project.godot`, a `ConfigFile`-shaped text file (**R**);
headless selects dummy display/audio drivers (**B/R**) — safe on a
workstation in use, never visual evidence. A `SceneTree`/`MainLoop`
GDScript runs via `--script` and `quit(n)` is the exit code exactly
(**R**: 0, 3, 7). Syntax errors exit 1 before anything runs; a
runtime `_init()` error prints `SCRIPT ERROR` and idles — run under
`timeout`, deadline = failure. Import is separate: sources convert
to `.godot/imported/` with a `.import` file beside each source
(**R**); a zero-byte source imports as an error. A data pack
(`.pck`) needs no downloads and works on primo (**R**); runnable
exports need export templates, absent on primo as of 2026-11-02
(**S/R**) — installing them is the Owner's call. On failure: stderr
first, then deadline (124 = hang), then the evidence legend.

## RE alignment

Full detail: `godot-re-alignment.md`. Studying other people's Godot
games is look-only, never run; a `.pck` census is measurement, and
nothing studied becomes ours.

- **Static only.** A `.pck` is `GDPC` magic + u32 format version (4
  here, **R**); listing/extracting/hashing/parsing it are static byte
  operations. `--main-pack` execution is for estate projects only,
  never a studied pack, scene, or script (scenes carry scripts, and
  scripts are code; studied GDScript ships as `.gdc` / zstd token
  streams). Extracted assets are untrusted — copies out of
  `~/.local/share/ntranch-game-re/<slug>/`, never originals.
  Study records carry slug, STUDY.md section, `content_label: nsfw`,
  and origin at birth; attribution names the studio only.
- **Pilot MODIFICATION_APP:** fathom's `inspect_godot_pck` verified
  18,828/18,828 entries MD5 — full, importer-grade. **D-459: build
  the Godot importer**, oracle = reproduce the §G5 paper map (clock,
  schedules, 39-node path graph, save shape) as Torogao records;
  §G5's "attempt-count conditions" were not found (6/7 agreed).
  Named gap: a `.gdc` token/string extractor beside fathom.
- **Torogao adopts capability, never formats** (D-457): Godot scene/
  runtime/pack formats never become Torogao's; capability crosses via
  unified-map §3 intake, and the importer consumes fathom's census
  and the study — never source assets, scripts, or dialogue. Seams:
  atelier audio, fathom measurement, lumen textures/meshes/rigs.
- **D-505** graphics-enhancement convention must be stated wherever
  asset pipelines are described, but its text was not staged, so its
  content is **U** — record the obligation (converters, lumen seam),
  do not invent it.

## Tiger Style treatment

Priority order, always: **Safety > Performance > Developer
Experience.**

### Bounds

Estate policy, not Godot limits. Every run carries named limits with
units. Alphabetical:

| Name | Value | Reason |
| ---- | ----- | ------ |
| `CHECK_TIMEOUT_S` | 30 s | CPU-only; longer = wrong |
| `EXPORT_TIMEOUT_S` | 300 s | Import + pack; longer needs named reason |
| `IMPORT_TIMEOUT_S` | 120 s | Big projects justify their number |
| `PACK_FILES_MAX` | 4096 files | Named file list; no unbounded walks |
| `PROBE_STDOUT_BYTES_MAX` | 4 KiB | `--version` is one line |
| `PROBE_TIMEOUT_S` | 10 s | Prior-family bound for `--version`-class calls |
| `RUN_STDERR_BYTES_MAX` | 64 KiB | Captured whole, truncated to 2 KiB for the record |
| `RUN_STDOUT_BYTES_MAX` | 1 MiB | Larger censuses go to a file |
| `SCRIPT_TIMEOUT_S` | 30 s | Bounded transforms; exists for the runtime-error hang (**R**) |
| `UID_SIDECAR_REVIEW` | every new `.gd.uid` | Reviewed, committed deliberately |

### Contracts

Answered before every run: **bounds** above, always with a `timeout`
wrapper (Godot will not reliably kill itself, **R**); **failure** =
non-zero exit, missing sentinel, `SCRIPT ERROR`/`ERROR:` on stderr,
missing/misshapen output, or timeout — reported with the run record,
partial outputs deleted or quarantined; **inputs accepted** =
absolute `--path` containing `project.godot`, existing `res://`
scripts, `export_presets.cfg` before any export flag; **inputs
rejected** = relative paths, nonexistent `--script` (exit 1, **R** —
reject before the run), output equal to any input, studied
pack/scene/script as a run input; **cleanup** = runner removes its
scratch copies, a working project's `.godot/` is never
pipeline-deleted; **trust boundary** = every project is code
(including GDExtensions) — untrusted projects are censused
statically, never opened.

### Converters

Code-first: the code form is canonical, Godot's forms derived. Every
conversion is a **named, versioned converter**; its version bumps
whenever argv, normalization, or the pinned Godot version changes.

| Converter | Direction | Fixed route | Normalization before comparison |
| --------- | --------- | ----------- | ------------------------------- |
| `gdcensus@1` | project → census JSON | `--headless --script` census: scenes via `ResourceLoader`, scripts, autoloads, import sidecars | Lines as data in emitted order; sorted keys; `.godot/` excluded (derived state) |
| `gd2pck@1` | project → data pack | `--headless --export-pack <preset> <out>.pck` | Compare extracted **file census** (paths + per-file SHA-256), never pack bytes — byte-stability is **U** |
| `spec2scene@1` | code spec (JSON/RON) → `.tscn` | `--headless --script` builder: `PackedScene.pack`, `ResourceSaver.save` | Parse saved scene, compare node/property record with **`unique_id` stripped** (random per save, **R**); then load, instantiate, compare live tree |
| `spec2cfg@1` | code spec → `project.godot` / ConfigFile text | `ConfigFile.set_value` in spec order, `ConfigFile.save` | Byte comparison: same values **in same order** saved byte-identical (**R**); insertion order is part of the spec |

**Deterministic IDs** (**R**): script/resource UIDs (`uid://…` in
`.gd.uid` sidecars and `.import` files) are assigned once at first
scan, then stable — usable as IDs only after the first import is
reviewed and sidecars committed. Node `unique_id` values in text
scenes are random per save: never an ID, strip before hashing always.
Converter output IDs are content addresses (SHA-256 over the
normalized record).

**Pinning.** Each converter version pins Godot `4.7.2`. On a pacman
upgrade, goldens are regenerated **and reviewed** and the converter
version bumps; a silent pass across an upgrade is not trusted (the
95-flag `--help` shows how much surface moves between versions).

**Golden tests** are half validation, half adversarial, run on
scratch copies under the bounds above; the 2026-11-02 probes
exercised most asserted behaviours, and cases not yet run as a
packaged suite are marked designed-not-run, never silently claimed.
The twelve cases and fixture spec: `godot-golden-tests.md`.

### Isolation

No per-run HOME isolation story: runs write into the project's
`.godot/` and the user editor settings (`~/.config/godot/`, holding
per-version `editor_settings-4.7.tres`, **S**). Rules are about
*which project* a run touches: pipelines run on **scratch copies**
(never `--path` at a live tree; the copy is the output); editor
settings are the Owner's — automation never passes bare `--editor`,
`--project-manager`, or `--import` against a project being edited;
`.godot/` is regenerable but deleting it forces a full reimport on
the Owner's next open, so runners clean only their own scratch trees.

### No hidden behaviour

- **First scan writes files.** Any editor-shaped pass (`--import`,
  export, `--script` in a fresh checkout) creates `.godot/`,
  `uid_cache.bin`, and per-script `.gd.uid` sidecars (**R**). A
  "read-only look" is never read-only; take the copy first.
- **Exports compile scripts:** packs store `.gdc` bytecode, not `.gd`
  source (**R**). A pack is not a source artifact, cannot be diffed.
- **Import names are hashes:** `<file>-<32 hex>.<ext>` in
  `.godot/imported/` (**R**); what the hex hashes is **U**. Refer to
  artifacts through their `.import` files, never reconstruct names.
- **Sentinels over silence:** every tool script prints `OK <job>`
  last before `quit(0)`; any other ending — including clean-looking
  exit after `SCRIPT ERROR` — is failure.
- **`--write-movie` is not a capture route:** crashes headless on
  this build (**R**); no pipeline may list it as a step.

### Tool-script contract (headless GDScript)

Language style is the `tiger-style-gdscript` skill's territory; this
is the run contract on top. Alphabetical:

1. **Bounded work:** named maxima on loops; walk only a counted tree.
2. **Deterministic output:** sorted/spec order (`ConfigFile`/scene
   saves preserve build order, **R**); normalize `unique_id` at
   comparison, never "seed it away".
3. **Every path quits:** `quit(code)` on success and handled failure.
   An `_init()` error idles the process (**R**) — prefer staged
   `MainLoop._process` (return `true` to quit) or a validating
   `_init` that `quit(1)`s itself.
4. **Failure is a code and a line:** `printerr` `FAIL <reason>`, quit
   non-zero yourself; never rely on an engine error to exit.
5. **Inputs through argv, validated:** `OS.get_cmdline_user_args()`
   (**B**), count/shape checked at the top; missing = `FAIL`, exit 1.
6. **No editor state:** `Engine.is_editor_hint() == false` (**R**);
   `EditorScript`/`@tool` routes are Owner-supervised, **U** as
   automation.
7. **Output paths are parameters,** never inside the project read,
   checked different from every input.
8. **Static typing exact:** 4.7 return types are exact (census
   `PackedStringArray` lesson, **R**); mismatch = runtime error +
   hang. Gate with `--check-only` first.
9. **Success sentinel:** last print before `quit(0)` is `OK <job>`.

## UNVERIFIED register

Also marked **U** at point of use; probe-settled items were removed
and marked **R** at use. Unverified: TYPE_BLEND_SHAPE track via
`AnimationPlayer` in an editor-authored scene (code-built probes
failed at mixer name resolution; editor route untested, not
condemned); `AnimationTree`/state-machine playback headless;
`--export-debug`, `--export-patch`,
`--install-android-build-template`, and any successful runnable
export; `--lsp-port`/`--dap-port` live sessions;
`--validate-conversion-3to4`, `--validate-extension-api`;
`--write-movie` under a real display driver; C#/.NET in the primo
binary; exit code of a runtime error in a running scene (`_ready()`;
the `_init` hang is **R**); imported-artifact 32-hex hash input;
out-of-range blend-shape values and skinned-morph order; `.pck`
byte-stability across identical exports; `SkeletonIK3D` solving,
`SpringBoneSimulator3D`, `XRFaceTracker`/`XRFaceModifier3D`
behaviour; the 18-class gap between runtime class list (1,054, **R**)
and extension API dump (1,036, **S**).

## Detail Files

Open with `muse.read`; paths are relative to this directory.

- `godot-census.md` — full operation census: every operation class
  as CLI-NATIVE / SCRIPTABLE-HEADLESS / GUI-ONLY with terminal route
  and evidence. Open when classifying a job.
- `godot-cli.md` — flag table: exact spellings, order notes,
  per-flag evidence, exit-code and output contract. Open before
  composing any Godot argv.
- `godot-facial-rigging.md` — ARKit-52 mapping, blink construction,
  bone facial rigs, eye/eyelid mechanics, gaze, morph channels in
  full. Open when building or linting faces, eyes, or rigs.
- `godot-gdscript-api.md` — verified headless API surface
  (animation, blend shapes, skeletons, packs, project files). Open
  when writing a tool script against engine APIs.
- `godot-golden-tests.md` — the twelve golden cases (6 adversarial,
  6 validation) and fixture spec. Open when building or running the
  converter suite.
- `godot-owner-use.md` — plain-language mechanism and the seven
  first commands with checks. Open when teaching or handing the
  Owner a first Godot session.
- `godot-re-alignment.md` — static-RE rules, MODIFICATION_APP
  pilot, D-459/D-505, Torogao crossings and seams. Open for any
  studied-Godot-game work.
