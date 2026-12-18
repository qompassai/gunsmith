---
name: local-depth-mapped-layers
description: >-
  Image-to-scene: build a camera-projected 2.5D scene from one still
  plus REGISTERED passes — decoded depth, normals, object-ID mattes,
  authored roughness — all sharing the reference camera's UV
  rectangle, split into layers wherever depth jumps, inpainted behind
  occluders out to the declared camera move, so the still gains
  occlusion-correct parallax and camera-matched material response.
  Includes the manifest form (layer record with ranges in scene
  units), the registration discipline (decode before resize, nearest
  for categorical IDs, soft coverage kept separate from binary
  labels), and the relight stage (one raking-key event shown in full
  material and in clay from the same camera). Use beside scene-3d/1
  authoring when a composition exists as a picture and needs depth, a
  camera move, or relighting. Trigger keywords: depth-mapped layers,
  image-to-scene, 2.5D projection, registered passes, disocclusion,
  camera projection, relight layers.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  origin_lane: mengto-adapt-cluster-a-20261215
  content_label: sfw
---

# Depth-Mapped Layers — a still, registered, becomes a scene

## Provenance

Adapted clean-room from MengTo's `project-depth-mapped-layers` with
its Blender sibling `relight-layers-in-blender` folded in as the
lighting stage (MengTo/Skills, MIT, © 2026 Meng To; census of record
`~/workspace/mengto-census-lane-20261215/CENSUS.md`, 3d category,
ADAPT-CANDIDATE + STUDY-fold). Estate formulation: the source's
hosted image-model pass generation is replaced by the estate's own
intake discipline — passes are *intake artefacts with provenance*,
however produced (measured, estimated, or authored), and the route
itself is renderer-neutral data + projection, consumed by
scene-3d/1 authoring or the WebGPU/WebGL surface. Reference pixels
are study/intake material under the estate's standing rule: a
shipped scene carries the derived layer data, and any plate that
ships is an estate-authored or keeper-gated artefact.

## The decision that comes first

**Choose the largest intended camera move before requesting or
making any pass.** The move determines which hidden background pixels
need painting (disocclusion), which silhouettes need separate
meshes, and whether another angle is necessary at all. A layer stack
built for a 2° drift fails a 15° orbit at every occluding edge, and
no later step can repair that.

## The registered passes

Every pass is the same still, pixel-registered, at the delivery
aspect ratio:

| Pass | Content | Discipline |
| --- | --- | --- |
| Depth | Camera distance encoded across every subject and the sky; encoding and polarity **stated** | Decode with the matching decoder to a scalar field *before* any resize; calibrate near/far planes; a luminance conversion of a packed/rainbow encoding discards the distance |
| Normals | Surface directions only, in a stated coordinate convention | Reference-camera space (+X right, +Y up, +Z toward viewer) or tangent space — named in the manifest, never assumed |
| Object IDs | Each named subject one flat distinct colour; gaps between spokes, railings, cables kept open | Nearest sampling only; soft coverage kept in a *separate* pass from the binary labels |
| Roughness | Authored by material: wet asphalt and painted plate take tighter highlights than fabric, rubber, concrete | Separate metallic and coat masks when exposed metal or clearcoat matters |
| Coverage | Soft alpha per layer | Edge-extended into the transparent gutter (below) |

Check the maps at the hard places before cutting layers: a visor, a
spoke, a distant roofline. Correct crop or perspective drift at this
stage — drift found after layering is drift baked into geometry.

Record per pass: generated or authored, by what route, from which
source still. Provenance is part of the layer record, not a comment.

## Build the scene

1. **Inpaint a clean background** behind the hero and middle-distance
   objects, out to the expected disocclusion of the chosen move.
2. **One projected surface per independently occluding object.**
   Matte and edge-extend its colour and depth into the transparent
   gutter so the contour stays clean at the move's extremes.
3. **Split at depth jumps.** Road, facades and skyline separate
   wherever depth changes abruptly. Establish relative distances from
   the horizon, feet and building contact lines; use normals to
   suggest finer relief.
4. **Colour spaces:** colour as sRGB; scalar, normal and coverage
   maps as linear/data. All layers share the reference-camera UV
   rectangle; cropped atlases are first placed back at their
   documented UV bounds.
5. **Projection:** layers displaced by decoded inverse depth
   (white-near by default; polarity is a manifest field), the builder
   interpolating in reciprocal distance. Each layer's range is in
   scene units. Grid density rises around thin shapes; a `max_jump`
   bound discards faces spanning more than its value in scene units,
   so a depth cliff becomes a cut, not a stretched membrane.
6. **Anchor the move.** Track a chosen foreground anchor across the
   move; use camera shift or a subtle compensated orbit to limit its
   screen travel while deeper subjects move. Check actual pixel drift
   and disoccluded edges at both extremes. For a reverse shot, build
   a separately registered stage — never mirror this one.

Manifest shape (of record in the source, kept): resolution,
horizontal FOV, grid long edge, and per layer `{ name, color, depth,
normal?, normal_space, roughness, mask?, range: [near, far] }`,
paths relative to the manifest.

## The relight stage

Once layers carry registered materials and depth, light them as a
scene: choose **one event the viewer can follow** — a warm area key
crossing the subject, picking out a worn edge, catching a wet floor.
Rig: a warm area key, a broad cool fill, a focus target, the key
animated across the timeline; rig sized to the subject. Show the
event in the fully textured scene and repeat it in a clay (or
scan-breakdown) view from the same camera — the clay pass is the
proof that the light, not the paint, is doing the work. Review the
resulting silhouette in clay before adding motion.

## Rules, each with the failure it prevents

- Camera move chosen before passes — else disocclusion debt at
  every edge.
- Decode before resize, nearest for IDs — else distance and labels
  are destroyed by the helpful default resample.
- Soft coverage separate from binary IDs — else refined edges and
  categorical masks corrupt each other.
- Edge-extend into the gutter — else contours fringe at the move's
  extremes.
- `max_jump` cuts at cliffs — else faces stretch across depth
  discontinuities into membranes.
- One stage per direction — a mirrored stage relights wrong and
  occludes backwards.

## Validation note (the gate a future lane runs)

No estate implementation exists yet. The proving lane: take one
estate still with a known composition and pass — (a) registration:
the decoded depth, normals and ID passes re-project onto the source
still with sub-pixel agreement at named checkpoints (a spoke-class
thin structure among them); (b) move test: at both extremes of the
declared camera move, disoccluded regions show inpainted background,
never smeared foreground, and the anchor's measured pixel drift is
inside its declared bound; (c) cliff test: a scene with a hard depth
discontinuity produces cut faces, zero stretched membranes (mesh
census); (d) relight: the same key event in material and clay views
from one camera, silhouettes agreeing. Verdict pack frames captioned
by class (fixture / construction / finished).

## Borders

Full 3D authoring is `local-3d-scene-authoring` (scene-3d/1); this
route feeds it layer stacks where a composition starts as a picture.
Pointer-driven relighting of a flat sprite (no scene build) is a
different, smaller technique — filed as a note in
`~/workspace/mengto-adapt-cluster-a-20261215/notes/notes-for-character-pipeline.md`.
Environment plates proper are Route E (`local-environments`); a
depth-mapped stack becomes an environment only by entering that
route's lock/unify/freeze discipline.
