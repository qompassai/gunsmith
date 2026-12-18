---
name: local-moondeep-animation
description: >-
  Author MoonDeep interaction and battle animation from the measured
  Kotama grammar: phase-chained battle timing and the pose+idle
  interaction grammar as build inputs, grammar-timed expression
  transitions (settle 32f / peak 16f / settle-after 24f), the emphasis
  pulse on register params, freeze-hash admission into the playback
  library (ADMITTED_CLIPS, CANON_PIN re-derived on admission,
  non-admitted refused by name), OE-1b gates, and the measured
  plate-route ceiling — plate rigs carry timing grammar and
  gesture-scale staging only; the 3D route is the fidelity path. Use
  when authoring MoonDeep clips, staging a contest turn, restaging an
  interaction scene, or admitting a clip to the library. Trigger
  keywords: MoonDeep animation, Kotama grammar, motion-clip freeze,
  ADMITTED_CLIPS, CANON_PIN, emphasis pulse, grammar-timed transition,
  plate ceiling, contest staging.
origin_lane: ntranch
content_label: nsfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# MoonDeep Animation — Kotama grammar in, freeze-hash admission out

MoonDeep's animation is authored in `torogao-motion-clip/2` from a
**measured grammar of record** — the Kotama census — not from
generic cadence intuition. MoonDeep's battle is the Descent contest
(`contest.rs`: the decision layer is MoonDeep's own; presentation is
what this skill owns), and admitted clips play through the frozen
playback substrate (`playback.rs`, frozen clips at **24 fps**).

## 1. The grammar as build input

### Battle census (BATTLE-GRAMMAR.md — 1,669 unique body clips of
1,704; 4,215 instances; sample rate 30 fps in the source)

Phase-chained attacks: `Born → Idle/Move/Turn → AttackN_Start →
AttackN_Middle → AttackN_End`, plus Blocked and Hit chains.
Measured phase medians @30 fps:

| Phase | Median |
|---|---|
| Anticipation (Start) | **30f** (1.00 s) |
| Strike (Middle) | **18f** (0.60 s) |
| Recovery (End) | **38f** (1.27 s) — the longest phase |
| Enemy hit reaction | **54f**; boss split 40/40/23f |
| Turn | 13–24f — the cheapest action |
| Idle loop | 32–40f, true loops |

Weight comes from duration, not speed. **Contact timing is never
baked into clips** — zero AnimationEvents in all 4,215 source
clips; hit timing lives in the staging layer and hitbox events.
Spectacle split, as budget: ≈10 particle instances per clip
instance on the character side, but 1,669 body clips : 35 effect
clips by unique authored actions — copy the phase grammar *and*
budget the dressing; either alone diverges.

Context discipline: these are battle values. The compressed
card-game staging pass (battle T1) runs its own estate-derived
parameter table (P-ANT 6f, Travel 4f, P-CON 2f, hitstop 3f +2f per
chain tier, Reaction 6f / fixation 9f, P-REC 8f, P-SET 12f floor)
with the fold-in retune at 24 fps (anticipation 24f / recovery 30f /
reaction 43f as staged) — three context-distinct anticipation
numbers (30f census, retuned staging, 6f compressed pass) that are
never interchanged silently. Floors are law: SETTLE 12f,
ANTICIPATION 2f, RECOVERY 4f; hold cap 8f.

### Interaction grammar (INTERACTION-ANIMATION.md — 34 Spine
skeletons, 127 animations)

- **63 expression poses are 0.00 s** — held poses (attachment swaps
  + slot colour), not animations. **64 timed animations** 0.6–5.33 s.
- Idle loops **2.67–3.33 s**; admitted MoonDeep idle loops are
  **72f = 3.0 s at 24 fps**, inside the measured band, and are
  strict single cycles gated on exact closure.
- Nuance channels: slots (colour/blush/visibility — 112 animations)
  and attachments (59); **deform timelines: 0** — faces are swaps,
  not warps.
- Owner direction of record: Kotama quality **minus the flashy
  particle effects** — vivid, nuanced character animation instead.
  The interaction system segregates its spectacle (film + ambient
  particles are a separate layer), so dropping it costs the grammar
  almost nothing structurally. The headroom is timed transitions:
  the source itself mostly poses statically (only CLARE_101's set
  is fully acted).


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-moondeep-animation/SKILL.md (~3025 est. tokens)
