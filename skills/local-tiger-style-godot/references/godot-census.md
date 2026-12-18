# Godot CLI census — operation classes

Detail file for `TIGER_STYLE_GODOT.md`. Version basis Godot 4.7.2.stable, evidence 2026-11-02; legend B/R/S/D/U is defined in the main guide. Open when classifying a job CLI-NATIVE vs SCRIPTABLE-HEADLESS vs GUI-ONLY. Flag spellings: `godot-cli.md`; API members: `godot-gdscript-api.md`.

Classes:

- **CLI-NATIVE**: one or more flags do the whole job.
- **GUI-ONLY**: no terminal route exists. This is an honest negative.
- **SCRIPTABLE-HEADLESS**: needs a GDScript script run with
  `--headless --script`.

Exit-code behaviour for all classes is in `godot-cli.md` ("Exit-code
and output contract"). The headlines: parse errors exit 1; export
failures exit 1; script `quit(n)` propagates `n` exactly; runtime
errors in a SceneTree `_init()` hang until the deadline; headless
`--write-movie` crashes on this build. Bounded-work rules are the Bounds table in `TIGER_STYLE_GODOT.md`.

| Operation class | Class | Terminal route | Evidence |
| --------------- | ----- | -------------- | -------- |
| Animation authoring (curves, tracks, state machines by hand) | GUI-ONLY | None. The Animation editor panels are the authoring surface. Code construction of `Animation`/`AnimationLibrary` resources is the headless alternative (next row) | D |
| Animation construction and evaluation in code | SCRIPTABLE-HEADLESS | `--headless --script`: build `Animation` resources, add tracks/keys, evaluate with `blend_shape_track_interpolate`, or play through `AnimationPlayer.advance()` with a TYPE_VALUE track | R |
| Asset import (textures, audio, models) | CLI-NATIVE | `--headless --path <proj> --import`. Writes `<asset>.<ext>.import` sidecars and `.godot/imported/<name>-<32 hex>.<artifact>` | R (PNG → `CompressedTexture2D` `.ctex`; WAV → `AudioStreamWAV` `.sample`) |
| Blend-shape / morph authoring on a mesh | SCRIPTABLE-HEADLESS | Register names with `ArrayMesh.add_blend_shape`, supply one blend array per name to `add_surface_from_arrays`, drive values via `MeshInstance3D` | R |
| C# solution build | CLI-NATIVE | `--build-solutions` (implies `--editor`). The primo binary is the standard build; .NET support in it is **U** (no C# project was probed) | B; U |
| Documentation dump (engine API XML) | CLI-NATIVE | `--headless --doctool <existing dir>`. A nonexistent target directory exits 1 | R (6.8 MB dump) |
| Editor session (scene editing, node placement by hand, inspector work) | GUI-ONLY | None, by definition. Everything the estate needs from an editing session must be re-expressible as a script or it is Owner work | — |
| Export: data pack (`.pck`/`.zip`) | CLI-NATIVE | `--export-pack <preset> <path>` with `export_presets.cfg`. Needs **no** export templates | R (exit 0; pack runs standalone via `--main-pack`) |
| Export: patch pack | CLI-NATIVE | `--export-patch <preset> <path>` + `--patches`. Behaviour **U** on primo | B; U |
| Export: runnable build (debug/release) | CLI-NATIVE | `--export-release` / `--export-debug <preset> <path>`. Requires installed export templates; primo had none on 2026-11-02, so the verified behaviour is the exit-1 template error | R (failure); U (success) |
| Extension API dump (bindings JSON) | CLI-NATIVE | `--headless --dump-extension-api` in the target cwd (6,965,061 bytes here; 1,036 classes) | R; S |
| Face tracking (XR) | GUI-ONLY | No terminal route. `XRFaceTracker` exists in the API dump but needs an XR runtime and a tracking device; none existed on primo on 2026-11-02 | S (existence); U (behaviour) |
| GDExtension interface dump | CLI-NATIVE | `--dump-gdextension-interface` / `--dump-gdextension-interface-json` | B |
| GDScript documentation dump | CLI-NATIVE | `--doctool` with `--gdscript-docs <path>` / `--gdextension-docs` | B |
| Godot 3.x → 4.x project conversion | CLI-NATIVE [no-automation] | `--convert-3to4` rewrites a project **in place**; `--validate-conversion-3to4` reports only. Run the converter on a copy only | B; U (behaviour) |
| Headless game/scene run (smoke test) | CLI-NATIVE | `--headless --path <proj>` (main scene) or `--scene <path>`; bound it with the scene's own `quit()` or `--quit-after <n>` | R (main scene; exit 7 propagated) |
| Movie / frame-sequence capture | GUI-ONLY on this build | `--write-movie` is CLI-NATIVE in `--help` but **crashes headless** on 4.7.2 (`godot-cli.md` settles the negative). With a real display it is **U** | B; R (crash); U |
| Pack authoring (project files → `.pck`) | SCRIPTABLE-HEADLESS | `PCKPacker` in a tool script: `pck_start` / `add_file` / `flush`. Header magic `GDPC`, format version 4 | R |
| Pack inspection (`.pck` census) | SCRIPTABLE-HEADLESS | Estate route is fathom's `inspect_godot_pck` (see `godot-re-alignment.md`); a script can read the header (`GDPC` + version) itself | R (header); S (fathom route, PHASE1) |
| Performance benchmark | CLI-NATIVE | `--benchmark` / `--benchmark-file <abs path>` (JSON) | B |
| Profiling / GPU debug views | GUI-ONLY | `--profiling`, `--gpu-profile`, `--debug-collisions` etc. exist (**B**) but their output is an interactive debugging surface; no pipeline consumes it | B |
| Project creation from scratch | SCRIPTABLE-HEADLESS | Write `project.godot` (a `ConfigFile`-shaped text file) + scenes from a tool script or a text template. There is no `godot --create-project` flag in `--help` | B (absence); R (hand-written project ran) |
| Project manager | GUI-ONLY | `--project-manager` is a window. Nothing an agent needs lives there | B |
| Scene construction / census / edit | SCRIPTABLE-HEADLESS | `--headless --script`: build node trees, `PackedScene.pack`, `ResourceSaver.save`; or load with `ResourceLoader` and census children/properties | R |
| Script parse check (CI gate) | CLI-NATIVE | `--headless --path <proj> --check-only --script <script>`. Exit 0 clean, 1 on parse error | R |
| Scripted tool run (any project transform) | SCRIPTABLE-HEADLESS | `--headless --path <proj> --script res://scripts/<tool>.gd`, structured per the tool-script contract in `TIGER_STYLE_GODOT.md` | R |
| Skeleton / IK setup | SCRIPTABLE-HEADLESS | Bones by code: `Skeleton3D.add_bone` / `set_bone_parent` (verified). IK solving (`SkeletonIK3D`) exists but is **U** headless | R (bones); U (IK) |
| UID and import-cache maintenance | CLI-NATIVE | A side effect of `--import` and of any editor pass: writes `.godot/uid_cache.bin` and per-script `.gd.uid` sidecars | R |
| Visual / screenshot verification | GUI-ONLY | Headless rendering is the **dummy** driver: it produces no image and crashes Movie Maker. Visual gates need a real display driver (**U** here) or another engine's render | B; R |

Exact flag spellings, order notes, and per-flag evidence are in
`godot-cli.md`. The verified API members behind the scriptable rows
are in `godot-gdscript-api.md`.
