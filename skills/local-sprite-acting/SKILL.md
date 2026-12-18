---
name: local-sprite-acting
description: >-
  Direct 2D character performance so a sprite reads as a living actor instead of a sliding cutout: three motion layers running at once — primary (what the body is doing), secondary (what drags behind: antennae, hair, held items), and ambient (breathing, blinking, weight shifts) — from timing and layered transform math over existing sprites, with no new art.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  category: animation-motion
  content_label: sfw
---


# Sprite Acting

Characters read as "alive" when three motion layers run at once:
**primary** (what the body is doing), **secondary** (what drags behind —
antennae, hair, held items), and **ambient** (breathing, blinking, weight
shifts). The reference is *Claude Dreaming* (Dream in Code, "Claude 5.5
Opus creates a small 2D/3D video with code"): the cube-headed companion's
bouncy run (~2:06), the robot's idle bob and tilt in the attic (~0:12),
and the antenna-star wobble in the space drift (~3:10) are all built from
the inventory below. None of it needs new art — it is timing and layered
transform math over existing sprites.

Plain-English version: a sprite that only translates looks dead. Give it
a heartbeat (idle cycle), weight (squash & stretch), and drag (secondary
motion), and the same pixels start acting.

## Workflow

1. **Cast the moment.** Name what the character is doing (idling,
   running, reacting, celebrating). Acting without a verb is fidgeting.
2. **Build the primary first:** the body's main transform track —
   position hop for a run, crouch for anticipation, lean for a reaction.
   Get the silhouette readable at 2× speed before adding anything else.
3. **Add secondary motion:** pick 1–3 trailing parts (antenna, hair,
   scarf, held tool) and drive each with a spring-damper chasing the
   primary. Lag is the whole trick — the trailer must arrive late.
   Prerequisite, stated plainly: a part can only trail independently
   if the source separates it (its own layer/region) with a recorded
   pivot. On a flat, unseparated sprite the honest move is a
   whole-sprite transform, and the limitation is named in the work
   record — faking a part pivot the art does not carry tears the
   figure at the seam.
4. **Add the ambient layer last:** breathe cycle, blink timer, weight
   shift, look target. These run even when the character "does nothing."
5. **Verify at phone scale, at speed.** Watch the silhouette only
   (squint test): if the action reads as a blur, the primary is too
   small — scale it up before touching the secondary.

## Technique inventory

| # | Technique | One-line mechanism | Video moment |
|---|-----------|--------------------|--------------|
| 1 | Idle breathe | Position bob ±2 px + scale 1.0→1.02 on a ~1.2 Hz sine; never perfectly periodic (add a second detuned sine) | Robot in the attic |
| 2 | Squash & stretch run | Volume-preserving scale: stretch (1.15 y / 0.87 x) mid-stride, squash (0.85 y / 1.15 x) on footfall | Companion's run ~2:06 |
| 3 | Anticipation crouch | 6–10 frame squash *opposite* the coming action before launch | Run takeoff, jump prep |
| 4 | Spring-damper trailers | Secondary parts chase primary with stiffness k and damping c; underdamped (c < 2√k) for wobble | Antenna star, dangling bits |
| 5 | Blink & look | Lids close 2 frames every 2.5–5 s (randomized); pupils ease toward points of interest | Dialogue close-ups |
| 6 | Weight shift | Idle lean ±3° / ±2 px with 4–7 s period; feet planted, hips move | Human character standing |
| 7 | Gesture overshoot | Hand/head moves ease past target 5–10% (easeOutBack) then settle | Robot's excited tilt |
| 8 | Landing settle | On impact: 1-frame squash, then 2 decaying bounce oscillations | Every jump/footfall |

Mechanism detail, timing numbers, and spring math:
[references/techniques.md](references/techniques.md).
Concrete Bevy/Rust sketches: [references/bevy-notes.md](references/bevy-notes.md).

## Posing order — static pose work (Night School Plan 34)

Adopted 2026-11-08 (per D-1088) from Night School Plan 34's gated
comparison (4 poses × 2 orders on a conformed rig; PASS3-REBUILD
numbers in the plan record). Their order's spine, for STATIC pose
work, with the estate retentions:

1. **Support-chain first.** The chain that carries the weight is
   posed first; feet are finished as their own late pass. Standing
   → hips+legs together; seated/prop → thighs first, pelvis as
   their block; second subjects → placement first.
2. **Mid-build distance read before hands (T8).** A Workbench
   preview (front + side) is a scheduled phase in scripted posing,
   not a final verify. It caught the seated pose's support defect
   while correction was still cheap; the estate order's late read
   cost a post-build pelvis move under finished hands.
3. **Contact terminal (T10), prop-to-body.** Hands and contacts
   are finished last, against the final body — the comparison's
   best hand registration (pose 4, −2.0 cm vs the estate run).
4. **Chain-scoped partial capture.** Poses are saved as full +
   chain-scoped partials during the session and verified by
   re-application to a reset figure (library practice, Pass 1
   evidence).

Retentions: **look-leads-head** stays for animated work (head-after-
chest, T5, is recorded stills-neutral, not superior), and the
ambient/expression layer stays last in animated work (absent from
the source entirely — a stills artifact). Posing order is craft,
not content: the same grammar applies unchanged to SFW pose work.

## Operating Rules

1. **Primary first, always.** If the silhouette doesn't read with
   secondary and ambient disabled, no amount of wobble will save it.
2. **Volume is conserved.** Squash & stretch keeps x·y ≈ 1 (area);
   breaking this reads as a glitch, not energy.
3. **One anticipation per action.** Wind up once, commit. Double
   wind-ups read as indecision.
4. **Secondary lag is bounded.** Trailers chase within 100–250 ms;
   slower reads as drunk, faster reads as rigid.
5. **Blinks punctuate.** Trigger a blink on state changes (line of
   dialogue ends, target reached) — random-only blinking looks nervous.
6. **Never write to a game repo as part of this skill.** Deliver
   technique guidance and sketches; integration is a separate
   authorized task.
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
