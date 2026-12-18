---
name: local-timeline-semantics
description: >-
  Timeline semantics for the estate timeline compiler and motion-clip authoring: GSAP's model in
  estate vocabulary — placement expressions (append, absolute, relative, label, previous-start/end
  anchors), nested clips, label markers, defaults inheritance, segment kinds (to/from/fromTo/set),
  compile-time resolution, ease catalogue (power/back/bounce/circ/elastic/expo/sine ×
  in/out/inOut, parameterised/free curves), stagger/distribution (each/amount, from
  start/center/end/edges/random, grid, distribution easing), value semantics (relative keys,
  per-target generators, rotation-path qualifiers), loop semantics; GSAP concepts with no estate
  counterpart. Use when authoring/reviewing clip structure, specifying what the compiler must
  express, or translating GSAP-described references. Trigger keywords: timeline semantics,
  position parameter, stagger, nested timeline, labels, ease catalogue, fromTo, distribution,
  timeline compiler vocabulary. Judgement lives in local-motion-design; this is its grammar.
metadata:
  category: animation-motion
  content_label: sfw
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
---

# Timeline Semantics — the authoring grammar of a clip

GSAP's timeline model is the most refined timeline semantics in common use.
The estate does not build in GSAP and ships no JavaScript runtime; what
transfers is the *semantics* — the set of things an author can say about
placement, easing, and distribution — re-expressed for the estate's model:

> Authoring proposes a clip → the compiler freezes it to a deterministic spec
> (D-1397) → the spec compiles to rig/curve data. Nothing is evaluated at
> playback that wasn't frozen at compile time.

Every mapping below is read through that filter. Where GSAP evaluates at
runtime and the estate freezes at compile time, the mapping says so. Where no
estate counterpart exists, §10 names it a **gap** — gaps are recorded, never
silently dropped.

**Provenance.** Mined from GreenSock's official `gsap-skills` repository
(github.com/greensock/gsap-skills, MIT, © 2026 GreenSock; cloned 2026-12-15 at
`aed9cfd`): skills gsap-core, gsap-timeline, gsap-utils, gsap-plugins,
gsap-scrolltrigger, gsap-performance. Rewritten as estate vocabulary; GSAP
names are kept in the mapping tables so a GSAP-described reference can be
translated mechanically. GSAP the library (now fully free, all plugins, post-
Webflow) is a study oracle — estate products are not built in it.

## 1. Core model

| GSAP | Estate term | Notes |
|---|---|---|
| Tween | **segment** | One channel-set animated over one interval on one target set |
| Timeline | **clip** | An ordered composition of segments and sub-clips |
| Nested timeline | **sub-clip** | A clip placed inside a clip; freezes recursively |
| Playhead | **sample time** | Shipped clips are sampled, not played |
| Target | **target** | A rig node, part, glyph, or property channel set |
| vars | **segment parameters** | Duration, ease, value spec, stagger, loop |

A clip's total duration is *derived* — the latest end among its children —
never declared independently of them. (GSAP is explicit that a timeline
constructor "duration" is not a tween duration; the estate makes the same
distinction a rule.)

## 2. Placement expressions

A segment's start is a **placement expression**. GSAP's position parameter is
the reference grammar; the estate adopts its forms whole:

| Form | GSAP example | Estate reading |
|---|---|---|
| Append (default) | *(omitted)* | Start at the clip's current end |
| Absolute | `1` | Start at 1.0 s from clip start |
| Relative to end | `"+=0.5"` / `"-=0.2"` | Start 0.5 s after / 0.2 s before current end |
| Label | `"intro"` | Start at the label (§3) |
| Label-relative | `"intro+=0.3"` | Start 0.3 s after the label |
| Previous-start anchor | `"<"` | Start when the previously placed segment starts |
| Previous-end anchor | `">"` | Start when the previously placed segment ends (the append default, made explicit) |
| Anchored offset | `"<0.2"` | Start 0.2 s after the previous segment's start |

Authoring rules: prefer labels over absolute times in anything a human will
maintain; prefer anchors (`<`) over hand-computed absolutes for "together"
relationships — the anchor survives retiming, the absolute doesn't. Chaining
segments with bare delays instead of placement expressions is an authoring
smell in both vocabularies.

