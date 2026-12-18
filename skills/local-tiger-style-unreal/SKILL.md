---
name: local-tiger-style-unreal
description: "Drive Unreal Engine 5.8 in the Owner's Tiger Style: UnrealEditor-Cmd commandlets and -run=pythonscript headless routes on scratch projects only (project Python/startup scripts auto-run, so project content is executable), RunUAT BuildCookRun packaging judged by log and outputs never exit code alone, named deterministic converters with deterministic asset GUIDs, static-only RE rules for studied Unreal games, and the Seahawk broker as the only agent GUI route (observe, ground, act_verified; execute-class default-deny; append-only op log). Use when working with .uproject projects, commandlets, Editor Python, morph targets and facial rigs, Movie Render Queue, or studied Unreal games. See references/TIGER_STYLE_UNREAL.md for the full guide and references/unreal-cli.md and references/unreal-python-api.md for the command and API tables."
metadata:
  evidence:
    strength: independent
    supporting-families: 1
    maturity: provisional
  content_label: sfw
---

# Tiger Style Unreal Engine

> **Prerequisite:** `tiger-style-cpp` (sibling skill) — apply it first
> to every C++ file this skill produces or reviews. Python written
> under this skill follows `tiger-style-python`.
>
> **Terminology:** platform terms follow the estate register at
> `~/workspace/engine-terminology-20261103/TERMINOLOGY.md` (D-655) —
> Unreal's words in Unreal text, crosswalks resolved there.

## Purpose

Automate Unreal Engine the way its installed tooling supports it:
`UnrealEditor-Cmd` commandlets and Editor Python headless for
everything inside a project, `RunUAT` for build/cook/package, and
Seahawk — never raw GUI clicking — when an agent must touch the
Editor GUI. Safety order, always: **Safety > Performance >
Developer Experience.**

Version basis: **Unreal Engine 5.8.0 source build** at `/opt/Unreal`
on primo (`Engine/Build/Build.version`: Major 5, Minor 8, Patch 0 —
**S**). Upstream's latest is **5.8.4** per Azoth's forum citation
(**A/D**); primo does not run it, and no route in this package rests
on a 5.8.4-only behaviour. Every claim carries an evidence mark.
**R** means verified by run on primo on 2026-11-02 (the command is
named at the point of use). **S** means static read of an installed
file on 2026-11-02 (the file is named). **D** means official
documentation as cited by Azoth's drafts — the staged docs tree he
cited no longer exists on primo, so those citations cannot be
re-read there and stay **D**, never **S**. **A** means an Azoth
draft claim kept with attribution. **U** means UNVERIFIED. The full
reasoning is in
[references/TIGER_STYLE_UNREAL.md](references/TIGER_STYLE_UNREAL.md).
Verified tables are in `references/unreal-cli.md` and
`references/unreal-python-api.md`. This file is the operational
core. When it and the full guide disagree, the full guide wins.

Official sources (alphabetical):

- Facial mechanisms: `FACIAL-RIGGING.md` in the engine-tiger-guides
  workdir — settled there; this skill cross-references it and never
  re-derives it.
- Installed engine source: `/opt/Unreal/Engine/` (5.8.0).
- Seahawk surface record: `~/.local/share/seahawk/SURFACE.md` and
  the deployed config `~/.config/seahawk/seahawk.toml` (read-only).

## Workflow

These steps are sequential, so they are not alphabetical.

1. Detect the engine. Never assume `/opt/Unreal` is present or is
   the version a project wants; read
   `/opt/Unreal/Engine/Build/Build.version` and the project's
   `EngineAssociation` first.
2. Classify the job with the CLI census (full guide). If the job is
   GUI-ONLY, route it through Seahawk (agents) or hand it to the
   Owner by name — never script a clicker around it.
3. Treat every project as executable content (see the auto-run
   contract below). Work only on a **scratch copy**: copy the
   `.uproject`, `Config/`, and the `Content/` folders the job
   needs; never open a studied game's project or a real project
   tree in place.
4. Preflight the scratch copy for auto-run content: no
   `Content/Python/init_unreal.py`, no plugin `Content/Python/`
   startup scripts you did not place there. The facial leg's Probe 4
   ran exactly this check before its census run (**R**, cited).
