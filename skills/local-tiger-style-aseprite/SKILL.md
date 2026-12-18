---
name: local-tiger-style-aseprite
description: "Drive Aseprite from the CLI and Lua in the Owner's Tiger Style: headless batch exports, sprite-sheet pipelines, and scripted pixel work with explicit contracts, isolated runs, named deterministic converters, version guards, static-only RE rules, and a documented LibreSprite divergence table. Use when working with .aseprite files, sprite sheets, frame exports, palettes, studied-game sprite assets, or the diver games/aseprite module. See references/TIGER_STYLE_ASEPRITE.md for the full guide and references/aseprite-cli.md and references/aseprite-scripting-api.md for the flag and API tables."
license: Apache-2.0
compatibility: >
  Requires Aseprite 1.3.18.6 (reference build, /usr/bin/aseprite) driven headless in batch mode (-b) from the CLI and Lua scripts; usable by any coding agent that can invoke the CLI and run Lua under the batch contract in this skill.
metadata:
    language: lua (Aseprite scripting)
    lsp: none catalogued for Aseprite Lua in this skill
    formatter: none catalogued
    dap: none catalogued
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Aseprite

> **Prerequisite:** `local-tiger-style-lua` (sibling skill at `../local-tiger-style-lua/SKILL.md`) — apply it
> first to every Lua script this skill produces or reviews, including Lua
> embedded in generated Aseprite scripts.

## Purpose

Automate Aseprite the way its docs describe it. Use the CLI for exports and
introspection and Lua scripts for pixel-level work, always in batch mode
for headless pipelines. Safety order, always: **Safety > Performance >
Developer Experience.**

Version basis: **Aseprite 1.3.18.6** (`aseprite 1.3.18.6-1`,
`/usr/bin/aseprite`, prints `1.3.18.6-dev`), scripting API level 41.
Every claim carries an evidence mark. **B** means binary `--help` capture
(2026-10-15, re-verified by run on 2026-11-02). **S** means static read of
an installed file (2026-11-02). **D** means official docs. **U** means
UNVERIFIED. Where a run on 2026-11-02 settled a claim, the text says
"run-verified 2026-11-02" (see `VERIFY-aseprite.md` in the
engine-tiger-guides workdir for the per-item record). The legend is
defined in `references/aseprite-cli.md`. The full reasoning is in
[references/TIGER_STYLE_ASEPRITE.md](references/TIGER_STYLE_ASEPRITE.md).
The verified tables are in `references/aseprite-cli.md` and
`references/aseprite-scripting-api.md`. This file is the operational core.
When it and the full guide disagree, the full guide wins.

Official sources (alphabetical):
- API changes (version guards): <https://aseprite.com/api/Changes>
- API index: <https://www.aseprite.org/api/>
- CLI: <https://www.aseprite.org/docs/cli/>
- LibreSprite releases: <https://github.com/LibreSprite/LibreSprite/releases/tag/v1.3>
- LibreSprite scripting API: <https://github.com/libresprite/libresprite/blob/v1.3/SCRIPTING.md> (v1.3 tag; the divergence table was re-verified against it on 2026-10-15)
- Scripting overview: <https://www.aseprite.org/docs/scripting/>

## Workflow

These steps are sequential, so they are not alphabetical.

1. Detect the binary and probe it. Never assume `aseprite` is installed,
   on PATH, or the right version.
2. Classify the job with the CLI census (full guide). If the job is
   GUI-ONLY, hand it to the Owner. Agents never click through it.
3. Prefer direct CLI flags when they cover the job (`--save-as`,
   `--sheet`, `--tag`, `--split-layers`, `--scale`). Reach for `--script`
   only when pixel-level logic is required.
4. Run everything in batch mode (`-b`) under an isolated `HOME` /
   `XDG_CONFIG_HOME`. Guard every script with the batch contract below.
5. Write generated Lua to a temp file and invoke it with an argv array.
   Enforce a bounded timeout. Check the exit code **and** the `OK <path>`
   sentinel. Clean up the temp file and the isolation directory.
6. Version-guard every API feature younger than the minimum supported
   Aseprite with `app.apiVersion`. Never use a deprecated alias.
7. Treat LibreSprite as a different product. Consult the divergence table
   in `references/aseprite-scripting-api.md` before running any
   Aseprite-1.3 script or flag against it.
8. Append the run record (full guide → Agent use) to the task report.

## Operating Rules

Subsections are alphabetical.

### Agent route

- **Do not build a socket bridge.** A Lua `WebSocket` bridge that lets
  outside tools drive the editor is an unauthenticated localhost bridge,
  which is a rejected estate pattern.
