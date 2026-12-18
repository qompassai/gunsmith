---
name: local-weather-systems
description: >-
  Treat weather as a deterministic state system, not a pile of effects:
  a frustum-anchored rain volume, a storm that is the same rain leaned
  and driven harder, lightning on its own light with thunder scheduled
  by distance, snow that blows into blizzards and settles into ground
  cover, wet ground as a ground-state consequence, and seamless looping
  ambience. Trigger when a scene needs clear, rain, storm, or snow as
  a named state a viewer or a title can turn — or when weather is being
  added as separate one-off effects that share nothing.
metadata:
  category: animation-motion
  content_label: sfw
---

# Weather Systems

Weather is a state, not an effect. A scene does not have "a rain
effect", "a storm effect", and "a snow effect" bolted on separately;
it has one weather record, one fixed-step update that advances that
record, and render surfaces that read the record. Change the record
and the whole scene — particles, light, fog, ground, sound — moves
together, because all of it was derived from the same values.

Plain-English version: build the smallest system that can be calm,
then let rain be that system with its dials turned, and a storm be
the rain leaned harder still. If a second system appears, the design
has already failed.

## Provenance

- Source technique: `threejs-weather` (web-design, ADAPT-CANDIDATE,
  census detail #16).
- Subject path:
  `~/workspace/mengto-census-lane-20261215/subject/agent-skills/web-design/threejs-weather/`
- Licence: MIT, © 2026 Meng To.
- Census of record: `~/workspace/mengto-census-lane-20261215/CENSUS.md`
- Estate surfaces served: ambient-life (the living-scene layer) and
  environments / Route E (the environment record a scene is built
  from). This skill supplies the weather record and its update rules;
  those surfaces consume it as data.
- Clean-room note: this is an estate reformulation in its own words.
  No source prose or code is carried over.

## The weather state record

One record per scene. Every field is plain data — serialisable,
diffable, and freezable into a frozen spec. No field holds a renderer
handle; renderers keep their own objects and read the record each
step.

| Field | Meaning |
|---|---|
| `state` | Named state: `clear`, `rain`, `storm`, `snow`. A label for the current parameter path position, never a separate system selector. |
| `precip_kind` | `none`, `rain`, or `snow` — which particle family the single precipitation system draws. |
| `precip_density` | Fraction (0–1) of the pre-allocated particle pool actually drawn. Density is a draw count over a worst-case pool, never a reallocation. |
| `fall_speed` | Base descent rate for the active precipitation, before wind. |
| `wind_vector` | Horizontal drive (direction + magnitude). Rain slant and snow drift are both derived from this one vector. |
| `slant` | Lean of falling rain, derived from wind and fall speed — it grows faster than fall speed alone, which is what reads as driven rain rather than merely faster rain. |
| `pool_capacity` | The worst-case particle count, allocated once (full storm / full blizzard). All states cost the same memory. |
| `volume_anchor` | The precipitation volume's placement rule: a compact, deep, tall volume carried in front of the camera, aligned to camera heading, marked never to be frustum-culled by its own bounds. |
| `sun_factor` | Daylight multiplier under the current state (clear highest, storm lowest). |
| `fog_far_factor` | Fog reach as a multiplier of the scene's clear-weather fog distance. Storm and blizzard pull it in; neither rewrites the scene's base fog. |
| `lightning` | Sub-record: dedicated-light intensity, the scheduled pulse list for the current strike, and the strike's origin direction. Owned by no other system. |
| `thunder` | Sub-record: scheduled onset time and gain for the current strike, both derived from strike distance (see below). |
| `strike_distance` | Normalised distance (0 = overhead, 1 = far horizon) sampled per strike; drives thunder delay, thunder gain, and pulse strength together. |
| `blizzard_phase` | Position inside the snow envelope cycle (calm → build → blow → ease), with its phase clock. Reset to the calm start whenever the snow state is entered. |
| `blizzard_strength` | Current envelope value (0–1); modulates snow density, flake size, sideways drive, and fog during the blow phase. |
| `snow_pack` | Settled-snow amount (0–1): the slow accumulation state. Rises while snow falls, melts back more slowly when the weather turns. Independent of how much snow is currently in the air. |
| `ground_wetness` | Ground-state wetness (0–1): rises under rain, falls as the scene dries. Drives surface roughness/reflection response. |
| `puddle_level` | Standing-water amount derived from `ground_wetness`; puddles appear in low ground as decals or a ground-pass term once wetness passes a threshold. |
| `splash_rate` | Splash spawn rate, proportional to rain density — the ground-level cue that rain is actually landing. |
| `ambience` | Sub-record: the looping ambience bed's identity, its loop points (loop start, loop length, crossfade length as data), its weather gain-bus level, and any swell layer (e.g. blizzard wind) with its own level. |
| `look_version` | A cheap change marker over the slow values (blizzard strength, snow pack, wetness). Relighting and ground re-shading run only when the slow values have moved past a small threshold, not every frame. |
| `step` | The fixed-step counter the record was last advanced on. The record plus the step count fully determines the scene's weather. |

## Mechanism catalogue

### 1. Frustum-anchored precipitation volume

Particles placed in a world-sized box around the origin are mostly
invisible: a real camera sees a narrow cone, so most of a world box
is off-screen waste. Instead, keep one compact volume — narrow,
deep, tall — and carry it in front of the camera, turned to face the
way the camera faces, every step. Disable bounds-based culling on
it; the volume moves by design and its stored bounds will fight the
placement. Sanity check for any implementation: pick one drop and
follow it from spawn to ground. If no single drop can be followed,
the volume is not where the camera is looking.

### 2. One precipitation system, density as a draw range

Allocate the pool once, at the worst case the scene will ever show.
Lighter weather draws the first portion of that same pool; heavier
weather draws more of it. Nothing is allocated or freed when the
state changes, so a transition never hitches at the exact moment the
viewer is watching the sky.

### 3. The storm is the rain, leaned and driven harder

There is no storm system. A storm is the rain record with its
parameters pushed along one path: density to the full pool, fall
speed raised, slant raised faster than the speed increase (slant
scales super-linearly with speed, which is the visual difference
between "fast rain" and "wind-driven rain"), daylight cut further,
and fog pulled in further. Any implementation that branches to a
second particle system, a second ground pass, or a second ambience
bed for `storm` is out of shape — fix the record, not the branch.

### 4. Lightning on its own light; thunder scheduled by distance

Lightning never edits the time-of-day or sky state. It owns one
dedicated light that nothing else writes to, so a strike can play
over any sky — dawn, noon, or night — and leave that sky exactly as
it was when the pulse decays. One strike is a short pulse train: a
leading pulse followed by a few weaker returns, each decaying
exponentially, and the light's direction is re-chosen per strike so
successive strikes do not all arrive from the same side.

Thunder is data, not an afterthought: its delay is the strike
distance divided by the speed of sound, recorded in the `thunder`
sub-record as a scheduled onset, and its gain falls as that delay
grows. Light first, sound later, quieter the later it is — that one
correlation is what makes a strike read as distant instead of as a
sound effect pasted onto a flash.

**OE-1b fence (binding):** the pulse train above is specified only
in its slow, bounded form. Pulse count is small, decay is smooth,
peak intensity is capped, and strikes are spaced so the illumination
never becomes rapid flashing or strobing. No implementation of this
skill may produce a fast-repeating luminance flash pattern; where a
faster or brighter form is ever wanted, it is held until it passes
the estate's OE-1b gate (`local-review-ui-motion`) and the Owner's
eye. The distance/thunder mechanism and the ground/sky response do
not depend on the flash being fast, and must not be made to.

### 5. Snow, blizzards, and settling

Snowfall is not constant-rate. It runs under a slow envelope —
calm, build, blow, ease, repeat — and the envelope value modulates
density, flake size, sideways drive from `wind_vector`, and fog.
Entering the snow state resets the envelope clock to its calm start
every time; arriving in snow must never drop the viewer into the
middle of a whiteout.

Falling snow and settled snow are separate variables. `snow_pack`
integrates slowly: it climbs while snow falls and retreats more
slowly when the weather clears, and it whitens the ground — and,
where a surface mixes its colour internally, that surface's own
whitening term, tips and exposed parts first — for as long as it
lasts. Standing in snow for two minutes must not look like arriving
in it.

### 6. Wet ground as a ground-state consequence

Wetness is a consequence of the record, not a rain-only material
swap, applied in payoff order: first the ground's roughness drops
(and its sky reflection strengthens) as `ground_wetness` rises; then
puddles appear in the hollows as `puddle_level` follows; then
splashes spawn at `splash_rate`, proportional to rain density.
Splashes are the cue that sells falling rain as landing rain. When
rain stops, wetness, puddles, and splashes decay on their own slow
timers — the ground remembers the rain after the sky has cleared.

### 7. Seamless looping ambience

A generated ambience clip does not loop by fading out and back in;
that dip to silence is audible on every lap. The loop is seamless
by construction: the clip's tail is folded over its head with an
equal-power crossfade and the overlap is discarded, so the clip
ends where it begins. The loop points — start, length, crossfade
length — are fields in the `ambience` sub-record, not constants
buried in a player. Weather audio rides its own gain bus, separate
from music, and a blizzard is a second layer swelling over the
snow bed, never a hard swap to a different clip mid-storm.

### 8. Gated relighting

Blizzard strength, snow pack, and wetness drift continuously, and
re-deriving scene lighting is not free. Re-light (and re-shade the
ground) only when the combined slow values have moved past a small
threshold since the last refresh — a few times a second at most.
Nothing on screen can tell the difference; the profile can.

## Transition rules

States are positions on parameter paths, not modes. A transition is
a timed interpolation of the record's fields from the current
position to the target position, advanced by the same fixed-step
update as everything else.

| Path | What moves | What must not happen |
|---|---|---|
| `clear → rain` | `precip_kind` to rain; density, wetness, splash rate rise; sun and fog ease down | No pool allocation; no ambience hard swap (the rain bed fades in on the weather bus) |
| `rain → storm` | Same rain record pushed further: density to full pool, fall speed up, slant up super-linearly, sun and fog further in; lightning/thunder become active | No second system, no new buffers, no change of particle family |
| `storm → rain` | The same path walked back; lightning ceases when the path leaves the storm band | No leftover lightning light intensity; the dedicated light returns to zero and stays owned |
| `rain/storm → clear` | Density falls to zero; precipitation stops; wetness, puddles, splashes decay afterwards on their slow timers | Ground must not snap dry the frame the rain stops |
| `clear → snow` | `precip_kind` to snow; blizzard clock reset to calm; `snow_pack` begins integrating from its current value | Never enter mid-blizzard; never reset `snow_pack` — settled snow is history, not state entry |
| `snow → clear` | Airborne snow stops; blizzard envelope ends; `snow_pack` melts back on its slower timer | Ground must not snap white-to-bare; whitening follows `snow_pack`, not the named state |
| Any → any | All shared fields (sun, fog, wetness, ambience levels) interpolate; nothing teleports except `blizzard_phase` on snow entry, which resets by rule | No field may be written by two systems during a transition |

## Workflow

1. **Name the state path first.** Write down the sequence the scene
   must walk (e.g. clear → rain → storm → rain → clear) before
   touching particles. The path is the deliverable; the visuals are
   its rendering.
2. **Author the record.** Fill every field of the weather state
   record for each named state on the path, including the slow
   fields (wetness, snow pack behaviour, ambience loop points).
3. **Allocate once.** Size the particle pool for the worst state on
   the path. Every lighter state is a draw range over that pool.
4. **Wire the consumers.** Precipitation volume, dedicated lightning
   light, ground pass, fog/sun, and the ambience bus each read only
   the record. If a consumer needs a value the record lacks, extend
   the record — do not add a side channel.
5. **Step it deterministically.** Advance the record and all derived
   motion on a fixed step (see Operating Rules). Scrubbing or
   replaying the step count must reproduce the weather exactly.
6. **Check the slow variables.** Let snow settle and rain soak in
   real time; verify ground cover and wetness move, relighting stays
   gated, and thunder never lands on its flash.

## Operating rules

1. **One system, parameter state.** Rain, storm, and blizzard are
   parameter positions of a single precipitation system. A second
   system for any of them is a defect, not an optimisation.
2. **Deterministic by construction (frozen-spec, D-1397).** The
   weather update runs on a fixed step from the record plus a seed;
   the same record, seed, and step count produce the same weather,
   byte-for-byte in the emitted timeline data. Randomness (strike
   timing, strike direction, envelope jitter) is drawn from the
   seeded stream the step owns, never from wall-clock or unseeded
   chance.
3. **Parameters are data for other surfaces.** ambient-life and
   environments consume the record; they do not fork it. A scene's
   weather must be settable, inspectable, and freezable from code
   alone, to surgical precision, without opening a renderer.
4. **Allocate the worst case once.** Density is always a draw range
   over a pre-allocated pool. State changes never allocate.
5. **Slow variables are state, not effects.** Snow pack, ground
   wetness, and puddle level persist across state changes and decay
   on their own timers. Resetting them on a state entry is a defect.
6. **Lightning stays in its OE-1b bounded form** (Mechanism 4):
   slow, smooth-decaying, intensity-capped, widely spaced. No
   strobing, in any surface, under any state.
7. **Relight on change, not on frame.** The gated-refresh rule
   (Mechanism 8) is part of the system, not a later optimisation.
8. **Reduced motion and quiet apply.** A global weather-scale factor
   can still precipitation and ambience without changing the record's
   named state; the ground-state consequences (wet, white) remain
   legible at scale zero.
9. **Never write to a game repo as part of this skill.** Deliver the
   record, the parameter paths, and guidance; integration is a
   separate authorized task.

## Validation note (future proof)

This skill is authored, not yet proven in a scene. A future lane
proves it, in this order:

1. **Named-scene state walk.** Drive one named test scene through a
   full recorded path — clear → rain → storm → rain → clear, then
   clear → snow (held long enough for `snow_pack` to visibly whiten
   the ground and for one full blizzard envelope to arrive and pass)
   → clear — and capture the run. Each transition is checked against
   the transition table: no allocation hitch, no mid-blizzard snow
   entry, no ground snapping dry or bare, thunder always delayed
   behind its flash and quieter when later.
2. **Twin-run determinism.** Run the identical record, seed, and
   step count twice and compare the emitted weather timeline data;
   the two runs must agree exactly (D-1397). Any divergence names
   the unseeded source, and the skill is not proven until it is gone.
3. **Owner's-eye pack.** Captures at phone-readable scale from the
   state walk — storm slant, settled-snow whitening, wet ground with
   puddles and splashes, and the bounded lightning form — go to the
   Owner's eye, captioned by frame class. Numeric checks support the
   pack; they do not replace the verdict.
