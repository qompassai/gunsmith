---
name: local-threejs-game-pack
description: >-
  The organisation of a director-and-specialist game skill pack,
  re-expressed engine-neutrally for estate packs in ardor and Loaf:
  one director skill that owns scope, routing, and the consolidated
  verification pass; phase-named specialist skills loaded only when
  their phase begins; an evidence manifest that declares the captures
  a run must produce before any are taken; canvas-inspection QA that
  checks pixels, state hooks, and run identity rather than file
  existence; and a five-beat VFX choreography grammar with topology
  diversity and budget guardrails. Use when structuring a new estate
  skill pack for game production, or when a pack's QA needs declared,
  checkable evidence. Trigger keywords: skill pack structure, director
  skill, specialist routing, evidence manifest, canvas inspection,
  VFX choreography, five-beat effect.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  category: game-production
  content_label: sfw
---

# Game skill packs — director, specialists, declared evidence

A game-production skill pack works when three structures hold: a
director routes, specialists stay in their phase, and verification
is declared before it is run. This skill carries those structures —
plus the source pack's VFX choreography grammar — re-expressed
engine-neutrally for estate packs built on ardor and Loaf. The
engine the source pack targets is not the estate's authoring home;
only the organisation transfers.

**Category choice.** `game-production`, a better fit than
`animation-motion`: the trigger is organising how a game gets made
(studio process, routing, QA), which is the game-production family's
stated scope. The VFX choreography section touches motion, but one
section does not move the pack's centre of gravity.

**Provenance.** Adapted clean-room from
majidmanzarpour/threejs-game-skills
(github.com/majidmanzarpour/threejs-game-skills, MIT, (c) 2026
Majid Manzarpour; seat LICENSE verified 2026-12-16 in the linkwalk2
tranche-4 build). **Non-transfers:** the source pack's generator
skills route asset creation through paid third-party generation
APIs; those skills and every paid route are **excluded entirely**
under the estate's no-spend rule — estate assets come from estate
tooling. The upstream installer, its scripts, and its engine code
are not copied, run, or depended on; the pack's host-engine agent
configuration files were read as data only. No upstream text,
templates, or asset kits are carried.

## 1. The director pattern

One skill in the pack is the director. Its job:

- **Own the scope call.** The requester's own words set the bar: a
  small game is not a request for the premium pipeline, and a
  request for polish is not satisfied by a first playable slice.
  The director states which bar applies before routing anything.
- **Own the route table.** A phase table names each specialist,
  what it owns, and when it is loaded. Users name the outcome; the
  director names the specialists — nobody should have to enumerate
  the pack to use it.
- **Own integration and the one verification pass.** Specialists
  report to the director; the director consolidates their results
  into a single check set sized to the change, instead of every
  specialist running its own full suite.
- **Delegate with contracts.** Independent work goes out with
  separate file ownership, an explicit input/output contract, and
  acceptance criteria; normally a lead plus at most two workers.
  Blocking integration work stays with the lead.
- **Keep the progress artefact.** Substantial builds maintain one
  living progress file: intent and constraints, decisions, completed
  work, pending items with their identifiers, known defects, and
  next actions. After any interruption it is re-read before work
  resumes, and a correction updates pending work rather than
  replacing the objective.

## 2. Specialist organisation

- Specialists are named by phase and surface, not by tool: loop and
  feel, world and look, signature effects, interface, triage and
  performance, QA and release. Asset production is a specialist
  family of its own, split by medium.
- **Phase-gated loading.** References and specialist bodies load
  when their phase begins, never all upfront; a narrow change loads
  only the affected specialists and the exact reference rows it
  touches. Record what was actually loaded when reporting — a phase
  label is not an invocation.
- Each specialist ends with a report contract: what it built, the
  measurements it took, and the evidence it produced, addressed to
  the director's consolidated pass.
- Sibling resolution is by the loaded pack's own directory first;
  mixing versions of a pack across install locations is a defect.

## 3. The evidence manifest

Verification is declared before it is run. A manifest file in the
project states, for one run: a run identifier, the capture set, and
the artefacts the change requires.

- Each capture names a viewport class and a state. Pairs are
  distinct; the set is non-empty; a capture that failed is never
  dropped from the declaration to make the set pass.
- A fresh run identifier and output directory are used whenever
  code or assets change; old reports are never relabelled as new
  evidence.
- A named state must be reached through a real hook the project
  implements: the hook finishes setup, acknowledges the state it
  actually reached, and can freeze simulation while rendering
  continues, so a capture shows a settled frame of a real state.
  Faked acknowledgements are a gate failure, not a shortcut.