- **GUI-ONLY work is handed to the Owner by name.** If the Owner
  explicitly authorizes GUI driving for a task, verify the result
  headlessly (`-b` export plus comparison). Screenshots are not the
  record.
- **No broker exists for Aseprite.** Seahawk fronts Unreal only, tackle
  (IDEA-0003) targets Unity and then Godot, and no Aseprite connector or
  MCP server exists. Agents use the deterministic CLI/Lua routes only.

### Binary detection and probing

- **If no binary is found, stop and say so.** Do not download Aseprite
  silently. A download needs explicit approval and a checksum/signature
  note.
- **Parse the version from stdout** and compare with `Version` semantics.
  Require Aseprite ≥ 1.3 for any feature listed as v1.3+ in the
  references, and LibreSprite ≥ 1.1 only for the LibreSprite-safe subset.
- **Probe with an argv array**, never a shell string:
  `{ bin, '--version' }`. Bound stdout (4 KiB) and time (10 s).
- **Search order:** `ASEPRITE_BIN`, then `NVIM_ASEPRITE_BIN` (diver
  convention), then executable candidates on PATH (`aseprite`,
  `Aseprite`). Record which one won and report it.

### CLI invocation contract

- **Absolute paths only.** Reject any path beginning with `-`. Aseprite
  does **not** honour `--` as an end-of-options marker (run-verified
  2026-11-02: it is treated as a filename), so never rely on it.
- **Always an argv array** (one element per argument), never an
  interpolated shell string. Paths with spaces stay single elements.
- **Always `-b` (batch) for automation.** GUI launches need explicit
  approval. `--shell`, `--preview`, and `--noinapp` are banned in
  pipelines.
- **Bound every run.** Set an explicit timeout (default 120 s for
  exports; longer only with a named reason) and bounded stdout/stderr
  capture (1 MiB / 64 KiB).
- **Don't pass unverified flags.** The verified flag table is in
  `references/aseprite-cli.md`. Notably, `--split-grid` and
  `--export-tileset` require v1.3-beta21+. Fractional `--scale` factors
  work (run-verified 2026-11-02: on an 8×8 sprite, `0.5` → 4×4,
  `1.5` → 12×12, `2` → 16×16), even though the docs show integer
  examples only.
- **Exit-code contract:** `0` is necessary, not sufficient. A failure is
  any of: a non-zero exit, exit `124` from `timeout`, Lua error text on
  stderr, a missing `OK <path>` sentinel on a script run, or a missing
  expected output. Partial outputs from a failed run are deleted or
  quarantined.
- **Know which flags overwrite.** `--sheet` **overwrites** its output
  file. `--data ""` prints sheet JSON to stdout.
  `--save-as frame001.png` writes a numbered PNG sequence.
- **Option order matters.** Selection/export options apply to the next
  sprite opened on the command line, so place them **before** the
  `.aseprite` file: `--all-layers`, `--frame-range`, `--ignore-layer`,
  `--layer`, `--split-layers`, `--split-slices`, `--split-tags`, `--tag`.
  `--script-param name=value` goes before `--script script.lua`.
  `--scale` affects sprites opened **before** the option.
- **Temp-file hygiene.** Generated scripts go to a temp file with a
  distinctive suffix (e.g. `_diver_bgremove.lua`). They are removed after
  the run, whether it succeeds or fails.

### Converters and golden tests

- **Compare decoded pixels, not file bytes.** Decoded comparison is the
  gate. Byte-stability is supporting evidence only: frames PNG, sheet
  PNG + JSON, and `.aseprite` output were byte-equal across two identical
  runs on 2026-11-02 (run-verified, pinned version; no upstream promise
  covers other versions). Sheet JSON is compared parsed, with sorted
  keys and the version/path fields (`meta.version`, `meta.image`)
  dropped.
- **Every conversion is a named, versioned converter.** The set is
  `ase-census@1`, `ase2frames@1`, `ase2sheet@1`, and `spec2ase@1`, plus
  the QA converters `frame_diff@1`, `onion_composite@1`, `qa_sweep@1`,
  and `ramp_walk@1` (landed in the deployed converter home 2026-11-26;
  golden suite `bin/suite_qa.py`, 31/31 PASS on landing).
  Bump the version whenever the argv, the normalization, or the pinned
  Aseprite version changes. On an Aseprite upgrade, regenerate the
  goldens and review them.
- **Golden suites are half validation, half adversarial.** The case list
  is in the full guide. The fixture is generated from a checked-in spec
  by `spec2ase@1`, never hand-made.
