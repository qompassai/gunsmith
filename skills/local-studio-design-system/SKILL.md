---
name: local-studio-design-system
description: Author or revise a Game Design Document (GDD) for one game system in the studio pipeline's systems-design phase. Builds the systems map first (every system, its dependencies, the pillar it serves), then writes the per-system GDD in required sections and checks alignment against the pillars. Use when the Owner asks to design a system, write or extend a GDD, map the game's systems, or propagate a design change across systems. Do NOT use for the concept or pillars themselves (local-studio-brainstorm) or for breaking an approved GDD into work (local-studio-create-epics).
metadata:
  content_label: sfw
---

# Studio Design System — GDD authoring

## Purpose

Produce design documents that the production loop can consume without
interviews: each system described once, in fixed sections, explicitly
aligned to the pillars, with its interactions and open decisions
visible. The GDD is a contract for story-writing, not a vision essay.

## Inputs

- The approved concept doc with numbered pillars (from
  `local-studio-brainstorm`).
- The systems map, if it exists; the system to design, named by the
  Owner or by the map.
- Project config, gate registry, state file (stage detected by
  `local-studio-start`). Artefact names, homes, and formats per the
  single definition in `local-studio-start`
  (`~/workspace/custom-skills/local-studio-start/references/artefact-schemas.md`).

## Procedure

1. **Systems map first.** If no map exists, build it before any GDD:
   every system the concept implies, one line each — name, what it
   owns, what it consumes from other systems, the pillar it serves.
   A system serving no pillar is a `scope` question for the
   `producer`; flag it, do not design it.
2. **Read by section, never whole-file.** When revising, load only the
   sections the change touches. Long design docs are navigated by
   their headings; whole-file reads waste the context the review
   needs.
3. **Write the GDD in required sections:**
   - Purpose — what this system does for the player, in player terms.
   - Pillar alignment — cite pillar ids; state how the system serves
     each and what would count as breaking it in play.
   - Behavior — the rules, stated precisely enough to implement:
     inputs, state, outputs, ordering.
   - Interactions — every other system it touches, the direction of
     each dependency, and who owns the shared data.
   - Tuning — knobs, units, bounds, and safe defaults.
   - Edge and failure behavior — degenerate inputs, conflicting states,
     what the player sees when it goes wrong.
   - Acceptance evidence — what a finished story for this system would
     show (screen, log, measurement) so stories can cite it.
   - Open decisions — anything undecided, one line each, with the
     decider named.
4. **Check cross-system effects before finishing.** If the design
   changes a shared input, output, or assumption, list every dependent
   system. Cross-domain propagation is coordinated by the `producer`;
   this skill names the blast radius, it does not silently edit the
   dependents.
5. **Escalate by domain.** Design conflicts → `design-authority`.
   Feasibility or boundary conflicts → `technical-lead`, and run the
   `architecture` gate before authoring further systems on a disputed
   boundary. Do not settle another domain's conflict locally.
6. **Small changes take the short path.** A tuning change or a single
   rule clarification is a delta section appended to the GDD with a
   date, not a rewrite. Match document weight to change weight.
7. **Draft, approval, write, record** — the same collaboration order
   as every studio skill; decisions land in the decision log.

## Outputs

- The systems map (created or updated) and one GDD per designed
  system, passing `artifact-parses` and `required-sections`.
- Open decisions recorded in the GDD and mirrored to the state file.

## Gates

- `gdd-alignment` — judgment gate per GDD, reviewer seat:
  `design-authority`, run via `local-studio-gate-check`. Advisory; a
  CONCERNS verdict with named pillar risks can be accepted by the
  Owner, with the acceptance logged.
- `architecture` — when a system crosses a technical boundary or two
  systems dispute shared data.
- Deterministic layer first: `required-sections` and
  `artifact-parses` failures are fixed before any gate runs.

## Failure behavior

- The system contradicts a pillar: stop and surface it. Either the
  design changes, or the Owner amends the pillar — amending a pillar
  is a concept decision, never a GDD side effect.
- A needed input system has no GDD: design order follows dependencies;
  write the dependency first or record the assumption explicitly in
  both documents.
- The GDD grows past what one review can hold: split by subsystem.
  Two reviewable documents beat one authoritative tome nobody reads.
