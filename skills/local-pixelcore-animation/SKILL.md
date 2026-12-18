---
name: local-pixelcore-animation
description: >-
  Pixel frames from primitives, not sprite sheets: frames are depth planes;
  surfaces: shape (which pixels), form (facing/depth), material (composition,
  light response), lit by computed deferred-2D operators (key, fill, lamps,
  cast/contact shadow, occlusion, haze, reflection, gloss, bloom, palette
  snap) moved by motion operators (rigid parts on pivots, warps from a held
  edge, shared fields, cycles/states), never painted shading/pasted bitmaps.
  frame spec; gated workflow (clock>blockout>test strip>light
  one-by-one>motion>look rounds>capture>handover); debug views; pixel laws
  (whole-pixel held steps, clusters not speckle, seeded determinism,
  byte-identical loop closure). Use making/reviewing pixel art, pixel
  loops/films/stills, parallax scenes, character sheets, or 2D computed
  lighting for lumen/torogao 2D emission. Trigger keywords: pixel animation,
  pixel art composition, depth planes, deferred 2D lighting, light operators,
  motion operators, no sprite sheets, look rounds, palette snap.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  category: animation-motion
  content_label: sfw
---

# Pixelcore Animation — frames composed, lit, and moved by operators

A pixel frame is not drawn. It is **composed**: a stack of depth planes,
surfaces built from shape + form + material, light computed over the stack,
and motion applied as operators to the painted shapes. Because every frame
is a composition of named primitives, a frame is a spec — animatable by
construction, measurable per operator, and reproducible from a seed. That
is the estate's code-as-animation doctrine (D-1397) expressed in the pixel
medium: the spec is the truth, the pixels are its emission.

**Provenance.** Adapted clean-room from xikhar/pixelcore
(github.com/xikhar/pixelcore, MIT, © 2026 Shikhar; seat LICENSE verified
2026-12-16 in the linkwalk2 tranche-1 build — see the programme record).
The method — primitive families, deferred-2D light model, frame spec, and
the round/shot/record gate discipline — is re-expressed here in estate
words for the estate's pixel medium. **Non-transfers:** the upstream
WebGL2/Node engine and its scripts are *study material only*, not an estate
dependency (native-tooling doctrine: the mechanism is re-implemented in
estate tooling — lumen's computed-light / WebGPU authoring lane is the
nearest home — never imported as JS); upstream subject kits, gallery
frames, palettes, and page templates are not adopted; no upstream code is
copied into this skill.

## 1. The six primitive families

Every thing in a frame answers six questions. If one has no answer, the
thing is not yet composable.

| Family | What it is | The question it answers |
|---|---|---|
| Plane | A depth band with its own parallax factor, value range, haze share, and detail level | How far away is it? Does it scroll? How dark may its darks go? |
| Shape | A pixel mask — silhouette with its edge treatment decided on purpose | What is its outline? Where is the edge quiet, where broken? |
| Form | Per pixel: surface coordinates (u, v), a facing (normal), a depth offset | Which way does each pixel face? Where would light and shade sit? |
| Material | A colour ramp, a pattern laid in (u, v), wear, emission, and light-response properties | What repeats? Is it matte, glossy, lit-through, mirroring, or unlit? |
| Light operator | One cause in the lit frame, with its own switch and its own debug view | Which operators touch this surface? Which does it cause? |
| Motion operator | One way a painted shape changes over time | What moves it, driven by what, with what phase? Does its light follow? |

A noun is not a primitive. "A roof" cannot be composed; "a pitched plane in
overlapping courses, glossy, casting shadow, behind the play plane" can.
When a brief names a thing, translate it into the six families before
touching pixels (see §4).

## 2. The light model — computed, never painted

Deferred 2D lighting at the frame's internal resolution:

1. Bake **unlit mid-tone albedo** — material colour only, in whole ramp
   steps. Painted shading is forbidden: it gets lit a second time by the
   operators and ignores every lamp.
2. Per pixel, carry the G-buffer channels the operators read: **depth**,
   **normal** (2D facing), **emissive**, **occluder**.
3. Run the operators, each independently switchable and viewable:
   - **Key** — the one dominant direction (sun/moon). Sets the fields every
     other operator must agree with.
   - **Fill / ambient per plane** — the shadow floor; farther planes get
     their own level, never the near plane's.
   - **Lamps / point lights** — local sources; each emitter must land on
     something. A lit area with no fixture is a soft, low-intensity light,
     not a hard point (hard points band plain walls into rings).
   - **Cast + contact shadow and occlusion** — baked after painting;
     things must visibly touch the ground they stand on.
   - **Haze / air** — per-plane share; depth fog lives behind the play
     plane, never on it.
   - **Reflection and gloss** — a reflective surface shows what is above
     it; without a reflection pass a liquid is a painted band.
   - **Light-through / emissive spill** — emitters spill onto their
     surroundings; glow comes from bloom over real emissive pixels, never
     from a drawn halo.
