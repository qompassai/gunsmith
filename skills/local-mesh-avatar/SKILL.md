---
name: local-mesh-avatar
description: >-
  Turn one illustration into a live 2D mesh avatar the estate way: a
  coordinate-accuracy self-check before any rig placement, zoomed-grid rig
  drafting in source-image coordinates, layered mesh construction (inpainted
  base, per-part layers, hair mask, eye curves), drawn expression and vowel
  variants as sprite swaps layered over mesh deformation, a fixed-pose
  motion review as the authoring gate, deformation and temporal quality
  metrics (flipped triangles, area ratio, vertex jitter), and a validated
  single-file avatar bundle whose format separates the playable artefact
  from the editable one. Use when building a Live2D-class avatar from a
  single illustration for lumen or a Loaf surface, designing an avatar
  bundle format, or reviewing a mesh avatar's rig quality. Trigger
  keywords: mesh avatar, single illustration avatar, layered 2D rig,
  .mavatar, expression variants, lip sync avatar, live avatar.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  category: animation-motion
  content_label: sfw
---

# Mesh Avatar — one illustration to a layered, live-driven 2D avatar

The single-illustration branch of the estate's 2D puppet work: an
illustration becomes a **layered mesh rig** — parts cut into layers over an
inpainted base, deformed by parameters, swapped with drawn variants for
expressions and vowels, driven live by numeric motion values — and ships
as **one validated bundle file**. Construction grammar for parameter-and-
deformer puppets lives in `local-cubism-inochi2d-authoring`; bone-skinned
part-set puppets in `local-weighted-mesh-puppet`; loop cadence in
`local-tweened-puppet-loops`. This skill owns the single-image intake, the
layer-build discipline, the review gate, and the bundle-format design
lessons. It is the authoring end of the live-avatar line that lumen
performs.