- **Pinned IDs.** Output IDs are content addresses: SHA-256 over width,
  height, frame index, and decoded RGBA. Never use Aseprite layer `uuid`s,
  mtimes, or temp paths.
- **`frame_diff@1`** diffs two composited frames (pair mode: two frames
  of one sprite, or one frame each of two sprites; range mode:
  consecutive pairs). Compositing is Aseprite's own renderer
  (`Image:drawSprite`) — the same pixels `ase2frames@1` exports. The
  hand-ordered JSON report carries, per pair, `changed`, `total`,
  `ratio` (exact string form), `identical`, and `bbox` (or null).
  Dimension mismatches and out-of-range frames are named errors; no
  report is written on failure.
- **`onion_composite@1`** renders a motion arc to one PNG: previous
  frames ghosted pure red, next frames pure blue (source RGB discarded,
  alpha scaled `(a·opacity)//255`), painted farthest-first with the
  current frame full on top, under one fixed integer alpha-over formula
  stated in the script header. Ghost counts are "up to" the requested
  count (arc ends contribute fewer), bounded at 16.
- **`qa_sweep@1`** audits sprites against a project conventions file.
  Checks run in the fixed order **canvas, colors, grid, padding** over
  the union of all composited frames. The runner orchestrates single
  files and folders: a file that cannot be audited at all is a FAIL row
  carrying the named error — never a skip, and never fatal to the sweep.
  Exit 0 is all-pass; exit 1 is any-fail.
- **`qa_sweep@1` conventions format v1:**
  `{"version":1, "canvas":{"width":W,"height":H},
  "grid":{"width":GW,"height":GH}, "palette_cap":N,
  "padding":{"min":A,"max":B}}` — all keys required. Canvas is an exact
  size; grid requires the content bounding box's x, y, width, and height
  each divisible; `palette_cap` bounds the distinct opaque colours
  across all frames; padding bounds the per-side transparent padding. A
  sprite with no content fails grid and padding with the detail
  `no content` while canvas and colors still evaluate.
- **`ramp_walk@1`** shifts every pixel one or more steps along a
  hand-ordered palette ramp. RGB sprites walk by exact palette-colour
  membership (alpha > 0; the first ramp position wins on duplicate
  colours); INDEXED sprites walk by palette index; other colour modes
  fail `unsupported-color-mode`. Positions clamp per pixel at the ramp
  ends, but a delta whose magnitude exceeds the ramp span is a named
  `delta-out-of-range` error. Output goes to a new path only
  (`saveCopyAs`); output equal to input is refused.
- **Runner input gate for scripted converters.** A converter taking a
  `.aseprite` input routes through the runner's gate first: the file
  must exist, be at least 128 bytes (the fixed header), and carry the
  magic bytes at offset 4, else a named error before any exec.
  Zero-byte and header-truncated inputs fail closed this way; longer
  truncations remain in the binary's known leniency class (see
  `adv-corrupt-input` in the full guide).
- **`Image:saveAs` requires the `palette` argument** on the pinned
  binary (1.3.18.6-dev, probe-verified 2026-11-26). Scripts that save
  images pass the sprite's palette explicitly.

### Diver wiring (games/aseprite)

Read from the live tree on 2026-11-02, read-only. Proposals go to Pax's
lane.

- **Binary lookup:** `ASEPRITE_BIN`, `NVIM_ASEPRITE_BIN`, then PATH
  candidates `aseprite`, `Aseprite` (`util.find_binary()`).
- **Default config:** 128 px frames, background-key options, palette size
  64, auto-open behaviour, and `scale_via_cli = true`. Diver's Aseprite
  import path passes a **fractional** `--scale` (`%.3f`). That behaviour
  is run-verified 2026-11-02 (see the CLI invocation contract above), so
  the default rests on verified behaviour.
- **Established export argv shapes:** `-b <sprite> --sheet <png> --data
  <json> --format json-array`, with
  `--sheet-type packed|rows|columns|horizontal|vertical` for the preset
  action. `--save-as` handles PNG sequences and GIF. It does **not**
  handle `.gpl` palette output: run-verified 2026-11-02, `--save-as
  <out>.gpl` writes nothing, prints `Aseprite can't save … file ("gpl")`,
  and still exits 0. The working `.gpl` route is Lua `Palette:saveAs`
  inside a `-b --script` run (run-verified 2026-11-02).
- **Gaps still open:** headless actions run under the Owner's real
  `HOME` with no isolation, the runner checks only the exit code and never
  the sentinel, and the sentinel is not `OK <path>`.
