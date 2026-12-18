---
name: local-wannier
description: >-
  Work with wannier, the SFW sibling of boudoir: a
  deterministic CLI scaffolder over the SFW template catalogue
  (flake + templates + lib + overlays, consolidated 2026-12-08)
  AND an rmcp MCP server (the boudoir-pattern five tools over
  wannier's own catalogue; the CLI stays whole as the hand
  surface). Installed at /opt/wannier (0.2.0, verified
  2026-12-08). Use when scaffolding from the SFW catalogue,
  checking wannier's surface state, or citing the Bloch split
  (SFW scaffolds and catalogue here; NSFW templates live in
  boudoir). Trigger keywords: wannier, SFW scaffolder,
  catalogue, template, boudoir sibling, flake.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# Wannier — SFW scaffolder + MCP (installed 2026-12-08)

## Install status (/opt) — INSTALLED, verified 2026-12-08

~~PENDING-INSTALL state struck 2026-12-08 by the fleet
skills audit: the MCP build gated and the install
landed the same day.~~ The MCP expansion build
(branch `pax/wannier-mcp-20261208` @ `3432001`, local
only, NO PUSH) delivered five-tool parity with boudoir
over wannier's own SFW catalogue — catalogue_list,
catalogue_get, template_validate, template_resolve,
template_enrol — with the CLI kept whole as the hand
surface and the flake still evaluating (suite 35/0).
Installed at `/opt/wannier/bin/wannier` (0.2.0; MCP
face = `wannier serve`); the catalogue of record (83
entries, 3,191 files) lives at
`/opt/wannier/specs/catalogue`, resolved via
`--root` / `$WANNIER_ROOT` (the shells default it to
the installed catalogue when unset). The agent card at
`/opt/wannier/specs/agent-card.json` was generated
from the installed binary's live tools/list and
validated PASS; smoke from /opt verified all five
tools and a freeze-verified catalogue_get. Basis:
wannier-mcp build record + /opt MANIFEST §16.

## Surface of record today

The deterministic CLI scaffolder in qompassai/wannier
(flake, templates, lib, overlays — consolidated onto
the CONSOLIDATED-FILES pattern 2026-12-08; consolidation
branches pushed and read-back verified). Bloch split,
absolute: wannier carries SFW catalogue and scaffolds
only; NSFW templates are boudoir's catalogue of record
(see local-boudoir-templates), and executable build
scaffolds for NSFW work live in ardor.
