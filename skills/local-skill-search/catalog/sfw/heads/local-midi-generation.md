---
name: local-midi-generation
description: "Generate MIDI files as chart-source music for the estate's games: compose melodies, chord progressions, and rhythm patterns with proper music theory using the vendored, audited MIDI Generation bundle (MIT, tubone24 via mcprush). Use when creating or prototyping music for light-show (chart extraction), Strobe's D6 music layer (beat charts), or as design input to atelier S3 (Aria) — notation work, not rendered audio. Do NOT use for trailer-music selection (tabled) or for generating finished audio (that is ACE-Step/Aria's lane)."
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-midi-generation/SKILL.md (~910 est. tokens)
- PROVENANCE.md — 3010 bytes
- vendor/bundle.tar.gz — 25282 bytes
- vendor/midi-generation/.mcprush.json — 2781 bytes
- vendor/midi-generation/LICENSE.txt — 2546 bytes
- vendor/midi-generation/README.md — 6577 bytes
- vendor/midi-generation/SKILL.md — 4779 bytes
- vendor/midi-generation/midi_types/__init__.py — 436 bytes
- vendor/midi-generation/midi_types/gm_instruments.py — 6523 bytes
- vendor/midi-generation/midi_types/music.py — 1585 bytes
- vendor/midi-generation/requirements.txt — 178 bytes
- vendor/midi-generation/resources/chord-progressions.md — 3135 bytes
- vendor/midi-generation/resources/counterpoint.md — 5085 bytes
- vendor/midi-generation/resources/modes-scales.md — 4640 bytes
- vendor/midi-generation/resources/music-theory.md — 3480 bytes
- vendor/midi-generation/resources/orchestration.md — 5983 bytes
- vendor/midi-generation/resources/rhythm-patterns.md — 4980 bytes
- vendor/midi-generation/resources/voice-leading.md — 4077 bytes
- vendor/midi-generation/skills/__init__.py — 624 bytes
- vendor/midi-generation/skills/convert_to_wav.py — 5145 bytes
- vendor/midi-generation/skills/generate_midi.py — 6507 bytes
- vendor/midi-generation/skills/normalize_composition.py — 3335 bytes
- vendor/midi-generation/skills/refine_composition.py — 3978 bytes