- **Import pipeline.** It generates a background-keying Lua script run as
  `{ bin, '-b', input, '--script', script_path, ['--scale', f], '--save-as',
  out }`. The live script asserts on a nil sprite, gates
  `ColorMode.RGB`, uses `app.transaction`, and prints an `OK` line. The
  prior skill's gaps (`app.alert` in batch, no colour-mode check) are
  **fixed**. The limits are three different things: `BATCH_FILES_MAX = 64`
  for batch imports on either path, `INPUT_MEGAPIXELS_MAX = 16`
  (megapixels) on the Aseprite path, and `MAGICK_TIMEOUT_MS = 120000` for
  both paths. Palette quantization is manual on the Aseprite path.

### Isolation

- **Every automated run sets `HOME` and `XDG_CONFIG_HOME`** to a fresh
  throwaway directory. Config resolution is settled by run on
  2026-11-02: `$XDG_CONFIG_HOME/aseprite` when `XDG_CONFIG_HOME` is set,
  else `$HOME/.config/aseprite`. Set both anyway, so the route is pinned.
  Isolation is load-bearing: an extension's `contributes.scripts` script
  executes at startup under `-b` (even for `--version`) when the
  extension is present (run-verified 2026-11-02).
- **The curated config is off limits.** `~/.config/aseprite/aseprite.ini`
  is Owner-curated, and its own header warns that Aseprite may rewrite it.
  Automation never reads it as input and never lets a run touch it.
- **User extensions are executable Lua.** Isolation keeps them out of
  pipelines. Never rely on release-note claims about batch-mode
  preference saving.

### LibreSprite boundary

LibreSprite is **not** API-compatible with Aseprite 1.3 scripts, and it is
not installed on primo (**S**, `command -v libresprite` empty on
2026-11-02). The divergence table in `references/aseprite-scripting-api.md`
was re-verified against LibreSprite v1.3 (October 2026) on 2026-10-15. The
summary below is that table's substance. Its two unverified rows (the
extension mechanism and the CLI flag set) are marked there and are not
presented as current. Alphabetical:

- **Different `app` surface:** `app.activeFrameNumber`/`app.activeImage`/
  `app.activeLayerNumber`/`app.activeSprite` (the names Aseprite
  deprecated), `app.createDialog()` instead of `Dialog()`, and
  `app.version` returns a **string**. There is no documented
  `app.apiVersion`, `app.isUIAvailable`, or `app.params`.
- **Different `Image`:** only `clear(color)`, `getImageData`/
  `putImageData`, `getPixel`/`putPixel`, and `getPNGData`. There is no
  `drawPixel`, `flip`, `pixels()` iterator, `resize`, `saveAs`, or
  `shrinkBounds`.
- **Different `Sprite`:** `commit()`, `layer(n)` (0-indexed from bottom),
  and `saveAs(fileName, asCopy)`. There is no `saveCopyAs` and no
  transactions named as such.
- **No `--script-param`** in its scripting docs. CLI batch/script support
  (`-b`, `--script`) is corroborated by third-party source reading, not
  by official LibreSprite docs. Verify with `libresprite --help` on the
  real binary before relying on it.

When one pipeline must serve both, write a compat shim (feature-detect,
never version-sniff LibreSprite), or keep two scripts. The full divergence
table is in `references/aseprite-scripting-api.md`.

### Lua script contract (batch mode)

Every script run via `-b --script` must satisfy all of these
(alphabetical):

1. **`app.sprite` can be `nil`.** Check it before touching it. When the
   CLI opens the input file (`-b input.aseprite --script s.lua`), that
   sprite becomes active, but never assume it.
2. **Color mode first.** Pixel math with `app.pixelColor.rgbaA/B/G/R`
   assumes RGBA. Read `sprite.colorMode` and compare it against
   `ColorMode.RGB` before interpreting pixels. Indexed images hold palette
   indices, not channel bytes. RGB components are **not** premultiplied by
   alpha.
3. **Deterministic pixel work.** For raw pixels, prefer `Image:pixels()`
   iteration and the clone→modify→`cel.image = img` pattern (the image
   setter is the documented single-undoable-action replacement) over
   `app.useTool`, which depends on thin batch-mode editor state.
4. **Input through `app.params`.** CLI `--script-param name=value` pairs
   arrive as strings in `app.params`. Validate and coerce every param at
   the top of the script, and fail loudly on missing or invalid values.
   The output path must be named and must differ from every input path.
5. **No destructive action without confirmation.** `sprite:close()` does
   not prompt, and `saveAs()` marks the document saved and retargets it.
   Scripts that must not disturb the open document use `saveCopyAs()`.
   In interactive contexts, confirm before overwriting user files. In
   batch pipelines, the explicit output path in the invocation is the
   confirmation, and it is never defaulted to the input path.
