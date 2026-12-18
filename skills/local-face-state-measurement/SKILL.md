---
name: local-face-state-measurement
description: >-
  Measure and gate generated character faces deterministically:
  the face-state metric set (lid aperture per eye, iris centroid
  fx/fy, crossing displacement, heart-pupil mass/solidity,
  pupil-visibility grade, mouth and fluid census), the grid-read
  manual method with automated-segmentation warning, the
  display-size small-read gate (wink test, pupil findability,
  set differentiation), the candidate selection protocol
  (measure all, reject by spec, name runner-up and swap
  condition), and the failure-mode diagnosis table mapping wrong
  reads to channel cause and recipe fix. The 3D method of
  record: panelbar / key-travel on the 56-key Fac_ panel.
  Companion to local-nsfw-face-states, which owns the state
  specs. Use when selecting keepers from a generation series,
  reviewing face candidates, or diagnosing why a face reads
  wrong. Trigger keywords: face measurement, aperture, iris
  centroid, heart mass, small read, 480px, wink test, candidate
  selection, face gate, panelbar, key travel, Fac_ panel, 3D
  face measurement.
metadata:
  content_label: sfw
---

# Face-State Measurement — the deterministic gate for generated faces

Terminology: platform terms (shape keys in Blender, blend shapes in
Unity, morph targets in glTF) follow the estate register at
`~/workspace/engine-terminology-20261103/TERMINOLOGY.md` (D-655).

Built 2026-10-26 from the Torogao rounds v5–v10. The Owner's eye
is the final gate; this skill exists so that what reaches his
eye has already passed every check that numbers can pass — and
so that when his read disagrees with the numbers (it happened
at v9 on both faces), the disagreement is diagnosable instead
of mysterious.

## 1. The metric set

Per face, per eye, at native resolution:

- **Aperture** — visible eye-opening height ÷ eye width.
- **Iris centroid (fx, fy)** — pupil/heart centroid as fractions
  of the eye box; fy low = iris high. Anchor: un-rolled fy
  ≈ 0.62–0.65.
- **Visible iris height** — px of iris visible below the upper
  lid (the half-visible peak reads ~half the full iris height).
- **Crossing displacement** — centroid offset toward the nose
  vs the character's un-crossed anchor, px.
- **Heart mass + solidity** — solid heart-pupil area px, and
  class: SOLID (filled mass) / OUTLINE (thin ring) / GHOST
  (pale, dissolved). Solidity class outranks area.
- **Pupil-visibility grade** — at the intended display size:
  FINDABLE (identifiable in < 1 s) / PRESENT (on inspection) /
  LOST.
- **Mouth** — class (closed / gasp / wide / slack / tongue /
  smirk) + openness grade.
- **Fluid census** — tears (none / film / streams), drool
  (none / strand / pool), saliva, sweat: present-or-absent,
  never assumed from the prompt.

## 2. Method — and its warning

Grid-read manual measurement is the estate standard (the v7
precedent, reaffirmed at v9): overlay a grid, read centroids
and apertures per eye, record L and R separately. Slow is
fine; wrong is not.

**Warning (v9 evidence):** automated aperture segmentation was
tried twice and both overlays failed visual validation —
numbers from an unvalidated overlay are worse than no numbers.
Any automated measurement (segmentation, landmark model) must
pass an overlay eyeball check on the actual image before its
output is trusted, and the report must say which method
produced each number.

## 2A. The 3D method — panelbar / key-travel on artefacts

Scope split, stated honestly: §2's grid-read is the method for
**generated (2D) faces**. For **3D artefacts** (rigs / GLBs
carrying the `Fac_` panel), the method of record is
panelbar / key-travel measurement on the artefact itself —
this is a gate, not a generation target (contrast §7, whose
"NOT A GATE" status applies only to the 2D corpus-derived
states F-13…F-18).

- **Panelbar** — the panel-completeness gate over the base
  panel of record: 56 `Fac_` keys, each key present and
  proven to move what its name claims (moved-vert set,
  displacement centroid vs its named region, max travel —
  the rule-10 probe shape used in the panel-completion
  cure). Gate of record: Alma **PASS 56/56 keys** (0 fail,
  0 unproven), official build, full key travel measured
  (`fleet-buildout-20261201/PRINCIPALS-RECORD.md` §2.5).
- **Key travel** — max displacement per key, measured on the
  artefact (probe files), in mm. Of record:
  `Fac_Exp_Torogao` travel across the six cured girls ranges
  **10.65–20.85 mm** (Maren 10.65 … Sable 20.85; full
  per-key × per-girl table in
  `panel-completion-cure-20261201/RECORD.md` §3, travel
  table). Travels are recorded, not bar-judged, for keys
  that are sub-5 mm by design on the base too (pupil keys
  ~1–2 mm, Ee2, Smirk) — their panel citizenship is
  inherited from the base panel's definitions (same record,
  panel-bar note).
- **L-160 caveat (census-style counting).** Where a panel or
  export census is counted from a GLB, counts alone never
  carry the census: Blender's glTF exporter binds unskinned
  vertices to an added `neutral_bone` joint with real
  weight, so a GLB-side zero-weight count reads clean on a
  planted-bad artefact. The census trips on the pair of
  signals — blend-side zero count **and** GLB joint-count
  mismatch vs the blend — never on GLB weight sums alone
  (rig-lessons L-160,
  `~/workspace/rig-lessons-20261127/LESSONS.md`).

## 3. The small-read gate

Every keeper candidate is read at its **intended display size**
(for headers: the 480 px preview and the ~213 px disc) before
selection:

