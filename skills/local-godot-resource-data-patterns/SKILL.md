---
name: local-godot-resource-data-patterns
description: >-
  Read and lower Godot Resource data in estate terms: shared (flyweight)
  definitions versus per-instance copies, local-to-scene duplication,
  nested resource serialisation in .tres files, typed collections, and
  the string-ID / path discipline that census_godot_project surfaces and
  the estate-scene-spec/1 lowering must preserve. Use when reading a
  studied Godot project's data, designing data containers for an ardor
  title, or deciding whether a value is a shared definition, a copy, or
  runtime-only state. Trigger keywords: Resource, RefCounted, .tres,
  local_to_scene, duplicate, flyweight, nested resource, item database.
license: Apache-2.0
metadata:
  origin_lane: skills-adaptation-20261216/tranche2-godot
  content_label: sfw
---

# Godot Resource Data Patterns — estate reading and lowering guide

## Source

Adapted in the estate's own words from the `godot-resource-data-patterns`
skill in the primo Godot skills pack (`/home/phaedrus/.godot/skills` on
primo, a primo path), reviewed in hatch
`~/workspace/godot-skills-review-20261216/` (CENSUS.md, verdict
ADAPT-AS-SKILL, rank (b)2). Licence: none found anywhere in the source
pack; treated as most permissive under the estate NO-LICENCE standard
(Owner ruling 2026-12-16); the terms ledger records "licence: none
found". No source prose or GDScript is copied here — mechanisms only.

## Purpose

A Godot project's data is mostly Resources. Misreading the sharing
semantics is the fastest way to corrupt a lowering: one shared
definition edited as if it were per-entity state silently changes
every entity that references it. This skill is the decoder ring for
that semantics, for RE reading first and estate authoring second.

## The three kinds of data

| Kind | Lifetime | Serialised | Estate reading |
| --- | --- | --- | --- |
| Shared definition | One asset, many referents | Yes, as its own `.tres`/sub-resource | A definition record; never mutate at runtime |
| Per-instance copy | One entity | Only if explicitly saved | Entity state; the copy is the thing that changes |
| Runtime-only value | One run | No | Derived or transient; recompute, do not persist |

## Operating rules

- **Sharing is the default.** A Resource referenced from several
  places is one object. Runtime code that needs unique state must
  obtain a copy first (the source pattern is `duplicate()` /
  local-to-scene); a lowering must record which of the two each
  reference is, or the estate version will share state the original
  kept separate — or duplicate state the original shared.
- **Local-to-scene is a semantic flag, not a detail.** When a resource
  is marked local to a scene, each scene instance gets its own copy at
  instantiation. Preserve that distinction in the lowered spec.
- **Resources hold data, not live objects.** A serialised resource can
  carry values, nested resources, and references by path/UID; it
  cannot carry a live scene-tree node. When a `.tres` appears to point
  at an entity, it is pointing at an identifier — resolve it as one.
- **Nesting is a tree with sharing edges.** Nested (sub-)resources
  serialise inline inside their parent file; external resources are
  referenced. Walk both: inline children belong to the parent record,
  external references are separate records joined by ID.
- **Typed collections are part of the data's meaning.** A typed array
  or dictionary in the source constrains what the data may hold; an
  untyped one in decompiled data is a census finding, not a licence
  to assume a type in the lowering.
- **Defaults matter.** A resource created in code starts from its
  declared defaults; a field absent from a `.tres` file takes the
  default, it is not missing data.
- **Cycles are a defect.** Mutually referencing resource files are a
  load hazard in the source engine and a lowering blocker: report the
  cycle, do not silently break it.
- **High-frequency values do not belong in definitions.** Anything
  updated per frame (velocity, timers) is runtime state even if a
  studied project stores it in a resource; classify by update rate
  when the storage shape is ambiguous.
- **Scale changes the format answer.** Past a few thousand records,
  one file per record stops being the right shape; a studied project
  doing that is spending load time for inspector convenience, and the
  estate lowering should use a table keyed by stable string IDs.

## RE reading workflow

1. Census first (fathom `census_godot_project`); list resource files,
   their classes, and their external references before reading bodies.
2. Build the sharing graph: which resources are referenced more than
   once, and which carry a local-to-scene flag.
3. For each multi-referenced resource, decide: shared definition
   (flyweight — one estate record, referenced) or template for copies
   (one definition record plus per-instance state records).
4. Record absent fields as defaults, not gaps.
5. Report cycles, untyped collections, and per-frame values stored in
   resources as findings with file paths.

## Review checklist

- [ ] Every multi-referenced resource classified shared vs copied.
- [ ] Local-to-scene flags carried into the lowered record.
- [ ] No live-node reference treated as data; IDs resolved as IDs.
- [ ] Absent fields read as declared defaults.
- [ ] Cycles and untyped collections reported, not normalised away.
