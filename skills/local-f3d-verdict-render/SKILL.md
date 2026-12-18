---
name: local-f3d-verdict-render
description: "Render cheap, deterministic verdict-pack stills of a mesh with F3D (BSD-3-Clause, upstream binary, hash-pinned via the seat flake): named content-free camera presets (front, three-quarter, profiles, back, top), an 8-frame turntable set, and debug views (edges, normals-as-colour, normal glyphs, depth, armature) — headlessly, with every output PNG pixel-verified before it counts, because raw f3d can exit 0 having written nothing. Use when a torogao/lumen/meister mesh or rig needs a look-check, a verdict pack needs stills, or the Owner wants a fast by-hand viewer for a GLB/glTF/FBX/OBJ/STL/USD asset. This is the cheap first-look rung only: it does NOT replace Blender or the A10.1/A10.2 gates, does no rig/weight/bend analysis, and edits or exports nothing."
metadata:
  content_label: sfw
---

# F3D Verdict Render — cheap deterministic stills for verdict packs

## Purpose

One job: answer "what does this asset look like, rendered, from a set
camera, reproducibly?" — mechanically, in about a second per still,
without opening Blender. F3D (f3d-app/f3d, BSD-3-Clause) is adopted
as-is and wrapped, never forked: this skill is the wrapper, the preset
table, and the verification discipline around it.

## Routing position — a default route (2026-12-16)

Under the GPU-render-routing discipline (brief template
[BLOCK: GPU-RENDER-ROUTING]; evidence: hatch
`~/workspace/gpu-wedge-cure-20261216/RECORD.md`), F3D is one of the
two DEFAULT routes for verdict/QA stills — the other is Blender
Cycles on CPU — and Blender GPU rendering is the named exception,
never the default. All three primo GPU wedges on 2026-12-16 were
unpinned Eevee jobs on the desktop card; a still that only needs a
look never justifies that risk. Escalation to Blender for
gate-grade evidence stays exactly as designed below — on CPU
unless the brief names the exception.

## What this is NOT — read before reaching for it

- **Not a gate.** Blender and the A10.1 bend battery / A10.2 export
  census remain the gates of record for rig-and-mesh verdicts. An F3D
  still is evidence *in* a verdict pack, never the verdict.
- **Not rig inspection.** No weight painting analysis, no bend tests,
  no shape-key checks. The `armature` preset draws the skeleton; it
  says nothing about whether the rig *works*.
- **Not an editor or converter.** F3D has no export feature. If a
  still raises a question F3D cannot answer, escalate to the Blender
  route — that escalation is the designed path, not a failure.

## The honesty rules (the skill is these rules)

- **f3d's exit code is not evidence.** On primo, the nixpkgs build of
  f3d exits 0 having written no file when its GL stack fails to
  initialise (and segfaults on other routes). Every render the wrapper
  produces is therefore verified by `scripts/pngcheck.py`, which
  *decodes the PNG* and counts non-background pixels. A render that
  fails the pixel check fails the run, loudly. Never bypass the
  wrapper with a bare `f3d --output` call in a verdict pack.
- **Always `--no-config`.** A stray user f3d config on the host
  silently changes framing, grid, and overlays (proven on primo: the
  same mesh rendered 3/4-view with filename overlay under the host
  config, head-on and clean under `--no-config`). The wrapper pins
  `--no-config` plus every surface parameter explicitly.
- **Deterministic means byte-identical.** Same mesh + same preset +
  same binary ⇒ identical PNG bytes (verified: three consecutive
  `front` renders, one sha256). If two runs of a preset ever differ,
  something on the host changed — find it before filing the still.
- **Caption construction renders as construction.** These stills are
  construction-class frames in every verdict pack (hero-review rule
  9): attach quality language only to finished-class frames, which
  these are not.

## Install — the primo seat (pinned, with one named deviation)

Seat: `~/.local/share/pax/f3d-20261206/` on primo.

