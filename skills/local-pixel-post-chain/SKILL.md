---
name: local-pixel-post-chain
description: >-
  Specify a 2D/pixel post-processing chain as event-driven data for the
  estate's 2D render surfaces: shockwave ripples with a ripple history
  buffer, lens bends, chromatic aberration with event kicks, bloom from a
  bright pass plus an emissive layer, a light map for pixel art, heat haze,
  wet-floor shimmer, dithered fog and effect alpha, and a closing
  grade/vignette/grain/flash/fade stage — every effect kicked by named
  events and decayed in a fixed-step deterministic loop. Trigger when the
  Owner asks for post processing on a 2D or pixel-art surface, a ripple or
  distortion on hit or selection, bloom or a light map for pixel art, heat
  haze, wet-floor shimmer, dithered fog, or wants a scene's post effects
  written down as a record instead of tuned live in a renderer.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  content_label: sfw
---

# Pixel Post Chain

## Purpose

A 2D scene can be fully drawn and still read flat: hits land without a
visible aftermath, selections change without the room reacting, fire
does not bend the air above it. This skill specifies the screen-space
pass that supplies that aftermath — not as renderer code, and not as a
bag of shader tricks, but as one **ordered chain record**: data that
names the input layers, the stages in order, the per-area settings, and
the events that disturb the chain, in a form any estate 2D render
surface can consume and replay exactly.

Plain-English version: the game decides *what happened*; the chain
record decides *how the picture carries it, and for how long*. An event
injects an impulse into a named stage; a fixed-step loop then decays
every impulse by a stated rule, so overlapping events blend instead of
cancelling or stacking without bound, and the picture at any frame can
be recomputed from the record alone.

Two disciplines run through everything below:

- **Frozen-spec determinism (D-1397).** Chain state at frame N is a
  pure function of (chain record + event list + N). No wall-clock time,
  no unseeded randomness, no per-rendered-frame decay anywhere in the
  chain. Grain, shake offsets, and flicker are derived from the frame
  index and the record's seed, never sampled live.
- **The chain is data, not a drop-in.** A renderer implements the stage
  semantics once; a title, scene, or area contributes only its record.
  Tuning a scene means editing its record, never forking the chain.

## Where it sits

- **Game-feel juice decides the event; this chain renders its
  aftermath.** `local-game-feel-juice` owns the moment — the timing
  skeleton (anticipation → action → overshoot → settle), hit-stop,
  trauma/shake, particle spawns, and which of its techniques a moment
  earns. When a juice moment also has a screen-space consequence, juice
  nominates an impulse (stage, position, magnitude) and this chain owns
  the resulting post state: its rise, its overlap with other impulses,
  and its decay. Juice does not reach into stage parameters directly,
  and the chain never invents an event of its own.
- **Hit-stop and shake stay upstream.** Hit-stop is a game-loop state
  the chain *obeys* (see decay ordering below); shake is a camera
  offset the chain *consumes* as an input, applied to every world layer
  and never to the HUD. The chain creates neither.
- **Ambient life feeds it, it does not replace it.** Flickering lamps,
  drifting motes, and breathing light shafts from `local-ambient-life`
  are drawn into the chain's light, emissive, and scene layers; the
  chain is what makes that light bloom, bend fog, and grade as one
  picture.
- **Clip export consumes the frozen record.** When the chain feeds a
  clip, the clip route (see `local-clip-export`) steps this same
  fixed-step function frame by frame — there is no separate "video
  version" of the chain with different behaviour.

## The chain, in order

Displacement comes first and moves a single lookup coordinate, so every
layer sampled through it stays registered with every other. Stages that
must not be displaced (vignette, grain, HUD) sample the undisplaced
coordinate. The order is part of the record's meaning: reordering stages
is a new chain, not a tuning change.

