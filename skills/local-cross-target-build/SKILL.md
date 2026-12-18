---
name: local-cross-target-build
description: >-
  Build and ship estate games/apps for Android, Linux, and
  Windows from one deterministic core: where the three targets
  genuinely differ (windowing and input, packaging, GPU API,
  perf budgets, filesystem rules) and where a single practice
  serves all three (spec-driven content, frozen deterministic
  artefacts, census-gated inventories). Includes the rustup
  cross-target std check and the freshness-no-op trap for
  cross-compile steps. Use when scaffolding a title's
  three-target build, reviewing a build battery, choosing a
  packaging route, or writing per-target UI/input guidance.
  Trigger keywords: cross-target, Android build, Windows PE,
  aarch64, rustup target, packaging, three-target proof.
metadata:
  origin_lane: modapp-skills-mcp-20261217
  content_label: sfw
---

# Cross-target build — Android / Linux / Windows

## The one practice that does not differ

- One framework-free core crate holds the domain logic; each
  target gets a thin surface. Content is a frozen,
  deterministic spec (never a runtime-generated artefact), so
  a build is byte-reproducible and a behavioural difference
  between targets is a surface bug, not content drift.
- Inventories are census-gated identically on all targets:
  what ships is enumerated, hashed, and checked — the target
  changes the container, never the discipline.

## Where the targets genuinely differ

### Windowing and input

- **Linux:** Wayland-first, X11 fallback; input via the
  compositor — never assume a global hotkey or a fixed window
  position. Respect the desktop's close/focus model.
- **Windows:** one top-level window per app instance is the
  safe default; handle DPI scaling per-monitor (declare the
  awareness level in the manifest) or text renders blurry on
  mixed-DPI desktops. Gamepad via XInput; keyboard focus loss
  on Alt-Tab must pause, not hang.
- **Android:** the window is the activity; there is no close,
  only lifecycle (pause/resume/destroy with state save).
  Touch is the primary input — hit targets ≥ 48 dp, and every
  pointer-only interaction needs a touch equivalent. Back is a
  navigation event, not an exit.

### Packaging

- **Linux:** a plain directory or tarball with a launcher
  script is the estate default; no installer framework.
- **Windows:** a portable directory with the `.exe` at its
  root; PE32+ x86-64. Do not write to the install directory at
  runtime — per-user state goes to the user's data dirs.
- **Android:** APK/AAB with the native library under
  `lib/arm64-v8a/`; assets are read-only inside the package,
  so writable state is copied out on first run. Min SDK and
  target SDK are deliberate choices, recorded in the build
  record.

### Performance budgets

- **Linux/Windows desktop:** budget against the weakest
  desktop GPU the estate supports; a scene that only runs on
  the flagship card is not done.
- **Android:** budget memory first (per-app caps are hard
  kills, not slowdowns), then thermals: a sustained-load scene
  must survive thermal throttling without dropping its
  interaction rate. Texture memory dominates; transcode to the
  device's compressed formats at build time, never decode
  full-size PNGs at runtime on the Android surface.

### Filesystem

- Case: Linux/Android filesystems are case-sensitive,
  Windows is not — an asset path that works on Windows can
  silently miss on Linux. Census asset paths in the case they
  will be opened.
- Separators and length: keep asset paths short, `/`-joined in
  specs, translated at the surface.

## The cross-compile checks (proven traps)

- **Target std presence:** a pinned toolchain may carry only
  the host target. Before trusting any cross step:
  `rustup target list --installed` for the pinned toolchain,
  and `rustup target add` the missing ones — record which were
  added.
- **Freshness no-op:** cargo can report rc=0 for a cross step
  that compiled nothing. A cross step is a compile proof only
  when the target std is present AND the step's inputs changed
  (or the build was forced). State which kind of green each
  step earned in the build record.
- Cross steps run under the same step-file discipline as the
  rest of the battery (explicit argv, no shell, every exit
  code reported) — see local-godot-pipeline for the battery
  shape and the gantry `pipeline_skeleton_build` tool.

## Failure classes

- FC-1 target std missing → cross green is void; install,
  re-run, restate.
- FC-2 case-mismatch asset path → works on Windows only;
  census catches it before the battery does.
- FC-3 runtime write into the install/package dir → fails on
  Windows (permissions) and Android (read-only) while passing
  on a Linux dev tree; surfaces must route state to per-user
  dirs from the first commit.