- The checker verifies only the declared set: run identity,
  viewport and state fields, a successful non-blank inspection, no
  recorded runtime errors, and required artefacts present and
  non-trivial. It proves coverage and freshness — never artistic
  quality or gameplay correctness, which still require looking at
  the captures and playing the game. A legacy existence-only check
  (do cited files exist) is named as such and carries no freshness
  claim.

## 4. Canvas-inspection QA

The inspector behind the manifest reads the rendered surface
itself, not the DOM around it:

- capture each declared viewport/state pair, saving the frame
  beside its report at the declared size;
- record pixel metrics with the report (a blank or single-colour
  frame fails, however clean the logs are);
- record requested state, applied state, and run identity with
  every capture, so a stale or mislabelled frame is detectable;
- bound the preparation: after state setup, wait for visual
  stability and rendered frames inside a timeout; missing hooks,
  unknown states, timeouts, and mismatched acknowledgements all
  fail the capture;
- deterministic captures need a seed hook, held to the same
  standard: requested explicitly, acknowledged honestly.
- Motion work needs motion evidence: unpaused sequences covering
  the beats of section 5, not only stills — a paused frame cannot
  prove timing.

## 5. VFX choreography patterns

The source pack's effects grammar, engine-neutral:

- **Five beats, always.** A signature effect is choreographed as
  anticipation (build-up at the source, often drawn inward), a
  readable telegraph (the shape that tells the player what is
  coming), a brief hold into the impact climax (a short stillness
  or dip, then a one-to-three-frame punch), the sustained payload,
  and a cooling aftermath (residue, embers, settling). Flat loops
  and instant pop-ins are not signature effects.
- **Topology diversity.** Distinct abilities get distinct
  silhouettes — rails, cones, cages, tendrils, chains, waves,
  swarms, drops, barriers, ruptures. Recolouring one spinning ring
  per ability is the named anti-pattern.
- **Shape and value before glow.** An effect must read as a crisp
  dark-to-bright silhouette with bloom disabled; bloom is reserved
  for hot cores and impact edges, at restrained strength, over a
  high-dynamic-range pipeline that does not clamp before the bloom
  pass.
- **Depth-softened integration.** Soft effects sample scene depth
  to fade hard intersections and paint contact light where they
  meet floors, walls, and characters — with an explicit fallback
  tier where depth sampling is unavailable.
- **Deterministic, allocation-free, NaN-safe.** Buffers and scratch
  objects are pre-allocated; effects run from accumulated effect
  time and a seeded generator, never wall-clock randomness, so
  captures and scrubs reproduce; shader math guards every
  fractional power and normalisation, because one NaN fragment can
  black out an entire HDR frame.
- **Coupling.** Anticipation anchors to real bones or sockets;
  impact triggers the gameplay side's hitstop, shake, and field-of-
  view response; phase-matched sound is aligned to the beats.
- **Budgets are part of the design.** Draw calls, shared texture
  count and size, dynamic lights, and full-screen transparent
  layers each carry a desktop and a reduced target; an effect that
  busts the budget is redesigned, not shipped hopefully.
- **Layered construction.** A signature effect combines three to
  five complementary layers — contrast backing, a carved main
  body, instanced debris or glints, source anticipation, a brief
  pooled light, an optical shockwave — sharing geometry and
  materials, with a clean trigger/update/dispose contract and a
  reduced-motion switch.

These patterns pair with `local-game-feel-juice` for the moment-to-
moment impact vocabulary and with `local-motion-design` for the
timing and easing tables the beats are set against.

## 6. Assembling an estate pack

1. Write the director first: scope rule, route table, progress
   artefact, verification ownership.
2. Add specialists by phase; each gets its report contract before
   its techniques.
3. Adopt the evidence manifest and canvas-inspection discipline
   from the first playable build, not at release time.
4. Give every signature effect a choreography brief (topology,
   three-value palette, beat timings, anchors, clarity clearance)
   before implementation.
5. Keep the pack's own maintenance honest: when the pack itself
   changes, compare behaviour on fixed evaluation tasks, and let
   the results — not familiarity — say whether the change helped.

## Cross-references

- `local-ardor` — the estate game/app maker; packs organised by
  this skill are built for its surfaces.
- `local-game-feel-juice` — impact and celebration vocabulary that
  the choreography beats draw on.
- `local-motion-design` — timing, easing, and choreography tables
  for the beats and interface motion.
