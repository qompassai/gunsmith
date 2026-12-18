# Godot capture + silent-trap checklist

Re-derived from the godogen engine guides for Godot 4 (both the C#/.NET
flavour and the GDScript flavour). Substance only; wording is estate-fresh.
Serves: **Desperado and every other estate Godot work.**

## Contents

- Build gate and project shape
- Build scenes in code, never by hand-editing the saved file
- Silent traps — serialisation
- Silent traps — runtime and rendering
- Deterministic capture recipe

## Build gate and project shape

- [ ] Read the installed versions first (`godot --version`, and
  `dotnet --version` on a .NET project). Let the project files agree with
  them: `config_version` in `project.godot`, and on C# projects the SDK
  version / target framework in the `.csproj`. Never paste version fields
  from memory; on an existing project, leave them as they are.
- [ ] C# only: every Godot-derived class is declared `partial`, the
  `.csproj` name matches `assembly_name`, and dynamic loading is enabled.
- [ ] For 3D, pin the physics engine (Jolt) and a fixed
  `physics_ticks_per_second` in `project.godot`.
- [ ] Keep `assets/` for files the running game actually loads. Generation
  inputs, references, and captures live outside it.
- [ ] Gate in this order, and treat a step's own output as the evidence:
  1. C#: `dotnet build`.
  2. `godot --headless --import` — after any asset change, and (GDScript)
     after adding or renaming a `class_name`, because other scripts cannot
     resolve the new name until the import has run.
  3. GDScript: `godot --headless --check-only --script <file>.gd` on each
     changed script; a non-zero exit is a parse/type failure.
  4. `godot --headless --quit`. Leak warnings on headless exit (RID /
     ObjectDB) are expected noise, not failures.
- [ ] GDScript: type everything. The parser can only check what it can
  type, and untyped code defers its failures to whichever runtime path
  happens to execute it. Watch the known `:=` traps — calls on untyped
  receivers, the generic `abs`/`clamp`/`lerp`/`min`/`max`, values pulled
  from untyped arrays/dictionaries. Annotate the variable, or use the
  typed variants (`absf`, `clampf`, `lerpf`, `maxi`, ...).
- [ ] GDScript: a `SCRIPT ERROR` kills only the function it occurs in.
  The game keeps running and the process still exits 0. A headless gate
  that does not grep its log for `SCRIPT ERROR` has not gated anything.

## Build scenes in code, never by hand-editing the saved file

Generate each `.tscn` from a one-shot `SceneTree` builder script, run
headless (`godot --headless --script scenes/build_x.gd`, or the `.cs`
equivalent), that assembles the hierarchy, sets properties, attaches
scripts, packs, saves, and quits. Builders hold no runtime behaviour:
no `_ready`/`_process`, no signal wiring, no game state. Build leaf
scenes before their parents, and `load()` generated scenes from other
builders — preloading a scene that does not exist yet is a parse error.

## Silent traps — serialisation

These pass parsing/compilation and only show up in the saved `.tscn` as
missing nodes, missing values, or a file orders of magnitude too large:

- [ ] **Ownership decides serialisation.** A node whose owner is not the
  scene root is silently left out of the pack. After building, walk the
  tree and set every descendant's owner to the root — except: never
  recurse into an instantiated sub-scene or GLB node (non-empty
  `scene_file_path` / `SceneFilePath`). Recursing into a GLB folds its
  meshes into the `.tscn` as text and produces a 100 MB+ file.
- [ ] **Count before and after.** Count nodes before packing, instantiate
  the packed scene, count again, and only save when the counts match.
  Without this check a silent drop looks exactly like success.
- [ ] **Script first, then properties (GDScript).** Setting an `@export`
  property on a node that does not yet carry its script discards the
  value without a warning. Attach the script, then assign.
