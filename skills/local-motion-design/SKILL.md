---
name: local-motion-design
description: >-
  Motion-design judgement: estate-normalised duration/easing tables
  (milliseconds and frames at 60 fps, distances as stage fractions), twelve
  Disney principles per estate medium (2D rig, sprite/pixel art, 3D skeletal,
  cel, GIF, composite), motion-personality archetypes and brand-motion
  identity, emotion-to-motion mapping, choreography rules (three layers, the
  1/3 rules, stagger budgets, counter-motion, depth-through-speed), and the
  quality checklist as a gate list for authored clips/scenes. Use when
  choosing durations, easing families, or choreography for a beat; when a clip
  feels robotic, flat, cheap, or distracting and needs a principled fix; or
  when setting a title's motion identity. Trigger keywords: motion design,
  duration table, easing choice, Disney principles, squash and stretch,
  anticipation, follow-through, stagger budget, motion personality, emotion to
  motion, choreography, quality checklist. Companion to the animation-grammar
  atlas (measurement): its judgement layer.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 2
    maturity: provisional
  category: animation-motion
  content_label: sfw
---

# Motion Design — timing, easing, principles, choreography, gates

The estate's general-purpose motion-design layer: *how long, which curve, in what
order, and how do we know it's good* — for authored motion in any estate medium.
Measurement lives in the animation-grammar atlas; compiler/authoring vocabulary
lives in local-timeline-semantics. This skill is the judgement between them.

**Provenance.** Adapted clean-room from LottieFiles' `motion-design` skill
(github.com/LottieFiles/motion-design-skill, MIT, © 2025 LottieFiles; cloned
2026-12-15 at `d77a9fc`). Every section is rewritten in estate voice; tables are
re-expressed against estate media, not UI widgets. The source's hosted Creator
MCP export route is **not adopted** (paid hosted route; estate export is its own
pipeline). Per-section source files are named so any value can be re-checked.

**Estate normalisation (applies to every table below).**
- Durations are given in **ms and frames at 60 fps** (frames = ms × 0.06, rounded;
  estate-derived conversion). For cel work on twos/threes, round the frame count
  to the exposure step — never split an exposure to hit a ms figure.
- Source distances were pixels on a UI canvas. Estate media have no fixed canvas,
  so distances are **fractions of the relevant stage dimension** (width for
  horizontal travel, height for vertical). The source's 100 px reference distance
  is normalised to **0.1 stage units**.
- Source element classes (tooltip, card, modal…) are mapped to estate element
  classes (control feedback, panel, overlay, scene transition…). The mapping is
  by *viewer-attention weight*, not by widget type.

## 0. The decision order

Before any technical choice, in this order (source: SKILL.md + director/
core-philosophy.md, re-expressed):

1. **Emotional target** — what should the viewer feel? Drives easing, timing,
   amplitude. A beat with no emotional target is decoration; cut it or give it one.
2. **Narrative shape** — every beat is a micro-story: setup → action → resolution
   (§5). Flat motion is motion with the setup and resolution amputated.
3. **Three layers** — primary (the action the viewer follows), secondary
   (supporting richness: shadows, attached parts, props), ambient (background
   life). A beat missing layers reads flat; a beat missing its *primary* layer
   fails the gate (§7).
4. **Personality** — one archetype per title (§4), applied consistently.
5. **Then** duration, easing, properties — from the tables.

Property economy: one animated property reads direct, two reads polished,
three or more risks noise. Choose the primary property by communicative goal:
entrance/exit → position; emphasis → scale; state change → opacity + colour
(never opacity alone for an important change); direction/flow → position with
path-following rotation; depth → scale + shadow/parallax; progress → rotation
or a fill; error/alert → position shake (source: reference/property-selection.md).

## 1. Duration tables

### 1.1 By element weight (source: reference/timing-easing-tables.md)

