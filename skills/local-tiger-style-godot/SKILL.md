---
name: local-tiger-style-godot
description: "Drive Godot from the CLI and GDScript in the Owner's Tiger Style: headless imports, exports and tool scripts with explicit contracts, exact exit-code discipline (runtime errors can hang, not fail), named deterministic converters, blend-shape/skeleton discipline measured against FACIAL-RIGGING.md, static-only RE rules for studied Godot games, and version guards. Use when working with Godot projects, project.godot, .tscn/.tres files, GDScript tool scripts, .pck packs, studied-game Godot assets, or the diver Godot LSP/DAP wiring. See references/TIGER_STYLE_GODOT.md for the full guide and references/godot-cli.md and references/godot-gdscript-api.md for the flag and API tables."
metadata:
  evidence:
    strength: independent
    supporting-families: 1
    maturity: provisional
  content_label: sfw
license: Apache-2.0
compatibility: >
  Requires Godot 4 (reference build 4.7.2) driven headless from the CLI and GDScript tool scripts; usable by any coding agent that can invoke the godot binary and honour the exit-code discipline in this skill.
allowed-tools: Read Edit Bash
---

# Tiger Style Godot

> **Prerequisite:** `local-tiger-style-gdscript` (sibling skill at
> `../local-tiger-style-gdscript/SKILL.md`) — apply it first to every
> GDScript file this skill produces or reviews, including tool
> scripts. This skill governs the engine around the language: CLI,
> projects, converters, and verification.

## Purpose

Automate Godot the way its command line actually behaves on the
installed build. Use flags for imports, checks, and packs; use
headless GDScript tool scripts for everything structural; never
drive the editor by clicking. Safety order, always: **Safety >
Performance > Developer Experience.**

Version basis: **Godot 4.7.2.stable** (Arch package `godot 4.7.2-2`,
`/usr/bin/godot`). Every claim carries an evidence mark. **B** means
present in the `--help` capture of 2026-11-02 (129 lines, 95 unique
long flags). **R** means run-verified on 2026-11-02 by a bounded
headless probe on a scratch project. **S** means static read of an
installed or generated file (2026-11-02). **D** means official docs
or a staged estate source. **U** means UNVERIFIED. The legend is
defined in `references/godot-cli.md`. The full reasoning is in
[references/TIGER_STYLE_GODOT.md](references/TIGER_STYLE_GODOT.md).
The verified tables are in `references/godot-cli.md` and
`references/godot-gdscript-api.md`. This file is the operational
core. When it and the full guide disagree, the full guide wins.

Official sources (alphabetical):
- Class reference: <https://docs.godotengine.org/en/stable/classes/>
- Command-line reference: <https://docs.godotengine.org/en/stable/tutorials/editor/command_line_reference.html>
- Exporting: <https://docs.godotengine.org/en/stable/tutorials/export/exporting_projects.html>
- GDScript reference: <https://docs.godotengine.org/en/stable/tutorials/scripting/gdscript/gdscript_basics.html>

## Workflow

These steps are sequential, so they are not alphabetical.

1. Detect the binary and probe it. Never assume `godot` is installed,
   on PATH, or the right version.
2. Classify the job with the CLI census (full guide). If the job is
   GUI-ONLY, hand it to the Owner. Agents never click through it.
3. Prefer direct CLI flags when they cover the job (`--import`,
   `--check-only`, `--export-pack`, the dumps). Reach for `--script`
   only when structure-level work is required.
4. Work on a scratch copy of the project. Any Godot pass writes into
   the project (`.godot/`, `.gd.uid` sidecars) — a look is never
   read-only.
5. Run everything headless under `timeout`, in an argv array. Check
   the exit code **and** the `OK <job>` sentinel **and** stderr for
   `SCRIPT ERROR`/`ERROR:` lines. All three, every time.
6. Verify outputs after a zero exit: every promised output exists
   with the promised shape (census, dimensions, hashes).
7. Append the run record (full guide → Agent use) to the task report.

## Operating Rules

Subsections are alphabetical.

### Agent route

- **Deterministic routes only.** CLI flags first, headless tool
  scripts second, GUI never (see the census). GUI-ONLY work is handed
  to the Owner by name.
- **No broker exists for Godot.** Seahawk fronts Unreal only. Tackle
  (IDEA-0003) is the estate's live-editor broker — Unity backend
  first, Godot later — so until its Godot backend lands and is gated,
  there is no agent GUI route for Godot at all, and this skill
  proposes none.
- **No socket bridges.** Do not expose the editor's LSP/DAP ports or
  a script-opened socket as an agent control channel. Diver's LSP
  (6005) / DAP (6006) wiring is the Owner's editor tooling.

