---
name: local-scenario-animation-workflows
description: >-
  Clean-room animation-workflow families adapted from an expert-tool skill
  collection: a lead-plus-specialists pattern for Blender animation work
  (stepped blocking with pillars, late and partial splining, handle types
  as timing decisions, lip sync as rhythm before shapes, measurement-based
  review gates), sprite animation production (grid-spec sheets, frame-order
  verification, measured seam closure, one shared palette, baseline
  alignment), a concept-frame-locked 2D shot built from image cards in
  Blender (parallax layers, measured ground line), and video-to-motion capture treated as a rough,
  cleanup-needing motion source (choose the output form first, footage
  that captures well, multi-performer limits). Use when planning or
  reviewing character animation in Blender, producing sprite cycles,
  building a 2D card shot, or sourcing motion from reference video.
  Trigger keywords: blocking splining pillars, lead specialist animation,
  sprite sheet grid spec, seam closure, video to motion, mocap cleanup,
  parallax card shot.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  category: animation-motion
  content_label: sfw
---

# Scenario Animation Workflows — expert families, clean-room

Four animation-workflow families, adapted as **method only** from an
expert-tool skill collection: how a lead routes work to specialists, how
Blender character animation is blocked and splined, how sprite cycles are
specified and proven, how a 2D shot is built from flat cards in Blender,
and how motion is sourced from video. The estate homes are unchanged:
authoring lives in the estate engines and the Blender bench, judgement
lives in `local-motion-design` and `local-animate-a-character`, and this
skill supplies the workflow patterns those skills call.