| Estate element class | Duration | Frames @60 | Notes |
|---|---|---|---|
| Control feedback (hover, press) | 80–180 ms | 5–11 | Must feel instant; see §1.3 latency |
| Micro state change (icon, badge, toggle) | 150–250 ms | 9–15 | |
| Panel / card enter–exit | 200–350 ms | 12–21 | |
| Overlay / modal focus shift | 300–400 ms | 18–24 | Heavy class; 0% overshoot |
| Scene / page transition | 400–600 ms | 24–36 | Context switch |
| Hero / dramatic reveal | 600–1200 ms | 36–72 | Theatrical build |
| Ambient loop | 2000–20000 ms | 120–1200 | §6 ambient patterns |

Weight cross-check (source: director/disney-principles.md §9): heavy subjects
400–800 ms, light subjects 100–250 ms; sad/serious beats 600 ms+, happy/light
200–400 ms, urgent 100–200 ms. If the two tables disagree for a beat, the
*weight* reading wins — it describes the subject, not the container.

### 1.2 Distance scaling (source: reference/timing-easing-tables.md)

Duration scales with travel distance. Reference distance 0.1 stage units = 1.0×:

| Distance (stage units) | 0.05 | 0.10 | 0.20 | 0.30 | 0.40 | Full stage |
|---|---|---|---|---|---|---|
| Duration multiplier | 0.8× | 1.0× | 1.3× | 1.5× | 1.6× | 1.8–2.0× |

### 1.3 Enter/exit asymmetry and latency

- **Entrances are longer than exits**: entrance = 100%, exit = 65–75% of
  entrance. Viewers care about what arrives.
- Interactive latency ceilings (for ardor/interactive surfaces): hover response
  <100 ms, press/tap <150 ms, release/settle 200–300 ms, error shake 300–400 ms
  (2–3 oscillations), long-press 500–800 ms, drag start <50 ms.
  (Source: reference/timing-easing-tables.md.)

### 1.4 Personality duration palettes

Quick / standard / slow per archetype — full archetypes in §4.
(Source: director/motion-personality.md.)

| Archetype | Quick | Standard | Slow |
|---|---|---|---|
| Playful | 150 ms (9f) | 250 ms (15f) | 400 ms (24f) |
| Premium | 350 ms (21f) | 500 ms (30f) | 800 ms (48f) |
| Corporate | 200 ms (12f) | 300 ms (18f) | 450 ms (27f) |
| Energetic | 100 ms (6f) | 180 ms (11f) | 300 ms (18f) |

### 1.5 Character-action timing chart (frame counts)

For character beats (the §1.1 tables are element-weight based), the
authoring priors in frames at 24 fps — multiply by 1.25 for 30 fps, by
2.5 for 60 fps, and round to the exposure step on twos/threes. Source:
the ai-3d-animator fold-in (§11).

| Action | Frames @24 | Note |
|---|---|---|
| Blink | 3–4 | 1f close, 1f closed, 1f open |
| Head turn, small / large | 6–8 / 10–14 | Eyes lead the small turn by 2f |
| Wave, one cycle | 12–16 | |
| Hop anticipation / rise / fall | 4–6 / 6–8 / 5–6 | Rise decelerates, fall accelerates (§2.1) |
| Landing squash / settle after land | 2–3 / 6–8 | Biggest deform is the contact frame; settle overshoots 5–8% |
| Reveal (panel, curtain) | 18–24 | |
| Idle breath cycle | 48–60 | The period must divide the loop length |
| Playful 360° turn | 30–36 | |

A hold is a timing tool, not empty time: a ~12f hold after a landing is
where the viewer catches up. These are priors to author from, not
measurements — a contested beat is measured by the grammar atlas, not
settled by this chart.

## 2. Easing

### 2.1 Directional law (source: SKILL.md + disney-principles.md §6)

- **Entrance → decelerate** (ease-out family): fast start, gentle landing.
- **Exit → accelerate** (ease-in family): gentle start, fast departure.
- **On-screen travel → ease-in-out**: smooth at both ends.
- **Ambient loop → sine ease-in-out**: seamless at the wrap.
- **Rotation, progress, timers → linear is permitted.** Linear is forbidden for
  spatial movement — this is a CRITICAL gate (§7).

### 2.2 Named curves (source: reference/timing-easing-tables.md)

Cubic-bezier control points, estate names added. These are *authoring
vocabulary*; the compiler's curve identifiers live in local-timeline-semantics.

