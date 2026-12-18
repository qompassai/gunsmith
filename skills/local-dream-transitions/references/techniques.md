# Dream Transitions — Techniques

Mechanism-level detail. Times in seconds at 60 fps. Every transition
below is three beats: **departure** (leave A, ~25%), **passage** (the
effect, ~50%), **arrival** (settle into B, ~25%).

## 1. Particle-bloom open

From black: a single bright mote appears center-frame, holds 10 frames,
then emits an expanding ring burst of 60–120 sparks (radial velocities
80–300 px/s, drag 2.5/s, life 0.6–1.0 s, additive). As the burst peaks
(~0.4 s), the scene fades up *through* the particles — scene alpha
0→1 over 0.5 s starting at burst emission. The eye follows the sparks
outward and discovers the scene already there. End state: sparks dead,
scene at full alpha. Total ~1.2 s.

Why it works: the burst gives the eye motion to track, so the fade
doesn't read as a PowerPoint transition.

## 2. Wash dissolve

Departure: scene A scales 1.0→1.03 and darkens 15% over 0.3 s while a
particle wash (40–80 soft dots drifting inward from screen edges, or
rising like embers) thickens to cover ~60% of the frame. Passage: at
peak wash, swap scenes (instant, hidden). Arrival: wash particles
reverse — drift outward and fade over 0.4 s — revealing scene B, which
scales 1.03→1.0. Total ~1.1 s.

Wash particle spec: 6–14 px soft circles, alpha 0.25, velocity toward
a vanishing point or straight up (embers), additive or normal alpha
depending on palette. The wash must be dense enough to hide the swap
but sparse enough to read as atmosphere, not fog.

## 3. Light-flash cut

> **OE-1b — HELD (D-785, fence added 2026-12-01, U-MEDIA).**
> This technique and its double-flash variant below are
> rapid near-white fullscreen luminance flashes. Under the
> OE-1b safety hold (dynamic-stage transitions must be
> slower, flicker-free; epilepsy/seizure risk) they are
> **held**: `local-review-ui-motion`'s OE-1b override — the
> gate of record — Blocks any rapid luminance flashing or
> strobing pattern automatically, in any surface, and
> cannot Approve a dynamic-stage transition; landings stay
> held until slower, flicker-free clips pass the Owner's
> eye. The text below is retained as the record of the
> technique, not as a standing prescription. Use the wash
> dissolve (§2) or particle handoff (§8) for the same cut
> until a flash form passes that gate.

The workhorse (pre-OE-1b wording; status above governs). On the cut frame: fullscreen quad at near-white
(1.0, 0.98, 0.95), alpha 0.85, additive — hold 2 frames, then decay
`alpha *= exp(-14 * dt)` (~150 ms to invisible). Cut from A to B on
the *first* flash frame. Optional: tint the flash (warm for dreams,
cool for shocks). Total felt time ~0.25 s — this is the fastest
"crafted" transition.

Variants: double-flash (two 1-frame flashes 80 ms apart) for impacts — **also held under the OE-1b fence above**;
color-flash (scene B's dominant color) to pre-tint the arrival.

## 4. Iris wipe

Circular mask: shader or stencil circle whose radius animates.
Out: radius full→0 over 0.45 s, ease-in (accelerating close feels
decisive). Hold 0.1 s on the point. In: 0→full over 0.5 s, ease-out.
Center the iris on the subject (the character's face, the portal) —
an iris to screen-center is generic; an iris to the subject is
storytelling. Edge: 2–4 px soft ring, or a hard pixel-art stepped edge
for retro scenes (radius quantized to 4 px steps).

## 5. Match cut on motion

No effect at all — cut on matched motion. Requirements: subject at a
matched screen position (±10%) and moving in the same direction at the
cut. Best cut points: jump apex (velocity ~0, maximal forgiveness),
impact frame (masked by juice), camera whip mid-pan (motion blur hides
everything). In the video, dream edits land mid-glide so the creature's
velocity carries across the cut. If you can't match, don't use this —
a mismatched match-cut is worse than a plain cut.

## 6. Push/slide with parallax

Scene A slides out (ease-in, 0.35 s) while scene B slides in from the
opposite side (ease-out, 0.45 s, starting 0.1 s later so they overlap).
Parallax: each scene's layers offset by depth — foreground moves 1.3×
the slide distance, background 0.6×. The differential is what sells
"traveling" vs "sliding a card." Direction semantics: push left = forward
in a sequence; push up = ascending/dreaming; push down = returning.

## 7. Scale-punch through

Under any flash/wash: camera scale 1.0→1.06 over the passage (0.3 s,
ease-out), then settle 1.06→1.0 on arrival (0.4 s, ease-in-out). The
punch is subliminal (6%!) but the inner ear reads it as passing
*through* something. Never punch without a masking effect — a naked
zoom reads as a mistake.

## 8. Particle handoff

A signature stream — petals, sparks, spores — flows through the end
of scene A (departure: stream thickens, 0.3 s), the cut happens inside
the stream, and the same stream (same color, same drift direction)
thins out as scene B arrives (0.5 s). Continuity of the particle
system across the edit tells the brain "same world, new place."
Implementation: the stream is owned by the transition manager, not by
either scene, and persists across the swap.

## Timing skeleton (reference)

```
0.00  departure begins (anticipation nudge if needed)
0.20  passage begins (bloom/wash/flash/iris)
0.45  hidden swap (for wash/iris) or visible cut (flash/match)
0.70  arrival settles (scale 1.03→1.0, particles clear)
1.00  done — input/timers resume
```

Scale the skeleton: ×0.6 for menus, ×1.3 for dream sequences.