5. Run headless with `UnrealEditor-Cmd <proj> -run=pythonscript
   -script=<file> -nullrhi -unattended -stdout -abslog=<log>`,
   wrapped in an outer wall-clock bound
   (`timeout --kill-after=30s <bound>s`).
6. Judge the run by its log sentinel (`Python script executed
   successfully`, `Success - 0 error(s)`) and its declared output
   files — never by the exit code alone (see Exit-code discipline).
7. Record the run (engine version, project path, argv, log path,
   output SHA-256, sentinel line) in the task report. The record is
   the evidence; a screenshot is not.
8. For GUI work, go through Seahawk only: `gui.observe` →
   `gui.ground` → `gui.act_verified`, with the op log as the record.
   Execute-class downstream tools stay default-deny.

## Operating Rules

Subsections are alphabetical.

### Agent route (Seahawk)

- **Seahawk is the only agent route to the Unreal Editor GUI.**
  It is a born-modern rmcp broker at `~/.local/bin/seahawk`
  fronting UE 5.8's built-in MCP server (downstream
  `http://127.0.0.1:8123/mcp`, timeout 30 s — **S**, deployed
  config). Token auth at the broker; the downstream Epic plugin
  itself has **no auth** (**S**, Seahawk SURFACE.md §2), which is
  why the broker and lab discipline exist.
- **The 8 broker tools** (**S**, strings/SURFACE record):
  `seahawk_status`, `seahawk_surface`, `seahawk_oplog`,
  `seahawk_acquire` (read/operator surfaces), `gui.observe`,
  `gui.ground`, `gui.act_verified` (the GUI ladder), and
  `code.feedback` (read-class diagnostics/lint/format via
  theodolite/periscope). This leg did not acquire anything and did
  not launch the Editor GUI, per its bounds.
- **Execute-class is default-deny via `decide()`.** Downstream,
  Epic's surface measured 830 tools across 52 toolsets, classified
  395 read / 409 write / 26 execute / 0 unclassified (**S**,
  SURFACE.md §3–§5). Anything unclassified is refused until an
  operator classifies it. `execute_tool_script` — one Python call
  reaching every write in the surface — is the centre of the
  threat model and stays denied.
- **Deterministic routes beat GUI work, always.** Preference
  order: `UnrealEditor-Cmd` commandlet → `-run=pythonscript` →
  Seahawk GUI ladder → Owner's hands. GUI is the last resort.

### Auto-run contract (the first-class safety rule)

- **Unreal project content is executable.** `init_unreal.py`,
  Editor startup scripts, and plugin `Content/Python/` scripts
  auto-run when the Editor loads a project (project-level claim
  **A**, corroborated for engine plugins by facial Probe 4 —
  **R**). Opening an untrusted `.uproject` is running untrusted
  code with the user's privileges.
- Consequences, all mandatory: studied games are **static RE
  only** — never opened in the Editor, never cooked, never run.
  Estate projects run headless only from scratch copies that
  passed the step-4 preflight. No exceptions for "just looking".

### Exit-code discipline

- Commandlet and UAT exit codes are **not** a trustworthy verdict
  on their own: Azoth's register leaves both UNVERIFIED per-flag /
  per-code (**D** [A]), and multi-process cook is documented to
  sometimes report success on a failed cook (**D** [A]; the page
  says UE 5.4, whether 5.8 fixed it is **U**).
- This leg's probes (**R**, 2026-11-02, scratch project): a
  successful `-run=pythonscript` run exits 0; a script that raises
  exits non-zero (see `references/unreal-cli.md` for the measured
  values). Even so, the gate is always log sentinel + declared
  outputs + output hashes. Gate cooks run single-process.

### Facial work

Settled in `FACIAL-RIGGING.md` (Unreal Engine section) and
`VERIFY-facial.md`; cited here, never re-derived:

- Morph census: `SkeletalMesh.get_all_morph_target_names`
  returned 63 morph names on each of two skeletal meshes
  (**R**, facial Probe 4); `unreal.MorphTarget` (`UMorphTarget`,
  `Animation/MorphTarget.h:227` — **S**) exists.
