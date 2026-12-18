---
name: local-design-dna
description: >-
  Quantified design identity for estate surfaces: capture a reference
  design as a three-layer JSON profile (measurable tokens, qualitative
  style, special-rendering effects), measure its colours deterministically
  instead of estimating them by eye, generate against the profile, and
  close the loop with a numeric verify gate (per-colour delta E,
  coverage-weighted mean, coverage drift) that passes or fails the build
  before any human eye is asked to judge fidelity. Use when a bespoke or
  lumen surface must match a reference design, when a style must be
  carried across surfaces as data, or when "does it look right" needs a
  number. Trigger keywords: design DNA, design profile JSON, measured
  palette, delta E verify, colour fidelity gate, tokens from reference.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  category: code-craft
  content_label: sfw
---

# Design DNA — a measured design profile with a numeric verify gate

A design reference stops being an opinion when it is a profile: a JSON
document with three layers, where the first layer is numbers, and a
verify pass that re-measures the built surface and scores it against
those numbers. This skill is that pattern, re-expressed as a Loaf
quality pattern for bespoke and lumen surfaces: profile as data,
measurement deterministic, verdict numeric first and human second.

**Category choice.** `code-craft`, not a design category of its own:
the closed vocabulary has no design family, and the job here is design
discipline plus verification — the artefact produced is a gate verdict
on a surface, which is the code-craft family's stated scope. It sits
beside `local-design-lock`: the lock fixes direction before code; this
skill measures whether the built result kept that direction.

**Provenance.** Adapted clean-room from zanwei/design-dna
(github.com/zanwei/design-dna, MIT, (c) 2026 the design-dna authors;
seat LICENSE verified 2026-12-16 in the linkwalk2 tranche-4 build).
**Non-transfers:** the upstream skill instructs visiting agents to
run its bundled scripts on reference images unasked — that
pattern is **not** transferred and never adopted: estate measurement
runs only through estate tooling the operator names, never because a
skill file said to run something. The upstream Node scripts themselves
are not copied, run, or depended on; the measurement and verify
mechanisms below are specified so they can be re-implemented natively
in estate tooling. No upstream reference designs, screenshots, or
example profiles are carried.

## 1. The profile: three layers, one JSON document

Every profile is a single JSON object with a `meta` block (name,
description, source references, creation date) and three layers.

### Layer 1 — the measurable system

Token-level values only; anything here must be checkable.

- **Colour.** Palette type (monochromatic, analogous, complementary,
  triadic, split-complementary); primary, secondary, and accent, each
  a hex plus a semantic role; a neutral scale ordered lightest to
  darkest with its usage note; semantic colours (success, warning,
  error, info); surfaces (background, card, elevated); the contrast
  strategy in words. When the palette was measured (section 2), the
  profile also carries the measurement configuration and the measured
  palette — each entry a hex, a coverage fraction in 0..1, and a role —
  so verification can repeat the measurement identically.
- **Typography.** A named type scale (display, three heading levels,
  body, body-small, caption, overline), each step carrying size,
  weight, line height, and tracking; heading, body, and mono font
  families; a short style note.
- **Spacing.** Base unit, the scale built on it, content density
  (compact, comfortable, spacious), and the section rhythm.
- **Layout.** Grid system, maximum content width, column count,
  gutter, breakpoints, alignment tendency.
- **Shape.** Corner radii (small, medium, large, pill), border usage,
  divider style.
- **Elevation.** Shadow style, three depth levels, and which depth
  cues the design relies on.
- **Iconography.** Style, stroke weight, size scale, preferred set.
- **Motion.** Easing character, a three-step duration scale (micro,
  normal, macro), entrance and exit patterns, and the motion
  philosophy in one phrase.
- **Components.** Button, input, card, navigation, modal, and list
  styles as short pattern descriptions, plus notes.

### Layer 2 — the qualitative style

Judgement fields, written in descriptive language, never numbers:
aesthetic (three to five mood words, a visual metaphor, era
influence, genre, personality traits, adjectives); visual language
(complexity, ornamentation, whitespace usage, weight distribution,
focal strategy, contrast level, texture usage); composition
(hierarchy method, balance type, flow direction, grouping strategy,
the role of negative space); imagery (photo treatment, illustration
style, graphic elements, pattern usage, image shape); interaction
feel (feedback style, hover behaviour, transition personality,
loading style, microinteraction density); brand voice in the UI
(tone, formality, call-to-action style, empty-state approach, error
tone).

### Layer 3 — special rendering