| # | Stage | What it does to the picture |
|---|-------|-----------------------------|
| 0 | Bright pass + bloom (computed, applied at stage 8) | Thresholds the *lit* scene, adds the emissive layer at full weight regardless of threshold, blurs at two radii (tight at quarter resolution, wide at eighth) |
| 1 | Shockwave ripples | Each live ring displaces the lookup radially around its centre, strongest at its expanding crest, and adds a small fringe to the aberration amount at the crest |
| 2 | Lens bends | Each live lens pulls the lookup toward its centre (magnification), with a slow radial shimmer; bounded so the centre never folds over itself |
| 3 | Heat haze | Lookup wobbles by a small, fast, summed-sine offset, gated by a warmth key derived from the wide bloom — only clearly warm, saturated glow shimmers; white, gold, and violet light do not |
| 4 | Wet-floor shimmer | Below the recorded floor line only, the lookup shifts horizontally by summed sines of the vertical coordinate, ramping in just below the line so the floor's lip stays crisp |
| 5 | Chromatic aberration | The scene layer — and only the scene layer — is sampled three times along the radial direction from screen centre: red outward, blue inward, green at the lookup. Zero at the centre, growing toward the corners |
| 6 | Light map | The sampled scene is multiplied by the light layer (mid-grey = as painted, darker = unlit, brighter = up to a capped gain). Fog (stage 7) and bloom strength read this lit value |
| 7 | Dithered fog | Two drifting noise sheets at different scales, speeds, and camera-parallax factors, thickest toward the floor, quantised to the art grid and posterised to a small number of levels with ordered dither. Fog is scaled by lit-ness, so it shows inside light pools and shafts and stays invisible in darkness |
| 8 | Effect layers + bloom composite | The unlit effect layers are mixed in with their soft alpha converted to ordered dither on each layer's own texel grid; the stage-0 bloom is added, at reduced weight over effect pixels so effects keep their silhouette |
| 9 | Grade / frame (closing stage) | Desaturation toward a cool grey, a per-area tint, an S-curve, vignette, then grain on a fine grid — all on the undisplaced coordinate |
| 10 | HUD, flash, fade | The HUD is composited last, undisplaced, ungraded, and ungrained. The flash stage then adds its bounded luminance term, and fade multiplies the whole frame |

## Chain-record field catalogue

A chain record is a single versioned document. Fields marked **state**
are not authored per scene — they are the deterministic runtime state
the record's rules produce, serialised so a frame can be inspected,
hashed, and replayed.

### Header

| Field | Meaning |
|-------|---------|
| `version` | Record schema version; a renderer refuses a version it does not implement |
| `art_grid` | The pixel-art resolution (e.g. 480×270) and the integer scale to output; dither and fog quantise to this grid, never to screen pixels |
| `output_size` | Output width × height; chosen so the fractional layer sizes below come out whole |
| `fixed_step` | The step duration (1/60 s is the estate default); all decay is per step |
| `seed` | Record seed from which grain patterns, flicker phases, and any per-step offsets are derived as functions of frame index |

### Input layers

| Layer | Relative size | Sampling | Cleared to | Contents |
|-------|---------------|----------|------------|----------|
| `scene` | full | nearest | the art itself | Everything lit: world, characters, props, motes that should exist only inside light |
| `emissive` | quarter | linear | black, drawn additively | Deliberate glow only: flames, gems, runes, spell cores, shaft haze. This layer, not a low threshold, is where bloom comes from |
| `light` | quarter | linear | the area's ambient colour, every frame | Additive radial lights, flattened floor pools, and shaft shapes on top of the ambient. Never transparent black — the light layer is a multiplier, so black means a black scene |
| `fx` | art grid | nearest | transparent | Unlit effects: sparks, embers, slashes, projectiles. Not lit and not split by aberration; soft alpha becomes ordered dither |
| `fx_full` | full | nearest | transparent | Hand-drawn full-resolution effect frames, treated as `fx` at screen resolution |
| `hud` | full | nearest | transparent | UI and text. No stage except flash and fade may touch it |

Two feeds cross between layers by rule, not by authoring: a small fixed
fraction of the `fx` layer is added into the `light` layer (a passing
blade or spell lights the wall behind it), and selection or focus is
expressed *in the light layer* — unchosen items are multiplied down,
the chosen one gains a warm floor pool and a deliberately low key, so
contrast is built by sinking the others rather than clipping the chosen
one to white.

### Per-stage parameters (record data)

Starting ranges, in screen-relative units; per-area records tune within
them.