- [ ] **Wrapper disposal (C#).** Setting a script disposes the C# wrapper
  object. Attach scripts last, once the hierarchy is built; for the root,
  park it under a temporary node, set the script, and re-fetch the node
  before packing.
- [ ] **MultiMesh + GLB does not survive a pack.** A `MultiMeshInstance3D`
  built over a GLB mesh loses the mesh on save; use individual instances.
  Likewise a material override set on a node inside a GLB never
  serialises (its owner is skipped) — build a procedural mesh when a
  custom material is required.
- [ ] **Builders live outside the tree.** In a builder, `look_at()` and
  the `global_*` properties log an error and quietly do the wrong thing:
  `look_at()` leaves rotation untouched, `global_position` degrades to a
  local offset. Set local transforms, and compose facing with
  `Transform3D.looking_at()` / `looking_at()`.
- [ ] **Imported-mesh collision is a performance trap.** Never derive a
  trimesh or convex shape from an imported mesh. Instantiate the model,
  measure its `MeshInstance3D` AABB, scale from that, and collide with a
  primitive (box / sphere / capsule) fitted to the AABB. The generated
  shapes can drop the game below 1 FPS.

## Silent traps — runtime and rendering

- [ ] **Wrap every Godot call in a timeout.** On macOS a fatal error (a
  missing main scene included) raises a modal the headless process cannot
  dismiss; the process then idles at 0 % CPU forever. Exit 124 from the
  timeout is the failure signal. (Estate work is Linux-first, but the
  habit costs nothing and the hang is otherwise undiagnosable.)
- [ ] Output that stops at the .NET module-initialising line means the
  engine's sharp support directory was not found — check how `godot` is
  installed (symlink vs wrapper) before debugging the project.
- [ ] **Procedural meshes need generated normals to receive shadows.**
  Without `generate_normals()` / `GenerateNormals()` the shadows simply
  do not appear. Do not mask it by disabling culling; fix the winding.
- [ ] **Raycasts against trimesh (`ConcavePolygonShape3D`) shapes are
  unreliable.** Use a shape query, or sample the height analytically.
- [ ] **`.gdignore` silences a whole directory.** The importer skips any
  directory carrying one, with no diagnostic. Captures/screenshots may
  carry one; `assets/` never may.
- [ ] **Do not guess C# enum names.** Training data leans GDScript, so
  plausible-looking C# names are frequently wrong. Read the name out of
  the installed assemblies / API docs instead of inventing it.
- [ ] Damp frame-rate-independently: multiply by `exp(-rate * delta)`,
  never by a per-tick `(1 - drag)` factor.

## Deterministic capture recipe

- Real video needs a hardware Vulkan device (Metal on macOS). Software
  Vulkan (llvmpipe/lavapipe) is acceptable for stills and too slow to
  trust for motion.
- On a headless Linux box, run capture under a virtual display
  (`xvfb-run -a -s '-screen 0 1920x1080x24'`), preferring the hardware
  Vulkan ICD. Do not combine `--headless` with `--write-movie`: the
  movie writer aborts on a null parameter in that combination.
- Capture from a dedicated capture script (a `SceneTree` script kept
  apart from the game, e.g. under `test/`), never by recording a live
  session:

```bash
godot --headless --import
godot --write-movie screenshots/result/frame.png \
      --fixed-fps 30 --quit-after 450 --script test/presentation.gd
ffmpeg -y -framerate 30 -pattern_type glob -i 'screenshots/result/frame*.png' \
       -c:v libx264 -pix_fmt yuv420p -movflags +faststart screenshots/result/video.mp4
```

- `--fixed-fps` is what makes the capture deterministic: frame count
  divided by fps is the exact duration (450 @ 30 fps = 15 s).
- Position the camera before the first frame: the first movie frame is
  rendered before `_process` runs, so set the camera up in the capture
  script's initialisation (GDScript `_initialize()`), not in per-frame
  code. Note the follow-on trap: `_ready()` of nodes added during
  initialisation runs after it returns and can overwrite what it set.
- Autoloads exist during capture but a `SceneTree` script cannot refer
  to them by name; fetch them through the root (`root.get_node("Name")`).
- Drive every capture-time action from the script. Live key input makes
  the capture non-reproducible.
- The movie writer also writes the scene's audio, in sync, to a `.wav`
  beside the frames. Add it as a second ffmpeg input when the video
  needs sound — and, per estate discipline, that file is data to mux,
  never something to play back during the gate.