| Estate name | Bezier (x1,y1,x2,y2) | Source name | Use |
|---|---|---|---|
| `standard` | (0.2, 0, 0, 1) | MD3 Standard / Snappy UI | Default on-screen motion |
| `emphasized` | (0.05, 0.7, 0.1, 1) | MD3 Emphasized | Entrances, attention |
| `accelerate` | (0.3, 0, 1, 1) | MD3 Accelerate | Exits, dismissals |
| `decelerate` | (0, 0, 0, 1) | MD3 Decelerate | Pure entrance landing |
| `hig` | (0.25, 0.1, 0.25, 1) | Apple HIG | Neutral platform default |
| `gentle-float` | (0.4, 0, 0.2, 1) | Gentle float | Ambient, background, premium signature |
| `bounce-settle` | (0.175, 0.885, 0.32, 1.275) | Bounce settle | Playful overshoot landing |
| `elastic-snap` | (0.68, −0.55, 0.265, 1.55) | Elastic snap | Dramatic, energetic only |

### 2.3 Material easing (source: reference/timing-easing-tables.md)

Implied material scales duration and caps overshoot — apply to the *subject*,
not the container:

| Material | Duration scale | Overshoot |
|---|---|---|
| Rigid (metal, stone) | 1.2× | 0% |
| Paper / card | 1.0× | 3–5% |
| Glass | 0.9× | 0% |
| Elastic (rubber, gel) | 0.8× | 15–25% |
| Fluid (water, paint) | 1.5× | 5% |
| Gas (smoke, fog) | 2.0× | 0% |

### 2.4 Springs (source: reference/timing-easing-tables.md)

Where a surface authors true springs (physics-driven follow-through), the
source's stiffness/damping bands, in its own parameterisation:

| Feel | Stiffness | Damping |
|---|---|---|
| Gentle | 100–150 | 20–25 |
| Very bouncy | 100–200 | 5–10 |
| Bouncy | 150–250 | 10–15 |
| Standard | 250–350 | 18–24 |
| Very stiff | 400+ | 25–30 |

Caution: the source mixes absolute damping values (this table) with damping-
*ratio* language elsewhere ("<1 oscillates, 1 = critical"). Do not carry a
number across parameterisations — see the lane record's UNVERIFIED list.

### 2.5 Overshoot budgets (source: reference/timing-easing-tables.md)

| Context | Overshoot |
|---|---|
| Error | 0% |
| Premium register | 0% |
| Feedback | 2–5% |
| Success | 5–10% |
| Celebration | 15–25% |

## 3. The twelve principles, per estate medium

Adapted from director/disney-principles.md (which itself adapts Disney's twelve
for UI); re-expressed here for character and scene animation. The numbers are
the source's; the medium expressions are estate-derived.

**1. Squash and stretch.** Deformation sells weight and impact. Source ranges:
squash ≈ scale [1.2, 0.8], stretch ≈ [0.85, 1.15], volume preserved (width +20%
⇒ height shrinks proportionally); impact 2–4 frames, recovery 4–8 frames.
Volume preservation in exact form (ai-3d-animator fold-in, §11): scaling one
axis by `s` scales the other two by `1/√s`, and the scale is applied from the
contact point, not the centre — a squash about the centre sinks the subject
through its floor.
*2D rig:* deformer/morph keys on the impact frames only. *Sprite:* baked into
the drawn frames — draw the extremes, don't scale the cel (pixel crunch lies).
*3D skeletal:* bone-scale keys or a squash control; keep it off the root.
*Cel:* drawn deformation, strongest of all media here. *GIF:* same as sprite —
the loop must read at full speed. *Composite:* apply to the element layer, not
the plate. Skip entirely in the Premium register.

**2. Anticipation.** A small counter-move before the main action: 100–200 ms,
10–20% of the main action's magnitude. Skip for micro-feedback under 150 ms —
anticipation there reads as lag. In character work this is the wind-up; in the
narrative frame (§5) it is Act 1, scaled by total duration.

**3. Staging.** One primary action per timing beat. Non-hero elements dim to
40–60% opacity (or 2–4 px-equivalent blur) while the hero works; the hero
enters 100–200 ms after its supporting elements so the eye is already parked.