**Provenance.** Adapted clean-room from scenario-labs/skills
(github.com/scenario-labs/skills, MIT, © 2026 Scenario Inc.; seat read
2026-12-16, LICENSE verified MIT from the seat's own file) — specifically
its expert-tool families (the Blender DCC family) and its sprite-animation,
Blender-2D-animation, and video-to-motion skills, re-expressed in estate
terms. What was **not** adapted is named under Non-transfers and binds
every use: the paid hosted generation core is barred as load-bearing, and
none of its pointers, accounts, or filing routes appear here as routes.

**Why one skill, not several.** The four families share one scaffolding —
a lead that routes, specialists that execute one stage each, measurement
gates between stages, and a hard line between authored motion (which
ships) and generated or captured motion (which is reference or rough
input). Splitting them would duplicate that scaffolding and the exclusion
discipline four times; as sections of one skill, each family keeps its own
procedure and gates while the shared law is stated once.

## The lead-plus-specialists pattern

- **A lead skill routes; specialists execute.** The lead owns the
  execution protocol (which channel, what a stage backup is, when work
  goes headless) and the map to specialist skills: animation, rigging,
  retopology, UV and baking, export, previs, and the rest of the bench's
  crafts. A specialist never re-decides the lead's protocol; the lead
  never re-teaches a specialist's craft.
- **Work is a loop, not a script.** Build big to small; at every stage,
  turn the artefact, measure it, and fix it before adding detail. A stage
  ends with a saved backup copy that leaves the working file untouched,
  so a later stage can always restart from the last good state.
- **Channels are chosen by the work.** Interactive craft (sculpting,
  weight painting, judging a viewport) goes through the live session, one
  short idempotent step at a time, each returning a compact result. Batch
  work (renders, audits, bakes, exports) goes headless, factory-clean,
  with a failing script producing a failing exit — a headless run that
  reports success on a crashed script is a defect in the harness, not a
  result.
- **A timed-out step has an unknown outcome.** Read the scene again
  before retrying; never resend a step blind.
- **Version deltas are checked, not remembered.** The bench's Blender
  version is read at the start of the work, and any remembered operator
  or API from an older version is verified against the running build
  before it is trusted. (Estate build of record: Blender 5.3 — see
  `local-blender-authoring-loop`.)

## Family 1 — Blender character animation

The craft core, distilled from studio animators. Numbers are authoring
priors at 24 fps unless stated; scale them by the shot's rate, and let
`local-motion-design` judge the result.

### Blocking discipline

- **Stay stepped long.** Computer in-betweens are unintentional poses:
  they make notes hard and motion floaty. Keep adding hand-made
  breakdowns while the shot is stepped; splining is short and late.
- **Never spline the whole blocking.** Key every main control on every
  key pose, copy each pose to the end of its hold (**pillars**), then
  spline the body only; face and fingers stay stepped until their own
  pass. The measured failure this prevents: a naive whole-blocking
  conversion lets the next move bleed across a hold, while pillars hold
  the pose exactly.
- **A continuous contact is not a hold.** Pillaring a landing frame
  brakes the body before impact and the landing floats. Contacts inside
  continuous motion stay in the interpolated set, with hard (vector)
  handles on the contacting foot.
- **Snaps are authored.** A pose change after a hold takes 2–3 frames by
  hand; only big deliberate moves are left to interpolation. A pose needs
  about 6 frames of hold to read.
- **Key poses on odd frames with even gaps**, so a true middle frame
  exists for the breakdown. The breakdown shapes the arc first and the
  timing second; favouring it late leaves more travel for the last
  frames, and the fastest part of a move is what draws the eye.
- **Handle types are timing decisions.** Clamped-auto handles keep holds
  flat; plain auto overshoots between equal keys (use it deliberately to
  push a pose or cushion a settle); vector handles are for hard hits,
  contacts, and take-offs; free handles for burst spacing and exact arcs.
- **Lead with one part.** Block a torso-only rhythm pass first, or lead
  with the centre of gravity for mechanics and the head or eyes for
  acting; layer the rest over it. Overlap belongs in the blocking, and a
  head never turns on one axis only. After splining softens the shot,
  re-inject energy: timing accents, overshoots, parts desynchronised by
  1–2 frames per chain link, head lag of 2–3 frames in cycles.

### Lip sync and face

- **Rhythm before shapes.** Key the jaw first, stepped, opened big only
  on accents; closed-mouth consonants (M, B, P) are closed at least
  2 frames and closed *before* the sound. Off-sync is usually a missing
  preparation beat, not a global offset — do not slide the whole track.
- **Eyes lead.** Eye darts take 1–2 frames and lead the head; brow
  changes take 3–10 frames. A jaw that opens on every syllable chatters;
  accents are clearly fewer than syllables.

### Measurement gates (an agent cannot scrub, so it measures)

- Hold drift near zero after splining; overshoots only where a settle was
  authored.
- Foot slip under a millimetre on contacts; the lowest point of the body
  never below the floor, sampled at sub-frames.
- Airborne centre of gravity fits a ballistic arc with a gravity ratio
  near 1 at real scale; one gravity governs the whole shot, and flights
  are whole frames (rounding flights to even frame counts measurably
  changes hop heights).
- Limb extension stays under full length wherever the limb is meant to
  stay bent; a leg at stand or push-off that reads straight is an
  IK-stretch defect, cured with soft knees, not by shortening the move.
- Arcs are checked in camera pixels at the real render size (normalised
  coordinates squeeze one axis and invent sharp turns at apexes).
- Staging: the subject is at least ~12–15% of frame height for a single
  subject, and the shadow's gap visibly closes at contacts — a subject
  lost in an empty frame fails however good its curves are.
- Squash is applied on the object itself in world axes, never on a
  parent that also aims it (the measured failure twists the pattern on
  stretch frames); a bouncing object gets keyed whole-frame contacts and
  a squash frame, never a bounce easing curve, which shows no squash.

## Family 2 — Sprite animation

- **A sheet is a written grid spec, not a hopeful prompt.** Rows and
  columns, one scale, one camera, one facing, one ground baseline, the
  beats per frame range with the last frame matching the first, generous
  margins, no labels. A hold is the same pose across extra frames — it is
  specified in the grid, not requested as a production step.
- **Frame order is verified, never assumed.** Extracted or delivered
  frames carry no trustworthy index; their order is proven against a
  contact sheet and the clip's first and last frames before any stride
  math, slicing, or assembly. Order is then carried as the lane's own
  list — never rebuilt from listings or timestamps.
- **Seam closure is measured against the motion itself.** A loop closes
  when the frame-to-frame delta across the seam sits at or below the
  baseline delta of the window being looped — not the whole sequence's
  baseline, and not an eyeball pass on locomotion (eyeballing passes
  visibly broken loops; on a near-static idle, comparing first and last
  frames is enough).
- **If the seam is wide, search before regenerating.** A generator's
  first frame often diverges from its own later frames; no re-run fixes
  a loop anchored to it. Search start/end pairs inside the delivered
  frames, excluding frame 0, and take the tightest closing window that
  still carries real motion. Trim to where the motion is: a duration
  longer than the action leaves a static tail, and the stride comes from
  the active window, not the delivered length.
- **Alignment is a post step, not a prompt.** Bodies drift between rows
  of a sheet (in one measured run the grounded feet sat dozens of pixels
  higher in the last row); measure each tile's body box and shift every
  tile onto one baseline and one horizontal centre on a wider canvas, so
  nothing clips, before slicing the final sheet.
- **One palette for the whole cycle.** Quantising each frame to its own
  colours makes the cycle shimmer as shades swap between frames; build
  one palette from all approved frames and apply it to every frame.
- **Timing is planned in frame counts.** After generation, frame rate is
  the only timing lever, and delivery formats quantise it (GIF delays sit
  on a 10 ms grid, so rates that divide 100 stay exact). Generate at
  sprite cadence (roughly 8–12 fps, 8–16 frames per cycle) rather than
  decimating a faster render down.
- Estate sprite craft proper — acting, sheets as shipped artefacts, pixel
  discipline — lives in `local-sprite-acting`, `local-pixelfx`, and
  `local-pixelcore-animation`; this family is the production workflow
  around them. Generated frames are reference-class material under
  D-1397 until an estate route re-authors them; a generated sheet does
  not ship as-is.

## Family 3 — The 2D card shot in Blender

A side-view shot built once and re-looked cheaply: **generate (or draw)
the art once per look; animate it once in Blender.**

- **A concept frame locks the look.** One imagined in-game screenshot
  fixes the style; every other picture (sky, far and mid layers, ground
  strip, foreground, props sheet, tree, the hero in two poses) is made
  against it as reference, so the set holds together. Layers are wide and
  tileable; sheets carry wide gaps so pieces cut cleanly.
- **The shot is flat cards in depth.** Pictures become image cards at
  measured depths under an orthographic camera that follows the hero;
  parallax falls out of the depth spacing. Jumps are keyed; props that
  fall or roll get rigid-body physics constrained to the picture plane —
  a prop leaving the plane is the family's signature defect.
- **Measure the set, do not eyeball it.** Horizon, the walkable ground
  line, and platform tops are measured numbers in a per-set config. The
  ground line sits slightly *into* the ground's lip (the measured cure
  for heroes floating a few centimetres plus the run's bob above the
  grass tips in every look).
