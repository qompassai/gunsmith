---
name: local-boudoir-templates
description: >-
  Enrol templatable artefacts from NSFW workflows into boudoir
  (NTRanch/boudoir), the estate's NSFW template home: structure-first
  enrolment through Store::enrol / template_enrol, catalogue census and
  validate_all gates, planted refusal controls, and Bloch labels from
  boudoir's closed label set. Use when a templatable thing from an NSFW
  workflow needs a home, when adding a family or kind to boudoir, when
  enrolling a structure or instance document, or when checking the
  catalogue state. Also covers consuming templates through
  template_resolve (binding a clothing template to a body-parameters/1
  document under a parameter assignment, emitting resolved-garment/1 /
  resolved-hair/1) and authoring cookbook/1 plans against
  cookbook-template/1, link-record/1 freeze pinning, and skill-record/1
  enrolment. Trigger keywords: boudoir, NSFW template home, template
  enrolment, Store::enrol, catalogue census, validate_all, cookbook fold,
  drama family, clothing-build family, template_resolve, resolved
  garment, cookbook authoring, link record.
origin_lane: ntranch
content_label: nsfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# Boudoir Templates — the NSFW template home

NTRanch lane (origin_lane: ntranch, content_label: nsfw). Repo:
**NTRanch/boudoir**. Owner ruling (2026-12-01): **templatable things from
NSFW workflows go to boudoir** — boudoir is the template home; when a lane
produces something templatable, enrolment here is its landing, not an
afterthought. Records of record: `~/workspace/boudoir-build-20261201/RECORD.md`
(the server + enrolment law), `~/workspace/boudoir-drama-20261201/RECORD.md`,
`~/workspace/boudoir-cookbook-20261201/RECORD.md`,
`~/workspace/fleet-buildout-20261201/GARMENTS-RECORD.md` §6 (clothing-build).

## 1. Enrolment mechanics

- Enrol through the server's own surface: `template_enrol` (the MCP tool)
  / `Store::enrol` (the store call underneath it) / `boudoir-enrol`
  (the CLI face, branch `pax/buildout-f21-enrol-cli-20261201` @ `49a84f58`:
  all four arguments caller-named, no default catalogue — a bare
  invocation refuses by name). Never hand-edit
  `catalogue/catalogue.json` — the catalogue manifest is the report of
  record and is produced by enrolment.
- Enrolment is **governed** (build record, tool table): manifest-grade
  provenance required (`BDR-PROVENANCE`), a Bloch label from the closed set
  (§3, else `BDR-LABEL`), family validation, freeze computed over the
  document exactly as authored, duplicate refused (`BDR-DUPLICATE`), a
  pending slot of the same id+family is fulfilled by the enrolment, and the
  whole-catalogue census re-runs with **rollback on failure**.
- **Structure first, always.** Instance kinds enrol only against an
  already-enrolled structure: absent structure → `BDR-NOTFOUND`, pending
  structure → `BDR-PENDING`, embedded schema freeze differing from the
  structure's → `BDR-FREEZE` (both hashes named). Where a source artefact
  carries its own discipline, boudoir's law states the dialect rather than
  reshaping the artefact (the drama family's base law: the frozen document
  names its base by content, and the store resolves the enrolled structure
  whose `format_id` the document's format names).
- **Rehearse before the real enrolment:** run structure + template + all
  controls against a scratch copy of the catalogue first, then enrol
  against the real catalogue through the server's own `template_enrol`
  (drama and cookbook folds both ran this shape).
- Reads are freeze-verified: `catalogue_get` on a tampered entry refuses
  `BDR-FREEZE`, on a pending entry `BDR-PENDING`, on an unknown id
  `BDR-NOTFOUND`. `template_validate` validates by document or by enrolled
  id and reports the freeze hash.
- Tool surface of record: `catalogue_list`, `catalogue_get`,
  `template_validate`, `template_enrol`, `template_resolve`, plus the cookbook fold's
  `cookbook_list`/`cookbook_get`, `skill_list`/`skill_get`, `link_catalog`.
  (10 verbs served; `template_resolve` restored to this list 2026-12-01 —
  it was live and card-carried but missing here; drift item B1 in
  `skill-card-audit-20261201/buildout/D3.md`.)
  The server **serves** enrolled documents; it never executes them
  (cookbook law, carried as format law).


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-boudoir-templates/SKILL.md (~4913 est. tokens)
- references/SOURCES.md — 1256 bytes
