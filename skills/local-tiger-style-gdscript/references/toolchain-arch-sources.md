# Tiger Style GDScript — Toolchain, Arch Linux, and Sources

Detail for `TIGER_STYLE_GDSCRIPT.md`: the verified toolchain pairing, the
Arch Linux install/working loop, and the source list. Open when setting up
or verifying the GDScript toolchain, or when checking a claim's provenance.

## Toolchain pairing

Verified against the Owner's diver catalogues (2026-10-17):

- **LSP:** the Godot editor's built-in language server, reached over TCP
  (Diver `lsp/gdscript_ls.lua` connects to `127.0.0.1` on the port from
  the `GDScript_Port` environment variable, default `6005`). There is no
  standalone server binary; the editor must be running with the project
  open.
- **Formatting:** `gdformat` from the godot-gdscript-toolkit (Diver
  `formatters/gdformat.lua`, stdin in, formatted out).
- **Lint:** `gdlint` from the same toolkit (Diver `linters/gdlint.lua`);
  Diver also catalogues godot-gdscript-linter (graydwarf's in-engine
  analyzer, `linters/gdscript-linter.lua`) as a second source.
- **Debugging (DAP):** the Godot editor's built-in debug adapter (Diver
  `lua/dap/godot.lua`; the editor serves DAP on TCP, default
  `127.0.0.1:6006`).

Honesty note: **neither gdformat nor gdlint is installed on the reference
machine** (probed 2026-10-17: commands absent, the `gdtoolkit` Python
module absent). On that machine the format/lint gates do not exist; the
parse gate (`godot --headless --check-only`) does exist and is run. A
missing tool is a missing gate, not a passed one.

## Arch Linux development

On Arch (the reference machine), Godot installs from the official
repositories:

```bash
sudo pacman -S godot        # Godot 4.7.2
godot --version             # 4.7.2.stable.arch_linux...
```

Verified on the reference machine (2026-10-17): package `godot 4.7.2-2`;
the `godot` binary serves the editor, the language server, the DAP server,
and the headless check gates — one binary is the whole toolchain. The
godot-gdscript-toolkit is a Python distribution (`pip install gdtoolkit`,
or a pipx install); this guide does not install it. Neovim connects to
the editor's servers via the diver files above — both exist only while
the editor holds the project open, the normal Godot workstation state.

The working loop, run inside the project so the global class cache
resolves:

```bash
godot --headless --check-only --script res://path/to/script.gd
```

## Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities. Its language-specific rules are
adapted, not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-17; use documentation matching
your pinned version):

- **[G1]** [GDScript reference](https://docs.godotengine.org/en/stable/classes/class_gdscript.html)
  and the [GDScript basics](https://docs.godotengine.org/en/stable/tutorials/scripting/gdscript/gdscript_basics.html)
  — static typing, `typeof`, annotations; version facts for the reference
  build itself came from `godot --version` on the machine (4.7.2), not
  from the docs' latest branch.
- **[G2]** [GDScript style guide](https://docs.godotengine.org/en/stable/tutorials/scripting/gdscript/gdscript_styleguide.html)
  — declaration order, naming, formatting.
- **[G3]** [GDScript warning system and command-line tutorial](https://docs.godotengine.org/en/stable/tutorials/editor/command_line_tutorial.html)
  — `--check-only`, `--headless`, and the export/debug differences.
- **[G4]** [godot-gdscript-toolkit](https://github.com/Scony/godot-gdscript-toolkit)
  — `gdformat`/`gdlint`, the catalogued formatter and linter.
- **[G5]** Diver catalogue files consulted 2026-10-17:
  `lsp/gdscript_ls.lua` (editor LSP over TCP, `GDScript_Port`),
  `lua/formatters/gdformat.lua`, `lua/linters/gdlint.lua`,
  `lua/linters/gdscript-linter.lua`, `lua/dap/godot.lua` (editor DAP,
  default port 6006).

The numeric limits, naming choices, function-size review threshold, and
example API are this guide's policy choices, not claims that the language
specification mandates them.
