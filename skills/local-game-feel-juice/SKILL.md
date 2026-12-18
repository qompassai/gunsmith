---
name: local-game-feel-juice
description: >-
  Add game-feel juice that makes 2D animation feel detailed and alive: the eight cheap techniques — anticipation, overshoot, particles, flash, shake, tumbling debris, hit-stop, warp streaks — layered over existing sprites in the 200 milliseconds around an event. None of them needs new art; they are motion, timing, and particles.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  category: animation-motion
  content_label: sfw
---


# Game-Feel Juice

The eight cheap techniques that make animation read as "detailed."
The reference is *Claude Dreaming* (Dream in Code, "Claude 5.5 Opus creates
a small 2D/3D video with code"): its LEVEL UP fanfare (~1:05), the
tumbling hate-comment cards (~0:30), and the warp tunnel (~3:26) are all
built from the list below. None of them needs new art — they are motion,
timing, and particles layered over existing sprites.

Plain-English version: detail is not more drawings. It is what happens in
the 200 milliseconds around an event — the anticipation before, the
overshoot after, the particles, the flash, the shake. Add those and a
static sprite feels alive.

## Workflow

1. **Pick the event, not the effect.** Name the game moment first
   (level complete, splice fused, outage starts, button pressed). Juice
   without an event is noise.
2. **Choose 2–4 techniques from the inventory** that fit the event's
   emotional weight. A small UI tap gets a scale pop; a level win gets
   the full fanfare stack (flash + burst + hop + shake).
3. **Set the timing skeleton first:** anticipation (wind up) →
   action (fast, 80–150 ms) → overshoot → settle. Most "floaty" or
   "cheap" feeling comes from missing anticipation, not from bad art.
4. **Layer particles last**, tuned to the palette of the scene
   (see references/techniques.md for spawn math and parameter ranges).
5. **Verify on the real target** (phone screen for Light Show): juice
   that reads at 27" can vanish at 6". Record a capture and watch it
   at phone scale before calling it done.

## Technique inventory

| # | Technique | One-line mechanism | Video moment |
|---|-----------|--------------------|--------------|
| 1 | Squash & stretch | Scale x·y ≈ 1 (volume preserved); stretch along motion, squash on impact | Robot's jump/land, card bounces |
| 2 | Anticipation → overshoot | easeOutBack past the target, then settle; wind up opposite first | LEVEL UP hop, UI pops |
| 3 | Particle burst | Cone spawn, gravity + drag, lifetime curves on alpha/size, additive blend | Confetti/sparkles at fanfare |
| 4 | Screen flash | 2–4 frame fullscreen additive quad, exponential decay — **fenced under OE-1b (see Operating Rule 5); the fullscreen flash form is not standing** | Fanfare hit frame |
| 5 | Trauma screenshake | trauma 0..1, decays linearly; offset = trauma² · max · smooth noise | Warp entry, big impacts |
| 6 | Physics debris | Pos + velocity + angular velocity per piece; bounce damping; sleep at rest | Tumbling hate-comment cards |
| 7 | Hit-stop | Time scale → ~0.05 for 60–90 ms on the impact frame | (punctuation for heavy hits) |
| 8 | Warp streaks | Radial particles stretched along velocity (length ∝ speed), hue cycling | Hyperspace tunnel ~3:26 |

Mechanism detail, easing math, and parameter ranges:
[references/techniques.md](references/techniques.md).
Concrete Bevy/Rust sketches: [references/bevy-notes.md](references/bevy-notes.md).

## Operating Rules

1. **Juice serves the event.** If removing an effect does not weaken the
   moment, remove it. Cluttered juice reads as a bug.
2. **Anticipation is mandatory, duration is not.** Even a 100 ms event
   gets a 2-frame wind-up; without it the action reads as a teleport.
3. **One shake source at a time.** Multiple shake systems sum into mush —
   route all shake through a single trauma value.
4. **Particles are pooled, never allocated per burst.** Pre-allocate the
   pool; a burst just re-arms dead particles. (Bevy: reuse entities.)
5. **OE-1b fence — the flash is held to a hard safety rule, not
   an optional flag (D-785).** OE-1b SAFETY HOLD (the Owner,
   2026-11-03, D-785): dynamic-stage transitions must be
   slower (epilepsy/seizure risk); persona-batch and
   dynamic-stage landings are held until slower, flicker-free
   clips pass the Owner's eye. `local-review-ui-motion`'s
   OE-1b override — the gate of record — makes any rapid
   luminance flashing or strobing pattern an automatic
   Block, in any surface. The fullscreen screen flash
   (inventory #4, techniques §4) and the 1-frame flash kept
   inside hit-stop (techniques §7) are therefore **not
   standing prescriptions**: do not build them in their
   fullscreen rapid-flash form unless they first pass that
   gate and the Owner's eye under OE-1b. Carry the beat in a
   non-flash channel instead (particle burst, hop, shake
   within its own limits, a banner pop). Reduced-motion
   support still applies on top of this fence: gate
   shake/flash behind an accessibility flag when the game
   has one, and keep the information the effect carried in
   a non-motion channel too. (Fence added 2026-12-01,
   U-MEDIA, per A-MEDIA D-D1; supersedes the earlier
   flag-only form of this rule.)
6. **Never write to a game repo as part of this skill.** Deliver technique
   guidance and sketches; integration is a separate authorized task.

## Activation

<skill_resources>
</skill_resources>

- **Dedup:** the harness tracks activated skills per session. If already
  in context, skip re-injection.
- **Subagent delegation:** fine for surveying a codebase for juice
  insertion points, but keep the final technique selection in the main
  session — taste does not parallelize.
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
