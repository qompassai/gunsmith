# Godot for the Owner — mechanism and first commands

Detail file for `TIGER_STYLE_GODOT.md`. Version basis Godot 4.7.2.stable, evidence 2026-11-02; legend B/R/S/D/U is defined in the main guide. Open for the plain-language mechanism and the seven bounded first commands with their checks.

## Plain-language opening

Godot is a game engine with a window, but underneath it is also a
command-line tool. With `--headless`, no window opens and no sound
plays: Godot reads your project, does what the flags or a small script
say, writes the result, and exits. You can import assets, check
scripts for errors, build scenes, export a data pack, and run your
game as a smoke test that way. You need the window for drawing scenes
by hand, authoring animation curves, and playing the game yourself.

## Mechanism, in full depth

- **A project is a folder.** `project.godot` at its root is the
  marker; `--path <dir>` points Godot at it. The file itself is a
  text file in the same section/key shape as a `ConfigFile` save
  (**R**), so you can read and diff it like any config.
- **Headless means dummy drivers.** `--headless` selects the
  `headless` display driver and the `Dummy` audio driver (**B**, **R**).
  Nothing renders to a screen and no audio device is opened. That is
  why headless runs are safe on a workstation in use — and why they
  can never be visual evidence.
- **Scripts are programs.** A GDScript file whose class extends
  `SceneTree` (or `MainLoop`) can be run directly with `--script`.
  Its `quit(n)` becomes the process exit code, exactly (**R**: 0, 3,
  and 7 observed). The estate's tool scripts print an `OK <job>` line
  when they finish, because of the next point.
- **Errors do not always stop the process.** A syntax error is
  refused before anything runs (exit 1, **R**). But a *runtime* error
  inside a tool script's opening function prints `SCRIPT ERROR`,
  abandons that function — and the engine keeps running with nothing
  to do (**R**). From the terminal that looks like a hang. Every
  example below therefore runs under `timeout`, and a run that hits
  its deadline is a failed run, whatever it was doing.
- **Importing is a separate step.** Source assets (PNG, WAV) are not
  used directly; an import pass converts them into `.godot/imported/`
  artifacts and writes a small `.import` text file beside each source
  naming the conversion (**R**). If a game behaves as if an asset is
  missing, the `.import` file and one `--import` run are the first
  things to check. A zero-byte source file imports as an error, not
  an asset (Azoth's probe WAV was 0 bytes; its import log shows the failure).
- **Exports come in two kinds.** A *data pack* (`.pck`) is just the
  project's data, packed; it needs no extra downloads and primo can
  make one (**R**). A *runnable export* (an actual game binary)
  additionally needs Godot's **export templates**, which are a
  separate download and were **not installed on primo** on
  2026-11-02 (**S**, **R**):
  the export stops with an error naming the missing template files.
  Installing them is your call, from the editor's Manage Export
  Templates dialog or the official release page.

## First commands, with the check for each

All commands are bounded and silent (headless = dummy audio). They
rest on **B/R** facts verified 2026-11-02.

```bash
# 1. Which binary, which version.
command -v godot           # expect: /usr/bin/godot            (S)
godot --version            # expect: 4.7.2.stable.arch_linux…  (R)
echo $?                    # expect: 0
```

```bash
# 2. Look at a project without opening it: the marker file is text.
cat /abs/proj/project.godot          # sections like [application]
grep -n 'run/main_scene' /abs/proj/project.godot   # the entry scene
```

```bash
# 3. Import pass (converts new/changed assets; safe to re-run).
timeout 120 godot --headless --path /abs/proj --import
echo $?                              # expect: 0                 (R)
ls /abs/proj/.godot/imported/        # expect: one artifact per asset
cat /abs/proj/assets/red.png.import  # the conversion record, as text (R)
```

```bash
# 4. Parse-check one script (the CI gate; runs nothing).
timeout 30 godot --headless --path /abs/proj \
  --check-only --script res://scripts/tool.gd
echo $?                    # expect: 0; a syntax error gives 1  (R)
```

```bash
# 5. Smoke-run the game headless; the scene must quit itself,
#    or bound it with --quit-after <frames>.
timeout 60 godot --headless --path /abs/proj --quit-after 120
echo $?                    # the game's own quit code           (R: 7 in probes)
```

```bash
# 6. Export a data pack (verified 2026-11-02) and run it back.
timeout 120 godot --headless --path /abs/proj \
  --export-pack "Linux/X11" /abs/out/game.pck
echo $?                                                # expect: 0  (R)
timeout 30 godot --headless --main-pack /abs/out/game.pck --quit-after 2
echo $?                    # the packed game runs standalone        (R)
```

```bash
# 7. What a runnable export needs (failed on primo on 2026-11-02).
timeout 120 godot --headless --path /abs/proj \
  --export-release "Linux/X11" /abs/out/game.x86_64
# expect: exit 1, stderr names …/export_templates/4.7.2.stable/
# linux_debug.x86_64 and linux_release.x86_64 as not found        (R)
```

When a check fails, stop. Read stderr first (that is where `SCRIPT
ERROR` and export errors live), then check the deadline (a 124 is a
hang, most often a script error that never reached its `quit()`),
then check the evidence legend for whether the route was ever
verified on this version.