**4. Straight ahead vs pose to pose.** Pose-to-pose is the estate default —
shipped animation is a frozen spec of keys (D-1397). Straight-ahead is for
candidate-stage and generative work, particles, and ambient life, where the
unplanned feel is the point. Never ship straight-ahead output unreviewed.

**5. Follow-through and overlapping action.** Parts stop at different times:
attached/child elements lag the parent by 50–150 ms, trailing elements offset
their stops by 100–200 ms. Lower spring stiffness = more trailing. This is the
single highest-yield principle for character rigs — hair, cloth, props, tails.
The same offsets in frame form, for character work at 24 fps (ai-3d-animator
fold-in, §11): body starts at f0, **head +2f, arms +4f, tail/ears +6f**, and
the trailing parts keep moving 2–4f after the body stops — overshoot slightly
past, return, rest. The frame form and the ms form are one prior at two
rates; use the form of the timeline you are authoring in, never both.

**6. Slow in and slow out.** The directional easing law, §2.1. Restated here
because it is a principle, not a preference: linear spatial motion is a defect.

**7. Arcs.** Natural motion curves. Perpendicular offset at path midpoint:
~5% of travel for the corporate register, 10–20 px-equivalent (estate: 0.01–0.03
stage units) for neutral, pronounced for playful. Straight paths are a
deliberate mechanical statement, never a default.

**8. Secondary action.** Amplitude 30–50% of the primary, starting 50–100 ms
after it, on a *different* easing family. The shadow that grows as the card
lands; the prop that settles after the hand. See also the three-layers rule, §0.

**9. Timing.** §1's tables, as a principle: timing *is* the acting. Weight and
mood are read from duration before any other cue.

**10. Exaggeration.** Beyond-target scale 10–30%, rotation ±5–15°, scaled by
register: Playful 15–25%, Energetic 20–30%, Corporate 0–5%, Premium 0%.
Exaggeration is a register decision, not a per-beat whim.

**11. Solid drawing.** In estate terms: volume and proportion consistency
across keys. A rig that changes a character's proportions between poses has
failed this principle regardless of how good any single pose is — this is the
principle-level statement of the estate's identity discipline. Implied light
(shadow behaviour) must stay consistent with the scene's source.

**12. Appeal.** The sum property: smooth curves over sharp angles, consistent
personality, timing that satisfies. Named appeal killers: jerky motion,
inconsistent timing, abrupt stops, uniform animation (everything moving the
same way at the same amplitude).

## 4. Motion personality and brand identity

One archetype per title, applied to ≥90% of beats; borrow another archetype
only for marked moments (a corporate title may borrow Playful for its success
beat) and ease into the shift — never snap. (Source: director/
motion-personality.md.)

| Archetype | Duration band | Signature easing | Overshoot | Squash | Path character |
|---|---|---|---|---|---|
| Playful | 150–300 ms | ease-out-back, bouncy springs | 10–20% | Yes, on impacts | Arcs, never straight |
| Premium | 350–600 ms | (0.4, 0, 0.2, 1) | 0% | Never | Smooth curves, subtle parallax |
| Corporate | 200–400 ms | (0.2, 0, 0, 1) | 0–3% | No | Mostly straight, small arcs |
| Energetic | 100–250 ms | ease-out-expo / elastic | 15–30% | Yes, exaggerated | Dramatic arcs, diagonal, large displacement |

**Brand motion identity = three constants**, fixed per title:
1. **Signature easing** — one curve carries ~80% of beats (Playful:
   ease-out-back; Premium: gentle-float; Corporate: standard; Energetic:
   ease-out-expo).
2. **Duration palette** — the quick/standard/slow triple from §1.4.
3. **Entrance pattern** — one consistent entry style (Playful: rise from below
   with bounce; Premium: fade + scale 98%→100%; Corporate: slide + fade;
   Energetic: edge snap with overshoot).

Keyword routing when a brief is vague: fun/whimsical/cute → Playful;
elegant/minimal/luxury → Premium; clean/professional/dashboard → Corporate;
dynamic/bold/exciting → Energetic. Unspecified UI → Corporate; unspecified
illustration/character work → Playful.

