---
name: local-weather-system
description: >-
  Weather as a state system for ambient-life and environments, not a pile of effects: rain anchored inside the frustum, a storm that is the same rain leaned on rather than a second system, lightning on its own light with thunder scheduled by distance, a blizzard as a slow envelope, falling snow and settled snow as two separate variables, wet ground, and ambience that loops with no seam. Trigger when a scene needs clear/rain/storm/snow as states a viewer or timeline can turn.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  category: animation-motion
  content_label: sfw
---

# Weather System

Weather fails in two ways: the particles miss the camera entirely,
or every state is a separate system that shares nothing. Both are
avoidable. Weather here is **one state record with modifiers**,
consumed by ambient-life and environments scenes; the ground it
falls on is `local-polar-landscape`.

## Anchor the volume in the frustum

The first version of any rain system puts a world-sized box of
particles around the origin and looks empty: with a long lens the
camera sees a narrow cone, so almost every drop is off-camera. Build
a small volume (narrow, deep, tall) and carry it in front of the
camera, facing the way the camera faces. Disable frustum culling on
it — it moves every frame and its bounding sphere will fight you.

## Density is a draw range, not a new buffer

Allocate the worst case once — a full storm, a full blizzard — and
thin it by drawing less. A storm then costs no more memory than
drizzle; it just stops hiding most of the drops. Reallocating
buffers when the weather changes causes a hitch exactly when the
viewer is watching.

## A storm is the rain leaned on

Do not write a second particle system. Take the rain state and push
every dial:

| | rain | storm |
|---|---|---|
| drops drawn | ~60% of pool | 100% |
| fall speed | ×1.0 | ×1.42 |
| slant | base | scales with speed² |
| sun | ~30% | ~14% |
| fog far | ×0.52 | ×0.38 |

Slant grows faster than speed (`slant = base · v²`) because that is
what sells wind rather than "rain, but quicker".

## Lightning is its own light

Do not modify the time-of-day state to flash. Add a light nobody
else touches, so a strike can flash over whatever the sky happens
to be doing. One strike is several flashes — a leader and two or
three return strokes — each an exponential decay, summed. Reposition
the light on every strike; a flash that always comes from the same
side stops reading after the second one. **Thunder is delayed by
distance and quieter the longer it takes** — that single correlation
is what makes a strike feel far away. Keep any screen flash under
the text and faint, and under the OE-1b fence
(`local-game-feel-juice` rule 5) at all times.

## A blizzard is a slow envelope, not a state

Snow does not fall at one rate forever. Run a cycle — calm, build,
blow, ease — and modulate the snow state with it: during the blow,
open the flake pool, thicken the flakes, drive them sideways, pull
the fog in. **Reset the phase clock to zero when leaving the snow
state**, or arriving in snow drops you into the middle of a whiteout.

## Falling snow and settled snow are two variables

The one people forget. Track what has already landed on its own slow
timer, rising while snow falls (slow, ~tens of seconds) and melting
back when the weather turns (a different, faster constant). Let it
keep whitening the ground, the stones and the grass for as long as
it falls — arriving in snow and standing in it for a minute should
not look the same. Where surface colour is mixed inside a shader
(instanced grass usually is), give that mix its own uniform, and let
snow lie on the tips first and work down.

## Re-light only when the slow values move

Relighting is not free, and blizzard strength and snow depth drift
continuously. Gate the refresh on the summed slow values moving past
a small threshold — it fires a few times a second instead of sixty,
and nothing on screen can tell.

## Wet ground

Three cheap things, in order of payoff: drop roughness and add a
little metalness so the ground catches the sky; flat translucent
puddle decals in the hollows; then instanced splash rings with a
short life, spawned in proportion to rain intensity. The splashes
are what make it read as *falling* rain rather than a rain texture.

## Ambience that loops with no seam

Generated audio never loops cleanly. Fold the tail back over the
head with an equal-power cross-fade and throw the overlap away — the
clip then ends where it starts. Fading the clip in and out instead
dips to silence every lap, which everyone hears. Give weather its
own gain bus, separate from music, and run the blizzard as a second
layer swelling over the base bed rather than a cross-fade to a
different clip.

## Checks before calling it done

Watch a single drop from spawn to ground (if you cannot find one,
your volume is outside the frustum). Leave it in snow for two
minutes (ground visibly whiter; at least one blizzard arrives and
passes). Enter snow from clear five times (calm every time). Stand
in a storm for a minute (strikes from different sides; thunder never
lands on the flash). Profile with the storm running — particles are
cheap; the relight you forgot to gate is not.

## Validation

A future lane proves this procedure by: (a) stepping each state
(clear, rain, storm, snow) from a fixed seed twice and diffing
captures (identical required); (b) asserting the storm invariant
from the state record — storm parameters are the rain parameters
under the named multipliers, with no second particle system in the
build; (c) entering snow from clear five times and confirming the
blizzard phase starts at calm each time, and that settled snow
rises monotonically while snow falls; (d) measuring thunder delay
against strike distance in the event log. A failure names the rule
that under-specifies the system.

## Provenance

Adapted clean-room from the technique `threejs-weather` in
MengTo/Skills (MIT, © 2026 Meng To,
https://github.com/MengTo/Skills), re-derived as an ambient-life /
environments weather state record under frozen-spec determinism;
no source code or prose was carried over. The depth-snow craft in
the same collection (`render-depth-snow`, STUDY) folds into this
skill's family notes (see the adaptation record).
