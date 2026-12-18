---
name: local-pixelfx
description: >-
  Deterministic code-authored pixel effects asset-free: pure/fixed-step
  functions of t into colour (hard ramp-stepped, dithered/truly translucent
  alpha) + additive light (glow, pools, impact), composited over scene: colour
  + light. `act` block (bodies): pose keys, wind-up pre-t=0, release pose,
  hits {t, stop, shake, amp, push} (hitstop freeze, target reaction), readable
  sans effect code. Loop (1-line direction, draft, contact sheet, look, fix
  worst, rerender; 3+ rounds); lint (spills, seams, unseeded randomness, slow
  frames, act order); quality (lines/light not fills, translucent volumes,
  phased choreography, reads at 1x); sprite-sheet export: transparent grid +
  Aseprite JSON (rects, durations, fps, loop, pivot, act). Use
  creating/reviewing pixel, impact/spell/weather/UI effects, chained moves, or
  game juice for torogao/lumen. Trigger keywords: pixel VFX, pixel effects,
  act model, hitstop, wind-up recovery, two-buffer compositing, light buffer,
  contact sheet, sprite sheet export.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  category: animation-motion
  content_label: sfw
---

# PixelFX — code-authored pixel effects with acted timing

An effect here is a small piece of code, not an image. It can be played
live, recoloured, mirrored, reseeded, chained into a move, and rendered to
a sprite sheet for any engine — because nothing in it is baked. Two ideas
carry the whole method: the **two-buffer frame** (colour + light) and the
**act** (the body's timing around the effect, as data). Everything else is
the discipline that keeps those two honest: seeded determinism, a fixed
simulation step, and a render–look–fix loop with a lint gate.

**Provenance.** Adapted clean-room from patch-gg/pixelfx
(github.com/patch-gg/pixelfx, MIT, © 2026 Patch and © 2026 Hugo Duprez;
seat LICENSE and NOTICE verified 2026-12-16 in the linkwalk2 tranche-1
build — see the programme record). The upstream NOTICE credits the act
mechanism's origin to Hollow Crown (MIT, © 2026 rehan-remade) and the
particle-simulation techniques to Sprite Fusion's open-source pixel VFX
(MIT, © 2026 Hugo Duprez); those credits travel with the mechanisms.
**Non-transfers:** the upstream JS library and its effect catalogue are
not copied or depended on — mechanisms are re-expressed here for estate
implementation in torogao/lumen; the upstream installer and publishing
CLI/flow are **never** run or adopted (estate distribution is its own
route); the gallery font in the upstream repo is **not** under its MIT
licence (per its NOTICE) and is excluded entirely — no font material was
read for, or is carried by, this skill; no specific game's sprites,
characters, or logos are ever recreated.

## 1. The frame: two buffers

Every effect draws into a frame of two same-size buffers:

- **Colour buffer** — the pixels themselves: opaque, dithered-alpha
  (ordered threshold, e.g. a 4×4 Bayer pattern), or truly translucent.
  Colour is built from **hard ramp steps** (a palette ramp, dark → bright);
  softness lives in the light buffer and in translucent volumes, never in
  smooth colour gradients — gradients are what makes pixel work read as
  vector art.
- **Light buffer** — additive glow only: hot cores, pools on the floor,
  light along arcs and beams, the flare at the moment of impact. Hot
  things look hot because of the light buffer, not because their colour
  pixels are bright.

Compositing is `colour over the scene, plus light`. Draw order supports a
back pass (what goes behind a character, or the far half of a floor ring)
and a front pass, so one effect can wrap a body. Several effects may share
one frame. The frame contract is small and inspectable — width, height,
origin/pivot, colour, light — and is the unit that gets exported (§5).

## 2. Two kinds of effect

- **Pure effects** — the frame at time *t* is a function of *t* alone.
  Loops, auras, portals, beams, ambient critters. Because there is no
  state, a loop is seamless by construction when its cycles are built
  from whole-period functions (phase-wrapped noise, `sin(phase · 2π · n)`).
- **Simulated effects** — particles, debris, smoke, fire: state stepped at
  a **fixed step (120 Hz reference)**, so behaviour is identical at any
  display rate. Spawning happens in the step, drawing reads state.

Both kinds share the contract:

- **Local coordinates.** (0, 0) is the anchor — the caster's feet, the
  impact point, the base of the flame. Directional effects face right;
  ground effects stand on y = 0. Mirroring (`flip`) and rotation are the
  host's/painter's job, not the effect's.
- **Options are data:** a palette ramp (any length, resampled to the
  effect's working depth), a seed, and the effect's own knobs. Reserved:
  position, flip, angle, light strength.
- **Deterministic.** Every random draw comes from the seeded generator
  carried in the options. Unseeded randomness is a lint failure (§4),
  not a style choice — frame *N* must be identical every run (D-1397).
- **Endings.** A one-shot draws nothing at t = duration: set the duration
  long enough for the last smoke to clear, and let the tail shrink,
  dither out, or fall away rather than pop off.
- **Actor effects** may read the host character's silhouette/pixels in
  local space (recolour for frozen/poisoned/stone, outline for auras) and
  may declare how visible the character itself is over time.

## 3. The act — the body around the effect, as data

An effect alone looks like a sticker. The act is the data block that says
what the body does around it, so the *timing* survives even when the host
has its own character and never runs the effect's drawing code:

```
act = {
  target:  { x } | targets: [ { x }, … ] | false,   // who takes the hit
  poses:   [ [t, pose], [t, pose, "snap"], … ],    // keyed poses, see below
  hits:    [ { t, stop, shake, amp, push, … } ],   // contact records
  dust:    [ { t, x, n, dir } ],                   // secondary set-dressing cues
}
```

- **Time is the effect's own.** t = 0 is the effect's first frame, so a
  negative key is a **wind-up** before the effect exists. A one-shot's act
  may run past the effect's end (recovery); a loop's keys run 0..duration
  and match at both ends.
- **Poses say only what differs from standing easy.** A pose names
  end-effector targets (hands/feet in px from the feet), crouch, lean,
  turn/yaw, and what is held and at what angle; the skeleton between them
  is solved, not authored. Between keys, limbs move in **held 12 fps
  steps** while the body's root position stays smooth — held drawings,
  gliding root. Arrival modes per key: smooth (default), `out` (fast in,
  settles), `in` (slow start), `line` (constant speed), `snap` (hold the
  previous pose, jump on the key).
- **Hits are records, not code:** at time `t`, freeze *everything* —
  effect, caster, target — for `stop` seconds; shake by `amp` px for
  `shake` seconds; the target takes `push` (negative rocks it toward the
  caster), an optional flash, a status `skin` (a named tint state: ice,
  shock, holy, shadow, poison, …), and a shiver. Hit keys are lined up
  with the effect's own timing constants, never eyeballed separately.
- **Moves are chains:** a move composes effects as timed cues (charge →
  projectile whose position is a function of time → blast at the target),
  reusing other effects' acts with their keys shifted. Author a move, not
  a bigger effect, when the request is an attack.
- **What sells an act:** a wind-up in the *opposite* direction to the
  blow; a big silhouette change on the release frame; a freeze on contact
  scaled to weight (roughly 0.03–0.20 s, longer = heavier); follow-through
  that overshoots; weapon tips and effect origins that actually meet
  (the hand is lined up with where the effect fires from). Bodies have
  fixed bone lengths — step the body in rather than stretching an arm,
  keep a bend in the elbow, and let a swung weapon lag the hand so it
  whips. Host-side, the same records drive any character: play the
  attacker's animation `windup` seconds early, and at each hit, stop
  updating the world for `stop` seconds.

This is the estate's anticipation/hitstop/recovery choreography in data
form — the secondary-motion layer the fluidity programme (tiers F3a–c)
measures. `local-game-feel-juice` owns the general technique inventory;
this section owns its pixel-effect data contract.

## 4. The authoring loop and the lint gate

1. **Say it in one line** with art direction: what it is, how it moves,
   its palette, its timing. ("A frost nova: crystals erupt in a ring from
   the feet outward, a white flash at the centre, shards spin off, the
   floor stays frosted and fades.")
2. **Find the closest existing effects first** and read their techniques;
   most requests are an existing effect with different options (palette,
   seed, flip, angle, light). When the direction is open, draft several
   genuinely different takes, render all, and choose from the sheets —
   never from imagination.
3. **Draft → render a contact sheet → look → fix the worst thing →
   re-render.** Three rounds minimum; a showpiece takes more. Judge at
   1× (the size it ships) and zoomed; judge motion from consecutive
   frames or a full-speed preview, not from a contact sheet's samples.
4. **Act it out** if a character is involved (§3).
5. **Lint until clean.** The check list:
   - drawing outside the canvas / effect spills past its frame;
   - a one-shot that does not end empty; a loop with a visible seam;
   - unseeded randomness anywhere;
   - a frame that exceeds its time budget (slow frames);
   - in an act: keys out of order, unknown pose fields, hands that
     teleport between keys.
6. Delete the drafts not kept. The kept effect, its seed, and its options
   are the record.

Common reads and their fixes: mush at 1× → fewer colours, clearer
silhouette, one focal point, bigger shapes. Speckle inside shapes →
threshold the noise harder, no noise on small shapes. Floaty, no punch →
fast-in/slow-out easing, a 1–2 frame bright hero frame at release,
shorter total time. Stiff/mechanical → vary every particle's size, speed,
delay, and life; add secondary motion. Washed out → less light-buffer
strength, darker edge steps, white reserved for the hottest core.
Checkerboard smoke → smoke is a translucent volume lit on top, never a
dither pattern. Seam at loop wrap → rebuild the cycle from whole-period
functions.

## 5. Export as data

For hosts that cannot run the effect live, render it once to a sprite
sheet: a transparent PNG grid plus a JSON sidecar in the common
Aseprite-style shape — per-frame rects and durations, and a meta block
carrying fps, loop flag, frame size, column count, **pivot** (the effect's
origin — set the host's pivot from it), and the **act** (§3) so the timing
travels with the pixels. Import with nearest-neighbour filtering and no
compression, and play at the recorded fps. Glow is baked into an exported
sheet as colour-with-alpha, which reads as additive over dark scenes; for
bright scenes keep the effect live or render a recoloured variant. This
export shape is also a clean reference format for representing extracted
2D effects from corpus titles.

If a host needs the effect *live* but cannot run the reference
implementation, port the effect: pure effects port as a function of time;
simulated ones port their fixed-step particle state. Keep the two-buffer
split, the ordered-dither alpha, and the ramp lookups, and verify the port
against the original side by side, frame by frame.

## 6. The quality bar

1. **Lines and light, not fills.** Build from 1 px rims, rings, trails,
   and sparks; let the light buffer carry brightness. A large flat area
   of saturated colour is almost always wrong: white-hot cores and edges,
   tinted middles, deep colour only in shadow.
2. **Light everywhere it is earned.** A big soft pool at low strength, a
   tight hot one at the core, light on sparks and glints, a flare that
   rises at impact and falls away, a warm or cold pool on the floor while
   something burns or freezes.
3. **Translucent volumes.** Smoke, vapour, dust, and mist are soft,
   lit on top, swelling and thinning — never a dithered checkerboard.
4. **Real motion.** Sparks stretch with speed, fall, and bounce; debris
   tumbles, bounces, settles, and fades; fire rises and cools into smoke;
   things that land kick up dust. Drag separates the fast burst from the
   slow drift.
5. **Phased choreography.** Anticipation/charge (things gathering in) →
   release (hero frame, flare, burst) → spread → hold (twinkles, embers)
   → break/melt → long decay. Many small events, each varied.
6. **Depth.** Floor rings are flat ellipses split into back/front passes
   around the body; back rows are dimmer than front rows.
7. **Timing.** Fast attack, slow release. Big effects linger (seconds)
   while smoke clears; hits are snappy (a few hundred ms) but still carry
   follow-through.
8. **Reads at 1×**, one clear focal point, no speckle inside shapes.
9. **Original.** Generic motifs are fine; a specific game's sprite,
   character, or logo is never recreated.
10. **Clean.** Fits its canvas, ends empty or loops clean, deterministic,
    inside its per-frame time budget, lint-clean (§4).

## 7. Adjacent estate skills (integrate, don't duplicate)

- `local-game-feel-juice` — owns the general juice inventory (hit-stop,
  trauma shake, bursts, debris) across media; this skill is its
  pixel-medium, data-first specialisation. Do not restate its inventory.
- `local-pixelcore-animation` — owns composing whole pixel frames
  (planes, surfaces, computed scene light); this skill owns the
  transient effects that play *inside* such frames and their two-buffer
  compositing.
- `local-animate-a-character` — owns character route selection and
  gates; an act's poses are authored under its identity/pose discipline
  when the character is an estate character.
- `local-motion-design` — owns duration/easing/choreography judgement;
  act timings and effect phases are set from its tables.
- `local-frame-exact-capture` — owns deterministic capture; contact
  sheets and previews here are produced through it.

## Activation

<skill_resources>
</skill_resources>

- **Dedup:** the harness tracks activated skills per session. If already
  in context, skip re-injection.
- **Subagent delegation:** fine for drafting variant effects or censusing
  existing effects for reuse, but keep the look/fix rounds and the act
  timing in the main session — effect judgement does not parallelize.