## 5. Narrative shape of a beat

Four acts, scaled to total duration (source: director/narrative-structure.md;
the choreography essay's three-phase reading — setup 20–30% / action 30–40% /
resolution 30–40% — is the same shape with reaction folded into resolution):

| Total | Anticipation | Action | Reaction | Resolution |
|---|---|---|---|---|
| 100–200 ms | skip | 60–70% | skip | 30–40% |
| 200–400 ms | 10–15% | 40–50% | 10–15% | 25–30% |
| 400–800 ms | 15–20% | 30–40% | 15–20% | 20–25% |
| 800 ms+ | 20% | 30–35% | 15–20% | 25–30% |

Reaction timing: shadows/attached parts react 50–100 ms after the primary,
siblings 50–150 ms, environment 100–200 ms; counter-motion is simultaneous.
Resolution ends with **100–200 ms of stillness** before the next beat — even
50 ms of settle changes the read. Skip the reaction act for trivial toggles.

## 6. Choreography

(Source: director/choreography.md + SKILL.md stagger tables.)

- **Lead with the hero.** Largest displacement, strongest easing. Supporting
  elements are subtler in *every* dimension.
- **Spatial origin consistency.** Everything enters from a shared direction or
  origin. Mixed entry directions read as chaos, not richness.
- **Counter-motion.** When the hero moves, the ground answers at 20–30% speed
  in the opposite sense: hero enters left → background drifts right (20–30%);
  hero scales up → shadow scales down (10–20%); hero lifts → shadow spreads
  and softens (20–30%); hero rotates CW → ambient drifts CCW (15–25%).
- **The 1/3 rules.** (a) *Distance*: no unbroken travel beyond 1/3 of the stage
  without an intermediate key (direction change, speed change, arc adjustment).
  (b) *Density*: with 3+ elements in motion, at most 1/3 are active at once —
  element 1 settles as element 3 starts.
- **Stagger.** One easing family for the whole cascade; vary start times only.

| Pattern | Per-step delay | Total budget | Use |
|---|---|---|---|
| Micro cascade | 20–40 ms | <200 ms | Lists, grids, small parts |
| Standard | 50–100 ms | <400 ms | Panels, groups, rig parts |
| Wave | 30–60 ms | <500 ms | Bars, continuous fields |
| Dramatic | 100–200 ms | <600 ms | Hero sequences |

  Directions: reading order (lists), centre-out (hero), reverse (exits),
  random (organic fields). **Hard cap: total stagger <500 ms** — note the
  source's own dramatic row (600 ms) exceeds its stated cap; the cap governs
  (see lane record). Optional punctuation: the last element lands with slight
  overshoot.
- **Shared triggers.** Elements reacting to one event all *start* within 50 ms
  of each other; they may *land* staggered. Motion originates from the trigger
  point.
- **Depth through speed** (parallax law): foreground displacement 1.0×,
  midground 0.5×, background 0.2× — speed falls with depth.
- **Ambient patterns** (source: patterns/ambient-continuous.md): ambient
  amplitude 10–20% of primary, never attention-demanding. Breathing: scale
  0.98–1.02, sine ease-in-out, 2000–4000 ms/cycle (waiting/idle 3000 ms,
  background 4000 ms at 0.99–1.01). Floating: ±5–15 px-equivalent vertical,
  3000–5000 ms/cycle; layered floaters use *different* periods (e.g. 4000 /
  5500 / 3500 ms, phase-offset 30%/60%) so they never sync up. Pulsing beyond
  ±5% scale stops being ambient and becomes a demand.

## 7. Quality checklist as gates

Adapted from reference/quality-checklist.md. Severity is a gate decision:
CRITICAL blocks the beat; HIGH blocks unless the record names why; MEDIUM is a
named note. Items tied to web rendering (layout-property animation, viewport
element counts, transform/opacity compositing) are re-expressed as their
estate equivalents or dropped — see the lane record for the mapping.