## 3. Labels and markers

Labels are named times inside a clip (`addLabel("intro", 0)`; a label may
itself be placed by a placement expression). Estate uses:

- **Placement targets** — segments anchor to labels (§2).
- **Beat markers** — labels are the clip's named beats; the grammar atlas and
  verdict tooling address beats by label, not by raw time.
- **Range extraction** — GSAP's `tweenFromTo("intro", "outro")` (play one
  label range) maps to the preview surface's *play-range* verb and to
  authoring-time segment extraction (cut the sub-clip between two labels).
  Both are authoring/preview operations; the frozen spec just contains the
  range's curves.

## 4. Inheritance

- **Clip defaults**: a clip may declare default segment parameters (duration,
  ease, …) inherited by every child segment that doesn't override them
  (GSAP: `defaults` in the timeline constructor).
- **Global defaults**: an authoring project may declare its own default
  duration/ease (GSAP: `gsap.defaults()`); clip defaults override global,
  segment parameters override both. The cascade is: segment > clip > global.
- Inheritance is resolved **at compile time** and the resolved values are
  what freeze. A frozen spec never carries an unresolved "inherit".

## 5. Segment kinds

| GSAP | Estate segment kind | Compile-time resolution |
|---|---|---|
| `to` | **to-segment** | Animate from the target's state at segment start to the given values. The start state is *sampled by the compiler* from everything placed before it and baked in — a frozen spec cannot "read current state" at playback |
| `from` | **from-segment** (entrance) | Animate from the given values to the target's compiled state at that point. GSAP applies the start values immediately on creation (`immediateRender`); the estate equivalent is a compile-time key insertion at the segment's start |
| `fromTo` | **explicit segment** | Both endpoints declared. **The preferred estate form** — it is the only kind whose frozen form needs no sampling inference |
| `set` | **step key** | Zero-duration: values take effect at an instant (GSAP duration-0). In curve terms, a stepped key |

Authoring lint (from GSAP's own pitfall): two from-segments (or explicit
segments) writing the same channel of the same target with overlapping
ranges is a conflict — GSAP's version manifests through `immediateRender`
stacking; the estate compiler must refuse or resolve it by the §9 rule, in
the open, never by placement order silently winning.

Value forms inside a segment:

- **Absolute values** — the normal case.
- **Relative values** — GSAP's `"+=20"`, `"-=30"`, `"*=2"`, `"/=2"`: the end
  value is computed from the state at segment start. Estate: a **relative
  key**, resolved at compile time against the sampled start state.
- **Per-target generator values** — GSAP calls a function value once per
  target with `(index, target, targets)`. Estate: a **generator expression**
  over the target set, evaluated at compile time. It must be pure and
  deterministic — same inputs, same frozen spec, byte-identical (D-1397).
- **Directional rotation** — GSAP's suffixes `_short` (shortest path), `_cw`,
  `_ccw` on angle values. Estate: **rotation-path qualifiers** on angle
  channels — `shortest`, `clockwise`, `counter-clockwise` — frozen as the
  resolved arc, with the qualifier kept as provenance.

## 6. Ease catalogue

GSAP's catalogue is a family × mode grid. Base name = the `.out` mode;
`.in` accelerates away, `.out` decelerates into the target, `.inOut` does
both. Estate curve identifiers follow the same grid (judgement — *which*
curve a beat wants — is local-motion-design §2):

| Family | Character | Estate notes |
|---|---|---|
| `none` | Linear | Rotation, progress, timers only (motion-design CRITICAL gate) |
| `power1`…`power4` | Polynomial, 1 = gentlest, 4 = steepest | The general-purpose family; `power2.out` is the GSAP default feel |
| `sine` | Sinusoidal | Ambient loops, gentle on-screen travel |
| `expo` | Exponential | Hard stops and explosive starts; surprise/urgency registers |
| `circ` | Circular | Strong ease with a soft shoulder |
| `back` | Overshoot (parameter: strength, GSAP default in examples 1.7) | Playful landings; the overshoot is in the curve, budgeted by motion-design §2.5 |
| `elastic` | Spring oscillation (parameters: amplitude, period) | Authored oscillation; for true physics see §9 |
| `bounce` | Impact bounces | Literal impact beats only |