| Stage | Fields | Working range / rule |
|-------|--------|----------------------|
| Ripples | `ring_width`, birth ease-in distance | Width ≈ 0.05 of screen height (≈ 0.07 when a selection must read at a glance); strength eases in over the ring's first ≈ 0.08 screen heights of travel so a ring is never born at full push on top of the figure that caused it |
| Lenses | per-lens `{ centre, radius, strength }` (state, see below) | Radius 0.05–0.09 screen heights; strength ≤ 0.5 — well under the fold-over point, with headroom for the shimmer multiplier |
| Aberration | `aberration_base`, plus the kicked value (state) | Base ≈ 0.006 (a few pixels of split at the corners of a 1080p frame, none at centre) |
| Bloom | `bloom_threshold`, `bloom_knee`, `bloom_amount` | Threshold high, 0.88–0.93 indoors and higher outdoors, so painted pale surfaces do not bloom; knee ≈ 0.18; amount ≈ 0.42–0.62 before the composite's fixed reduction |
| Light map | `ambient` (per area), per-light `{ centre, radius, colour, alpha, flatten, tint }` | Mid-grey ambient = neutral; darker ambients need proportionally stronger lights. `tint` 0.3–0.5 is what turns a room toward a fire's colour instead of merely brightening it; floor pools flatten to 0.25–0.45 |
| Heat haze | `heat_amount`, warmth-key thresholds | Amount ≈ 2 px at 1080p when the warmth key is fully met; the key itself is renderer-fixed (see below) |
| Wet floor | `floor_line` (fraction from the top), `wet_amount` | 0.17–0.45 per area, 0 on dry floors. The stage has no mask: only floor may sit below the line, or the area sets `wet_amount` to 0 |
| Fog | `fog_colour`, `fog_amount`, sheet scales/speeds/parallax | Amount 0.42–0.62 in play areas, 0 in menus that are not rooms |
| Grade | `desaturate`, `tint`, `curve`, `vignette`, `grain_amount` | Tint within ±6% per channel; vignette 0.16 (bright play) to 0.42 (menus); grain ≈ ±1.5%, under the HUD |

### Dynamic state (produced, not authored)

| State | Shape | Rule |
|-------|-------|------|
| `rings[]` | Ordered history buffer, capacity 4, each `{ centre, radius, strength }` | New rings append; when full, the oldest is dropped. The stage sums all live rings, so crossing rings interfere where they meet — that interference is intended, and the history buffer is what makes it possible. Pruned when strength falls below ≈ 0.0005 |
| `lenses[]` | Per-frame list, capacity 4, each `{ centre, radius, strength }` | Not persisted across frames: each frame, the owners currently on screen (an orb, a charging spell, a projectile) re-declare their lens while drawing. A lens that stops being declared ends — and its owner ends it with a ring in the same step, so a bend never simply vanishes. Every lens must have a visible source in the light and emissive layers; a bend with no source reads as a rendering bug |
| Scalars | `aberration_kick`, `flash`, `fade` | Raised by events with a max-rule (see below), decayed per step |

## Event and decay semantics

**Events inject impulses; nothing scripts an effect timeline.** An
event is a record entry `{ step, kind, position?, target_stage,
magnitude }` in the event list that accompanies the chain record for a
replay. Kinds are game moments — impact, hit taken, spell burst, door,
selection change, selection confirm, thunder, death — and each kind's
impulse pattern is stated once, in the record's event table:

- **Rings are physical force** — impacts, bursts, doors, a selection
  that lands. Magnitudes, as lookup push at the crest: ≈ 0.011 for a
  small spell impact, 0.014–0.018 for a quiet UI tick, 0.022 for a
  ground slam, 0.026–0.030 for a full-screen choice that must read,
  0.045–0.055 only for a major spell, quake, or boss-scale event. UI
  ripples above ≈ 0.03 read as an error, not emphasis.
- **Aberration is shock to the viewer** — being hit, a choice, thunder.
  Kicks ≈ 0.012 (hurt) to 0.030 (confirm), applied to the kicked value
  over the resting base. A small persistent addition while the player
  character is dead is a legitimate standing entry, stated in the
  record, not hacked into the renderer.
- **Flash is light** — bursts, hits, confirms — and is the most
  restricted of the three (Operating Rule 1). ≈ 0.05–0.12 for hits,
  ≈ 0.25 reserved for once-a-scene moments. Most moments use one or two
  of the three channels, rarely all three.
- **Selection changes fire on change only.** Re-selecting the already
  selected item injects nothing. The ring originates at the item's
  centre, never at the pointer position.

**Combination rule.** Scalar impulses combine by maximum, never by
addition and never by overwrite: a small event arriving during a large
one in flight leaves the large one untouched, and the decay that
follows is a single smooth release. Rings combine by summation in the
stage itself, bounded by the history capacity.

**Decay rule.** Every impulse decays exponentially inside the fixed
step, by these half-lives:

