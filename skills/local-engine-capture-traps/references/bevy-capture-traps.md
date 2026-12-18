# Bevy capture + silent-trap checklist

Re-derived from the godogen engine guide for Bevy. Substance only;
wording is estate-fresh. Serves: **torogao and every other estate Bevy
work** — note this checklist is about driving a Bevy binary for capture
and about version/feature traps; the estate's core/surface crate shape
and headless-ECS test discipline live in `local-bevy`, which remains
the authority for how estate Bevy code is structured.

## Contents

- Version discipline
- Silent traps
- Offscreen capture binary

## Version discipline

- [ ] Resolve the version from the toolchain, not from memory:
  `cargo add bevy` writes the current stable release; pin exactly what
  it wrote, and skip any `-rc` prerelease.
- [ ] Keep every `bevy_*` crate on that same minor version. Mixed minors
  pull two copies of Bevy into the tree and their types stop unifying —
  the errors point at your code, not at the version skew.
- [ ] Assume the pinned minor is newer than anything in training data.
  Verify API shapes against the installed source (the crate sources
  under the local cargo registry, or `cargo doc`) before writing
  against them, and when a runtime log names a missing feature or a
  moved item, believe the log over recollection.
- [ ] Keep the dev profile usable: `opt-level = 1` for the workspace's
  own crates and `opt-level = 3` for dependencies
  (`[profile.dev.package."*"]`), or iteration slows to a crawl.
- [ ] Gate: `cargo fmt`, then `cargo check`, then `cargo build` — each
  step's own output is the evidence.
- [ ] Build the world from systems: spawn world root, camera, lights,
  and UI on entering the relevant state, tag everything for teardown on
  state exit, and keep app wiring in one place.

## Silent traps

These compile cleanly and fail only at runtime, usually as something
that renders wrong or not at all:

- [ ] **Texture formats are feature-gated.** A glTF scene whose textures
  are JPEG renders those surfaces white until the `jpeg` feature is
  enabled on the bevy dependency. The log line naming the disabled
  feature is the diagnosis; the fix is in the manifest, not the scene.
- [ ] **UI box properties live inside the `Node` component.** Border
  radius and layout fields are fields of that component, not separate
  components to spawn alongside it.
- [ ] **Procedural meshes are back-face culled by default.** Terrain
  wound the wrong way is invisible, which looks like broken generation
  and is actually index order. Check winding before debugging the
  generator.
- [ ] **An anchor with visible children needs both components.** A
  transform anchor that parents rendered children must carry
  `Transform` *and* `Visibility`; either one alone can leave the
  subtree unrendered with no error.

## Offscreen capture binary

Never record the windowed binary: on headless Linux the primary-window
path can panic under a virtual display even when the same build runs
fine on a desktop. Capture from a **dedicated offscreen binary** in the
same crate (e.g. `src/bin/capture.rs`) that reuses the real scene code
and renders into an image target:

- [ ] Plugins: the default plugin set, but with the primary window
  disabled (`primary_window: None`, exit condition set to never exit),
  the windowing plugin disabled, and the schedule-runner plugin as the
  runner.
- [ ] **Create the target image directly in the world, before anything
  reads it.** Allocate it through the world's asset store and publish
  the handle as a resource *before* the camera and state-entry systems
  run. Adding it through deferred commands in a startup system lands
  too late and yields black frames.
- [ ] Point the scene camera at the image render target, capture with
  the screenshot API observing a save-to-disk callback for the target
  handle.
- [ ] **Exit on completion, not on a guess.** Saving is asynchronous.
  Leave on a latched completion signal, or on an absolute finish tick
  recorded once at start — not on "current tick plus a delay", which
  races the save.
- [ ] Make motion deterministic with a manual time strategy at the
  capture frame step (e.g. a fixed 1/30 s duration), and drive
  capture-time action from the capture script, never from live input.
- [ ] Run the binary from the crate root so the asset server resolves
  `assets/` from the working directory. Quiet the logs (`RUST_LOG=warn`)
  and tag capture output with a unique marker so it can be grepped out
  of a combined log.
- [ ] Stitch with ffmpeg afterwards:

```bash
RESULT=screenshots/result/0
cargo run --bin capture -- frames "$RESULT" 450     # 450 frames @ 30 fps = 15 s
ffmpeg -y -framerate 30 -i "$RESULT/frame%05d.png" \
       -c:v libx264 -pix_fmt yuv420p -movflags +faststart "$RESULT/video.mp4"
```

- Software Vulkan (llvmpipe) does work for this route — slower, but the
  frames are real, which makes it a valid fallback for stills and short
  clips on a box with no hardware device.
- The upstream Bevy `headless_renderer` and `screenshot` examples show
  the current wiring for offscreen render and still capture; read them
  from the Bevy repo for the exact API of the pinned version rather
  than reconstructing it from memory.
