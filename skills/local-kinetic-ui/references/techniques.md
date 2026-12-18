# Kinetic UI — Techniques

Mechanism-level detail. Times in seconds at 60 fps.

> **OE-1b fence (D-785, extended here 2026-12-01, U-MEDIA).**
> OE-1b binds everywhere in this file, not only in
> `slint-procedures.md` P5: no technique here is a luminance
> flash or strobe. Rapid luminance flashing is an automatic
> Block under `local-review-ui-motion`'s OE-1b override
> (the gate of record); dynamic-stage landings are held
> until slower, flicker-free clips pass the Owner's eye.
> Per-section notes below mark the prescription points.

## 1. Typewriter

Reveal characters on a schedule, not a fixed rate:

```
base interval: 1/45 s per char (~45 chars/s — brisk but readable)
',' → +0.15 s     '.' '!' '?' → +0.30 s
'…' or '...' → +0.55 s        paragraph break → +0.40 s
```

Implementation: precompute a reveal-time per character index at line
start (walk the string, accumulate). Each frame, reveal all chars with
`reveal_time <= now`. Blinking continue-cursor (▾ or _) at line end:
2-frame blink at 1.8 Hz once the line is complete. (OE-1b note:
1.8 Hz is under P5's >3 Hz line and the blink is a small
cursor, not a fullscreen luminance pattern — it stands.) Per-character pop:
newest char scales 1.3→1.0 over 90 ms (easeOut) — subtle, sells the
"typing" rather than "appearing." Optional: soft tick sound per char,
pitched ±10% random (coordinate with audio owner).

Skip: any advance input completes the line instantly (reveal all) —
never make the player wait through text twice.

## 2. Dialogue panel

RPG box: dark rounded panel, 2 px light border, slides up 12 px +
scales 0.92→1.0 with easeOutBack over 220 ms. Portrait (left, 64–96 px)
pops 60 ms after the panel; name tag above the portrait. Lines queue;
panel persists across lines in one conversation (no re-pop per line —
re-popping every line is jittery). Panel exit: scale 1.0→0.92 + fade,
180 ms ease-in.

## 3. Personality progress

The bar lies a little, charmingly:

```
displayed = actual eased: fast 0→70% in first 40% of the time,
            crawl 70→99% over the next 50%, stall at 99% up to 2.5 s,
            then snap 99→100% in 150 ms with a completion pop.
```

Status lines cycle every 0.8–1.4 s from a curated list with escalating
personality ("unpacking petals.chr" → "unpacking wonder.dat" →
"almost there" → "okay, actually now"). Bar fill: striped/barber-pole
texture scrolling during activity, freezing during the stall (the
freeze is what makes the stall *honest*). Percentage counts with
easeOut (not linear) — digits visibly decelerate into the stall.
Completion: small particle puff + panel exits with a hop. ~~bar flashes white 2 frames~~ — **removed form (2026-12-01, U-MEDIA): a white completion flash is a luminance flash and is OE-1b-fenced (see header); the puff + hop carry the beat.**

## 4. Glitch text

**OE-1b fence:** a burst is a text *offset* effect (RGB split,
slice offsets, char scramble), never a luminance flash;
full-screen or repeated >3 Hz glitch patterns are prohibited
outright (P5's fence, restated at the prescription point).

2–6 frame bursts, triggered on "system voice" lines or impacts:

```
- RGB split: render the text 3× (red/cyan offset ±2–3 px), 2 frames
- Slice offsets: 2–4 horizontal slices shifted ±4–12 px, 1–2 frames
- Char scramble: 10–20% of chars replaced with random glyphs, 1 frame
```

Then clean for 0.5–2 s (randomized) before the next burst. Never glitch
during the player's first read of critical information — glitch the
repeat, the header, or the voice that deserves it.

## 5. Text disintegration

The signature move (~2:06): subtitle glyphs become particles. Per
glyph (or per word, left to right, 60–120 ms apart):

```
- glyph fades 1.0→0 over 0.25 s while 6–12 particles spawn from its
  bounding box with upward-outward velocities (40–140 px/s), drag 3/s,
  life 0.5–0.9 s, glyph-colored, additive
- slight upward drift bias (like embers) + 1–2 sparkle flashes
```

Trigger at the emotional beat (the pass, the reveal), not on a timer.
Reform option: particles can converge back into the glyph (reverse the
velocities, ease-in) for "reassembly" — the video melts "…the next
word." down to "word." then reforms it as a robot icon. Reassembly is
just disintegration played backward with an ease-in gather.

Implementation note: needs per-glyph positions — use a text layout
that exposes glyph rects (or monospace math: `x = col * advance`).

## 6. Count-up

Scores/percentages: `shown = target * easeOutCubic(t)` over 0.6–1.2 s,
rendered as integers. For large scores, digit-roll: each digit column
scrolls 0→9→target like an odometer (stagger columns 40 ms apart,
right to left). Tick sound per increment step (audio owner).

## 7. Emphasis pop

On the keyword's reveal (typewriter) or on line completion: the word
(or its text entity) scales 1.0→1.25 over 120 ms easeOut, holds 80 ms,
settles 1.25→1.0 over 200 ms easeInOut. Color-flash the word simultaneously
(key palette color, 150 ms). One pop per line maximum — two pops is
shouting.