Parameterised and free curves:

- **Cubic-bezier** — any CSS-style `cubic-bezier(x1,y1,x2,y2)` is a valid
  ease value (GSAP: CustomEase's simple form). This is how the motion-design
  named curves (standard, emphasized, gentle-float…) enter the compiler.
- **Free curve** — GSAP's CustomEase also accepts an arbitrary multi-point
  curve (an SVG-path-shaped control polygon). Estate: a **free-curve ease**,
  stored as its control points in the spec. If a compiler surface can't hold
  free curves yet, that is a named limitation of the surface, not a reason to
  approximate silently.
- **Derived-curve generators** — GSAP's EasePack/CustomWiggle/CustomBounce
  generate eases from parameters: `slow` (ease with a linear midsection →
  estate **piecewise curve**), `rough` (noise-modulated curve → freezable
  only as a *sampled* curve, baked at compile time), wiggle/bounce variants
  (oscillation count/strength parameters → parameterised curve family).

## 7. Stagger and distribution

A **stagger** fans one segment across a target set with per-target start
offsets. Two amount models (GSAP's, adopted):

- **`each`** — fixed offset per step (0.1 s between neighbours).
- **`amount`** — a total spread divided across the set (0.3 s across all,
  however many there are).

Origin (`from`): `start`, `end`, `center`, `edges`, or an explicit index.
GSAP also offers `random` — in the estate, random origin is an authoring-
time choice that **freezes as the concrete order it produced**; an unseeded
random order never reaches a shipped spec.

**Distribution** generalises stagger from *time* to *any channel*: GSAP's
`distribute({base, amount|each, from, grid, axis, ease})` assigns each target
a value by its position. Estate form: a **distribution spec** on a segment —
base value, spread (`amount` or `each`), origin, and an optional
**distribution ease** (the spread itself is eased: values bunch at one end).
**Grid mode** (`grid: [rows, cols]` or auto, optional `axis` restriction)
computes position from a 2D arrangement instead of a flat index — the form
to reach for with sprite sheets, part grids, and crowd layouts.

The motion-design stagger budgets (total <500 ms, per-pattern delays) are
the judgement layer over this grammar: local-motion-design §6.

## 8. Loops and time

- **Repeat** — a segment or clip repeats N times, or indefinitely
  (`repeat: -1` → estate **loop flag**; a looping clip declares its period,
  and ambient loops must wrap seamlessly — motion-design §2.1).
- **Yoyo** — repeats alternate direction (estate: **alternate** loop mode).
- **Repeat delay** — a held pause between iterations, part of the period.
- **Time scale** — a rate multiplier on a segment/clip. Used structurally
  (retime this sub-clip to 0.8×) it is an authoring operation that bakes
  into the frozen timings; it is not a playback feature of the spec.
- **Seek / progress / reverse** — preview-surface verbs (sample at time t,
  at fraction p, play a range backwards for review). They address the
  *preview*, and exist so a human can inspect what the compiler froze.

## 9. Conflict resolution and events

- **Overwrite** — GSAP resolves live channel conflicts at runtime (`true`
  kills competing segments on the same targets; `"auto"` kills only the
  overlapping channels). The estate has no live conflicts — a frozen spec
  has exactly one writer per channel per instant — so overwrite maps to an
  **authoring-time conflict rule**: when a new segment overlaps an existing
  one on a channel, the compiler applies the declared policy (refuse /
  replace-range / replace-channel) and records which. Silent resolution is
  forbidden (§5 lint).
- **Events** — GSAP's callbacks (`onStart`, `onUpdate`, `onComplete`) are
  runtime code. The estate counterpart is the **named event marker**: a
  label-class point in the spec that downstream surfaces (sound, game logic,
  beat eval) can subscribe to. `onUpdate`-style *continuous* logic has no
  spec counterpart — it is an updater, and belongs to the curve/updater
  semantics being extracted in the Manim lane, not to this grammar.

## 10. GSAP concepts with NO estate counterpart (gaps)

Named explicitly, per commission. A gap is not a defect in either system —
it marks where the models genuinely differ.

1. **ScrollTrigger's trigger system** — scroll-position triggers, pinning,
   `toggleActions`, scroll-scrubbing. Shipped estate media have no scroll
   surface. The one transferable idea: **driver-driven progress** — a clip
   whose sample time is driven by an external parameter (game state, audio
   position), including GSAP's numeric-scrub "catch-up" lag as a driver-
   smoothing parameter. That idea is recorded here; the trigger/pin system
   itself is a gap.
2. **Runtime-evaluated values** — GSAP evaluates function values, random
   values, and relative values when the tween first *renders*. The estate
   evaluates everything at compile time. Unseeded randomness in particular
   has no shipped counterpart; it is candidate-stage only.
3. **Runtime callbacks as behaviour** — arbitrary code on start/update/
   complete. Estate specs carry event markers (§9), not code.
4. **Automatic shape correspondence (MorphSVG)** — GSAP morphs between
   arbitrary paths by converting to beziers and matching segments
   (`shapeIndex`, size/position/complexity maps). Estate morphs use
   *authored* correspondence (morph targets on a rig). Auto-correspondence
   is a gap — a real one, worth a future study, not a silent omission.
5. **Input handling (Draggable, Inertia, Observer)** — drag, throw
   momentum, gesture normalisation. Interaction layer, not timeline
   semantics; no counterpart in the authoring grammar.
6. **DOM text mechanics (SplitText, ScrambleText)** — no DOM exists here.
   Only the decomposition idea transfers: text as per-glyph / per-word /
   per-line target sets for staggering (§7 applies unchanged).
7. **Live overwrite and mid-flight retargeting** — GSAP can kill, reverse,
   or retarget a running tween. A frozen spec cannot; §9's compile-time
   rule is the whole estate story.
8. **matchMedia lifecycle** — GSAP creates and *reverts* animations as
   media conditions change. Estate variant selection (including the
   reduced-motion variant a beat owes per local-motion-design §7) is
   static per build/target; there is no live revert lifecycle.
9. **Runtime physics (Physics2D / PhysicsProps)** — GSAP integrates
   velocity/gravity during playback. Estate physics is **baked**: computed
   at authoring time and frozen as curves (this is also how the estate's
   spring authoring works). The parameter vocabulary (velocity, angle,
   gravity, per-property velocity/acceleration) transfers as *baking
   inputs*; the runtime integration is a gap by design (determinism).

Partial counterparts, for completeness: **Flip** (capture state → change →
animate the difference) rhymes with the estate's transform-between-states
primitive but is layout-driven; **MotionPath** maps cleanly (path-follow
channel, `autoRotate` → tangent-follow flag, `curviness` → path smoothing);
**DrawSVG** maps to a stroke-reveal (trim) channel on vector/cel surfaces;
**GSDevTools** maps to the preview surface's scrub/inspect verbs (§8).

## 11. Worked translation

A GSAP-described reference, translated:

```js
const tl = gsap.timeline({ defaults: { duration: 0.5, ease: "power2.out" } });
tl.to(".a", { x: 100 })
  .to(".b", { y: 50 }, "<0.2")
  .addLabel("outro", "+=0.5")
  .to(".c", { opacity: 0, ease: "power3.in" }, "outro");
```

Estate authoring, same semantics: clip with defaults {duration 0.5 s, ease
power2.out}; segment 1: to-segment on A, channel x → 100, appended; segment
2: to-segment on B, channel y → 50, placement `<0.2` (0.2 s after segment
1's start); label `outro` placed at end +0.5 s; segment 3: to-segment on C,
opacity → 0, ease overridden to power3.in, placement `outro`. One judgement
flag the translation surfaces for free: opacity-only on C would trip the
motion-design HIGH gate if C's disappearance is an important state change.

## 12. What this skill is not

- Not a GSAP tutorial and not permission to build in GSAP — semantics only.
- Not the curve library itself: the compiler's rate-function catalogue is
  being specified from the Manim extraction; this skill fixes the
  *vocabulary* that catalogue must answer to (family × mode, parameterised
  and free curves, distribution easing).
- Not judgement: durations and curve *choices* live in local-motion-design.