- **The run loop comes from the clip's own frames.** A short in-place run
  clip is searched for its cleanest one-period loop; the period is copied
  from the search result, never hard-coded — different characters loop in
  different frame counts, and assuming one is a named mistake.
- **A new look is new pictures, same build.** Same file names, same
  measured config shape, a new config instance: the scene builds the new
  look frame-for-frame aligned with the old. Look swaps never re-animate.
- Review stills are read before any render: feet on the ground, no tiling
  seam, every piece inside the frame, structures standing until the hero
  reaches them.

## Family 4 — Video-to-motion (capture as a rough source)

Markerless capture from a reference clip is a **motion source of record
for study and rough passes** — in estate terms it feeds the retarget
stage of `local-mocap-pipeline` the way an FBX clip does, and its output
is never shipped uncleaned and unfrozen (D-1397).

- **Choose the output form before the tool.** Three different products
  hide under one name: the character mesh auto-rigged and animated (the
  rig is the tool's own — it does not retarget onto a skeleton the mesh
  already carries), motion only on a named standard skeleton (choose this
  when the character's existing rig must stay), or motion only from a
  mesh tool's animation-only option. Settling this first prevents the
  classic waste: a beautifully captured clip on the wrong skeleton.
- **Read every input field's type, not its name.** Across tools, the same
  field name takes a mesh in one and a reference image in another; the
  field's declared kind governs. Output formats likewise differ per tool,
  including engine-specific variants; pick the target at capture time,
  because a later format conversion is not documented to keep the
  animation. An export in ASCII text form can be rejected by a legacy
  importer — check the imported animation before calling a file
  bench-ready.
- **Settings that matter when present:** in-place motion for
  code-driven locomotion, looping for cycles, the frame-rate field
  (under whatever name), keyframe cleanup, and the forward/up axis
  fields. A result that arrives turned or lying down is an axis setting
  to fix, not a failed capture to discard.
- **Footage that captures well:** one person, full body in frame for the
  whole clip, feet visible, a static camera, nobody crossing in front.
  Loose clothing and props hide joints. Trim to the move that ships
  before capturing: cost and input caps both follow the clip, and an
  absent cap in a schema is not a promise of unlimited input.
- **Several performers are the hard case.** Few tools track more than
  one person; the performer count is set explicitly on every run (its
  default may be one, and the count changes the result), and there is a
  per-capture cap — split a larger crowd into groups. A performer hidden
  behind others captures poorly: isolate them into their own clip first,
  verify the isolation edit frame by frame (everyone else gone, the kept
  performer present and moving as in the source), and mark every span
  where the source hides them completely as **invented motion,
  unverified** in the record. Expect the isolated capture to keep some
  unwanted movement: promise a rough pass needing cleanup, because that
  is what it is.
- **No footage is a legitimate starting point** only through estate
  reference routes: a generated performance clip is reference material
  under D-1397 like any other, single full-body character on a plain
  background with a locked camera, described beat by beat — and it is
  then captured and cleaned like found footage, never shipped itself.
- **Creature and non-biped subjects** break the human-movement
  assumptions of every capture tool in this family: check frame by frame
  and expect a hand pass in the bench.

## Named non-transfers

- **The paid hosted generation core is barred as load-bearing.** The
  source collection's centre — a hosted MCP service driving paid
  image/video/3D generation under an account, with per-run pricing and
  dry-run quotes — is not adopted, pointed to, or treated as an estate
  route for any step above. Where a family workflow originally ran on
  generated assets, the estate route is its own local/free route of
  record, and generated material is reference-class under D-1397.
- **No session-report filing.** The source's skill that turns a stuck
  session into a report filed on a public tracker is not adopted in any
  form; estate session findings go to the lane's own record.
- **No account, spend, or team-administration machinery.** Skills for
  spend caps, API-key roles, and usage analytics have no estate analogue
  and were not read as workflow material.
- **No installer or hosted-connection instructions.** Nothing in this
  skill installs, connects, or registers an external service; a workflow
  step that cannot run on estate tooling is a named gap, not a route.
- **External-engine specialists are oracle material only.** The source's
  Maya, 3ds Max, ZBrush, After Effects, and game-engine families were
  not adapted: under the native-tooling doctrine those tools are study
  targets, and their animation specialists' transferable content
  (mocap cleanup, IK retargeting, blend spaces) enters the estate
  through `local-mocap-pipeline` and this skill's Family 4, not as
  engine skills.

## Adjacent estate skills

- `local-mocap-pipeline` — the retarget and contract-gate chain Family 4
  feeds and Family 1's output enters.
- `local-blender-authoring-loop` — the estate Blender build loop; this
  skill's lead protocol defers to its build-of-record and IK rules.
- `local-blender-rigify` — rigging specialist for Family 1 shots.
- `local-animate-a-character` — route selection and the shipping gate
  stack above every family here.
- `local-motion-design` — timing/easing judgement; Family 1's numbers
  are priors it can overrule with a measured reason.
- `local-sprite-acting` — direct 2D performance craft downstream of
  Family 2's production workflow.
