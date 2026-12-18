# glsl-studies — technique families in estate words

Adapted as a study guide from `gokayfem/glsl-studies` (MIT, Copyright
(c) 2026 Gökay Aydoğan), censused 2026-12-16. Everything below is a
description of techniques, written for estate use; no upstream shader
code is reproduced. Where a named helper belongs to a third party, the
attribution is noted — check the corpus's `credit.md` /
`THIRD_PARTY_NOTICES.md` before adapting any specific study.

The corpus is one fragment shader per idea, so its techniques are the
ones that survive that constraint: closed-form fields, bounded
searches, analytic falloffs, and colour paths that resolve in a single
pass. That constraint is also their estate value — a mechanism that
works in one ES 3.00 fragment ports as an *algorithm* anywhere.

## 1. Signed distance fields and raymarching

The backbone of sculpt, mechanical, minerals and the sdf3d showcases.
Primitives and boolean blends (smooth minimum/maximum — Quilez's
forms, MIT, via the corpus's notices), domain repetition with stable
IDs, and sphere tracing with a conservative step: the step must be a
true distance in ray units, scaled by any Lipschitz bound of a
deformed field; overshoot shows first at silhouettes, grazing angles
and thin gaps. Normals from tetrahedral gradient taps with the epsilon
on the offsets only, and a guarded near-zero gradient. Estate note:
every march loop is a bounded loop under Tiger Style — name the step
cap and hit tolerance in the contract header; a study's implicit
"march until close" is not a bound.

## 2. Bounded candidate search (Voronoi and neighbours)

Cellular patterns — mud cracks, fracture, scales, citrus, stone —
rest on nearest/bisector searches. The corpus's production lesson is
bounding: visit the inner 3×3 (2D) / 3×3×3 (3D) neighbourhood first,
reject outer cells only when a jitter-expanded bound proves they
cannot beat the current best border distance, and keep runner-up
winners when a bevel or wall depends on second/third neighbours —
pruning them once produced a large, visible channel error in the
fracture study. Keep owner IDs through every early-out. Estate note:
this is the model for any estate cell search — the bound is a proof
obligation, not a heuristic, and the ID channel is data, not debris.

## 3. Hash and noise

Value/gradient noise stacks, fbm with named octave caps, and several
hash families: hash-without-sine (Hoskins, MIT), integer-mixing
finalisers (Appleby's MurmurHash3 `fmix32`, public domain), `pcg3d`
(Jarzynski & Olano), and interleaved gradient noise for raymarch
jitter (Jimenez). Estate note: a hash is a determinism contract —
under D-1397-style frozen builds, state which hash, its input domain,
and its cross-driver story; sine-based hashes are the classic
cross-driver variance trap the Tiger Style determinism rule exists
for. Filter detail by footprint: fade narrow bands with derivatives
or projected pixel size before `fract`/cell selection, so features
shrink continuously instead of vanishing in unison or crawling in a
slow pan.

## 4. Heightfields and terrain

Terrain's 67 studies are the corpus's largest system: analytic
heightfields with strata colour bands, water/snow lines by height and
slope, erosion-*shaped* (not simulated) carving, and vegetation as
impostor cards and clone mosaics with blue-noise placement. The
transferable ideas: colour follows the same field that displaces (no
decoupled paint layer), impostor LOD is chosen by projected size, and
seasonal variants are parameter changes on one field, not new
shaders. Estate note: maps directly onto environment work; the
impostor/mosaic studies are the reference for cheap distant foliage.

## 5. Volumes and atmosphere

Volumes (41) plus atmosphere/volume showcases: density fields
integrated along a clipped ray interval `[max(tNear,0),
min(tFar,tSolid)]`, per-step transmittance `exp(-sigma * ds)`,
emission weighted by `T * (1 - Tstep)`, step budgets in the
48–64 range as a *trial* for bounded VFX, tightened locally around
thin shells, with jitter that must not checkerboard. Sky/sun/extinction
functions live in the atmosphere showcases. Estate note: name the
step cap, interval source and extinction units in the header; an
early exit on low transmittance is a quality decision and is stated
as one, with bright sources behind the volume checked before
accepting it.

## 6. Strands: fur, fibres, hair-like systems

Fur and fibres share a common strand layer: strands as parametric
curves with a *Spec*-struct parameter block (length, density,
clumping, colour variation), anisotropic highlight along the strand,
and coverage resolved by footprint — geometry for silhouette, normals
for resolved relief, roughness/average coverage for the unresolved
rest. Estate note: the *Spec*-struct pattern is worth borrowing
verbatim in spirit — one named parameter block per material system,
host-mirrored — it is the same discipline as Tiger Style's std140
block comments. Strand counts and pass costs are per-study
measurements, not transferable numbers.

## 7. Thin film, optics and structural colour

Soap film, opal, feathers, Bragg colour: interference colour from a
thickness/angle term through a spectral approximation into the
working colour space, plus lens/axicon geometry in optics. Estate
note: state the colour space the interference term is evaluated in
and where the single output transfer happens — the corpus's rule
(accumulate in scene-linear, apply exposure/tone/transfer once, watch
for double encoding in the host) is already estate law for tone
paths.

## 8. Water and liquids

Directional wave sums with analytic derivatives (normals from the
same sum that displaces), Fresnel dielectric reflection, attenuation
over the refracted path, short waves added only where the view
resolves them. Checks: horizon line, backlit crest, and the surface
must still read with fine noise disabled. Estate note: "reads with
the detail layer off" is a good standing test for any layered
material, not just water.

## 9. Colour and tone path

Cosine palettes, Oklab/Oklch mixing, sRGB↔linear discipline,
blackbody ramps, and ACES fits (Hill's fitted transform, MIT via
Baking Lab; Narkowicz's five-coefficient fit under CC0 — see the
corpus notices). The vfx_palette collection is the design-level
lesson: a whole effect family held to one declared palette, so
effects compose. Estate note: pick the tone curve per product and
name it in the shader header; never let a study's curve arrive
silently inside a copied helper.

## 10. Game VFX construction

The four VFX collections share a construction rule worth adopting as
a review test: the effect and its environment are the subject (no
character silhouettes), and shape, self-shadow and breakup must stay
legible **with glow disabled** — bloom is the last layer, never the
structure. Palette-held, stylised, physically-based and choreographed
variants show the same effect at four art-direction settings.
Choreographed studies add loop discipline: periodic terms on integer
harmonics of the loop length, particle ages/positions/lighting all
wrapped consistently — a wrapped clock alone leaves a seam in any
translating field.

## 11. Temporal and multipass (showcases)

Reprojection with rejection: out-of-bounds UVs, depth change, surface
ID mismatch and disocclusion each invalidate history; accepted
history is clamped to a local colour range. The jump-flood showcase
is the corpus's one explicit two-pass algorithm (seed, propagate over
log2 steps at fixed small resolution, consume) and the model for
reading any multipass showcase: pass order, channel bindings and
formats are part of the mechanism, and frame 0 is a defined state,
not an accident. Estate note: temporal reuse in estate renderers
keeps its own contracts; borrow the rejection checklist, not the
host assumptions.

## 12. The study form itself

Frame zero complete with only resolution set; the 1.2 s hero frame
clear at thumbnail size; light modes (hero / neutral / grazing /
backlit) and a macro camera as built-in inspection; neutral mode
suppressing glare and emission while keeping depth cues. Any estate
shader that will be iterated on benefits from shipping its debug
views with it — that, more than any single technique, is what makes
the corpus usable as a library instead of a pile of demos.