6. **No UI, ever.** `app.isUIAvailable` is `false` in batch mode, and
   `Dialog()` returns `nil` there (since v1.2.35). Do not call `Dialog`,
   `app.alert`, or `app.tip`. Report status with `print()` to stdout.
   Report failure with `error()` / `assert()`. `os.exit` is unavailable
   (rule 7), so it is never the failure path. The run ends with the
   success sentinel `print('OK ' .. output)`.
7. **Stdlib limits.** Aseprite embeds Lua 5.3 libraries. `os.exit` and
   `os.tmpname` are unavailable. `io.open` and `os.execute` may raise the
   installed script-access permission dialog (**S**) in interactive use;
   under `-b` there is no dialog and both succeed for `--script` runs
   (run-verified 2026-11-02). Keep their use in batch scripts to the
   minimum the job names.
8. **Transactions for edits.** Wrap document mutations in
   `app.transaction([label], function() ... end)`. It groups undo and
   rolls back the whole change on error. Since v1.3.16, property changes
   outside a transaction do not generate undo steps, so edits that must
   be undoable (or atomic) belong inside one.
9. **Version guards.** Use `app.apiVersion` (a number; `nil` on the very
   first scripting builds) for API features, and `app.version` (a
   `Version` object) for app behaviour. The per-version feature table is
   in `references/aseprite-scripting-api.md`. Never use a deprecated
   alias: `app.activeBrush`, `app.activeCel`, `app.activeFrame`,
   `app.activeImage`, `app.activeLayer`, `app.activeSprite`,
   `app.activeTag`, `app.activeTool`, or `putImage`/`putPixel`/
   `putSprite`.

### RE boundary

- **D-505 is stated wherever asset pipelines are described.** Its text is
  not staged for this guide, so its content is **U** until Pax supplies
  it.
- **Extracted assets are untrusted input.** Open only **copies** taken out
  of `~/.local/share/ntranch-game-re/<slug>/`, in batch, isolated, under a
  timeout, with outputs outside the extraction tree. Identify
  `.ase`/`.aseprite` files by magic (bytes 4–5 = `e0 a5`, **S**) without
  opening them.
- **Static only; nothing is executed.** Never run a studied game. Never
  install or run an Aseprite script or extension that a game ships:
  custom-format extensions run **on file open**. Read them as text only.
- **Studied-game pixels never become estate assets or Torogao records.**
  Census output (frames, tags, durations, layers) is measurement for a
  study and carries provenance and `content_label: nsfw` at birth.
- **Torogao's map names no Aseprite row.** Adoption candidates (atlas
  packing model, frame-timing model) enter only through the map's §3
  intake shape. Aseprite never becomes a Torogao format, runtime, or
  export target.

## Review checklist

Alphabetical:

- [ ] `app.apiVersion` guards on every post-1.3-beta API feature; no
      deprecated aliases.
- [ ] `app.sprite` nil-checked; `colorMode` checked before pixel math.
- [ ] argv arrays everywhere, absolute paths, no leading-dash paths;
      bounded timeout and output; exit code **and** sentinel checked;
      output files verified after exit 0.
- [ ] Binary detected and version probed; the winning path is reported.
- [ ] Converter named and versioned; goldens compared on decoded pixels;
      the suite is half validation, half adversarial.
- [ ] Every CLI flag is in `references/aseprite-cli.md` (or verified in
      the docs for the probed version); no **U** flag carries load.
- [ ] GUI-ONLY work handed to the Owner by name, not clicked by an agent.
- [ ] Isolated `HOME` and `XDG_CONFIG_HOME`; `~/.config/aseprite/aseprite.ini`
      untouched.
- [ ] LibreSprite divergence consulted if the target might be LibreSprite.
- [ ] Mutations inside `app.transaction`; `saveCopyAs` used where the open
      document must be undisturbed.
- [ ] Options ordered correctly (selection filters before the input file;
      `--script-param` before `--script`).
- [ ] RE work static only: copies of extracted assets, no game-shipped
      scripts or extensions, provenance stamped.
- [ ] Run record appended (argv, version, converter, isolation, exit,
      sentinel, hashes).
- [ ] Script has no UI calls in batch mode; input via `app.params`,
      validated; status via `print`, failure via `error`/`assert`, success
      via the `OK <path>` sentinel.
- [ ] Script validated by batch-mode execution (exit code, sentinel, and
      stderr checked). No upstream static analyzer for Aseprite scripts
      exists — see the Static analysis section of
      `references/aseprite-scripting-api.md`; do not record the batch gate
      as static analysis.
- [ ] Temp scripts and the isolation directory removed after the run,
      success or failure.
