---
name: local-skill-card-generator
description: Generate or refresh the governance card for an estate skill from its actual source files — what it does, owner, licence, dependencies, limitations, risks — through a discover, render, validate pipeline. Use when a skill directory exists and its card is missing or stale.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `skill-card-generator` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. Pipeline re-authored to estate card formats (see local_agent_cards / local_boundary_card / local_pattern_cards). -->

# Skill card generation

A card generated from anything except the skill's own files is fiction. Three steps, in order:

## 1. Discover

Read the skill directory itself: SKILL.md (frontmatter + body), bundled scripts/references/assets, any tests. Extract, with file evidence for each: purpose, trigger surface, owner, licence (from frontmatter or the tree's licence file — if absent, the card says "not stated", never a guess), dependencies (tools, packages, services, credentials — presence only, never values), and side effects (what it can run, write, send, or install).

## 2. Render

Fill the estate card shape: name, one-line purpose, owner, licence, dependencies, limitations, risks. Risks are skill-specific: name the actual dangerous instruction or failure mode this skill carries. A boilerplate risk paragraph pasted onto every card (the failure visible across NVIDIA's own cards, whose Known Risks sections are identical) is a defect — if you cannot name a specific risk, write what you checked and that none was found.

## 3. Validate

Cross-check the rendered card against the source: every dependency in the card appears in the files; every script the skill can run is accounted for; the licence line matches the source. Then a second reader (or the skill-evaluator Tier 1) confirms no claim in the card lacks a file behind it.

## Rules

- Regeneration replaces the card whole; never hand-edit a generated card into divergence from the source — fix the skill or the generator inputs.
- The card is a review surface, not a safety proof: a clean card does not authorise executing anything the skill bundles.