4. **Composite and snap**: lit colour is mixed against the palette the
   materials actually need under light (each material mixed toward each
   lamp that reaches it), then snapped to the deliberate palette. If the
   palette lacks the colours light makes, the snap invents rings and
   foreign hues — budget the palette for lit mixes, not just albedo.

Debug views are the gate instrument: `albedo`, `normal`, `depth`,
`light-only`, `occluder`, and `final` are judged separately (§6). The
light-only view alone must show the picture's structure; if it does not,
the frame is painted, not lit.

**Rigid background rule:** behind the play plane, light is a function of a
pixel's own plane position, never of screen position — scrolling must not
re-form a far plane's lighting.

## 3. Motion operators

Animation is not drawing frames; it is choosing, per piece, an operator and
its driver.

1. **Split the thing** at its narrowest places (joint, neck, hinge, knot)
   into 3–5 pieces that move against each other. Decide the split *before*
   painting: a piece that turns needs its own art and a pivot; a piece that
   bends needs a held edge and nothing rigid painted across it.
2. **Choose the operator per piece by how it is held:**
   - *Rigid part* — keeps its shape, turns/moves about a pivot; a parent
     chain carries children (what hangs from a moving thing lags, overshoots,
     and settles — follow-through is structural, not decorative).
   - *Warp* — bends from a pinned edge (cloth, banners, tails); state which
     edge is fixed and which axis slides.
   - *Field-driven* — one shared cause (wind, current, crowd pulse) read by
     many pieces. Shared drivers are law: five things swaying to five
     private rhythms read as machinery.
   - *Cycle / state* — gaits, idles, and state machines over the operators;
     periods are whole numbers of frames and every period divides the loop.
3. **Time from observation:** a period, two extremes, and the order parts
   move in — measured from a reference clip when one exists (the grammar
   atlas measures; this skill composes).
4. **Light follows motion:** a moving emitter moves its spill; a turned
   piece keeps its form, so its lit side turns with it.

## 4. From any input to a plan

