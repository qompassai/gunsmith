# Stills Lane — estate stills practice (Night School)

**Status: doctrine of record for estate stills work** (keeper
stills, verdict-pack renders, key art), landed 2026-11-08 per
D-1088 from the Night School stills cluster. Sources, all in
`~/workspace/night-school-20261105/` (`runs/` + `repo/results/`):
Plan 02 (template), Plan 11 (light groups), Plan 13 (beauty
pass), Plan 17 (finishing hand-off), Plan 40 (lighting &
colour), Plan 41 (framing grammar). The practice is
**rating-blind**: Plan 41's audit scored the SFW and NSFW
template variants identically on every item (fractions agree
≤ 0.006), and Plan 13's recipe is content-neutral by
construction.

## 1. Template of record — NS02 "Neon Backdrop" (Plan 02)

The lighting rig is a **role system, not a preset**: built per
shot, in role order, against a live camera render, starting
from a black silhouette.

| Role | Type | Defaults (tuned per shot) | Derivation rule |
|---|---|---|---|
| Environment | Curved backdrop mesh, emissive | Image Color → Emission Color; Alpha → Emission Strength + Alpha; World strength 0.000; NO HDRI | The backdrop is the light field AND the background; the subject starts unlit (silhouette) and is carved out of it with lamps |
| Key | Area, Rectangle | 0.6 m × 1 m, ≈1000 W, pale blue-white, Cast Shadow on | Size matched to the standing figure |
| Rim | Spot | 55°, Blend 0.150, ≈1000 W, magenta (HSV 0.817/0.932/1.000) | **Colour sampled from the backdrop's dominant neon**, so subject and ground share one palette |
| Fill | Area, oversized | Size/power are tuned values | Oversized and weak: intensity per unit area drops, lifting shadow without a second shadow direction |
| Accents | Points ×4 | White, 5 W, Radius 0 m, Cast Shadow on | Small hard accents (face/prop glints) |

- **Build order is doctrine:** silhouette-first (backdrop
  emissive + world 0, THEN lamps one at a time in the camera
  view). Plan 40's light-the-subject-alone step (§3) is the
  same discipline generalised.
- **Pristine copy precedes versioned saves (Plan 16, P3-2;
  landed here 2026-11-30).** The template's first act on any
  external file is a preserved, unedited copy, made before
  the first change; Plan 02's incremental versioning of
  build outputs (Fixed → Fixed1…) gains that step 0, so
  every later version has a known origin to diff or retreat
  to. Provenance: the D-1088 repair recorded this amendment
  against Plan 02's PASS3 in the programme `runs/` tree,
  which no longer exists on either machine; the rule is
  re-landed in the template's doctrine home from Plan 16's
  surviving PASS3-REBUILD text (primo
  `results/plan-16-porn-in-blender-part-1/PASS3-REBUILD.md`
  §P3-2). See `night-school-20261105/
  ADOPTION-CLOSURE-20261130.md`.