- The flake (`flake/flake.nix` in the lane record,
  `~/workspace/f3d-wrapper-20261206/`) pins nixpkgs rev
  `c555305170f8bdcc9d420912c04cdf3d6d61d08c`, whose f3d is **4.0.1**
  (BSD-3-Clause) — the version of record.
- **Deviation, named:** the *runtime* binary is the upstream official
  release tarball of the same 4.0.1 (`F3D-4.0.1-Linux-x86_64.tar.xz`,
  sha256 `c3ed56ed…a6850` hex), because the nixpkgs build's GL stack
  does not function on primo — EGL default-display init fails, the
  surfaceless route segfaults, and nix Mesa finds no GLX visual under
  Xvfb (all reproduced 2026-12-06; primo's NVIDIA user-lib pinning is
  the hostile context). The flake's `.#upstream` package fetches that
  exact tarball by hash and unpacks it; its `bin/f3d` is byte-identical
  to the seat's copy at `~/.local/share/pax/f3d-20261206/upstream/bin/f3d`.
  `nix build .#f3d` still builds the nixpkgs package as the
  licence/source pin. If a future nixpkgs VTK/Mesa bump makes the nix
  build render on primo, retire the deviation and say so in the record.

## The two surfaces (dual-usability, both first-class)

**By code** — the wrapper, resolved relative to this SKILL.md, run
where the mesh is (on primo for estate meshes):

```sh
scripts/f3d-verdict.sh MESH.glb PRESET OUTDIR
scripts/f3d-verdict.sh MESH.glb turntable OUTDIR   # 8 stills
scripts/f3d-verdict.sh --list                      # preset names
```

Output naming: `<mesh-stem>-<preset>.png`, turntable frames
`<mesh-stem>-turn-000.png` … `-turn-315.png`. Env: `F3D_BIN`
(binary override), `F3D_RES` (square resolution, default 1000).

**By hand** — the same binary is a desktop viewer: on primo,
`~/.local/share/pax/f3d-20261206/upstream/bin/f3d MESH.glb` opens the
interactive viewer (drag-and-drop also works). What the Owner sees by hand
is the same renderer the wrapper drives by code — no second tool to
learn, no divergence between the hand view and the filed still beyond
the pinned preset parameters.

## Preset table (content-free; every flag verified against the 4.0.1 binary)

Common to all: `--no-config --rendering-backend=egl
--resolution=1000,1000 --background-color=#303030 --anti-aliasing=fxaa`.
Camera angles are relative to F3D's default framing for the file
(for glTF characters: head-on front at azimuth 0 — verified visually).

| Preset | Adds | Reads as |
|---|---|---|
| `front` | azimuth 0, elevation 0 | head-on still |
| `three-quarter` | azimuth −35, elevation 12 | the default verdict-pack hero angle |
| `profile-l` | azimuth 90 | profile, figure faces frame-left |
| `profile-r` | azimuth −90 | profile, figure faces frame-right |
| `back` | azimuth 180 | rear still |
| `top` | elevation 75 | high-angle plan read |
| `turntable` | azimuth 0…315 step 45, elevation 10 | 8-still orbit set |
| `edges` | `--edges --line-width=2` | triangle/topology overlay on the surface |
| `normals` | `--coloring-mode=direct --coloring-array=NORMAL` | normal direction as RGB (needs a `NORMAL` array — glTF provides one) |
| `normal-glyphs` | `--normal-glyphs` | normal direction as glyphs (dense on detailed meshes) |
| `depth` | `--display-depth` | depth buffer as greyscale — the silhouette/shape read |
| `armature` | `--armature`, three-quarter camera | skeleton drawn over the mesh (a drawing, not a rig test) |

**Removed after proof, do not re-add without re-proving:** a `flat`
(unlit solid-colour) preset. On 4.0.1, `--unlit` makes a textured glTF
model vanish entirely (uniform background frame — caught by pngcheck),
and `--color` is ignored where materials exist. Both reproduced
2026-12-06; the evidence is in the lane record. `depth` covers the
shape read that `flat` was for.

