---
name: local-tiger-style-blender
description: "Drive Blender from the CLI and bpy in the Owner's Tiger Style: headless census, conversion, renders and rigging gates with explicit contracts, the two-build rule (Arch build segfaults on IK/Rigify; official build pinned for rigging), autoexec discipline (-Y always, -y never), named deterministic converters, static-only RE rules, and the FACIAL-RIGGING cross-reference for facial work. Use when working with .blend or GLB files, Blender scripts, rigs, shape keys, studied-game 3D assets, the custom.blender connector, or the diver games/blender module. See references/TIGER_STYLE_BLENDER.md for the full guide and references/blender-cli.md and references/bpy-scripting-api.md for the flag and API tables."
metadata:
  evidence:
    strength: independent
    supporting-families: 5
    maturity: corroborated
  content_label: sfw
license: Apache-2.0
compatibility: >
  Requires a pinned-by-path Blender build (official 5.3.0 pin for rigging-class work; see Binary choice for the current census) driven headless from the CLI and bpy scripts; usable by any coding agent that can invoke the binary under the canonical argv in this skill.
allowed-tools: Read Edit Bash
---

# Tiger Style Blender

> **Prerequisite:** `local-tiger-style-python` (sibling skill at
> `../local-tiger-style-python/SKILL.md`) — apply it first to every Python
> script this skill produces or reviews, including generated bpy
> scripts.
>
> **Terminology:** platform terms follow the estate register at
> `~/workspace/engine-terminology-20261103/TERMINOLOGY.md` (D-655) —
> Blender's words in Blender text, crosswalks resolved there.

## Purpose

Automate Blender the way the estate works: no window, a script, a
record. Use the connector for census and single frames, and bpy
scripts under the canonical argv for everything else. Safety order,
always: **Safety > Performance > Developer Experience.**