| Quantity | Behaviour per step |
|----------|--------------------|
| Ring radius | Grows at 1.5 screen heights per second |
| Ring strength | Half-life ≈ 0.22 s |
| Aberration kick | Half-life ≈ 0.12 s |
| Flash | Half-life ≈ 0.10 s — subject to Operating Rule 1's bounds, which override any table value |
| Camera shake offset (upstream input) | Half-life ≈ 0.08 s, chosen in the step, snapped to whole art pixels |

Exponential decay is the rule because it never overshoots, needs no
authored end time, and makes overlapping events blend for free.

**Hit-stop ordering.** Decay runs *after* the hit-stop check in the
step. While hit-stop is active the step advances neither the world nor
the chain, so an impulse holds at its peak for the hit-stop's duration
and releases afterwards. Moving decay before the check, or running it
per rendered frame, breaks both the feel and determinism and is a
defect, not a variant.

**Distance is measured in screen heights, aspect-corrected both ways**
— out when measuring (so rings are round), back when converting the
push direction to lookup units (so the push is not stronger sideways
than vertically).

## Operating rules

1. **OE-1b fence — the flash stage and every luminance kick are
   bounded and slow, never strobing (D-785).** OE-1b SAFETY HOLD (the
   Owner, 2026-11-03, D-785): dynamic-stage transitions must be slower
   (epilepsy/seizure risk); `local-review-ui-motion`'s OE-1b override —
   the gate of record — makes any rapid luminance flashing or strobing
   pattern an automatic Block in any surface. Applied here, as an
   operating rule of this chain and not an optional flag:
   - the flash stage's magnitude is capped per event kind (table
     above), its decay is the fixed exponential in the record, and no
     event pattern may re-kick flash — or any stage that raises overall
     luminance, including bloom amount and light-map flashes — at a
     rate or in an alternation that produces repeated luminance pulses;
   - a single bounded rise-and-decay is the only permitted flash shape:
     no oscillation, no alternating light/dark cycling, no train of
     flashes standing in for one;
   - where a moment needs more weight than the fence allows, the weight
     moves to a non-luminance channel — a ring, aberration within its
     bounds, particles from the juice layer — never to a faster or
     repeated flash;
   - player-facing comfort settings (below) may only tighten these
     bounds, never loosen them.
2. **Determinism is not negotiable.** Decay, offsets, grain, and
   flicker are functions of the step index and the record seed. A chain
   implementation that reads a clock or an unseeded random source is
   not this chain, however similar it looks.
3. **The HUD is exempt.** No displacement, no aberration split, no
   grade, no grain. Anything that must stay crisp — text, sparks,
   projectiles — belongs in a layer the relevant stage does not touch;
   that layer discipline, not per-object flags, is how crispness is
   kept.
4. **Dither lives on the layer's own grid.** Ordered-dither cells are
   the owning layer's texels, computed in *displaced* lookup space.
   Cells taken from screen pixels, or from the undisplaced coordinate,
   produce speckle finer than the art that crawls during ripples.
5. **Bloom is authored, not found.** Keep the threshold high and draw
   glow deliberately into the emissive layer. Lowering the threshold
   until ordinary walls bloom is the cheap version of this chain and is
   not permitted as a substitute.
6. **Guard the degenerate cases in the renderer, once.** Normalising a
   zero-length offset, dividing by a zero radius, or blurring a texture
   containing a NaN each turn one bad pixel into a black frame; the
   renderer's fixed epsilon guards are part of its constants (below),
   not per-scene settings.
7. **Player settings scale, never rewire.** Aberration, bloom, grain,
   and fog each expose an off / reduced / full scale applied to the
   record value at consumption time; a reduced-flash setting caps
   flash harder. Settings never change stage order, decay rates, or
   the record itself.
8. **A bypass view is mandatory kit.** Every consumer of a chain record
   can render the raw layers with the chain disabled, and every tuning
   change is judged against that bypass — including diffing the same
   frame with a single subtle stage (haze, fog, wet) on and off, since
   those stages are proved by their diff, not by eyeballing the
   composite.
9. **Upload discipline is part of the design.** Full-resolution layers
   are large; a consumer uploads a layer when it changed, reuses its
   storage, and treats the quarter- and art-grid layers as the cheap
   ones. A chain record that requires re-uploading every layer every
   frame has failed its performance budget by construction.
10. **Never write to a game repo as part of this skill.** Deliver the
    chain record and its guidance; integration into a title is a
    separate authorized task.

## Record data vs renderer constants