- **Wink test** — does either eye read as a wink? Shape-based:
  a smooth closed arc with no visible iris segment + a relaxed
  brow = wink, regardless of measured aperture. FAIL.
- **Pupil findability** — per state: peak faces must show
  half-visible solid pupils at size; torogao hearts must be
  FINDABLE; edge faces must show both irises.
- **Set differentiation** — faces in a set are read side by
  side at size: if two could swap captions, they fail as a set
  even if each passes alone (v9 O2/O3).

## 4. Selection protocol

1. Measure ALL candidates in the series; no pre-filtering by
   thumbnail vibe.
2. Reject by spec violation first (state bands in
   `local-nsfw-face-states` references/FACE-STATES.md),
   recording the violated band per seed.
3. Among survivors, select on the state's named priority
   (peak: roll band + crossing + solidity; torogao: solid
   mass, then slack; edge: shape test, then Δ bands).
4. Name the **runner-up and its swap condition** ("14206 if
   the no-fluid line is held absolute") — every selection
   ships with its alternative already measured.
5. Record the keeper chain: seed, recipe, measured values,
   file hash. Unmeasured faces are not presented to the Owner
   as candidates.

## 5. Failure-mode diagnosis

| Read (Owner's words become the row) | Channel cause | Fix lever |
|---|---|---|
| "just basically winking" | one eye a clean arc, no iris segment; brow relaxed | re-roll for both-eyes-open; asymmetry via iris height + lid tension, never closure (edge recipe) |
| "reads crying" | tear streams present | tear hygiene: remove tear tags from positive, add to negative (v9 fix) |
| "reads scared / pleading" | inner brows up + tear film + small sealed mouth, no pleasure anchors | add anchors (solid hearts, blush, parted mouth); negative the fear marker set |
| "basically the same" (set) | < 3 channels differ, or differences vanish at display size | differentiate on tension + pupil height + fluid axes simultaneously; re-check at size |
| hearts are outlines / ghosts | whitewash dissolved the iris | drop whitewash a step; select on solidity before height |
| roll too weak at peak | fy > 0.35, pupils fully visible | raise crossing/whitewash per RECIPES peak variant; select on fy band 0.13–0.30 |
| tongue reads playful, not slack | tongue thrust forward | negative tongue-out for torogao; select flat/lolling under fluid |
| hearts reduce to glints at size | hearts too small / too high in half-lidded eyes | tighter crop on the face, or re-roll for larger solid mass (v5 O2 lesson) |

## 6. Reporting

Candidate tables follow the Torogao report format: one row per
seed — measured values, verdict (pick / runner-up / reject),
and the rejection reason naming the violated band or read.
Honesty rules: state the measurement method per table, flag
every number an unvalidated tool produced, and report the
small-read outcome separately from full-size measurements.
A face the Owner rejects after passing every numeric gate is
data, not defiance: his read adds a row to §5.

## 7. Corpus-derived states — measurement status (2026-11-29)

The F-13…F-18 states and new variants in
`local-nsfw-face-states` (see its `references/
EXPRESSIONS-CENSUS.md`) were codified from prose inventories,
not from measured images. Their bands are generation targets
**in the 2D / generated-face scope only** — this section's
"NOT A GATE" status does not extend to 3D artefacts, where
panelbar / key-travel (§2A) is a gate of record.
What can and cannot be measured today, stated plainly:

- **F-13 Trance, spiral — UNTESTED numerically.** Spiral is a
  new pupil-FORM class for the §1 census (alongside heart /
  round / diffuse); form presence is eye-readable, but no
  corpus source gives apertures or centroids for spiral
  faces, so the lid/fy bands have no measured derivation.
  Do not present them as gated until a measured series
  exists.
- **F-14 Trance, vacant — UNTESTED.** The metric set has no
  gaze-focus measure (focus is a spec word in the taxonomy,
  not a §1 metric). Vacant vs Neutral differ mainly in
  fixation, which nothing here quantifies yet; a focus grade
  is needed and has NOT been derived. Aperture/fy overlap
  Neutral almost completely — expect misclassification
  until a focus metric exists.
- **F-15 Corpus peak — descriptive record, NOT A GATE.**
  Its squeezed form is measurable (aperture ≈ 0); its
  rolled-unspecified form is unmeasurable by design (the
  inventories do not state visibility). Never reject a
  candidate "for failing F-15"; F-05 remains the peak gate.
- **F-16 Defiance, F-17 Compelled shock, F-04 gritted
  defiance, F-08 scheming, predator-grin note — bands
  SINGLE-SOURCE, thresholds UNTESTED.** All derive from one
  work's in-file specs (Marsha, D-326). The channels they
  use (aperture, brow class, mouth class) are existing §1
  metrics, so the rules are *derivable in form*, but no
  second work has validated the numeric thresholds.
- **F-18 Gagging — PARTIALLY UNTESTED.** Aperture and mouth
  class are measurable; the distinguishing "watering" grade
  is not in the §1 fluid census (film / streams are; the
  watering-vs-film distinction is UNTESTED).
- **F-02 laughing variant — UNTESTED.** Laughter has no
  mouth-openness grade separate from "wide" in §1; the
  variant is selected by read, not by band, for now.
- **F-09 / F-12 brow geometry — UNTESTED against the
  corpus.** The inventories behind the census did not record
  inner-vs-outer brow direction, so the pleading/scared brow
  bands have no corpus test either way. Consumer feedback
  filed in the census: EXPRESSIONS extraction should record
  brow direction in future inventories.