Version basis: **Blender 5.3.0** — the estate full build at
`/opt/Blender` (source @ v5.3.0, commit `02f0899d78e3`), pinned
by absolute path. The qualified build, its build hash, and the
IK rule live in one place: `references/TOOLCHAIN-DESCRIPTOR.md`
(blender-toolchain/1, qualified 2026-12-16 under AN1); this
paragraph is the summary and the descriptor governs. History of
the pin: the official build of the same commit was adopted
2026-11-11 (D-1315) after the Vivienne textured-GLB gate passed
every item against 5.2.3 (census, shape keys incl. blink,
texture binding, pose drives, EEVEE render equivalence — gate
report: `~/workspace/blender53-gate-20261111/GATE-REPORT.md`).
The staged official tree was verified gone from primo on
2026-12-10, and the estate full build — first built and
load-tested IK-clean on both Yanagi files under the 2026-11-26
full-build record (see Binary choice) — became the pin. It moved to
`/opt/Blender` on 2026-12-15 (Owner ruling) and its former
home-directory tree was removed. There is currently **no**
`blender` on PATH in a non-interactive primo shell and no
system-package Blender (`pacman -Q blender` returns nothing),
so the Arch build is **not** a currently installed rollback,
and no 5.2.3 rollback tree remains staged (the 2026-12-01
census's open **U** on that point is resolved: removed).
5.3.0's embedded Python version was not recorded by the
adoption gate — **U**. Every claim carries an evidence mark. **R** means
verified by run on primo (2026-11-02 leg; the adoption gate's runs
are **R** dated 2026-11-11 where cited). **S** means static read of an
installed file (2026-11-02). **H** means the binary's `--help` text
captured 2026-11-02. **A** means an Azoth draft claim, attributed and
not re-verified. **U** means UNVERIFIED. The full reasoning is in
[references/TIGER_STYLE_BLENDER.md](references/TIGER_STYLE_BLENDER.md);
the verified tables are in `references/blender-cli.md` and
`references/bpy-scripting-api.md`. This file is the operational core.
When it and the full guide disagree, the full guide wins. Estate
stills practice (the NS02 template, the pass contract, the
NS40-ResolveFirst variant, the framing gate) lives in
`references/STILLS-LANE.md`. The render-lane verdict checklist
(NS35 series, D-1071) lives in
`references/CHECKLIST-RENDER-LANE.md`.

Official sources (alphabetical):

- Blender download + checksums: <https://www.blender.org/download/>
- Blender manual (5.3): <https://docs.blender.org/manual/en/5.3/>
- Command-line arguments: <https://docs.blender.org/manual/en/5.3/advanced/command_line/arguments.html>
- Python API (5.3): <https://docs.blender.org/api/5.3/>
- Rigify (manual add-ons chapter): <https://docs.blender.org/manual/en/5.3/addons/rigify/index.html>

(Doc links are **D**-class orientation only; every load-bearing claim
in this package rests on **R**/**S**/**H** evidence from the installed
tool, because Azoth's staged doc bundle no longer exists on primo.)

## Workflow

These steps are sequential, so they are not alphabetical.

1. Detect the binary and probe it (`--version`, bounded). Decide the
   build by job class (Operating Rules → Binary choice) and record
   which build ran.
2. Classify the job with the CLI census (full guide). GUI-ONLY work
   goes to the Owner by name; agents never click through it.
3. Prefer the connector's routes (census, image extraction, one
   frame) when they cover the job. Reach for a bpy script when they
   do not.
4. Run everything headless under the canonical argv, on a scratch
   copy of any input, with outputs in a scratch directory.
5. Check the exit contract: exit 0 **and** the `OK <name>` sentinel
   **and** every expected output present (plus golden comparison
   where one exists).
6. For facial work, read `references/FACIAL-RIGGING.md` (Leg 0,
   restored into this package 2026-12-01 — see the provenance
   note at its head) first — its Blender section is the mechanism
   reference; do not re-derive it.
7. Append the run record (full guide → Agent use) to the task report.

## Operating Rules

Subsections are alphabetical.

### Agent route

- **Connector first.** `custom.blender` covers GLB/.blend census,
  embedded-image extraction, and single-frame renders. It reads and
  renders only; conversion scripts live with the task until they
  graduate.
- **No socket bridges.** Neither the official Blender Lab MCP
  (IDEA-0084: a consumed upstream in lumen's orbit, never an estate
  server, never merged into `custom.blender`) nor the installed
  third-party `mcp-for-blender` package is an agent route: both are
  unauthenticated localhost sockets that execute received code
  (pattern **S** for the installed package; **A** for the Lab add-on
  read). Owner-supervised GUI lab use on a throwaway file is the
  Owner's call.
- **No Seahawk for Blender.** Seahawk fronts Unreal only; tackle
  (IDEA-0003) targets Unity, then Godot.

### Binary choice

- **Rigging-class work runs on the qualified build, pinned by
  path:** `/opt/Blender/bin/blender` (blender-toolchain/1;
  `references/TOOLCHAIN-DESCRIPTOR.md`) — IK evaluation, Rigify
  generation, and anything whose gate evaluates constraints. The
  Arch build segfaults (exit 139) on both, verified **R**; the
  official 5.2.3 build passes both (Rigify: rig `rig`, 706 bones,
  160 `DEF-`). IK evidence on 5.3.0: IK-carrying blends open
  cleanly under non-distribution 5.3 builds (TOOLS.md, proven
  2026-11-24, RefScene Yanagi), and the estate full build
  re-proved clean IK load + depsgraph evaluation on both Yanagi
  files (IKCOUNT 4, exit 0; the 2026-11-26 full-build record).
  The AN1 qualification (2026-12-16) re-proved the IK load on
  the qualified build at its `/opt/Blender` home (brokered
  controls; evidence in the descriptor). The earlier **U**
  scoped to the staged official 5.3.0 build is moot — that build
  no longer exists. Rigify generation on any 5.3.0 build remains
  **U**. The rule — rigging-class work on the qualified binary,
  pinned by path — is unchanged.
- **Census, glTF export, and Workbench renders are verified on both
  5.2.3 builds** (**R**, 2026-11-02). On 5.3.0 the gate verified
  census, shape keys, texture binding, pose drives, and EEVEE
  renders (**R**, 2026-11-11); glTF export and Workbench renders on
  5.3.0 are **U**. Anything else is verified per build before a gate
  trusts it.
- **Record the build in every run record** (path + `--version` build
  branch line). A version string alone does not identify the tool:
  the two 5.2.3 builds shared version and commit yet differed in
  crash behaviour, embedded Python (3.14.8 vs 3.13.13), and `.blend`
  bytes (**R**, 2026-11-02) — and primo's current census
  (AN1, 2026-12-16) is: one build — the estate full build at
  `/opt/Blender`; no Arch build and no staged official tree are
  currently installed.
- The official tarballs were staged, not installed (both trees
  since removed — see Version basis); replacing the system
  package is the Owner's call. The pinned 5.3.0 tarball was
  SHA-256-verified against the published `blender-5.3.0.sha256` list
  at staging (**R**, 2026-11-11 gate); the 5.2.3 tarball likewise
  matched its staged list (**R**, 2026-11-02).

### CLI invocation contract

- **Absolute paths only.** Reject any path beginning with `-`: an
  unrecognised `--argument` is treated as a file to load (**R**), so
  a leading-dash path is argument confusion, not a filename.
- **Always an argv array**, never an interpolated shell string.
- **Canonical argv** (order carries meaning): `timeout
  --kill-after=10s <N>s <BIN> -b -Y --factory-startup --offline-mode
  -noaudio -t <k> --python-exit-code 1 --log-file <abs> [file.blend]
  -P <script> -- <args>`. Render variant: `-E`/`-F`/`-o` after the
  file, `-f`/`-a` last — a render action executes the moment it is
  parsed, with whatever settings precede it (**R**: `-f` before `-o`
  silently rendered to the default path, exit 0).
- **Exit-code contract:** without `--python-exit-code`, a Python
  exception exits **0** (**R**). Failure is any of: non-zero exit,
  124 (timeout), 139 (segfault), a missing `OK <name>` sentinel, or a
  missing expected output.
- **Banned flags:** `-y`/`--enable-autoexec`, `--python-text`,
  `--python-use-system-env`, `--python-use-user-env`, `--online-mode`,
  `--addons` for Rigify (broken on both builds, **R** — use
  `addon_utils` inside the script), `--register`/`--unregister`.
- **Bound every run:** explicit timeout, pinned `-t`, captured
  stdout/stderr with caps (full guide → Bounds).

### Facial cross-reference

- Shape keys, blink construction, the Rigify eye/lid mechanism, gaze,
  and the ARKit-52 mapping live in `references/FACIAL-RIGGING.md`
  — cite it, never restate it. Its Blender findings are
  **S**/**R** (Leg 0 + verification finish).
- This package adds: Damped Track evaluates clean on both builds
  (**R**); the surface-clamp guarantee is at the bone layer only —
  mesh weights and shape keys layered on top are tuning.

### Python (bpy) contract

1. `import faulthandler; faulthandler.enable()` first. Progress lines
   that matter use `flush=True` (buffered stdout dies with a
   segfault).
2. Hold names, not RNA references; re-resolve after any operator or
   mode switch. Edit bones exist only in Edit Mode.
3. Prefer `bpy.data`/`bmesh` over `bpy.ops`; where an operator is the
   route (import/export, Rigify), set the active object explicitly
   and check the return set.
4. No background threads; no `bpy.app.timers` logic headless (a timer
   did not fire during a script sleep, **R**). One process per job,
   bounded by the runner.
5. Success is one `OK <name>` line; failure is an exception (the argv
   contract makes it a real exit code).
6. Add-ons are enabled with `addon_utils.enable(name,
   default_set=True, persistent=False)` inside the script — never
   `--addons`.

### RE boundary

- A `.blend` is executable content. Studied files: scratch copies
  only, `-Y` always, census before any other contact, never the GUI,
  never `-y`. (Probe-verified mechanism: a registered text block in a
  scratch file executed only under `-y`; plain CLI load and `-Y`
  both refused it, **R**.)
- Blender is not a game runtime and not a Torogao build target; what
  Torogao takes from Blender arrives through lumen as GLB-first
  records referenced by id (full guide → RE alignment).
- D-505's graphics-enhancement pass is an obligation at the asset
  pipelines; its text is not staged anywhere this programme can read
  — **U**, recorded, not invented.

## Canonical shapes

```bash
# Census / script run (any build the class is verified on)
timeout --kill-after=10s 120s <BIN> -b -Y --factory-startup \
  --offline-mode -noaudio -t 2 --python-exit-code 1 \
  --log-file /abs/scratch/run.log \
  -P /abs/scripts/census.py -- /abs/copy/scene.blend

# Rigging gate (qualified build only — blender-toolchain/1)
timeout --kill-after=10s 300s \
  /opt/Blender/bin/blender \
  -b -Y --factory-startup --offline-mode -noaudio -t 4 \
  --python-exit-code 1 -P /abs/scripts/rig_gate.py -- /abs/copy/char.blend

# Single frame (settings before the render action)
timeout --kill-after=10s 300s <BIN> -b -Y --factory-startup \
  --offline-mode -noaudio /abs/copy/scene.blend \
  -E BLENDER_WORKBENCH -o /abs/scratch/out_ -f 1
```

## Review checklist

- [ ] Binary named by path, and the build is the verified one for
      the job class (the qualified build for rigging).
- [ ] Canonical argv: `-b -Y --factory-startup --offline-mode
      -noaudio`, `--python-exit-code 1`, timeout, pinned `-t`.
- [ ] No banned flag (`-y`, `--python-text`, `--online-mode`,
      `--python-use-*-env`, `--addons` for Rigify).
- [ ] Inputs are scratch copies; outputs land in scratch; studied
      originals untouched.
- [ ] Exit 0 **and** sentinel **and** outputs present; 139/124
      treated as failures with the crash file cited.
- [ ] Script: faulthandler first, names not RNA refs, no threads or
      timers, `OK` on success.
- [ ] Facial work cites `references/FACIAL-RIGGING.md` instead of restating it.
- [ ] Run record appended (binary, script hash, argv, input/output
      hashes, exit code).
