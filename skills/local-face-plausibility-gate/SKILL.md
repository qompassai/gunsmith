---
name: local-face-plausibility-gate
description: >-
  Gate animated or rigged faces on anatomical possibility: a vision evaluator
  answers a five-item checklist — singularity, layer order, positional
  possibility, state possibility, temporal consistency — on crops taken from
  the FINAL encoded artifact at viewing size and at ≥6x, including expression
  extremes and mid-transition frames. Catches the failures the Owner's eye
  catches instantly: eyelids floating above the eyes, ghost pupils —
  configurations no real lid/iris/sclera arrangement can produce. One
  impossibility fails the artifact outright, regardless of other scores.
  Complements local-face-state-measurement (where things are), the D-216
  face-legibility gate, and the D-221 expected-vs-seen doctrine. Use before
  delivering any animated, rigged, or composited face — avatar rigs, idle
  strips, img2video output. Trigger keywords: plausibility, impossible eyes,
  superimposed, ghost eye, doubled pupil, lid above the eye, detached lid,
  face gate, pre-delivery.
metadata:
  content_label: sfw
---

# Face Plausibility Gate — could this face exist at all?

Terminology: platform terms (shape keys in Blender, blend shapes in
Unity, morph targets in glTF) follow the estate register at
`~/workspace/engine-terminology-20261103/TERMINOLOGY.md` (D-655).

Authored 2026-11-02, the day Prima avatar rig v2 passed the
face-legibility eval 9/9 and the Owner rejected it on sight:
take 1 had the eyelids *above* the eyes, and takes 2–3 still
carried blurry superimposed eyes. Every existing gate had done
its job — the numbers were in band, the paint was legible —
and none of them asked the question the Owner's eye asks
first: **could a real face be arranged like this?**

## Division of labour

Three face gates, three different questions. Run all that
apply; none substitutes for another.

- **Measurement** (`local-face-state-measurement`, specs in
  `local-nsfw-face-states`) — *where things are*: aperture,
  iris centroid, heart mass, against the state's bands.
- **Legibility** (D-216 gate; harness and RUBRIC.md in
  `~/workspace/ondine-smooth-20261027/legibility/`) — *whether
  the paint survives*: smear, feature drag, featureless blur,
  containment of the painted face under motion.
- **Plausibility** (this skill) — *whether the configuration
  could exist at all*: feature counts, layer order, anatomical
  position, state mechanics, frame-to-frame identity.

All three run inside the **D-221 doctrine**: a written
statement of what should be seen, crops from the final
delivered artifact at the size a person actually views, a
vision evaluator comparing seen vs should under a written
rubric with per-item PASS/FAIL in the gate report. Numeric
proxies are supporting evidence only and never carry the
verdict.

## 1. Procedure

1. **Source = the final encoded artifact** (the delivered
   mp4/GIF/file), never the pre-encode frames, the rig preview,
   or the source still. Encode and compositing artefacts are
   part of what is being judged.
2. **Crop the face** from that artifact at two scales:
   (a) the size the face will actually be viewed at, and
   (b) **≥6x enlargement**. Impossibilities hide at viewing
   size as "a smudge"; at 6x they are countable.
3. **Frame selection must include**: each expression extreme
   (peak aperture, peak roll, deepest blink), at least one
   **mid-transition frame** per transition (superimposition
   and layer separation live in transitions, not at rest),
   and enough consecutive frames around each transition for
   the temporal item (§2.5).