### Binary detection and probing

- **If no binary is found, stop and say so.** Do not download Godot
  silently. A download needs explicit approval and a
  checksum/signature note. Export templates are a separate download
  with the same rule.
- **Parse the version from stdout** (`godot --version`; one line).
  Require the probed version to match the guide's basis (4.7.2)
  before applying any **R** claim; re-probe after any pacman upgrade.
- **Probe with an argv array**, never a shell string:
  `{ bin, '--version' }`. Bound stdout (4 KiB) and time (10 s).
- **Record which binary won** (`command -v godot` =
  `/usr/bin/godot` here, **S**) and report it.

### CLI invocation contract

- **Absolute `--path` always.** A missing project directory exits 1
  (**R**). Script paths are `res://` paths inside the project.
- **Always `--headless` for automation.** It selects the headless
  display driver and `Dummy` audio driver (**B**, **R**): no window,
  no audio device. GUI launches need explicit approval.
- **Bound every run with `timeout`.** Defaults: parse check 30 s,
  tool script 30 s, import 120 s, export 300 s. A deadline kill
  (exit 124) is a failure, reported as one.
- **Exit-code contract (all R):** `quit(n)` in a script or scene
  propagates `n` exactly (0, 3, 7 observed). Parse errors exit 1.
  Missing script/project/export preset/templates exit 1. **A runtime
  error in a SceneTree `_init()` does not exit at all** — the error
  prints to stderr, the function aborts, and the engine idles until
  killed. Zero exit is therefore necessary, never sufficient.
- **Stderr is part of the verdict.** Any `SCRIPT ERROR` or `ERROR:`
  line fails the run even at exit 0. Leak *warnings* after a
  completed sentinel are recorded, not fatal.
- **Success sentinel required.** Every tool script ends with
  `print("OK <job>")` before `quit(0)`. Absence is failure.
- **Exports need their inputs named.** `--export-*` requires
  `export_presets.cfg` at the project root (exit 1 without it, **R**).
  Runnable exports additionally require export templates, which are
  **not installed on primo** (verified: the templates directory does
  not exist; `--export-release` exits 1 naming the missing template
  paths). `--export-pack` needs no templates and works (**R**).
- **Never `--convert-3to4` on an original.** It rewrites a project
  in place. Copies only.
- **Never `--write-movie` headless.** It crashes on 4.7.2 (signal
  11, 0-byte output; reproduced from Azoth's probe log and in this
  leg's probes, **R**). Headless rendering is the dummy driver; it
  is never visual evidence.

### Converters and golden tests

- **Every conversion is a named, versioned converter.** The set is
  `gdcensus@1`, `gd2pck@1`, `spec2cfg@1`, and `spec2scene@1`. Bump
  the version whenever the argv, the normalization, or the pinned
  Godot version changes. On a Godot upgrade, regenerate the goldens
  and review them.
- **Normalize before comparing.** Text scenes: strip node
  `unique_id` attributes (random per save, **R** — the only
  differing lines in a two-run diff). Packs: compare the extracted
  file census (paths + SHA-256), never pack bytes (byte-stability
  **U**). Config text: byte-compare — `ConfigFile` saves were
  byte-identical across runs when the authoring order matched
  (**R**); insertion order is part of the spec.
- **Golden suites are half validation, half adversarial.** The case
  list is in the full guide; the behaviours behind most cases were
  probe-verified on 2026-11-02 (mapping in `REPORT-godot.md` in the
  engine-tiger-guides workdir).
- **IDs.** Script/resource `uid://` values are assigned at first
  scan and then stable (**R**) — usable as IDs only after the first
  import's sidecars are reviewed and committed. Node `unique_id`
  values are never IDs. Converter outputs are content addresses
  (SHA-256 over the normalized record).

### Facial and rigging discipline

Cross-reference `FACIAL-RIGGING.md` (Leg 0; restored copy at
`../local-tiger-style-blender/references/FACIAL-RIGGING.md`,
provenance noted at its head) for the mechanisms; this is
Godot's surface in one screen.

- **ARKit-52 is a convention here, not a feature.** No ARKit string
  exists in the dumped API (**S**). Blend shapes are free-form names
  on `ArrayMesh`; lint the face mesh's name set against the estate
  channel list (`add_blend_shape` / `get_blend_shape_name`, **R**).
  A typo'd name fails silently without the lint.
- **Blink routes that are verified:** TYPE_VALUE track on the
  dynamic property `blend_shapes/<name>` through
  `AnimationPlayer.advance()` (reached exactly 1.0, **R**);
  `Animation.blend_shape_track_interpolate` offline (**R**); direct
  `set_blend_shape_value` (**R**). The TYPE_BLEND_SHAPE track
  through a player is **U** — code-built probes failed at the
  mixer's name resolution; do not depend on it until an
  editor-authored probe settles it.
- **Blend arrays are counted.** `add_surface_from_arrays` needs one
  blend array per registered blend shape; a mismatch errors and the
  surface is silently absent afterwards (**R**). Check
  `get_surface_count()` after building a mesh.
- **Bones are code.** `Skeleton3D.add_bone` / `set_bone_parent` are
  **R**; `BoneAttachment3D` is the eye-anchored-lid node form.
  `SkeletonIK3D` and `SpringBoneSimulator3D` exist but are **U**
  headless.
- **Gaze is −Z.** `Transform3D.looking_at` verified: looking from
  `(0,0,2)` at the origin gives `basis.z = (0,0,1)` (**R**).
- **Prima v2 is not a reference.** The Owner corrected its approval
  as an accidental tap (2026-11-02); verdict "still wrong". Never
  cite it.

### RE boundary

- **Static only; nothing is executed.** Never run a studied game's
  pack, scene, or script. `--main-pack` is for estate projects only.
  A studied `.pck` is censused with fathom's `inspect_godot_pck`
  (pilot-proven: 18,828/18,828 entries MD5-verified) and parsed as
  bytes (`GDPC` magic, format version 4, **R**).
- **Extracted assets are untrusted input.** Work on copies outside
  the extraction tree. A project's scripts are code; opening an
  untrusted project in Godot executes them. Census as text/bytes.
- **Studied-game content never becomes estate assets or Torogao
  records.** Census output is measurement with provenance and
  `content_label: nsfw` stamped at birth.
- **Torogao's Godot ruling is D-459: build the importer** (path
  graph, clock, schedules, save shape as the parity oracle). Godot's
  formats never become Torogao formats; the importer consumes
  fathom's census and the study, per the unified map §4.