One pass, whatever the input (words, photo, painting, existing pixel art,
sketch, a screenshot of the user's own game, a clip):

1. Squint for value: 3–5 value bands become the planes.
2. Trace each big silhouette as a box/outline in fractions of the frame;
   note overlaps.
3. Name each form from where its light and shade would sit.
4. Name each material by its repeating unit and its response to light.
5. Find the key (direction, in front or behind), every local source, the
   air, and what reflects.
6. Say what moves, by which operator, driven by what.
7. Choose the frame size: the smallest thing that must read sets a pixel
   floor (a figure needs its body-plan minimum at *this* frame size); the
   floor and its share of the frame set the size.

Authority split: a photo/painting is authority for layout, key, and colour
mood — you supply pixel handling and re-stage perspective as planes. A
pixel-art reference is authority for pixel size, ramp count, and cluster
size — its painted light is *un-baked* back into albedo + operators, never
copied. A clip is authority for phase order and relative amplitude — you
supply absolute speed. The user's own game is authority for everything
visible; match it before applying any default here. References are
measured, never used as textures.

## 5. The frame spec (before any pixels)

Write every line, with numbers, into the work's decisions record:

```
FRAME      W×H and why (smallest thing that must read: … px, … of short side); output scale (whole number); camera/view
PLANES     per plane: contents, value range, haze share, detail share; which plane holds darkest dark / lightest light
SHAPES     the 6–20 masses as boxes/outlines in frame fractions; edge treatment; which recur (→ shared recipes, varied per instance)
FORMS      per mass: flat | pitched plane (pitch/yaw) | round | relief | ridged/faceted
MATERIALS  per mass: ramp; repeating unit + size as share of short side + direction; light response; casts shadow?
LIGHT      key (azimuth, elevation, behind?, colour); fill near/far; each lamp + what it lands on; air; reflections; contact
MOTION     still: "none". Else per plane ≥1 mover: thing → operator → driver → period + amplitude; loop length
PALETTE    ramps dark→light incl. the lit mixes light will make; total ≤ 256; the accent and how rare it is
FORMAT     deliverable kind, length, files, budget · BANNED: what this build will not do · QA: 3–8 named regions + target
```

Then the specificity audit: *would this exact spec serve any similar
prompt unchanged?* If yes, it is generic — push silhouettes, material
units, palette, and motion toward this subject's own world before building.

Plane budget discipline: roughly 70% calm / 30% detail, and calm is never
empty; each plane behind the play plane holds ≥8% of the frame (less is a
strip, not a plane); a near/foreground plane is typically 10–20% in 2–3
tones.

## 6. The gated workflow — round / shot / record

Decide, block out, light, move, then look. Never polish a frame whose big
shapes or light are wrong. Time is budgeted up front (default: ~45 min a
still or UI screen, ~90 min a loop, film, or small game, scaled to the
commission) and the clock is part of the gate, not bookkeeping.

| Phase | Share of budget | Exit condition |
|---|---|---|
| Read, decompose, spec, plan | ≤15% | Spec complete (§5); plan faults named |
| First working version | by 35–45% | Blockout lit; masses, value order, and key read correctly at 1× |
| Light + forms/materials | inside look rounds | One operator at a time: key → fill → lamps → cast/contact → air → reflection → bloom → snap |
| Motion | inside look rounds | ≥1 mover per plane (animated kinds); one shared wind/cause |
| Look rounds | until ~80% | Round verdict `CAPTURE NOW` (see below) |
| Capture, checks, notes | last ~20% | §7 checks pass; honest handover notes |

- **Shot** — a capture of the frame *and its debug views* (final, albedo,
  normal, light-only, occluder, depth). The first look is always a shot;
  a scene's first surfaces are proven on this test strip before detail,
  because every later surface inherits them.
- **Round** — after every few changes: re-shot the views, measure the named
  QA regions (per region, per material: does it read as its material at
  4×?), and write the round's verdict as one block: what is open, the next
  single lever, the clock. Verdicts are `NOT DONE` (names what is open),
  `CAPTURE NOW`, or `OVER BUDGET`. Fix the biggest difference first; a
  round names its 3 biggest differences as *problem → change*.
- **Record** — for loops/films: a frame-stepped recording checked for seam
  (frame at t=0 byte-identical to t=T), even cadence, whole-pixel motion,
  and no boil (per-frame noise) on the motion map.
- **Handover** — only from the capture mark, and only with the round's
  verdict line first, then what was made, the numbers that matter, what
  falls short, and what was not verified. "It works" and "the checks pass"
  do not release a handover early; stopping early is an explicit,
  recorded exception, never a silent one.

Quality levers when a round stalls (apply the one the difference maps to):
judge material, not only tone; never stamp the same shape twice (recurring
things are recipes with per-instance variation); a pitched plane is drawn
tilted, in its own (u, v); reflective surfaces show what is above them;
things touch (occlusion baked); every light has a cause; a preset painter
that reads wrong is replaced by composing the thing from primitives.

## 7. Pixel laws and the check list

1. **One art pixel = one internal pixel**, shown at whole-number scales
   only. Resampling makes unequal pixels: a blurry upscale, not pixel art.
2. **No sprite sheets, no pre-drawn bitmaps** as the composition route —
   a pasted image carries painted light and no normals or depth: a sticker.
3. **Light is computed, never painted** (§2). Albedo stays flat mid-tone.
4. **Every surface has shape + form + material.** A flat fill gives light
   nothing to model. Any mass over ~2.5% of the frame shows a lit side and
   a shade side in the light-only view.
5. **Clusters, not speckle.** Marks are ≥2 px; lone pixels stay under ~1%
   of the frame (stars, sparks, glints excepted); no outlines on world art
   unless the chosen style has them; texture follows structure.
6. **Emissive accents are few, small, and real lights**, each with
   something to land on.
7. **Motion in whole pixels, in held steps, from shared causes**, on a
   fixed tick (1/60 s reference). Sub-pixel motion shimmers; per-frame
   noise boils; uneven holds stutter.
8. **Deterministic.** Seeded randomness only; the same seed + time give
   the same bytes; a still captured twice compares identical.
9. **Figures read by silhouette at 1×** at their size floor, are acting
   (not standing idle by default), and move ≥2 px — and every figure or
   named prop gets a named QA region, because an unmeasured thing is an
   unchecked thing.

Checks are a floor, not a verdict: a frame can pass every band and still
be wrong; when a frame that matches its target fails a band, the band is
wrong for this subject — say so in the record instead of bending the frame.

## 8. Adjacent estate skills (integrate, don't duplicate)

- `local-animate-a-character` — owns route selection and gates for
  character animation generally; this skill is the pixel-medium route it
  can select, and its character-sheet discipline defers to that skill's
  identity lock (Step 0).
- `local-companion-idle-animation` — owns companion idle strips and their
  posture/expression gate; use it for that deliverable, this skill for the
  composition/light method underneath.
- `local-frame-exact-capture` — owns deterministic capture mechanics;
  this skill's shot/record steps are executed through it.
- `local-motion-design` — owns duration/easing/choreography judgement;
  motion operators here take their timing from it.
- `local-depth-mapped-layers` and `local-3d-scene-authoring` — adjacent
  depth/layer composition routes outside the pixel medium.

## Activation

<skill_resources>
</skill_resources>

- **Dedup:** the harness tracks activated skills per session. If already
  in context, skip re-injection.
- **Subagent delegation:** fine for censusing a reference or drafting a
  plane/material decomposition, but keep the frame spec and the round
  verdicts in the main session — composition judgement does not parallelize.