## Workflow

1. Pick the mesh and the question. Look-check → `three-quarter` (plus
   `front`/`back` as needed). Pack filing → `turntable` + the debug
   views the question names.
2. Run the wrapper on primo. Read its output paths; a non-zero exit
   means no still was produced — read the error, fix the cause, never
   hand-render around the wrapper for a filed pack.
3. **View the frames** before filing them. The wrapper proves the PNG
   is real and non-blank; only a viewer (the lane, then the Owner's
   eye) proves it shows the right thing.
4. File stills in the verdict pack captioned as construction-class,
   with the preset name in the filename doing the camera documentation.

## The verdict-pack template + model-viewer inspector

`references/verdict-pack-template.html` is the pack template of
record: header (title, date, stakes), a pack-level SHOULD-be-seen
statement, and per-item sections carrying the item's SHOULD-be-seen
statement plus F3D still figures — each figure captioned with its
Rule-9 class chip, filename, and sha256 line, in the visual language
of the estate's filed packs. Fill the `{{PLACEHOLDERS}}`
mechanically; the expected pack directory layout (HTML, stills, GLB,
and the vendored module all beside each other) is stated in the
comment at the template's top. A pack works from `file://` or any
static server.

Each item also carries an **inspector**: Google's `<model-viewer>`
(Apache-2.0), vendored at `references/model-viewer.min.js` —
version, source URL, and sha256 in
`references/MODEL-VIEWER-ATTRIBUTION.md`, licence text in
`references/MODEL-VIEWER-LICENCE.txt`. Copy the module beside the
pack; the template loads it with a relative `<script type="module">`
tag. The inspector is configured for the named workflow — phone
judging of verdict packs: `camera-controls`, `touch-action="none"`,
and AR (`ar ar-modes="webxr scene-viewer quick-look"`) so the Owner
can rotate, zoom, and place the model from the device he judges on.

**The inspector is an adjunct, never evidence.** The captioned F3D
stills remain the evidence of record in every pack, exactly as the
honesty rules above require: the inspector is an interactive,
uncaptioned view — it carries no class chip, no sha line, and no
verdict, and it never replaces a captioned still. Anything seen only
in the inspector is a prompt to file a proper still (or escalate to
Blender), not a finding.

## Re-validating the wrapper (positive controls)

From the skill dir, on primo, with any estate GLB as `MESH`:

```sh
scripts/f3d-verdict.sh /nope/missing.glb front /tmp/x   # must exit 1: mesh not found
scripts/f3d-verdict.sh MESH bogus-preset /tmp/x        # must exit 1: unknown preset
F3D_BIN=/nix/store/isy2sqykn0iwp972fpysds8h1ja18xca-f3d-4.0.1/bin/f3d \
  scripts/f3d-verdict.sh MESH front /tmp/x             # must exit 1: render produced no file
scripts/f3d-verdict.sh MESH front /tmp/x               # must exit 0 and print the PNG path
python3 scripts/pngcheck.py /tmp/x/*-front.png         # prints dimensions + non-bg fraction
```

The third control is the load-bearing one: it points the wrapper at a
binary known to fail GL initialisation on primo, and the wrapper must
still refuse to call the render done. (The store path is the seat
build's; any GL-broken binary demonstrates the same point.)

## Placement (Bloch law)

F3D is pure mechanism — a format-agnostic renderer that knows nothing
about the content of the meshes it opens. The binary, the wrapper, and
the preset table are shared-layer and cross freely. The *assets and
the rendered stills* never cross: SFW assets render SFW-side, NSFW
assets render NTRanch-side, and no preset ever names an asset.

## Provenance

Adopted 2026-12-06 under the repo-review ADAPT verdict for f3d-app/f3d
(`~/workspace/repo-review-20261206/REPORT.md` §10), Owner-commissioned
the same day. Lane record: `~/workspace/f3d-wrapper-20261206/RECORD.md`
— pin evidence, GL-failure reproductions, proof-run hashes, controls.