This split is what lets chain parameters survive the clip-export route
unchanged: everything a scene may tune is in the record and travels
with the frozen spec; everything fixed is versioned with the renderer.

| Record data (travels with the scene / clip) | Renderer constants (fixed per renderer version) |
|---|---|
| Stage order and stage enable flags | The ordered-dither matrix |
| All per-stage parameters and per-area settings in the catalogue above | The two blur kernels' tap weights and spreads |
| Ambient colour and every light's fields | The warmth key's channel ratios for heat haze |
| Event table: kind → stage, magnitude, position rule | The epsilon guards against zero-length / zero-radius degenerate cases |
| Decay half-lives and ring travel speed | Texture filtering choices per layer class and the light layer's multi-tap read pattern |
| History capacities (rings, lenses) and prune thresholds | The S-curve's implementation form (its *amount* is record data) |
| `art_grid`, `output_size`, `fixed_step`, `seed` | Aspect-correction and coordinate-flip handling — one place in the renderer, never at call sites |

**Phone-playable output discipline.** When the chain feeds a clip, the
export steps the record's fixed step exactly — frame N of the clip is
chain state at step N, rendered — so a clip is a replay, not a
recording, and two exports of the same record + event list are the
same clip. No parameter may depend on display refresh rate, device
pixel ratio, or real elapsed time, because none of those survive the
trip to a phone; parameters stated in screen heights, art pixels, and
steps do. The exported file follows the estate's clip discipline
(phone-playable MP4, per `local-clip-export`), and the chain is judged
at phone scale before it is called done: a ripple or fringe that only
reads on a desktop monitor is tuned up in the record or dropped.

## Validation note (future proof — not yet run)

This skill is a specification; nothing in it is claimed proven until a
future lane runs, and reports, the following:

1. **Scripted drive.** Pick a named 2D scene with fire, a wet floor,
   and a selectable element, freeze its chain record, and drive it with
   a scripted event list covering at minimum: a selection change, a
   confirm, a hit, a spell burst, and two overlapping rings fired in
   quick succession.
2. **Twin-run byte-identity.** Run the drive twice from the same record
   + event list; serialise and hash the full chain state (rings,
   lenses, scalars) at every step. The two runs' state hashes must be
   byte-identical at every step — that, not a visual resemblance, is
   the D-1397 proof for this chain.
3. **Bypass and per-stage diffs.** For the same driven frames, render
   bypass (chain off) and single-stage-off variants; the diffs must
   show each subtle stage acting only where its rule says it may
   (haze only over warm glow, wet only below the floor line, fog only
   inside light).
4. **Owner's-eye pack.** Stills at several steps into a ring's travel
   (early frames hide behind their own source; mid-travel is where a
   ring reads), close crops of the busiest area at viewing size, and a
   short frame-exact, phone-playable clip of the full event list —
   captioned with their class (fixture / construction / finished) per
   the estate's hero-review rules. The Owner's eye, not the hash,
   carries the quality verdict; the hash carries the determinism one.

## Provenance

- **Source technique:** `pixel-game-shaders` — a WebGL2 post chain for
  2D/pixel games (shockwave ripples with a ripple history, lens bends,
  event-kicked chromatic aberration, bright-pass + emissive bloom, a
  pixel-art light map, heat haze, wet-floor shimmer, dithered fog and
  effect alpha, and a closing grade/vignette/grain/flash/fade stage),
  in the MengTo/Skills collection.
- **Subject path (read text-only, nothing executed):**
  `~/workspace/mengto-census-lane-20261215/subject/agent-skills/game-development/pixel-game-shaders/`
- **Licence:** MIT, © 2026 Meng To. This estate skill is a clean-room
  adaptation regardless: the mechanism is re-derived here as an
  event-driven chain *record* for the estate's native 2D render
  surfaces; no source prose, code, or JavaScript is carried over, and
  the subject's drop-in module shape is explicitly not adopted.
- **Census reference:** `~/workspace/mengto-census-lane-20261215/CENSUS.md`
  — row `pixel-game-shaders` (game-development, ADAPT-CANDIDATE) and
  detail entry #11: "the post chain as event-driven data, not the JS
  drop-in."

## Activation

<skill_resources>
</skill_resources>

- **Dedup:** the harness tracks activated skills per session. If already
  in context, skip re-injection.
- **Subagent delegation:** fine for surveying a 2D surface for chain
  insertion points or drafting a scene's chain record, but keep final
  parameter values and any OE-1b judgement in the main session.
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
