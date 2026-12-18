# Blender toolchain descriptor — blender-toolchain/1

Descriptor version **1**, issued 2026-12-16 (ASTRA 6.3 audit plan,
item AN1). This descriptor is the estate's single source of truth
for which Blender build runs on primo. Skills name this descriptor
instead of carrying a build path of their own; when the qualified
build changes, this file is re-issued (version bump +
re-qualification) and the skills keep pointing here.

## Qualified build

- **Path:** `/opt/Blender/bin/blender` (a symlink to
  `/opt/Blender/blender`).
- **Version:** Blender 5.3.0.
- **Build hash:** `02f0899d78e3` — from the binary's own
  `--version` report, read firsthand 2026-12-16. A version string
  alone does not identify a build; record the path and the hash in
  every run record.
- **Provenance:** the estate's own full build, source @ v5.3.0 —
  the same upstream commit as the official 5.3.0 release. The
  build lineage was first load-proven IK-clean on both RefScene
  Yanagi files under the 2026-11-26 full-build record; the
  binary at `/opt/Blender` reports build date 2026-12-13 (build
  hash as above). Installed at `/opt/Blender` on 2026-12-15
  (Owner ruling; the estate /opt pattern) and re-qualified under
  AN1 on 2026-12-16 (evidence below). The `custom.blender`
  connector pins this exact path (the `BLENDER` constant in its
  `blender_tools.py`).

## The IK rule

IK-carrying work — IK evaluation, Rigify generation, any gate
that evaluates constraints — runs **only** on the qualified
build, pinned by the absolute path above. The reason, proven
2026-11-24: a distribution (Arch) build of Blender segfaulted
(exit 139) during load-time depsgraph evaluation of any active
IK pose-bone constraint, while non-distribution builds of the
same version loaded the same files cleanly (minimal repro and
the cure record are in the estate TOOLS.md). No other build is
qualified for IK work:

- No `blender` is installed on primo's PATH and no
  system-package Blender exists — a bare `blender` invocation is
  a defect, never a fallback.
- The formerly staged official builds (the 5.3.0 pin and its
  5.2.3 rollback) are removed, and so is the qualified build's
  former home-directory tree. Any document still pointing at
  those paths points at nothing.
- Lumen's bundled Blender 5.0.1 (under `/opt/lumen/tools/`) is
  that tool's own pin for its geometry pipeline. It is not
  qualified for, and must not be used for, rigging-class or IK
  work.

Census, glTF export, and renders likewise run on the qualified
build unless a gate has verified another build for that class by
name; at issuance no other build is installed to verify.

## Qualification evidence (2026-12-16, AN1)

Brokered on primo (heavy broker, cpu class), one job under the
broker's class locks; the full record, including the pre-cure
census of every stale occurrence this descriptor replaces, is
`~/workspace/blender-toolchain-an1-20261216/RECORD.md` (hatch).

- **Version probe:** `/opt/Blender/bin/blender --version` prints
  `Blender 5.3.0` with `build hash: 02f0899d78e3`.
- **Positive IK control:** a headless load of the IK-carrying
  fixture `yanagi_rec.blend` (prima-canonical-base of record;
  18 objects) under the canonical argv (`-b -Y
  --factory-startup --offline-mode -noaudio
  --python-exit-code 1`), with depsgraph evaluation forced after
  load, exited 0; the probe counted the fixture's IK constraints
  and printed its OK sentinel. (Counts in the record.)
- **Negative controls:** each former route was executed and
  failed as a missing file (exit 127) — the qualified build's
  former home-directory tree, the staged official tree, and the
  system-package path — and `blender` resolves nowhere on PATH.
  The failure a stale document produces today is a fast, loud
  not-found, never a silent run on an unqualified build.

## Re-qualification

Any change to the build at `/opt/Blender` (rebuild, replacement,
version move) voids this descriptor until the controls above are
re-run against the new build and this file is re-issued with a
bumped version and the new build hash.