**Provenance.** Adapted clean-room from shinshin86's `mesh-avatar-studio`
(github.com/shinshin86/mesh-avatar-studio, MIT, © 2026 Yuki Shindo; seat
read 2026-12-16, LICENSE verified MIT from the seat's own file). The
method, format shape, and metrics are re-expressed in estate terms; no
upstream code, editor, or text is carried. Two carve-outs are named under
Non-transfers and bind every use of this skill.

## Doctrine bindings

- **Identity lock is Step 0.** The illustration is the character's keeper
  reference for this branch; an illustration that is not the admitted
  character does not get rigged (`local-animate-a-character`).
- **Dual usability.** The agent authors by code (a rig file of named
  fields and coordinates), the human corrects by hand (dragging control
  points over the image with live preview), and the bundle format — not
  either tool — is the artefact of record. A rig only an agent can adjust,
  or only a human can, is incomplete.
- **Expression is proven by mechanism (Rule 10).** This branch has two
  expression mechanisms and the record must say which one carries each
  expression: **mesh deformation** (parameters bend the drawn parts) or
  **drawn-variant swap** (a separately drawn eye/mouth image replaces the
  deformed one). A blink that is a drawn closed-eye swap and a blink that
  is a lid deform are different claims with different failure modes.
- **The source image stays home.** The illustration and everything derived
  from it live in the character's project folder. Nothing is sent to an
  external image service except by the Owner's explicit per-avatar
  decision (see Variants); there is no pre-consent flag, no unattended
  upload, and no approval shortcut of any kind in this workflow. Every
  tool request in this pipeline is reviewed by a human or by the lane's
  normal gate — an auto-approve mode is never enabled, inherited, or
  recreated.

## The workflow

### 0. Coordinate-accuracy self-check (before any placement)

The rig is placed by reading pixel coordinates off the illustration, so
the reader proves it can read coordinates before it places anything:
render a calibration image with numbered markers at known positions,
read the positions back, and score the error. A reader that fails the
calibration does not place rig points — its placements would all need
hand correction, which is named up front instead of discovered at review.
This is the intake gate for the whole branch.

### 1. Survey, then draft on zoomed grids

- Survey the full image on a coarse grid and record, in words: face
  centre, top of head including hair and accessories, chin, neck,
  shoulders; which optional parts exist (a hand near the face, hair buns,
  hanging accessories, long hair over the shoulders); and anything the rig
  cannot represent (hats, glasses, held objects) — those move rigidly
  with head or body, and the Owner hears that at survey time, not at
  review.
- Draft the rig part by part. For each part, make a **zoomed grid of that
  part's region** and read coordinates from it — never estimate a part
  from the full image alone. Eyes get the finest grid: the opening polygon
  follows the visible eye white and iris inside the lashes; the region of
  interest encloses the whole lash and lower lid line.
- Parts are areas of influence with named pivots (the head's pivot sits at
  the neck), strand polylines root-to-tip for every hair lock that should
  sway, and a mesh-density map: fine around face and hair, coarse
  elsewhere.
- Validate the draft mechanically (fields present, ranges sane), then
  render overlay drawings of every part on the illustration and **look at
  them**: the head area contains all hair and accessories and no shoulder;
  each eye opening tracks the eye-white edge closely all round; strands
  lie on hair, not on skin or background. Fix from the overlay, not from
  the numbers.

### 2. Build the layers

From the validated draft, build the layer set:

- **Base**: the illustration with the movable parts removed and the
  exposed area completed (inpainted). What the base invents under a part
  is only ever seen at deformation extremes — the extremes review (step 3)
  is where it is judged.
- **Per-part layers**: each movable part as its own image at its source
  rectangle (eyes as ball / lower lid / crease / lash sub-layers, hand,
  accessories, garment cutouts where cloth is authored).
- **Hair mask**: a full-size mask whose channel weights hair deformation,
  so sway moves hair and never drags face or clothing with it.
- **Eye curves**: each eye's upper and lower lid curves sampled as a
  series of points across its span, stored identically in the rig and in
  the layer metadata — the two copies must agree exactly; a disagreement
  is a build defect, not a rounding note.
- Garments, where authored, are separate cutout layers over a
  garment-free base, with their own attachment and hem lines; rear pieces
  are separate entries whose draw order and motion parenting are set
  independently (depth is drawing order; parenting is motion — confusing
  the two is a named defect class).

### 3. Fixed-pose motion review (the authoring gate)

Render the avatar in a **fixed pose set** — rest, half and closed eyes,
mouth open, head turned both ways, look up and down, tilt, body tilt, the
named expressions, and a hair-sway sequence — as a contact sheet with
zoomed eye and mouth crops, and read every frame:

- Closed eyes are fully closed: one clean lash line, no leftover iris or
  white.
- Turns and tilts at the parameter extremes do not tear the mesh, cut the
  chin or ears, or bend rigid accessories.
- The mouth opens without stretching the chin.
- Hair sways while face and clothing stay still.

A failing frame is cured in the draft (the related part), the layers are
rebuilt, and the set is re-rendered. **Three rounds, then stop and report
what still fails** — the review loop is bounded, and a rig that will not
pass is a report, not a fourth silent round. One tolerance is named: with
no drawn variants, a closed eye may keep faint fragments of the original
lash or crease above the closed line; if iris and white are gone, that
alone does not fail the rig — the variant pass removes it.

### 4. Drawn variants (expressions and vowels)

Deformation alone reads thin for blinks and speech, so the branch draws
**variant sprites**: closed / half / smiling eyes, sad and surprised
expression eyes, and mouth shapes for the vowel set plus expression
mouths (angry, sad, smile). Discipline:

- Each variant is drawn **inside a mask**: only the masked region may
  change; every pixel outside it must stay identical to the source. On
  import, only the masked area is taken, a small shift (a few pixels) is
  corrected, a uniform tint measured just inside the mask edge is removed,
  and a result that redraws outside the mask, spills over its edge, or
  changes the image's aspect is **rejected with the reason named** and
  redrawn — never quietly accepted.
- The mask deliberately leaves the eyebrows out: the rig moves the brows
  per expression, and a drawn brow would show twice.
- Variants are individually optional. A missing drawing falls back to the
  deformation behaviour for that feature; the bundle records which
  variants exist, and no reader may require a complete set.
- Custom expressions are data: a named expression selects drawn eyes and
  a mouth, numeric face parameters, and overlay layers, with a flag for
  whether blinking still applies over drawn eyes. Names are a closed,
  validated vocabulary in the bundle (see Format), not free text a
  runtime interprets hopefully.
- **Consent gate.** Drawing variants with an external image generator
  sends the illustration and a mask to that generator. That happens only
  with the Owner's explicit agreement for that avatar, asked before the
  first send. Estate-local generation needs no such send and is the
  default route. A declined consent ends the variant pass; the avatar
  ships deformation-only and the record says so.

### 5. Live driving

- Face and pose tracking produce **numeric motion values only** —
  parameters, gaze, head angles — which drive the rig locally. The camera
  and microphone stay on the performer's machine; what crosses to a
  stream view is numbers, never images or audio. That boundary is the
  privacy architecture of the live end, and an estate live surface keeps
  it.
- Calibration is a first-class step: a neutral calibration pose, mirror
  and sensitivity settings, and smoothing are recorded per performer, not
  rediscovered per session.
- Lip sync is driven by analysed loudness with named settings
  (granularity, openness, close speed); the settings are data in the
  bundle, playback always uses the numbers, and a preset name is only a
  record of which editor selection produced them.
- The autonomous life layer runs under the driven layer: blink, breath,
  gaze drift, and hair sway continue when no tracking input arrives, so
  the avatar never freezes mid-performance (the life-layer pattern the
  estate also uses in `local-companion-idle-animation`).

## The bundle format (design reference for a Loaf avatar bundle)

The upstream `.mavatar` is a worked example of a portable avatar bundle,
and its shape is the reference for an estate bundle in Loaf's
core-plus-surface sense: one format, several surfaces (editor, player,
live view, a native runtime) all reading the same files.

- **One file, plain contents.** The bundle is an archive with the project
  files at its root: a manifest, the complete rig, the built layers, the
  optional drawn sprites and overlays, and optionally the source image.
  Stored (uncompressed) entries, portable path rules, hard caps on entry
  count and entry size, and rejection of absolute or parent-escaping
  paths are all part of the format, not importer habits.
- **Manifest is validated, unknown keys are ignored.** Format name and
  version are required literals; name and author are display data, never
  paths; an artwork-licence field exists because the tool's licence does
  not grant rights to the artwork inside.
- **Playable vs editable is an honest distinction.** With the source
  image, the bundle can be re-edited and its layers rebuilt; without it,
  the bundle plays but cannot be rebuilt. Both are valid bundles; the
  manifest does not pretend otherwise. (Omitting the source is not an
  artwork-protection measure: the built base already contains most of the
  illustration, and the format says so.)
- **Forward compatibility is designed, not hoped for.** Readers ignore
  unknown files, keys, sprite names, and rig fields; new features arrive
  as optional data an older reader safely skips; a bundle without a new
  feature renders exactly as before. Version fields are explicit per
  file, and an unsupported version is an error naming the file and the
  version found.
- **Validation is a gate, not a vibe.** A bundle validator checks the
  schemas, required files, rectangle bounds, image-size agreement, and
  the rig/layer eye-curve agreement — and its limits are stated in the
  format: it does not decode every image or judge artwork or animation
  quality. Validation passing plus the step-3 review is the bar; either
  alone is not.

## Quality metrics (locating defects, not judging appeal)

Measured over the pose set and over seeded temporal scenarios, with the
same rig, images, duration, and seed giving a byte-identical report:

- **Static deformation**: per-triangle flipped-orientation count, area
  ratio distribution (1 preserves area), anisotropy and stretch from the
  deformation's singular values, and maximum vertex displacement — each
  with the worst offenders named by location, so a fix has an address.
- **Temporal motion**: per-parameter and per-vertex second differences
  (the jerkiness indicator), reported raw and with scheduled-event
  windows excluded, so a scenario switch is not misread as rig jitter;
  hair reports tip-separation growth against rest and against each
  strand's configured maximum.
- **Compatibility trace**: a fixed set of seeded scenarios sampled on a
  schedule; existing parameters must reproduce the recorded trace
  exactly (physics within a small tolerance). A format or rig change that
  moves the trace is a deliberate, reviewed act — never a silent drift.

## Named non-transfers

- **The bundled sample character is NOT MIT.** The sample avatar shipped
  with the source (the Miko character, © its original author, under its
  own character usage guidelines) is excluded from the MIT grant: it may
  not be redistributed standalone or as an asset collection, and it is
  not estate material. No sample asset, image, or rig from the source is
  transferred, referenced as available, or used as a fixture.
- **The vendored face/pose tracking models** in the source are under
  their own licence (Apache-2.0, per the source's census) and are not
  part of the MIT grant this skill adapts; estate tracking choices are
  made under their own intake gates.
- **The auto-approve agent pattern is stripped entirely.** The source's
  documented unattended-approval flow for running tools outside a
  sandbox, and its pre-consent flag for sending images out, are named
  here only as exclusions: no estate workflow auto-approves its own tool
  requests, and no consent in this skill is ever pre-granted by a flag.
- **The upstream editor/runtime stack** (web editor, element and player
  packages): study material for the format and the review discipline
  only. The estate implementation home is lumen's live-avatar surface
  and the Loaf bundle design; no upstream code is adopted.
- **The upstream hosted player and CDN element routes**: not estate
  surfaces; an estate bundle is opened by estate players.

## Adjacent estate skills

- `local-cubism-inochi2d-authoring` — the parameter/deformer construction
  grammar this branch's rigs are judged against (parts complete under
  overlaps, keyforms at extremes and corners, extremes sweep).
- `local-weighted-mesh-puppet` — the bone-skinned part-set grammar; the
  other 2D puppet construction, not interchangeable with this one.
- `local-tweened-puppet-loops` — loop cadence for rigged 2D puppets.
- `local-animate-a-character` — route selection and gates; this branch is
  its single-illustration 2D route with a live end.
- `local-companion-idle-animation` — idle-strip discipline; the live
  avatar's autonomous life layer follows the same never-frozen rule.
- `local-mocap-pipeline` — the 3D counterpart chain (concept to gated
  GLB); this skill is the 2D counterpart (illustration to gated bundle).
