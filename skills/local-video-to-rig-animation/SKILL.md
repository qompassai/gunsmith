---
name: local-video-to-rig-animation
description: >-
  Turn a reference video into a measured, code-authored animation
  on an estate Blender rig: measure the reference first (HSV/blob
  tracking for a distinctive prop, MediaPipe pose for body points,
  visual grounding for anchors — each validated or rejected with
  numbers), freeze a hashed motion spec, synthesize joint targets,
  drive the rig with analytic two-bone IK through a primo broker
  seat, verify driver FK against Blender's evaluated pose (0.0 m
  or the round does not count), calibrate composition from
  projection dumps (numbers govern, never camera intuition), and
  score the result with the fluidity instruments of record
  (seco_position position-form + velocity companion + HF share).
  Use when asked to match, replicate, or author an animation from
  a reference video or clip. Trigger keywords: match this video,
  reference video animation, video to rig, motion spec, pose
  estimation lane, two-bone IK driver, seco_position match.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: blender-prima-arm-anim-20261216
  category: animation-motion
  content_label: sfw
---

# Video → rig animation — measure, freeze, drive, score

One principle: **the video is reference only; the spec is the
contract; the numbers decide.** Born in the Prima arm-animation
lane (hatch `~/workspace/blender-prima-arm-anim-20261216/RECORD.md`),
where every shortcut this skill forbids was tried once and
measured wanting.

## The pipeline

1. **Extract frames into the lane, never /tmp** (hatch /tmp is a
   512 MB tmpfs). 15 fps is enough for spec work; keep a 60 fps
   montage for cycle-phase checks.
2. **Measure with the cheapest instrument that can carry the
   claim, and validate it before trusting it:**
   - A distinctive-coloured prop: HSV segmentation + blob
     moments. Verify the tracker against the largest-blob
     centroid numerically on sample frames; report valid-sample
     counts, not vibes.
   - Body points: MediaPipe pose (see the hatch build below) —
     then VALIDATE each joint class against visual grounding on
     anchor frames. In the origin lane shoulders passed (1–18 px)
     while elbows failed (67 px on a 53 px segment) and wrists
     were jitter-dominated at cycle frequencies. A joint class
     that fails validation is excluded from the spec, by name.
   - Grounded anchors (visual grounding at sparse times) are the
     slow series of record whenever tracker bias is shown.
   - Cycle frequency: motion-energy autocorrelation (energy
     peaks TWICE per cycle for symmetric strokes — divide by
     two) cross-checked with a phase montage. Name the ambiguity
     in the spec if it survives.
3. **Freeze the spec**: canonical JSON (sorted keys, compact
   separators); freeze hash = sha256 of the canonical form. The
   spec is the match target; targets synthesized from it are
   authoring, and the mapping constants are documented as such.
4. **Drive the rig code-first (D-1397)**: analytic two-bone IK.
   - Compose world orientations top-down:
     Qd = R_inc ∘ Qd_parent ∘ Qlocal.
   - Body-relative increments MUST be conjugated into the
     parent's posed frame; world-frame increments throw limbs
     at the camera (round-1 bug of record).
   - IK elbow placement uses a pole POINT (elbow = point on the
     IK circle closest to an anchor point S + offset), not a
     direction pole: direction poles lose their down component
     when the arm plane runs near-horizontal.
   - CHECK REACH FIRST: if |S−W| > L1+L2 the elbow is locked to
     the S–W line and no pole can move it. Most "IK won't bend"
     bugs are reach bugs.
   - Express hand targets in a pelvis-tilt frame decoupled from
     torso recline; at deep recline the coupled frame's front
     axis points up and hands ride onto the belly.
   - Verify: driver FK vs Blender evaluated pose bones must be
     0.0 m at anchors. Anything else is a driver bug, full stop.
5. **Calibrate composition from projection dumps**
   (world_to_camera_view per joint at anchor times), compared
   numerically against the reference anchors scaled to the render
   frame. Camera intuition is unreliable at reclined angles —
   two of nine origin-lane rounds were spent un-learning it.
6. **Render QA on the route that works**: Eevee on primo WEDGED
   the NVIDIA driver on 2026-12-16 (SIGKILL-immune process,
   nvidia-smi hangs; estate history has the same failure). The
   proven route is full-mesh Cycles CPU, 16 samples, no denoise,
   fixed seed (~3.1 s/frame at 512 px wide on the 1.6M-vert
   TRELLIS mesh). Decimate-at-apply does NOT finish on that mesh
   (12 min, zero meshes) — do not re-try it as a proxy route
   without a different reducer. Broker: cpu class takes
   --kind cargo, not blender (instant rc=2).
7. **Score with the instruments of record**: seco_position
   (znorm, signed peak cross-correlation over ±0.5 s lags, min
   overlap 16) ported definition-for-definition from the estate
   gate; velocity-form companion (can veto); HF share with its
   definition stated. Distinguish independent measurements from
   by-construction compliance (targets synthesized from the spec
   score 1.000 against it — that verifies the synthesis, nothing
   more) and say which is which in the record.

## Known limits (state them, don't hide them)

- Single-view 2D grounding cannot certify 3D elbow angles: the
  projected angle and the true angle disagree in both directions
  across anchors. Report the tables with the caveat, or bring a
  second view / depth model.
- Untextured clay-on-clay renders defeat pixel segmenters; match
  measurement lives on FK/target series and anchors until a
  clay-hand segmenter exists.
- A rig without finger bones cannot represent finger-led
  reference motion; that gap is replication debt, recorded, not
  smoothed over.

## Hatch pose-lane build (the gap this lane closed)

No cv2/mediapipe on hatch by default. Lane venv:
opencv-python-headless + mediapipe; MediaPipe needs
libEGL/libGLESv2 — extract from Ubuntu libglvnd debs into the
lane and run with LD_LIBRARY_PATH pointed at them (apt-get
update is the slow path; the deb route won). Pose model:
pose_landmarker_full.task (sha256 4eaa5eb7…, 9,398,198 B).