**CRITICAL — never ship:**
- [ ] Linear easing on spatial movement (rotation/progress/timers excepted).
- [ ] Opacity-only change for an important state.
- [ ] Unbroken travel beyond 1/3 of the stage with no intermediate key.
- [ ] Missing primary layer.
- [ ] Total stagger ≥500 ms.
- [ ] A property animated that the target medium cannot represent exactly
      (estate form of the layout/jank rule: if the frozen spec can't hold it,
      it doesn't ship).

**HIGH — block unless justified in the record:**
- [ ] Missing secondary layer.
- [ ] Duration outside the §1 tables for the element's weight class.
- [ ] Directional easing violated (entrance not decelerating, exit not
      accelerating).
- [ ] Personality inconsistent with the title's archetype (§4).
- [ ] No follow-through on attached/child elements (§3.5 offsets).
- [ ] No reduced-motion alternative on interactive surfaces (ardor UI):
      the beat must have a low-motion variant or a duration-0 form.

**MEDIUM — name it in the record:**
- [ ] Missing ambient layer.
- [ ] No anticipation phase on a beat ≥200 ms.
- [ ] Overshoot outside the §2.5 budget for its context.
- [ ] Missing or weak arcs on a non-mechanical path.
- [ ] Missing counter-motion where a ground/background exists.

**Emotional read checks** (source checklist, kept as review questions):
emotion named before properties were chosen; setup → action → resolution
present; intensity matched to the beat's importance; the same interaction
always uses the same motion; still appropriate on the hundredth viewing;
readable at full speed without slow-motion inspection.

## 8. Troubleshooting (source: reference/troubleshooting.md + SKILL.md)

| Symptom | Likely cause | Fix |
|---|---|---|
| Robotic | Linear easing, straight paths | Curves (§2) + arcs (§3.7) |
| Too slow | Duration above weight class; ease-in on an entrance | §1 tables; decelerate entrances |
| Cheap / flat | Missing secondary + ambient layers | §0 three layers; §6 ambient |
| Distracting | Too many elements active; amplitude too high | 1/3 density rule; cut amplitude |
| No personality | Generic easing everywhere | Fix the archetype (§4) and its signature curve |
| Weightless | No anticipation, no follow-through, overshoot on heavy subject | §3.2, §3.5, §2.3 material caps |

## 9. Adjacent estate skills (integrate, don't duplicate)

- `local-animate-a-character` owns route selection and the gate stack for
  taking a character to a shippable clip; this skill supplies the timing /
  easing / choreography judgement that route calls.
- `local-game-feel-juice` owns the event-layer techniques around an impact
  (hit-stop, shake, bursts) in the ~200 ms window; this skill sets the
  durations and curves those techniques ride on.
- `local-frame-exact-capture` owns deterministic capture for verdicts; a
  beat judged here is proved there, at full speed and at viewing size.

## 10. What this skill is not

- Not a renderer, exporter, or runtime. The source's Creator MCP export route
  is excluded by the evaluation that commissioned this skill.
- Not a substitute for measurement: if a beat's timing is contested, the
  grammar atlas measures the reference; this skill judges the recreation.
- Not UI-only: where the source spoke of widgets, this skill speaks of
  element weight and viewer attention, which is what the numbers were always
  measuring.

## 11. Fold-in provenance — ai-3d-animator priors

Three items were folded in from matinsizen's `ai-3d-animator-skill`
(github.com/matinsizen/ai-3d-animator-skill, MIT, © 2026 matinsizen; seat
read 2026-12-16, LICENSE verified MIT from the seat's own file): the
character-action frame-count chart (§1.5), the frame-form overlap offsets
(§3.5), and the exact volume-preservation form (§3.1). The rest of that
source was **not** folded, by comparison: its easing library duplicates §2
(named beziers and spring bands here; its polynomial forms are the same
curves in another parameterisation — see the §2.4 caution), its twelve
principles duplicate §3, and its anti-pattern audit duplicates §7/§8. Its
procedural-primitive example models and dual Three.js/Blender example
machinery were not transferred at all: they teach stylised motion on
primitives, carry no rig or format machinery, and the estate's benches own
that surface. The folded numbers are fluidity *priors* — authoring starting
points in the quantities the estate's fluidity tiers measure — never
evidence about any shipped clip.
