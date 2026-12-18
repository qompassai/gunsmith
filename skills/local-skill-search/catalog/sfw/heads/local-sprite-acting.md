---
name: local-sprite-acting
description: >-
  Direct 2D character performance so a sprite reads as a living actor instead of a sliding cutout: three motion layers running at once — primary (what the body is doing), secondary (what drags behind: antennae, hair, held items), and ambient (breathing, blinking, weight shifts) — from timing and layered transform math over existing sprites, with no new art.
content_label: sfw
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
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


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-sprite-acting/SKILL.md (~1613 est. tokens)
- references/bevy-notes.md — 5474 bytes
- references/techniques.md — 4475 bytes
- skill.yaml — 526 bytes
