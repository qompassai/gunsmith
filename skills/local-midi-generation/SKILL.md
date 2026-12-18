---
name: local-midi-generation
description: "Generate MIDI files as chart-source music for the estate's games: compose melodies, chord progressions, and rhythm patterns with proper music theory using the vendored, audited MIDI Generation bundle (MIT, tubone24 via mcprush). Use when creating or prototyping music for light-show (chart extraction), Strobe's D6 music layer (beat charts), or as design input to atelier S3 (Aria) — notation work, not rendered audio. Do NOT use for trailer-music selection (tabled) or for generating finished audio (that is ACE-Step/Aria's lane)."
metadata:
  content_label: sfw
---

# MIDI Generation (estate adaptation)

**Adapted and installed 2026-10-21** (Owner ruling: "adapt all that
you've recommended" on the mcprush media-studio review). Upstream
bundle vendored and audited before any execution; see
`PROVENANCE.md` in this folder for source, hash pin, and the audit
record.

## What this is

Symbolic music generation: note-level MIDI with GM instruments, built
on the vendored bundle in `vendor/midi-generation/` — 8 Python scripts
over the single pinned dependency `midiutil==1.2.1`, plus 7
music-theory references (chord progressions, counterpoint,
modes/scales, music theory, orchestration, rhythm patterns, voice
leading).

MIDI is **notation, not audio**. That is why it earns its place: a
`.mid` file is chart-source material. light-show is a music game whose
charts derive from note timing; Strobe's D6 music layer runs off beat
charts (pulses from the chart, strength from track intensity). This
skill complements atelier's Aria (ACE-Step renders audio); it never
competes with it.

## Estate deviation — read first

The upstream SKILL.md orders: *"Use the provided Python scripts. Do
NOT write custom code."* **That rule is dropped in this adaptation.**
The vendored scripts are reference implementations and a working
starting point. Writing estate code against `midi_types` or `midiutil`
directly is allowed and often cleaner, under the usual Tiger Style
discipline (explicit contracts, bounded work, tests where the output
feeds a game chart). Everything else in the upstream method stands:
consult the theory references, follow the dissonance rules (no
semitone clashes, bass on root/fifth, voices spread across octaves,
one track per MIDI channel).

## Workflow

1. **Frame the piece for its consumer.** Tempo (BPM), length in bars,
   mode/scale, and intensity arc first — a game chart needs a stated
   BPM and beat grid, not just a pleasant melody. For Strobe, note
   which D6 layer the chart feeds (music-layer baseline vs judgement
   accents).
2. **Compose** with the vendored scripts
   (`vendor/midi-generation/skills/generate_midi.py`, then
   `normalize_composition.py` / `refine_composition.py` as needed) or
   with estate code per the deviation above. Run Python with `uv run`
   and the bundle's pinned `requirements.txt`; never install into the
   system interpreter.
3. **Deliver the `.mid` plus a chart note**: BPM, bar/beat count,
   track list with GM instruments, and where the intensity peaks sit.
   A MIDI file without its tempo map stated is not a finished
   deliverable for chart work.
4. **WAV preview is optional** (`convert_to_wav.py`): it needs a
   system `fluidsynth` and an A320U.sf2 SoundFont, neither vendored.
   Skip it unless a listener actually needs the preview; the `.mid`
   is the artifact.

## Lanes

The output is notation — no imagery, no adult content transits
anything — so one artifact serves both the SFW lane (light-show) and
the NTRanch lane (Strobe) without separation machinery. Keep the
deliverables in each project's own tree as usual.
