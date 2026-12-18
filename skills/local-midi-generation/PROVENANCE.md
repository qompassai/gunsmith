# Provenance — vendored MIDI Generation bundle

- **Upstream:** "MIDI Generation" skill by tubone24, via mcprush
  (`https://mcprush.com/tubone24/midi-generation`).
- **Retrieved:** 2026-10-21, from the bundle URL published on that page:
  `https://mcprush.com/api/skills/midi-generation/bundle.tar.gz`
- **Tarball SHA-256:** `36d8be5c973f5b03b2370ea3df275e6e835d85e671c3f0d28818855675307478`
  (25,282 bytes). The unpacked copy lives in `vendor/midi-generation/`;
  the original tarball is kept beside it as `vendor/bundle.tar.gz`.
- **Licence:** MIT (declared in the upstream SKILL.md front matter and
  in `vendor/midi-generation/LICENSE.txt`).
- **Version:** upstream is unversioned ("no release on file"). The pin
  for this vendored copy is the tarball hash above plus the bundle's own
  per-file manifest (`.mcprush.json`): all 19 files were verified
  against that manifest on 2026-10-21, 0 mismatches. Do not silently
  refresh the bundle; a refresh is a new adoption with a new audit.
- **Adoption:** Owner ruling 2026-10-21 ("adapt all that you've
  recommended") on the mcprush media-studio review
  (`~/workspace/mcprush-media-studio-20261021/REPORT.md`, adaptation 1).
  Home: atelier S3 (Aria) design inputs, inside the estate skill
  `local-midi-generation`. No new server; no new home.

## Audit (Pax, 2026-10-21, before any execution)

All 8 Python scripts read before use:

- `skills/generate_midi.py`, `skills/normalize_composition.py`,
  `skills/refine_composition.py`, `midi_types/*.py` — pure Python over
  the single pinned dependency `midiutil==1.2.1`
  (`vendor/midi-generation/requirements.txt`). No network imports, no
  `eval`/`exec`, no file deletion. The only write is the MIDI/output
  file the caller names. The three `skills/*.py` entry points insert
  the bundle root into `sys.path` (their own layout; expected).
- `skills/convert_to_wav.py` — the only subprocess user: a list-argv
  call to a fixed `fluidsynth` binary (no `shell=True`), flags built
  from a typed options dataclass, output written to the bundle's own
  `output/` directory. A SoundFont URL appears only inside an error
  message; nothing is fetched. WAV conversion is optional and needs a
  system fluidsynth plus an A320U.sf2 SoundFont, neither vendored.
- The 7 `resources/*.md` files are music-theory references (chord
  progressions, counterpoint, modes/scales, theory, orchestration,
  rhythm patterns, voice leading) — text only.

## Estate deviation from upstream

The upstream SKILL.md orders "Use the provided Python scripts… Do NOT
write custom code" and "Never write custom Python/JS for MIDI
generation." **That rule is dropped in this adaptation.** The vendored
scripts are reference implementations and a working starting point;
estate code may be written against `midi_types` or `midiutil`
directly whenever that is cleaner, under the usual Tiger Style
discipline. Everything else in the upstream method (theory resources,
dissonance rules, GM instrument discipline) is retained.
