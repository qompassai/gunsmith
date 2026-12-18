---
name: local-opentoonz-host
description: >-
  Run OpenToonz as a hosted engine for the estate: the host driver of record
  renders on the DISPLAY route by default (driver-managed private Xvfb,
  QT_QPA_PLATFORM=xcb, flock-serialised), with the legacy offscreen route only
  behind an explicit flag. Use when rendering a .tnz scene through the hosted
  route, when a hosted OpenToonz render comes back empty or segfaults, when
  landing a driver change, or when scoping an OpenToonz adaptation item.
  Trigger keywords: OpenToonz host, toonz_driver, tcomposer hosted render,
  offscreen segfault, Xvfb xcb render route, opentoonz adaptation.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: qompass
  content_label: sfw
---

# OpenToonz Host — the hosted route

SFW tooling (origin_lane: qompass, content_label: sfw). OpenToonz mechanisms
are **hosted, not transplanted** — see §5. Records of record:
`~/workspace/opentoonz-host-followon-20261201/RECORD.md` (attribution) and
`LANDING-RECORD.md` in the same directory (the cure, landed 2026-12-01);
adaptation context in `~/workspace/opentoonz-adaptation-20261201/`
(`INVENTORY.md` ITEM1–17, `HOST-TRIAL-RECORD.md`, `HOST-FIX-RECORD.md`).

## 1. Driver of record

- Primo: `~/.local/share/pax/opentoonz-host-trial-20261201/driver/toonz_driver.py`
  — post-F13 sha256 `761d6d76587f6c727e8a7881ef494fee1b6264a7b37fd1c095ffabe02ac67f65`
  (`ardor-toonz-driver-spec/1` trial minimum; post-cure driver was
  `03cbf3ff…`, preserved on primo as `toonz_driver.py.pre-f13`). Pre-cure driver preserved on
  primo at `~/.local/share/pax/opentoonz-host-cure-20261201/toonz_driver.py.pre-cure`
  (sha256 `9e0802b7…`).
- Byte-identical mirror: `~/workspace/opentoonz-adaptation-20261201/host-trial-driver/toonz_driver.py`.
  After any install, verify the two copies hash-identical.
- Host binary is manifest-pinned and re-hashed by the driver at every
  invocation (Arch `tcomposer` sha256 `b211de0c…`, OpenToonz 1.8.0).
- Driver discipline carried over byte-for-byte from the pre-cure driver:
  argv discipline, destination-must-not-exist pre-flight, binary re-hash,
  census counting. Provenance records `platform` and `display` per render.

## 2. The DISPLAY route is the default

A render through the cured driver:

1. Acquires an flock render lock — concurrent invocations are serialised for
   the whole render.
2. Starts a **private Xvfb** on the first free display number in [99, 199]
   (1920×1200×24, `-nolisten tcp`), waits for its X socket.
3. Runs `tcomposer` with `QT_QPA_PLATFORM=xcb` and `DISPLAY` set to that
   private display.
4. Tears the Xvfb down (SIGTERM, SIGKILL fallback, process reaped) — start /
   render / teardown, no leaked processes, including on failure paths.

Failure shapes are named, never silent: Xvfb startup failure →
`toonz_display_unavailable` (exit 3), **never a silent fall back to
offscreen**; render timeout → `toonz_render_timeout`; existing destination →
`toonz_destination_exists` pre-flight refusal (exit 3).
`--output` must carry a recognised image extension (`.png`, `.jpg`, `.jpeg`, `.bmp`, `.tga`, `.tif`, `.tiff`) — tcomposer derives the output format from the extension, so an extensionless or unsupported destination is refused pre-flight by name (`toonz_output_needs_extension`, exit 3) before tcomposer is invoked.

The legacy offscreen route exists **only behind an explicit
`--platform offscreen` flag** on `render` (default `display`). The platform
is applied after the manifest env, so a manifest can never silently restore
the crashing route. Its legitimate uses: content classes where it was proven
fine, and the positive control in §4.

## 3. The defect law

**The offscreen Qt platform segfaults both builds — never debug the scene
first when an offscreen render dies.**

Established by the follow-on's render matrix (investigate-and-reproduce
first; both the Arch build and pinned upstream v1.8.0, same GUI-authored
scene):

- GUI-authored vector-level scene under `QT_QPA_PLATFORM=offscreen`:
  **SEGFAULT** in both builds (driver exit −11 / 139). `tconverter` on the
  same level segfaults the same way.