- The estate has no licensed neon-street photo: the template
  generates a **procedural neon-gradient backdrop** (emission
  gradient + window-light speckle) on the same curved mesh, so
  the derivation rules still operate. Wattages are named
  parameters with the video's values as defaults, not
  constants. Object names are truthful about types (the
  source's names lie — a Spot named "Area.002").
- **Artifacts of record:** `runs/plan-02/rebuild/
  template-nswfw.blend` + `template-sfw.blend`, built by
  `build_template.py`; parameters in `parameters-nswfw.json`.
- **Render pair:** noise threshold **0.0100** is the template
  default (a two-voice constant, Plans 02 + 40), recorded as
  *template defaults plus a named production retune step*
  (Plan 17, C-02-D). The ceiling is negotiable against a
  named downstream denoise stage: drafts may run 128-class
  ceilings when a second denoise is budgeted; keeper stills
  keep the current pair.

## 2. Pass contract + beauty-pass recipe (Plans 11, 13)

- **One render, many relights.** A render's light-group
  passes recombine by algebra in the compositor to reproduce
  the renderer's Combined at float precision — measured mean
  |diff| 2.59e-07 (Plan 11 full-EXR) and 1.69e-07 on estate
  geometry (Plan 13), 0.00 % of pixels beyond 1e-4. Grade
  variants (Plan 13: Gloss ×1.6, Emission ×2.0) are produced
  from the same passes with **no re-render** — this is the
  keeper-still finishing route for verdict packs.
- **NONZERO-ENERGY GATE (Plan 11's headline finding).** Before
  any relight or comp claim, every light-group pass must
  carry nonzero energy. Plan 02's Rim_Spot stood behind its
  own backdrop mesh and was fully occluded: `Combined_Rim`
  was identically zero (0 nonzero pixels), and no gain, tint,
  or grade applied to a zero pass yields rim light. A relight
  that cannot exist is named at intake, not discovered at
  grade time.
- **SSS rule (Plan 13).** With Subsurface passes disabled, the
  SSS contribution lands inside the enabled passes (diffuse)
  and the recipe still closes. A scene that needs SSS
  *separately graded* enables the SSS passes and adds a fifth
  branch — an extension rule, not a defect.
- **EXR interchange:** DWAA is rejected for estate EXR
  interchange (Plan 11's ZIP ruling stands).

## 3. NS40-ResolveFirst — the interior/dusk variant (Plan 40)

A standing variant alongside NS02 (the variant is
set-dependent; NS02 remains the tool for the neon-backdrop
read):

- Distributed micro-rig (no lamp > 25.7 W class), character/
  set separability, dark plate + grade finish.
- **Light-the-subject-alone build step:** append set and
  character as separate collections; zero the world; light
  the subject from silhouette; reunite. Also the structural
  vaccine against the §2 dead-rim class: lamps placed against
  black, one at a time, cannot silently die behind set
  geometry.
- **Toolbox fix (lumen/torogao):** Light Path → Transparent
  BSDF for set geometry that eats interior light.
- **The NS40 grade** is a named reusable comp preset —
  FilmicBlend → TealOrange → Contrast → Glow → Vignette →
  Sharpen — for stills that want the dusk read; not a
  replacement for the NS02 look. (Blender 5.2 compositor is
  socket-driven: build grades as socket chains and verify by
  stage readback — see Plan 40's bloch candidate, filed
  2026-11-08.)
- **Real DoF (f/2.4 class)** is a sanctioned finish for keeper
  stills where the template's deep focus reads synthetic.
  Honest label: untested in the Plan 40 rebuild by design
  (C-40-6).
- Artifact: `ns40-variant.blend` (primo canonical
  `~/.local/share/pax/night-school/plan-40/rebuild/variant/`;
  run copy in `runs/plan-40/rebuild/`).

## 4. Framing gate (Plan 41)

CONFIRMED as doctrine (measured; the estate template's gaps
against G4/G6 are recorded in the plan, not hidden):

- **G3** extreme fill: subject ≥ 0.90 of the dominant axis.
- **G4** minimal headroom: ≤ 0.03.
- **G5** centred head.
- **G6** face high: face centre y ≤ 0.20 — the face is the
  focus.
- **G9 invariant:** the face is finished LAST, against the
  final frame (the pose/camera order before it is style).
- **G10:** single-angle pose construction is licensed for
  stills deliverables (animation lanes keep transition-safe
  posing).
- **G12 (mechanism):** cheap samples + compositor denoise for
  previews and stills drafts; keeper renders keep the §1
  quality gate.
- **L1–L4 lighting:** many low lights, never one huge (L1);
  back light = edge separation, and solo each light when
  tuning (L2); radius is the sharpness dial (L3); shadow is
  a feature (L4).

CONTESTED — named per-series choices, not doctrine: G1
crop-to-interest (crop via camera/render region; using
resolution as the crop dial is REJECTED), G7 low camera
looking up, G8 one standing lens per series (the discipline
is confirmed; the focal length is the series' choice), G11
transparent-ground delivery (a product choice), C1 Look =
Medium High Contrast (a stills-side quick finish; the house
grade is the §3 chain / Resolve PowerGrade line).

## 5. Scoped tests on file (Plan 17 hand-off)

ST-17-1…5 (Plan 17 PASS3-REBUILD) are standing inputs to the
NS11 template-variant work and the Plan 13 recreation-variant
line; ST-17-4 and ST-17-5 consume the NS11 multilayer EXR
directly. Posture note (C-17-5): the source creator's
production workflow does not use light groups — NS11's estate
justification is the estate's own need (cheap relight
variants for verdict packs), and it is cited as such, never
as the creator's practice.