Effects a token sheet cannot express: an overview (effect intensity,
performance tier, fallback strategy, primary technology) and one
block per effect family — background effects, particle systems, 3D
elements, shader effects, scroll effects (parallax, triggered
animation, morphing), text effects, cursor effects, image effects,
glass or neumorphic surfaces, canvas drawings, SVG animation. Each
block carries an enabled flag, a type, a description, the technology,
and a parameter set. A family that is absent is recorded disabled,
never silently omitted, and a free-text composite note captures how
layered effects interact and any performance trade-off.

Completeness rule: every non-optional field is present in a finished
profile; optional fields appear only when their source data exists.
An empty string is a defect, not a placeholder.

## 2. Measure, do not estimate

Colour is the layer where eyes lie: a colour estimated from a
reference drifts toward familiar palette defaults, easily by a
perceptual distance of ten or more. So when the reference is an image
file, its colours are measured by a deterministic pipeline, and the
measured values enter the profile verbatim.

The measurement contract (mechanism, to be implemented in estate
tooling):

1. Decode the image; work in a fixed colour space with fixed
   constants — no adaptive settings between runs.
2. Cluster the pixels into k colour clusters (k recorded in the
   profile, clamped to a sane band such as 2..16, default 8).
3. Emit the palette as hex plus coverage fraction per cluster, and
   assign roles: the measured background maps to the background
   surface; the text colour anchors the contrasting end of the
   neutral scale, with that foreground use written into the neutral
   usage note; the accent maps to the accent slot. Primary and
   secondary are chosen by semantic role from what remains.
4. Persist the measurement configuration (including k) and the
   measured palette inside the profile. A measurement that cannot be
   re-run identically is not evidence.

Only when measurement is impossible (a reference that exists solely
as a live page that cannot be captured) may colours be sampled
visually, and the profile must say so in its meta block.

## 3. Generate against the profile

Generation consumes the profile as data, in layer order:

1. Tokens first: the measurable layer becomes the surface's custom
   properties or theme constants, value for value.
2. The qualitative layer steers the choices tokens cannot settle:
   density, ornament, focal strategy, voice.
3. Effects are built at the tier the profile declares, with the
   declared fallback when the target cannot carry the tier.
4. Conflicts between references are resolved before generation:
   record the dominant pattern in the profile and name the variant;
   never average two designs silently.

Pair this with `local-design-lock` when the surface also needs its
direction locked before implementation: the lock is the decision of
record, the profile is the measurable form of that decision.

## 4. The verify gate

After generation, capture the built surface as an image and score it
against the profile's measured palette. The gate is deterministic:
same profile, same capture, same verdict.

1. Re-measure the capture with the **same** pipeline and the **same**
   k the profile recorded.
2. Assign every implementation cluster to its nearest profile colour
   (perceptual distance in a uniform colour space — the CIEDE2000
   delta E family is the estate's measure of record for this gate).
3. Score both directions, because each hides a different failure:
   - per profile colour: the nearest implementation colour's delta E,
     and the summed coverage of all clusters assigned to it;
   - per implementation cluster: its delta E to the nearest profile
     colour, so a large wrong-colour area cannot hide inside a nearby
     group.
4. Aggregate: a coverage-weighted mean delta E over implementation
   clusters; a maximum delta E taken over significant colours in
   both directions (significance threshold: coverage at or above
   half a percent — a sub-percent remnant does not count as a colour
   being preserved, and an absent significant colour must still
   surface through the reference-side maximum); and total coverage
   drift, the sum of absolute per-colour coverage differences.
5. Verdict thresholds: mean delta E at most 5, maximum delta E at
   most 20, coverage drift at most 0.35. All three must hold.

On FAIL, fix the named offending colours and re-verify. The gate
exists precisely so fidelity is never argued from a screenshot by
eye: the numbers name what is wrong, and the human verdict (the
Owner's eye) is spent on the qualitative layer, where numbers do
not reach.

## 5. Anti-patterns

- Estimating hex values by eye when a measurable image exists.
- A profile with the measured palette but no measurement
  configuration — verification then silently uses different settings.
- Scoring in one direction only (a missing colour, or an invading
  colour, escapes).
- Unweighted mean delta E: a tiny wrong speck then counts as much
  as a wrong background.
- Treating a PASS as proof the design is good. The gate proves
  fidelity to the profile; whether the profile was worth matching
  is a design judgement, gated by `local-design-lock` and the eye.

## Cross-references

- `local-design-lock` — direction and token lock before code; this
  skill is its measurable companion and its fidelity gate.
- `local-ardor` — the game/app maker whose surfaces consume profiles
  as theme data.