4. **A vision evaluator answers the §2 checklist per crop**,
   in writing, per item, PASS or FAIL with the observed
   evidence named ("two heart highlights stacked in the left
   iris" — not "eyes look off"). Impressions are not verdicts;
   every FAIL names the feature, the frame, and the violated
   item.
5. **Flat pass — judge the delivered representation too
   (D-731, T-3).** Every artifact is also read in the form it
   will actually be delivered in: an untextured/flat pass over
   the same selected frames (texture and colour channels
   dropped; geometry and shading only), answered under the
   same §2 checklist. Detail carried only by a channel the
   delivery drops — texture paint on a silhouette-critical
   sprite, colour on a print deliverable — **is not detail**,
   and cannot carry a verdict the flat pass fails. The step's
   proving fixture: a texture-only-detail fixture FAILS the
   flat pass; a geometric-detail fixture passes it.
6. Results go in the gate report beside the measurement and
   legibility results for the same artifact, including the
   flat-pass verdicts. An artifact with no plausibility
   section — or no flat-pass section — in its report has not
   been gated.

## 2. The plausibility checklist

Every item is a question answerable from the crop. **All five
must PASS.** Answer them in order; they are ordered so the
cheapest convictions come first.

### 2.1 Singularity

Count the features. Exactly **two eyes, two brows, one nose,
one mouth** — and inside each eye, exactly **one iris and one
pupil mark**. FAIL on any superimposed, ghosted, doubled, or
echoed feature, *including faint copies*: a pale second eye
washed over the real one, a second pupil highlight stacked
inside one iris, a heart or catchlight appearing twice at two
heights, an eye fragment floating outside the eye outline.
Faintness is not a defence — a ghost at 20% opacity is still
a second eye.

### 2.2 Layer order

Do the parts stack the way anatomy stacks? The **eyelid
overlaps the eye from its top edge downward and stays
attached to the eye's outline** — a lid, lash line, or lid
band floating above the eye line, detached from the eye, or
crossing the brow/forehead is impossible. The **iris sits
inside the sclera boundary**; the pupil mark sits inside the
iris. No feature renders on top of a part that should occlude
it (lid paint over hair that should cover the lid, eye
paint over the lid that should cover the eye).

### 2.3 Positional possibility

Does every feature lie **within its anatomical region** of
the face? Paired features sit at plausible relative positions
and heights (two eyes on one eye line, brows above their
eyes, mouth below the nose). Nothing floats outside the
head's containment — no pupil marks above the eye line, no
lid geometry in the forehead, no feature displaced into
hair or background.

### 2.4 State possibility

Does the depicted state correspond to a configuration a real
lid/iris/sclera arrangement can produce?

- A **blink's lid edge crosses the eye**; a frame labelled
  mid-blink whose eyes are fully open while the lid sits
  elsewhere is impossible.
- **Partial aperture narrows the visible iris from the top
  (and/or bottom)** — the iris is occluded by the lid edge,
  never squashed, shrunk in place, or slid sideways.
- An **eye roll shows sclera in the roll direction** and the
  iris displaced toward the opposite edge, partly occludable
  by the lid — never a second iris, and never the iris
  duplicated at two heights.
- A **gaze shift moves both irises together** within their
  sclera boundaries.

If the frame's named state (from the take record or spec)
cannot be matched to a producible configuration, FAIL.

### 2.5 Temporal consistency

Across the consecutive frames around each transition: features
**do not duplicate, split, merge, or swap identities** between
frames; feature counts are constant; and the transition passes
through **possible intermediate states only** — a closing lid
sweeps across the eye surface, it does not detach and relocate
above it. A set whose keyframes each pass but whose transitions
teleport a part still FAILs here.

### 2.6 Closed-state purity

For every frame in which the eye is in its closed state —
determined by the *observed render state*, never by the
driver/lane document alone — census the eye region in the
FINAL delivered artifact, at viewing size and at ≥6×: the
region must contain the painted closed eye (lid line, lashes)
and **nothing else** — zero highlight, iris, pupil, sclera, or
saturated-red content above the encode noise floor (clusters
≥4 px in the eye ellipse). Instruments must separate iris red
(strict saturation class) from skin tones (loose class):
skin-class counts are reported, never counted as iris, and
never used to excuse a strict-class hit. **Any content painted
into base plates, sockets, or unrelated parts (hair, head)
that lands in the eye region counts as eye content** — a
"measurement confound" in the art is a defect in the render.
Beware coincident registration: a duplicate painted at the
same pixels as the original (e.g. iris hearts copied into a
hair part) is invisible to mass/layer accounting and to
open-state inspection; only the closed-state census sees it.
One purity failure fails the gate outright, under the same
hard rule as §2.1–§2.5. (Added 2026-11-02, from the T-B/T-E
Owner revocation; failure-catalogue entry in §4.)

### 2.7 Closed-state silhouette purity

§2.6 counts foreign *content*; this check governs *shape*.
For every closed-state frame (same frame determination as
§2.6), read the eye region in the FINAL delivered artifact,
at viewing size and at ≥6×: the region must read as
continuous skin carrying **exactly one lash arc per eye** —
and nothing whose outline traces the open eye. A tonal
region shaped like the eye (socket-shaped shading, an
arc-following wash, a shadow that reproduces the eye's
footprint) is a ghost eye even when every pixel in it is
legal skin tone: the closed face then carries the open eye's
silhouette *plus* the lash line, which the eye reads as two
pairs of eyes. Census support (never the verdict): threshold
the closed crop's luminance deviation from the surrounding
skin field and compare the mask against the open frame's eye
mask — report the overlap; count arc-like connected strokes
in the region — the count must be one per eye. Tonal
variation is permitted only as broad, non-eye-shaped
gradients (cheek blush, hair shadow). One silhouette failure
fails the gate outright, under the same hard rule as
§2.1–§2.6. (Added 2026-11-02, from the D-574 Owner verdict
on the native rebuild; failure-catalogue entry in §4.)

### 2.8 Closed-state region purity (the placed-on test)

§2.6 governs content, §2.7 governs strokes and outlines;
this check governs the *region*. For every closed-state
frame, read the whole eye zone (both eyes and the band
across them) in the FINAL delivered artifact, at viewing
size and at ≥6×: no contiguous region may read as *placed
on* the face. A zone whose texture statistics (grain,
smoothness, tonal level) visibly differ from the surrounding
face — bounded roughly by the construction that produced it
(a plate footprint, a patch edge, a feather boundary) —
fails outright, however pure its content and however clean
its arc count. Reference read: mentally cover the lash arcs;
if a shaped region still shows where the eyes are, the state
fails. Constructions that insert a foreign skin surface into
the face (a pasted plate or patch, however sampled) carry
this failure structurally; constructions whose closed surface
is a native part of the face — a lid that travels — do not.
Census support (never the verdict): local grain/variance
comparison between the eye zone and adjacent cheek/forehead
in the same frame, reported per frame. (Added 2026-11-02,
from the D-592 Owner verdict on round 3; failure-catalogue
entry in §4.)

## 3. The hard rule

**A single impossibility on any item, in any single frame,
fails the artifact outright** — regardless of legibility
scores, measurement bands, motion quality, or how many other
frames pass. There is no averaging and no "mostly plausible."
The artifact goes back for a curative fix (the rig/composite
defect is found and repaired, per the estate's fix curatively
rule), is re-exported, and the gate re-runs on the new final
artifact.

The Owner's eye is the final gate. This gate's whole purpose
is to catch what his eye catches, *before he has to* — an
artifact that reaches him with a floating lid has failed
twice: once in the making, once in the gating.

## 4. Failure catalogue (Owner-verdicted instances)

Each entry is a real artifact the Owner's eye convicted after
the automated gates of its day passed it. New Owner verdicts
on gated faces are added here as new rows — the catalogue is
the gate's memory.

- **Prima avatar rig v2 (2026-11-02)** — legibility eval
  scored 9/9 PASS; Owner verdict FAIL on sight.
  - Take 1, mid-blink frame: the lid/lash assembly renders as
    a band **above the eyes**, detached from the eye
    outlines, while both eyes stay fully open below it.
    → §2.2 layer order, §2.3 positional, §2.4 state.
  - Takes 2–3 (F-04 peak, F-05 plateau, build frames):
    **blurry superimposed eyes** — pale ghost copies of the
    eye washed over the real eyes, second heart highlights
    stacked inside single irises (two pupil marks in one eye
    at the T3 build frame), iris fragments above the eye
    line. → §2.1 singularity, §2.2 layer order.
  - Lesson: the legibility rubric asked whether paint was
    smeared or dragged; it never asked anyone to *count the
    eyes*. Questions phrased as counts and positions convict;
    questions phrased as impressions acquit.
- **Ondine v6 GIF (2026-10-28, D-216)** — adjacent legibility
  classes this gate complements, not replaces: the frontal
  face a smooth featureless smear, deep-turn frames streaked
  with features dragged horizontally. Those faces were
  *possible* configurations rendered illegibly; Prima v2 was
  legible paint in an *impossible* configuration. Either
  failure alone kills a delivery; the gates are complements.
- **Prima T-B/T-E eye trials (2026-11-02)** — Phase 1 gate
  passed both 5/5; Owner verdict FAIL on sight: white sparkle
  hearts sitting ON the closed lids, a red iris remnant under
  the lash line, doubled lid lines.
  - Attribution (knockout-proven): the **hair-locks part**
    carried copies of the painted iris hearts at the exact
    iris positions/sizes — in open frames they exactly overlie
    the real hearts, so mass/layer instruments never saw them;
    the closed patch under-covered the socket by ~8 rows,
    exposing socket sub-arc red; the patch's own texture remap
    carried socket red into it. The swap stack was exonerated
    (renders zero pixels at closed frames, even uncovered).
  - Lesson: the gate measured red mass and layer counts while
    the defects sat filed as a "measurement confound" in the
    socket plates. A confound in the art is a defect in the
    render. → §2.6 closed-state purity (added from this entry).
- **Prima T-B/T-E native rebuild (2026-11-02, D-574)** —
  round 2 rebuilt the face natively per D-572 (clean inpainted
  plate, single eye source); §2.6 purity passed 0/0 over every
  closed frame and Pax's crop inspection found no seam, no
  foreign content. Owner verdict FAIL on sight: "it still
  looks like two pairs of eyes."
  - Attribution (Pax re-inspection at 6×): the closed plate's
    **shadow wash is eye-shaped** — a tonal silhouette tracing
    the open eye's footprint, with a lash arc at its lower
    edge — and a **second lash/crease arc** sweeps below it
    across the blush. Two arc systems per eye = two pairs of
    closed eyes. Every pixel of the wash is legal skin/grey
    tone, so content censuses passed it.
  - Pax's framing error, recorded: the wash was disclosed to
    the Owner as a heavier "smoky eyeshadow" aesthetic dial.
    It was structural — a ghost of the open eye in tonal form,
    the D-571 superimposition class returning as shape.
  - Lesson: the gate kept measuring content while the failure
    lived in structure — third occurrence of the pattern
    (seam, then content, then silhouette). A closed state may
    carry tonal variation only as broad non-eye-shaped
    gradients, and exactly one lash arc per eye.
    → §2.7 closed-state silhouette purity (added from this
    entry). Curative direction: abolish the wash, never
    lighten it — lightening preserves the silhouette.

## 5. Retro-validation requirement

A plausibility gate that cannot convict a known-bad artifact
is not a gate. Before this skill's checklist is trusted on a
new artifact class (new rig, new medium, new evaluator), run
it against the catalogue in §4 and record the result: the
checklist, applied by an actual vision read of the crops,
must FAIL Prima v2 on §2.1 (takes 2–3) and §2.2 (take 1). If
an evaluator genuinely cannot convict a crop, that is
recorded as a limit of the gate or the evaluator — never
papered over by forcing the verdict. First validation:
`~/workspace/face-plausibility-gate-20261102/VALIDATION.md`.

## 6. Reporting

The gate report states, per artifact: the checklist verdicts
per item with the convicting evidence named (feature, frame,
item) for every FAIL; the frames and scales read (viewing size
and ≥6x, extremes + mid-transitions listed); the evaluator
that read them; and the frames *not* read, so coverage is
honest. A PASS claims only "no impossibility found in the
frames read" — the Owner's eye remains the final gate, and
his disagreement with a PASS is data that extends §4.
- **Prima T-B/T-E fixed builds (2026-11-02, round 1)** —
  §2.6 purity passed (0 crimson / 0 bright over 95 closed
  frames, Pax-inspected); Owner verdict FAIL on sight: the
  rebuilt closed patch's flat fill and boundary read as a
  **seam** across the eye region.
  - Lesson: purity is necessary, not sufficient. A closed
    state assembled from a pasted patch carries a construction
    seam (flat fill vs the face's shading gradient, a boundary
    crossing open skin) that the eye catches even when no
    foreign content remains. Prefer constructions with no
    boundary in the region (whole-plate per-state variants —
    the shipped-games pattern); where a patch is unavoidable,
    its fill must be gradient-true and its edges feathered
    onto natural edges. Seam readability at view size or ≥6×
    in the final artifact fails under §2.2/§2.3.
- **Prima T-B/T-E plate round 3 (2026-11-02, D-592)** —
  §2.6 purity 0/0, §2.7 texture census exact (no wash exists
  in the plate), Pax's crop inspection found one arc per eye
  and passed it; Owner verdict FAIL on sight: "Still fails
  my eye" — "it seems like its getting worse."
  - Attribution (Pax re-inspection at 6×): the rebuilt plate
    is a 149×100 patch of diffusion-smooth skin; its grain
    differs from the painted face around it, so the plate's
    own footprint reads as a grey band across both eyes. The
    silhouette failure recurred at *region* scale — one scale
    above the stroke scale §2.7 was written at. Every fix
    round had enlarged and smoothed the patch, so the region
    read worsened monotonically across rounds 1–3.
  - Pax's framing error, recorded: the smooth band was
    carried in the gate read as "natural socket shading plus
    a softness residual" — an aesthetic note — when it was
    the defect itself at the scale the Owner's eye reads.
  - Lesson: the checks must run at every scale — content,
    stroke, region — because a construction that inserts a
    foreign surface into the face fails at *some* scale, and
    iterating the surface only moves the failure up one.
    → §2.8 closed-state region purity (added from this
    entry). Curative direction (Owner-ruled, D-593): abolish
    the plate entirely; the production construction from the
    ripped corpus — travelling lid meshes deformed by the
    aperture parameter, eyeball clipped beneath, gleam
    deforming with the blink — has no foreign surface to
    convict.