- Driving: `USkeletalMeshComponent::SetMorphTarget(FName, float,
  bool)` (**S**, `SkeletalMeshComponent.h:1347`; existence also
  **R** Probe 4 — a live in-game invocation was not probed).
- Animation curves of type `MorphTargetCurve` are matched to morph
  targets **by name** and applied to the component (**S**,
  `AnimCurveTypes.h:32`; `AnimInstanceProxy.cpp:3597-3625`;
  `SkeletalMeshComponent.cpp:3383-3405`).
- FBX import: `UFbxSkeletalMeshImportData.bImportMorphTargets`
  gates morph import (**S**, `FbxSkeletalMeshImportData.h:89-91`).
  Pose assets: `UPoseAsset` blends poses by curve weight (**S**,
  `PoseAsset.h:311-315`). ARKit face channel count is 52 (**S**,
  facial leg).
- Still **U** from the facial leg — do not build on these:
  Control Rig lid constraints and Control Rig → morph driving;
  render-level singularity of the eye; eye-material translucency
  sort order; MetaHuman facial-rig internals (binary DNA
  payloads); the MetaHuman ARKit mapping pose asset; Live Link
  Face app details.

### Determinism and converters

- Conversion between the code form and Unreal's form is specified
  and deterministic per CODE-FIRST: named, versioned converters
  (full guide), golden tests, and deterministic asset GUIDs —
  `.uasset` identity is the asset path plus the package GUID the
  converter pins, never a fresh random GUID per run.
- No doc page guarantees bit-identical simulation across runs or
  machines (**D** [A]); determinism in Unreal is **measured, not
  asserted** — fixed timestep / manual physics substepping are
  configuration inputs to a measurement, not a proof.
- Renders for gates pass `-notexturestreaming` (**D** [A] rule)
  so frames are not time-dependent, and pin the Vulkan ICD on
  primo. Offscreen render behaviour on primo is **U** until a
  render probe runs (this leg ran `-nullrhi` only).

## First Commands (Owner)

```bash
# Version (static, no launch):
cat /opt/Unreal/Engine/Build/Build.version

# Headless Python census route (scratch copy only, after preflight):
timeout --kill-after=30s 600s \
  /opt/Unreal/Engine/Binaries/Linux/UnrealEditor-Cmd \
  <scratch>/<Proj>.uproject -run=pythonscript \
  -script=<script.py> \
  -nullrhi -unattended -stdout -abslog=<scratch>/run.log
# Verify: exit 0 AND log contains "Python script executed successfully".

# Package route (UAT; judge by log + staged outputs, not exit code):
/opt/Unreal/Engine/Build/BatchFiles/RunUAT.sh BuildCookRun \
  -project=<scratch>/<Proj>.uproject -noP4 -platform=Linux \
  -cook -build -stage -pak -archive -archivedirectory=<out>
```

## Review Checklist

- [ ] Engine version read from `/opt/Unreal/Engine/Build/Build.version` and the project's `EngineAssociation` — never assumed.
- [ ] Job classified with the CLI census; GUI-ONLY work routed via Seahawk (`gui.observe` → `gui.ground` → `gui.act_verified`) or handed to the Owner by name.
- [ ] Work ran on a scratch copy only; the step-4 auto-run preflight passed (no unplaced `Content/Python/init_unreal.py` or plugin startup scripts).
- [ ] Studied games treated as static RE only — never opened in the Editor, cooked, or run.
- [ ] Headless runs wrapped in an outer wall-clock bound, with `-abslog` (commandlets) / the UAT log named.
- [ ] Run judged by log sentinel + declared output files (+ output hashes), never by exit code alone; cooks gated single-process.
- [ ] Run record appended: engine version, project path, argv, log path, output SHA-256, sentinel line.
- [ ] Execute-class downstream tools stayed default-deny via `decide()`; nothing unclassified was run.
- [ ] Conversions used the named, versioned converters with deterministic asset GUIDs — no fresh random GUID per run.
- [ ] Facial claims cite `FACIAL-RIGGING.md` / VERIFY-facial evidence; items recorded **U** there were not built on.
- [ ] Platform terms follow the D-655 register (`~/workspace/engine-terminology-20261103/TERMINOLOGY.md`); morph-target terminology resolved there, not improvised.
