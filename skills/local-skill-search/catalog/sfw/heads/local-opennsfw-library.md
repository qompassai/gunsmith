---
name: local-opennsfw-library
description: >
  Govern the OpenNSFW audio library (SFX pack + voice pack) for the
  NTRanch/adult lane: the pack terms operationalized (attribution,
  no-repackaging, no AI likeness replication, per-file CC checks on
  Freesound-sourced files), the staged primo voice-pack tree and how
  to pull a clip from it into a project manifest, the ingest
  procedure and catalog schema for new packs, and the trigger +
  seed spec for graduating the library into an NTRanch MCP. Use
  when pulling OpenNSFW primitives for comped audio assembly or
  reaction-engine assets, ingesting an OpenNSFW pack, checking
  whether an adult SFX/voice clip may ship, or when the MCP build
  is commissioned. Trigger keywords: OpenNSFW, OpenNSFWSP, NSFW
  sound pack, voice pack, adult SFX library, audio primitives,
  per-file CC check, NTRanch audio.
---


# OpenNSFW Library — NTRanch audio primitives

Adopted by the Owner 2026-10-26, from the adult-audio tooling
dossier (`~/workspace/adult-audio-research-20261026/TOOLING.md`
§1.3). Skill-first staging: this skill is the operating artifact.
The MCP is deliberately deferred — §6 is its seed spec, followed
when the graduation trigger fires.

## 1. What the library is, and the scope wall

The library is the OpenNSFW community project's two packs — an
**SFX pack** and a **voice pack** — produced by contributing sound
engineers and voice performers specifically so the material stays
usable in commercial works. It is the estate's zero-cost,
commercially clear source of adult audio primitives: breaths,
efforts, wet/foley sounds, vocal fragments — the raw material for
comped assembly and baked reaction audio, not finished scenes.

**Scope wall: NTRanch / adult lane only.** The library never
touches all-ages or Qompass-side work. Two reasons, both load-bearing:

- **Lane separation.** Adult-lane assets live in the NTRanch estate
  (repos, staging, registry) and nowhere else. This library is
  never registered in the ai.qompass registry, never routed to
  Azoth, and public artifacts carry studio attribution (Nice
  Thoughts Ranch) only.
- **License provenance discipline.** The packs are clear *because*
  their terms are tracked per pack and, for Freesound-sourced
  files, per file (§2). That discipline only survives if every
  pull flows through this skill's manifest procedure instead of
  ad-hoc copying.

Consumers, in order: (1) the voice-performance spike's route C
comped assembly; (2) the Torogao / Hands-On reaction engine's
baked assets; (3) future NTRanch titles.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-opennsfw-library/SKILL.md (~3989 est. tokens)
