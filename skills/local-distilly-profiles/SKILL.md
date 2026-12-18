---
name: local-distilly-profiles
description: >-
  The transferable machinery behind generated agent profiles, stripped
  of any profiling product: a schema-validated profile writer as the
  only write path (versioned metadata schema, deterministic portable
  slugs, safe path segments with containment checks, a manifest built
  from the same metadata), a single host table as the one source of
  install locations, and per-host install tests that prove a generated
  profile lands where each host actually looks. Use when authoring or
  generating estate agent profiles or skill bundles that must be
  written once and installed, tested, and updated across several agent
  hosts without hand-edited files. Trigger keywords: profile writer,
  generated skill, schema-validated profile, per-host install, host
  table, skill manifest, portable slug.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  category: fleet-ops
  content_label: sfw
---

# Profile machinery — schema-validated writing, one host table, tested installs

Some profile systems earn their keep not from what the profiles say
but from how they are made: every generated profile passes through
one writer, one schema, and one host table, and every host route is
covered by an install test. This skill carries that mechanism into
the estate as a pattern for agent and skill profile authoring. It
carries nothing else from its source.

**Category choice.** `fleet-ops`: the job is agent infrastructure —
authoring, installing, and testing the profiles and skill bundles
the fleet's hosts load. The artefact is an installed, verified
profile, which is fleet operations, not content.

**Provenance.** Adapted clean-room from titanwings/distilly
(github.com/titanwings/distilly, MIT, (c) 2026 titanwings; seat
LICENSE verified 2026-12-16 in the linkwalk2 tranche-4 build).
**Scope limit, stated plainly:** only the mechanism transfers. The
source product builds profiles of people from their messages and
posts; **no part of that product transfers** — no person-profiling
content, no source-material collectors, no credential handling, and
no profile of any real person is authored, stored, or described
under this skill. Estate profiles under this pattern describe
agents, skills, and configurations — artefacts, not people.
**Non-transfers:** the upstream code is not copied or run; its
collectors, hosted services, and installers are not adopted; the
mechanisms below are specified for native estate re-implementation.

## 1. One writer, no hand-built files

Generated profiles are written by exactly one writer module. Agents
and humans request a write; they never assemble the files by hand
and never edit a generated file in place — a correction goes through
the writer as a new version, so every artefact on disk is one the
schema produced.

The writer owns:

- the fixed artefact set per profile (the entry document, its
  supporting documents, the metadata file, and the manifest), named
  from the metadata by one naming function — never invented per call;
- frontmatter and metadata assembly, including legacy-field mirroring
  when an older schema generation must keep reading the profile;
- the lifecycle fields (created, updated, version, status, and a
  corrections counter that increments on every corrective rewrite,
  so silent drift is visible in the metadata itself).

## 2. The schema is versioned and enriching

Metadata carries an explicit schema version. A single enrichment
function upgrades any accepted input — new or legacy — to the
current schema before anything is written:

1. Resolve the profile's family and preset from explicit fields
   first, then legacy aliases, then the generation block; one
   resolution order, documented, so the same input always resolves
   the same way.
2. Fill defaults from the family preset (storage root, knowledge
   directories, quality and merge settings) only where the input is
   silent; explicit values always win.
3. Derive the stable identity: a namespaced id built from kind,
   family, and slug, so a profile keeps its identity across renames
   of its display name.
4. Build the artefact-name table (entry names and invocation names)
   from the slug by the naming function, and let the manifest be
   generated from that same table — the manifest can never disagree
   with the files because both come from one source.

Validation is part of the schema, not a later lint: slugs are
normalised deterministically (fold to ASCII, lower-case, collapse
non-alphanumerics to single hyphens, cap the length, and fall back
to a short hash of the original when nothing survives); path
segments are rejected when empty, reserved by the filesystem,
overlong, or carrying separators or control characters; and a
child path is accepted only after resolution proves it stays a
direct child of its base — symlink escapes fail closed.

## 3. One host table

Install locations for every supported host live in a single data
file that both the writer's tooling and the installers read. A host
entry names its skills directory as path segments relative to the
home directory, an optional environment variable that replaces the
home anchor, any aliases the host answers to, and an override
directory for generated profiles when the host keeps them apart
from hand-written ones.

Rules that keep the table honest:

- No install path is hard-coded anywhere else. A host moving its
  directory is a one-line table change.
- Adding a host is a table entry plus its install test (section 4);
  a host with no test does not ship.
- Generated and hand-written profiles may live in different roots
  on the same host; the table, not convention, says which is which.

## 4. Per-host install and test discipline

Installation is a separate, small step from writing: the writer
produces a profile in its storage root; an installer places it into
the host's directory from the table. The discipline:

1. **Install from the manifest.** The installer reads the generated
   manifest for entrypoints and artefact names; it does not glob
   the profile directory and guess.
2. **Every host route has a test.** The test suite builds a profile
   with the real writer in a temporary root, installs it per host,
   and asserts the resolved directory for every documented host —
   including the environment-override case — matches the table.
3. **Legacy inputs are test fixtures.** A profile written by an
   older schema generation (missing manifest fields, older name
   shapes) is installed in tests and must still land correctly;
   enrichment, not the installer, absorbs the difference.
4. **Schema and writer have their own tests.** Slug normalisation,
   path-segment rejection, containment, and metadata enrichment
   each carry cases, including the hostile ones (reserved names,
   traversal attempts, empty-after-normalisation names).
5. **Docs are tested too.** The entry document's claims about
   invocation per host are checked against the table, so a host
   rename breaks a test instead of misleading an operator.

## 5. The estate pattern, applied

When an estate system generates profiles or skill bundles:

- Name the writer and make it the only write path before the second
  profile is generated; retrofitting one writer over hand-built
  files costs more than starting with it.
- Version the metadata schema from the first profile, and keep the
  enrichment function able to read every earlier version.
- Put host locations in one table the moment a second host appears.
- Treat install tests as gate evidence: a profile is not "ready"
  until the per-host tests pass, in the same spirit as
  `local-agent-cards` treats a probed card as the capability claim.
- Keep generated profiles' content inside the writer's templates
  and presets; free-form content belongs in skills a human authors,
  not in generated artefacts.

## Cross-references

- `local-agent-cards` — the fleet's capability manifests; the
  manifest-from-one-source rule here is the same discipline applied
  to generated profiles.
- `local-bloch` — fleet memory under lane law; profile metadata
  that must be remembered across lanes belongs there, not in a
  generated file's free text.