- The same scene under Xvfb + `QT_QPA_PLATFORM=xcb`: renders **correctly
  and byte-identically in both builds** (frame sha256 `909a3631…`).
- An in-chain zerary-class FX pass (SquareGradient01) follows the same law:
  content under xcb (`9db5ef71…`), segfault under offscreen.
- Packaging, the scene, and FX were each **exonerated by investigation**
  before the platform was convicted: the upstream GUI's own viewer displayed
  the authored content before any render (positive control 1), and the
  non-hosted xcb renders carried the content in both builds (positive
  control 2).

So: an empty or crashing hosted render is a **host-route** question first.
Check the platform in the render's provenance before opening the scene.

## 4. Gates for a driver change (the landing pattern)

Run every gate through the driver being landed, on primo:

| Gate | Bar |
|---|---|
| `status` | state `ready`, all binaries `manifest_match: true` |
| Content renders, default route | Recorded scenes reproduce their recorded frame hashes + channel means byte-/census-identically |
| Positive control | Same scene with `--platform offscreen` TRIPS as designed (SIGSEGV, 0 frames, driver exit 3) — the route switch is what carries the cure |
| Destination-exists | Re-render onto an existing destination refused pre-flight by name |
| Determinism | Same scene rendered twice byte-identical |
| Concurrency | Two parallel renders both succeed with exact hashes; the lock serialises them |
| Process hygiene | After every run, incl. the segfault control: no `Xvfb`, no `tcomposer` left; the driver's display lock/socket gone. Pre-existing foreign debris is named in the record, not silently removed |
| Honest non-cure | Any known-unfixed case is re-run and stated as NOT CURED in the landing record (see §6), never waived |

Gate language is verifier language: content gates HELD, controls TRIPPED,
unrun arms NOT RUN with their blocker named.

## 5. Adaptation context — host, don't transplant; build the gap

- **Adapt-vs-host ruling (Owner, 2026-11-30, Fyrox walk F8):** when a title
  needs an external engine's mechanism whole, the answer is a host ruling for
  that engine with its core-waiver — never a transplant. OpenToonz is a
  C++/Qt monolith; code transplant into the Rust-pure torogao tree is a hard
  no, and the inventory's candidate route is mechanism-level clean-room
  reimplementation in Rust, with HOST only where the mechanism is worthless
  unless whole (`INVENTORY.md` §0).
- **Gap-build rule (Owner, 2026-12-01):** where an audit identifies value but
  no consumer / front end / adapter / tool exists to use it, build that gap
  as part of the adaptation's cost (shape, home, interfaces, effort scoped).
  A missing consumer is a buildable gap priced into the adaptation — never a
  reason to drop or downgrade the value; verdicts resting only on "nothing
  would use this yet" are re-verdicted under this rule.

## 6. Named open remainders (do not re-derive; do not claim cured)

1. **Hand-authored raster scenes render empty in every configuration** —
   `trial.tnz` and `probeB.tnz` render empty under both builds, offscreen
   and xcb. They omit something a GUI save includes; what exactly is **not
   established**. Separate follow-on: the hand-authored scene construction
   diff. The display-route cure does not fix it and does not claim to.
2. **Raster scene arm NOT RUN** — a GUI-authored raster level exists
   (`guiraster.tlv`, strokes visible in the authoring GUI), but packaging it
   into a scene was blocked by the upstream GUI's file dialogs under
   synthetic input (Save-As never completes; Load Level's browser rejects
   absolute paths for files verified on disk). The scene-level raster
   question stays open for a follow-on with a working dialog route or a
   human at the desktop. TLV conversion in this environment is broken
   generally, so converter probes do not indict the GUI-authored TLV.
3. **Arch GUI defect is its own investigation** — the Arch build's GUI
   cannot author in this environment (toolbar icons don't render, dialogs
   systematically undersize/clipped, an unexplained mid-session death with
   no coredump). Authoring uses the upstream build's GUI until that defect
   is investigated. Operational notes from the record: the Startup popup is
   application-modal and silently eats main-window input while open
   (`startupPopupEnabled=false` in the trial HOME is the retained cure);
   SIGTERM to OpenToonz is intercepted by its crash handler and does not
   quit it — cleanup uses SIGKILL.

## Clauses

- **Bloch:** SFW tooling throughout; nothing NSFW crosses through this route.
- **Verifier:** every landing ships its positive control in the same session
  (the forced-offscreen segfault); a clean result without its control is
  UNVERIFIED, not PASS.
- **Skill-trust:** record the outcome at lane close via
  `~/workspace/bin/skill-trust.py record` (self-reported unless independently
  gated).