- **D-505 is stated wherever asset pipelines are described.** Its
  text is not staged for this guide, so its content is **U** until
  Pax supplies it.

### Tool-script contract (summary)

The full contract is in the full guide. The load-bearing rules:

- **Every path quits.** Validate first; on bad input `printerr` a
  `FAIL <reason>` and `quit(1)` yourself. Never rely on an engine
  error to end the run — it may idle forever (**R**).
- **Static types are exact in 4.7.** `ClassDB.get_class_list()`
  returns `PackedStringArray`, not `Array[StringName]`; the
  mismatch is a runtime error and then a hang (**R**). Gate scripts
  with `--check-only` before running them.
- **Inputs via `OS.get_cmdline_user_args()`** (args after `--`),
  validated for count and shape at the top.
- **Outputs are parameters**, never paths inside the input project,
  and never equal to an input path.
- **Sentinel last:** `print("OK <job>")`, then `quit(0)`.

## Review checklist

Alphabetical:

- [ ] `--check-only` clean for every script in the run; static types
      on the tool surface.
- [ ] argv arrays everywhere; absolute `--path`; bounded timeout and
      output; exit code, sentinel, **and** stderr all checked;
      outputs verified after exit 0.
- [ ] Binary detected and version probed; the winning path and
      version are in the run record.
- [ ] Blend-shape meshes: names registered before surfaces, one
      blend array per name, `get_surface_count()` checked; face
      meshes linted against the ARKit-52 name convention.
- [ ] Converter named and versioned; goldens normalized
      (`unique_id` stripped, pack census compared, config bytes
      compared); suite half validation, half adversarial.
- [ ] Export claims match primo's reality: presets present,
      templates absent, `--export-pack` the only verified export.
- [ ] GUI-ONLY work handed to the Owner by name, not clicked by an
      agent; no broker claimed for Godot (tackle is Unity-first).
- [ ] No `--write-movie`, no `--convert-3to4` on an original, no
      bare `--editor`/`--project-manager` from automation.
- [ ] RE work static only: fathom census and byte parsing, no
      studied pack/scene/script ever run, provenance stamped.
- [ ] Run record appended (argv, version, converter, exit, sentinel,
      stderr excerpt, hashes).
- [ ] Scratch copy used; the live project tree and the Owner's
      `~/.config/godot` untouched by the run.
- [ ] Tool scripts: every path quits, `FAIL` + own exit code on bad
      input, inputs validated, `OK <job>` sentinel printed last.
- [ ] **U** claims carry no load: TYPE_BLEND_SHAPE player route,
      AnimationTree playback, IK/spring-bone evaluation, XR face
      tracking, runnable exports, movie capture.
