---
name: local-weighted-mesh-puppet
description: >-
  Author animation in the weighted-mesh 2D skeletal puppet grammar — the
  Spine-class portrait/dialogue puppet: every body piece a separate weighted
  mesh on one atlas page, expression as pre-drawn face part-sets swapped over
  a shared base, the idle as one strict commensurate cycle of small rotations
  distributed across the body chain plus per-bone breathing scale, blinks
  baked as eye-bone scale pulses into the long idle only, and reactions as
  named animations over the same body cycle — on the estate route with
  grammar-timed face transitions, not a t=0 swap (see §5).
  Reference implementation measured from Elven Watcher's Elf_Queen (Spine
  4.1, 122 bones). Use when building or animating a 2D puppet character for
  dialogue/portrait scenes in SFW or NSFW workflows, and when mapping this
  grammar onto torogao's puppet route, torogao-motion-clip/2, and
  torogao-facecurves/1. Trigger keywords: weighted-mesh puppet, Spine-class
  puppet, portrait puppet, dialogue puppet, part-set face, baked blink,
  attachment swap.
origin_lane: ntranch-study
content_label: sfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated

---


# Weighted-Mesh Puppet — one skeleton, part-set faces, a shared body cycle

The construction grammar of the Spine-class 2D puppet: a character
built as a weighted-mesh skeleton (not a stack of flat sprites),
whose face is a wardrobe of pre-drawn part-sets, whose idle is a
single strict cycle every channel locks to, and whose reactions
are that same cycle wearing a different face. This skill owns the
medium's *construction* — how the puppet is built and how its
clips are put together. The loop's measured cadence signature is
`local-tweened-puppet-loops` (N-3); performance layering for flat
sprites is `local-sprite-acting`. Neither owns this construction.

Value tags used throughout: **[EW]** = measured on the Elven
Watcher reference implementation (canon pin, §0). **[estate]** =
estate doctrine or default, not measured there.

## 0. Lane and provenance

- `origin_lane = ntranch-study` · `content_label = sfw`. The
  mechanisms are lane-neutral fundamentals, codified **once** in
  the shared animation tooling for both SFW and NSFW workflows
  (the NS10 loop-grammar precedent). No NSFW worked examples in
  this skill; worked examples stay in-lane.
- **Canon pin (evidence of record):** the Elven Watcher teardown,
  2026-11-29, primo `~/.local/share/pax/elven-watcher-teardown-20261129/`:
  `elfqueen-dump.txt` (full skeleton/animation dump, 1,124 lines),
  `elfqueen-detail.txt` (keyframe-level timelines the tables below
  are read from), `Elf_Queen.atlas.txt` (atlas page + region
  census). The skeleton was parsed with the game's own shipped
  `spine-csharp.dll` under mono — the same code the game loads it
  with, so the numbers are the game's, not an extractor's guess.
  Source: *Elven Watcher Demo v0.2* (Sand Traveler), Unity
  2021.3.23f1 Mono build; heroine model `Elf_Queen`, Spine 4.1.21
  binary skeleton.
- Clean-room: measured grammar and method only. No Spine asset,
  file, or code ships in any estate artefact (D-1397); the native
  mapping is [references/native-mapping.md](references/native-mapping.md).
- **Built status (2026-11-29):** this grammar is no longer
  paper-only on the native side — weighted skinning and part-set
  collections were built in `torogao-rig` and proven against §8
  (Lanes A+B, branch `pax/weighted-mesh-puppet-20261129`, tip
  `7947c33`; no push/merge — landing is an Owner ruling). See §6
  and the mapping doc for the built shape and what remains
  paper-only.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-weighted-mesh-puppet/SKILL.md (~6022 est. tokens)
- references/native-mapping.md — 11298 bytes
