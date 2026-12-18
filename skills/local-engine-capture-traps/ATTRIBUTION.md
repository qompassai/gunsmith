# Attribution

This skill is adapted from **godogen** by Alex Ermolov:

- Source repository: https://github.com/htdt/godogen
- Source commit (HEAD of record): `07eaa1d11e82dc15bfdee1fcda994ec09cb6d965`
- Licence: MIT (full text below)

## What was taken

- The Godot headless-capture recipe and silent-failure checklist
  substance from `skills/engine-guide/godot.md` and
  `skills/engine-guide/godot-gdscript.md`, re-worded and merged into
  `references/godot-capture-traps.md`.
- The Bevy capture and silent-failure checklist substance from
  `skills/engine-guide/bevy.md`, re-worded into
  `references/bevy-capture-traps.md`.
- Fresh estate re-implementations of three small utility scripts from
  `skills/asset-gen/scripts/`, matching their observable behaviour and
  CLI shape: `grid_slice.py`, `find_loop_frame.py`, `loop_audio.py`.
  (`loop_audio.py` is narrowed to WAV-in / WAV-out on the Python
  standard library; the upstream version's external converter
  dependency was not carried over.)

## What was severed (not adopted)

- `skills/asset-gen/scripts/asset_gen.py` — not adopted in any form.
- Every hosted or paid asset-generation route, default, credential
  prompt, and service assumption in the upstream asset-generation
  material — none of it appears in this skill. All generation in the
  estate follows the estate's own local routes; the three scripts
  adopted here are local, files-only utilities that predate and are
  independent of any hosted service.
- The upstream guides for other engines (Babylon, Three.js, HTML) and
  the upstream setup material — out of scope for this adoption.

## MIT License

Copyright 2026 Alex Ermolov

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
