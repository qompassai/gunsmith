---
name: local-kinetic-ui
description: >-
  Give interface text a pulse: typewriter dialogue with punctuation timing, RPG dialogue panels, installer-style progress bars with personality, glitch text, and text-to-particle disintegration. Trigger when the Owner wants UI copy — dialogue, loading screens, announcements, subtitles — to feel like part of the animation, not pasted on top.
metadata:
  category: animation-motion
  content_label: sfw
---

# Kinetic UI

In *Claude Dreaming* (Dream in Code, "Claude 5.5 Opus creates a small
2D/3D video with code") the interface is a character: the attic
typewriter writes dialogue one letter at a time (~0:18), the installer
progress bar stalls at 99% while confessing "almost there" (~1:02), and
the subtitle "Just a machine predicting the next word." disintegrates
into particles as the creature runs past it (~2:06). **Text that moves
with intention stops being UI and starts being cinema.**

Plain-English version: players forgive a loading bar, but they remember
one with personality. Type the words, stall the bar, melt the subtitle —
every line of interface copy is a tiny performance.

## Workflow

1. **Cast the copy.** Which lines deserve performance? Dialogue,
   loading/installer sequences, announcements, and subtitles — not
   settings menus or error strings.
2. **Pick the performance per line:** typewriter for spoken words,
   personality-progress for waits, glitch for system/alien voices,
   disintegration for emphasis or scene punctuation.
3. **Time the punctuation.** Commas breathe (150 ms), periods land
   (300 ms), ellipses hang (500 ms+). Flat-rate typing is a teletype,
   not a voice.
4. **Rehearse the stall.** Every progress sequence needs one honest
   stall (90–99%) with a status line that acknowledges it — the
   audience bonds with a loader that admits it's slow.
5. **Verify readability first, cinema second.** Watch at phone
   scale: if the effect costs comprehension, halve the effect, never
   the text.

## Technique inventory

| # | Technique | One-line mechanism | Video moment |
|---|-----------|--------------------|--------------|
| 1 | Typewriter | Chars appear at variable rate; punctuation pauses; blinking continue-cursor | Attic dialogue ~0:18 |
| 2 | Dialogue panel | RPG box pops in (easeOutBack), portrait + name tag, per-line slide | Final dialogue ~3:40 |
| 3 | Personality progress | Non-linear bar (fast start, 99% stall), cycling witty status lines | Installer ~1:02 |
| 4 | Glitch text | RGB split + slice offsets + brief char scramble, 2–6 frames — **OE-1b-fenced: offset effect only, never a luminance flash (Operating Rule 7)** | System/alien voice |
| 5 | Text disintegration | Glyphs convert to particles that scatter + fade, word by word | Subtitle melt ~2:06 |
| 6 | Count-up | Numbers ease (not lerp) to target; digit roll for scores | Percentages, scores |
| 7 | Emphasis pop | Key word scales 1.0→1.25→1.0 with easeOutBack on arrival | Punchline words |

Mechanism detail and timing numbers:
[references/techniques.md](references/techniques.md).
Concrete Bevy/Rust sketches: [references/bevy-notes.md](references/bevy-notes.md).

## Operating Rules

1. **Readability is the floor.** No effect may drop comprehension —
   test every performance at phone scale, at speed, once.
2. **Punctuation has timing.** A typewriter without comma/period
   pauses is just a slow label. Encode the pauses.
3. **One voice per line.** Don't stack typewriter + glitch +
   disintegration on the same copy; pick the performance that fits
   who's "speaking."
4. **Stalls must resolve.** A 99% stall longer than ~2.5 s stops
   being charming and starts being a bug report. Cap it.
5. **Disintegration is punctuation, not decoration.** Melt the
   subtitle at the emotional beat (the run, the reveal) — random
   melts are noise.
6. **Never write to a game repo as part of this skill.** Deliver
   technique guidance and sketches; integration is a separate
   authorized task.
7. **OE-1b fence — binds in the body and techniques, not only
   in P5 (D-785).** OE-1b SAFETY HOLD (the Owner, 2026-11-03,
   D-785): dynamic-stage transitions must be slower
   (epilepsy/seizure risk); persona-batch and dynamic-stage
   landings are held until slower, flicker-free clips pass
   the Owner's eye. `local-review-ui-motion`'s OE-1b
   override — the gate of record — makes any rapid
   luminance flashing or strobing pattern an automatic
   Block, in any surface. In this skill that means: a
   glitch burst (inventory #4, techniques §4) is a text
   *offset* effect — RGB split, slice offsets, char
   scramble — never a luminance flash; full-screen or
   repeated >3 Hz glitch patterns are prohibited outright
   (the P5 fence in `references/slint-procedures.md`,
   restated here so a reader of the body or techniques
   alone meets it). The completion white flash in
   techniques §3 is re-specified to its compliant form:
   the particle puff + panel hop, with no white flash.
   The typewriter continue-cursor's 1.8 Hz blink
   (techniques §1) sits under P5's >3 Hz line and is a
   small cursor, not a fullscreen pattern — it stands.
   (Fence extended 2026-12-01, U-MEDIA, per A-MEDIA D-E1.)
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.

## Amendment 2026-11-27 — MMBN dialogue presentation details (from BurnCrowSP's MegaMan Battle Network walkthrough, studied 2026-10-05/06)

Folded in by the tutorial synthesis (~/workspace/tutorial-synthesis-20261127/SYNTHESIS.md); the panel/portrait/typewriter core was already in references/techniques.md, but the two details the Owner actually cited from the reference were never written down.

- **Dialogue blip.** A short blip sounds per character (or per 2–3 characters) while text types, pitched per speaker so regulars are recognisable by ear. The blip stops the moment typing stops — it is a typing sound, not a voice track. (Estate audio rule still binds: files only, never audible testing on primo.)
- **Mouth flap while typing.** The portrait's mouth flaps only while its line is typing and settles to closed/resting on completion or on the advance prompt. A portrait that talks while no text moves reads as broken.
- Presentation check against the reference shape: bottom dialogue bar, square portrait inset at the left, name/PET-style framing — verify against those three before inventing a variant.

## Amendment 2026-11-29 — corpus dialogue devices (from the doujin/video DIALOGUE census)

Folded in by the dialogue-consumer commission (census + mapping: `~/workspace/dialogue-consumer-20261129/REPORT.md`; 97 corpus `DIALOGUE.md` records censused mechanically). Four lane-neutral presentation devices the corpus records practise and this skill's inventory lacked. All four sit under Operating Rules 1–6 where they bind; no operating rule changes.

- **Repetition identity.** When a script repeats a line verbatim, the repeat gets the *same* performance — same rate, same pauses, same blip pitch. The audience is meant to recognise the performance, not just the words; varying it reads as a new line. (Corpus attestation: repetition structures in 40/60 doujin and 18/37 video records.)
- **Escalation ramp.** Across planned repetitions, intensity may build — typing rate and blip pitch ramp toward a named peak line, then reset. The ramp varies rate and intensity of the *same* performance only: never stack a second effect on the ramped line (Operating Rule 3 intact), and the peak line must still pass the readability floor (Rule 1).
- **Silent beats.** A measured stretch with no speech is presentation pacing, not dead air: hold the panel, stop the blip, let the last line sit. Script silent beats where the source scene's speech density drops (the video corpus censuses this as `[no subtitle]` grid stretches — 1,938 markers across 37 records) instead of filling every beat with copy.
- **Interiority performance.** Thought/internal lines are a distinct channel from speech: no dialogue blip, no mouth flap (extends the 2026-11-27 amendment — flap and blip are speech-only), and a visibly different text treatment (the panel's thought styling) so the audience never mistakes interiority for spoken lines.

## Amendment 2026-11-29 (evening) — callable Slint procedures

Folded in by the UI-domain lane (commission 2026-11-29 19:24 PT). The techniques above existed as prose, Bevy sketches, and dated amendments; `references/slint-procedures.md` now carries them as named, callable Slint procedures P1–P7 (DialoguePanel, reveal-schedule, blip-schedule, PersonalityProgress, glitch-burst, count-up/digit-roll, and the corpus performance procedures incl. the newly incorporated D10 delivery-register). All are labelled mechanism-extract / sfw with origins; D11 trigger/echo phrasing stays walled in local-manga-pages and does not cross. No operating rule changes at that time; no gate standard changes (OE-1b fence restated inside P5). **Update 2026-12-01 (U-MEDIA, per A-MEDIA D-E1):** the fence is now also stated as Operating Rule 7 in the body above and at the prescription points in `references/techniques.md`, so it no longer lives only in P5.

## Amendment 2026-12-10 — TextPro preset/parameter model (`text-effects-preset/1`)

Folded in by the Gumroad run-2 adaptation commission (Owner ruling 2026-12-10 16:08 PT: TextPro Free ADAPT-AS-ADJUSTED, preset/parameter model only). `references/text-effects-preset-model.md` documents the model and `references/text-effects-preset/` carries the machine files: `schema.json` (17 sections, 112 interface parameters with types/ranges/reference defaults, content + finishing + material parameter spaces), the six shipped presets as complete parameter instances, and `roundtrip_check.py`, which reconstructs every preset from the model and compares it against the extraction evidence (verdict at build: PASS, all six exact). The mechanism in one line: a TextPro preset is a Geometry Nodes text-effect stack on a carrier plane — its parameterisation is the group's 112-input interface plus content properties, font/material bindings and a 22-node material template encoded as deviations from fresh-node defaults. Clean-room boundary (source is GPL-3): parameters, values and organisation crossed; no code, no graph topology, no font or texture assets. This is the parameter model the estate's title/kinetic-text work consumes when it needs TextPro-style 3D text effects; the effect graph itself is estate work still to author, not part of this model.
