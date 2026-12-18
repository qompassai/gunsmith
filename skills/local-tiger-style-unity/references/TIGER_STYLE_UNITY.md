# Tiger Style Unity — full guide

Version basis: **unity CLI 1.0.0-beta.13** (`~/.local/bin/unity`) and
**Unity Editor 6000.6.6f1** (the build target), both on primo.
Editor 7000.0.0a10 is installed alongside; it is a 7.0 alpha, is not
a build target, and no route in this guide targets it. Where a
section rests on a different version, the section says so.

This guide holds the full reasoning; `../SKILL.md` is the
operational core, and this guide wins on disagreement. Command
tables: `unity-cli.md`; API tables: `unity-editor-api.md`; long
census/converter/RE/Owner/UNVERIFIED material: detail files at
the end. Facial mechanisms: `FACIAL-RIGGING.md`
(engine-tiger-guides workdir), cross-referenced, never duplicated.

## Evidence legend

Strongest first; the order carries meaning.

- **R**: run on primo on 2026-11-02, command named at point of
  use. Batchmode **R** via `VERIFY-facial-runs.md` Probe 3 ran
  2026-11-02 on a scratch copy, judged by logs and outputs.
- **S**: static read on 2026-11-02 of an installed file (Editor
  XML API docs, project file, package manifest, live diver tree),
  named at each use.
- **D**: official documentation — (a) text shipped in the
  installed CLI (`unity skill show` / `--help`, 2026-11-02),
  exactly the installed version; (b) Azoth's verbatim 6000.6
  manual / ScriptReference citations. His staged docs tree
  (`~/.local/share/tiger-style/engine-docs/unity/`) no longer
  exists on primo (checked 2026-11-02), so (b) stays **D** [A]
  and never carries a gate alone.
- **A**: Azoth draft claim (`un-guide.md` / `un-depth.md`,
  2026-10-27). Provenance, not evidence: only as strong as the
  **R**/**S**/**D** beside it.
- **U**: UNVERIFIED; never carries load without a probe first.
  All **U** items, with reasons, are in the register in
  `unity-owner-diver-unverified.md`.

**Execution status.** CLI surface exercised by run 2026-11-02
(version, editors, projects, env, license, status, pipeline list,
build targets, exit-code probes, commands manifest). Batchmode
rests on Probe 3 (three invocations, PASS) plus Track B failures
F1–F5 (2026-10-19); no new Editor run was launched by this leg —
good-neighbour rules and existing Probe 3 evidence made a
duplicate heavy run poor value.

## Agent use

Agents drive Unity as a build server would: the `unity` CLI
outside a project, short bounded batchmode runs inside one. No
clicking the Editor; no Seahawk for Unity.

Decision order for any Unity task:

1. Outside a project (versions, Editors, registry, licenses,
   package inspection)? → a `unity` CLI verb.
2. Inside a project and deterministic (census, import, build,
   test, capture)? → `unity build` / `unity test`, or a batchmode
   `-executeMethod` converter on a scratch copy.
3. Needs a *live* Editor's state? → tackle's read-only tools if
   the Editor is tackle-connected; else `unity status` / Pipeline
   verbs if the project carries the package; else the answer is
   "not observable headlessly today" — say so.
4. Arbitrary live-Editor mutation (`unity command` / `eval`)? →
   the Owner's explicit command for that call, scratch project,
   full run record. Otherwise stop.
5. GUI-ONLY per the census? → hand it to the Owner by name, with
   the headless verification that will check the result afterwards.

### Broker and connector reality

Checked on 2026-11-02; present-tense claims are as of then.

- **`custom.unity` connector**: wraps the CLI and batchmode
  pattern — lists projects/Editors, shows live Editor state,
  inspects a `.unitypackage` without importing, runs one named
  Editor method in batchmode (exporting `DISPLAY` /
  `XDG_RUNTIME_DIR`, echoing exit code, printing log tail). It
  deliberately does **not** wrap `command` / `eval`, sign in,
  manage licenses, or download store assets.
- **No Seahawk target.** Seahawk is an rmcp broker for Unreal
  Engine 5.8's built-in MCP server only (IDEA-0097); no Unity
  equivalent exists in the estate and none is proposed here.
- **Pipeline package.** The CLI drives a *running* Editor through
  the project's `com.unity.pipeline` package (`status`,
  `command`, `list`, `recompile`, `unity mcp` stdio). On primo on
  2026-11-02 it reached nothing: `unity status --json` exited 6
  with `STATUS_NO_INSTANCES`, `unity pipeline list --json`
  reported zero instances (**R**), and Strobe Track B carried no
  pipeline package (**S**). Preconditions (**D**, `unity skill
  show`): Unity 6.0+, package installed in the project, Editor in
  `ready` state (compile errors boot Safe Mode, where the package
  never loads), and explicit `--project-path` whenever more than
  one Editor could answer — a sibling checkout answers like your
  own.
- **tackle (IDEA-0003)**, the live game-editor broker MCP, Unity
  backend first: `com.qompass.tackle` 0.1.0, authenticated
  loopback WebSocket, Stage U0 read-only `editor_state` and
  `scene_hierarchy` (**S**, `~/tackle/unity/com.qompass.tackle/package.json`)
  — read-only observation, the analogue of Seahawk's
  `gui.observe`, no `act` surface yet. Azoth's description is
  corroborated by that manifest [A].
- **Unity's in-Editor MCP server is deprecated**; `unity mcp`
  replaces it and CLI tools "drive the Editor directly, without
  MCP in between" (**D** [A]). Never add the deprecated server to
  a declared-server list; `unity mcp` (stdio, fronting Pipeline)
  is Unity's route, tackle is the estate's.

### Capture and verification discipline

1. **Observe** — `unity status` / `pipeline list`, tackle's
   `editor_state` / `scene_hierarchy`, or a batchmode census.
   Read-only and cheap; before any act.
2. **Ground** — exact project path, Editor version, target, and
   method named before acting. An ungrounded act (wrong checkout,
   wrong version, project open in the GUI) is clicking the wrong
   window.
3. **Act verified** — CLI verb or bounded batchmode run;
   verification is sentinel + output census, not exit code or
   screenshot. An unfocused Editor can freeze at frame 1 while
   status reports `playing`, and a screenshot can render that
   frozen frame as if alive (**D**, `unity skill show`): proof of
   play is frame advancement and console state.

The **run record** replaces an op log: CLI and Editor versions,
scratch project path, full argv, log path, each output's SHA-256,
sentinel line, exit code, verdict (PASS / FAIL / SHUTDOWN-CRASH).
A run without a record did not happen.

### Configuration-writing commands are live-tree changes

`unity mcp configure <client>` writes an AI client's MCP config
and `unity skill install <client>` installs the CLI's bundled
skill into a client (both **R**, `--help` 2026-11-02; mutation
consequence **D** [A]). On primo those are live agent
configuration: neither runs outside staging without the Owner's
approval. Same for `unity setup`, `unity projects import`, and
`unity config` writes — read verbs are free, write verbs are
named in the run record before they run.

## Bounds

Named limits; a route needing more names the reason in the run record.

| Constant | Value | Meaning |
|---|---|---|
| `CLI_LIGHT_TIMEOUT_S` | 30 s | Bound for light CLI verbs (version, editors, env, license, projects, status). |
| `CLI_OUTPUT_BYTES_MAX` | 1 MiB | Captured stdout per CLI call; use `--format json` + `--quiet` past it. |
| `EDITOR_RUN_TIMEOUT_S` | 900 s | Outer batchmode bound (facial census used 600 s). |
| `EDITOR_KILL_AFTER_S` | 30 s | Grace between TERM and KILL in the outer `timeout` wrapper. |
| `HEAVY_JOBS_MAX` | 1 | Primo good-neighbour rule: one heavy job at a time; interactive work wins. |
| `LOG_TAIL_LINES` | 200 | Log tail quoted; full log kept by path as evidence. |
| `TEST_RETRIES_MAX` | 0 | Gates never retry failing tests into a pass. |

## CLI census — summary

Full table (every operation class marked **CLI-NATIVE**,
**SCRIPTABLE-HEADLESS**, or **GUI-ONLY**, with route and
evidence): `unity-census-and-converters.md`. Flags:
`unity-cli.md`; APIs: `unity-editor-api.md`.

Unity has the largest GUI-only share in this programme: Avatar
configuration, Build Profile contents, Inspector editing, Prefab
Mode, Timeline / Animator authoring, playtesting, and Asset Store
purchase/download have no terminal route. Builds, tests,
censuses, imports, project/Editor management, and package
inspection are fully scriptable. Unity is a *build and
measurement* target from the terminal and an *authoring* target
only through checked-in code — never simulated clicking.
Installing an Editor, activating/returning a license, and
creating a project are CLI-native Owner acts, never pipeline
side effects (`--allow-install` never passed silently).

## Converters and golden tests — summary

Per the CODE-FIRST doctrine: conversion between the code form and
Unity's form is specified and deterministic — named, versioned
converters, golden tests, and deterministic GUIDs where the
format has them. Unity's format *does* have them: the `.meta`
GUID. Full converter specifications and the golden case list are
in `unity-census-and-converters.md`.

The converter set, each pinning Editor 6000.6.6f1 and CLI
1.0.0-beta.13 (a bump of either re-gates the set):
`unity-asset-census@1`, `unity-build@1`, `unity-fbx-intake@1`,
`unity-meta-audit@1`, `unity-package-census@1`.

**D-505 obligation.** The FBX-intake and asset-census pipelines
are asset pipelines, so the D-505 graphics-enhancement pass
convention applies to them — and its text is not staged anywhere
available to this leg (**U**). The converters record provenance
and hashes so a D-505 pass can be inserted without re-specifying
them; nothing stronger is claimed.

### Determinism

- **`.meta` GUIDs are the pinned IDs.** Format **S**: each
  `.meta` begins `fileFormatVersion: 2` and a `guid:` line of 32
  hex characters (read from Track B assets). Check `.meta` files
  in; never let an import regenerate a GUID for an asset that
  already has one; assign a new asset's GUID once and treat the
  checked-in `.meta` as the record; audit duplicates with
  `unity-meta-audit@1`.
- **Editor scripts sort their collections.** `FindAssets` /
  `GetFiles` order is not guaranteed; sort by GUID or path before
  assigning serialized fields (**D** [A]).
- **No random or time-based values in asset generation**
  (`Random.value`, `Guid.NewGuid`, `DateTime.Now`) (**D** [A]).
  Where randomness is the subject, seed it (`Random.InitState`,
  cited by Azoth, **D** [A]).
- **Importer determinism check.** Azoth cites
  `-consistencyCheck` as the flag "intended to be used to test
  that importer output is deterministic" (**D** [A]). It is the
  named gate for `unity-fbx-intake@1`; this leg did not run it
  (**U** as a run claim).
- **Physics and time.** Fixed-step is the default shape
  (`Time.fixedDeltaTime`, **S**, CoreModule.xml:61487), but the
  interval between fixed updates is not fixed and Maximum Allowed
  Timestep drops simulated time under load (**D** [A]). Gates use
  Script simulation mode, manual `Physics.Simulate(step)` (**S**,
  PhysicsModule.xml:3288, :3799), constant step, deterministic
  spawn order, seeded RNG — and still promise no cross-machine
  bit-identity (floating-point differs by architecture, **D** [A]).
- **Capture timing.** `Time.captureFramerate` decouples capture
  from wall clock (property **S**, CoreModule.xml:61477; the
  `captureDeltaTime` coupling is **D** [A]). Gate captures set
  it; they never trust real time.

Golden suites are half validation, half adversarial; fixtures are
scratch copies and every case is judged by sentinel + outputs.
The facial census cases have run (**R**, Probe 3); the rest are
designed, not run, and are marked as such wherever a report cites
them. Case list: `unity-census-and-converters.md`.

## Facial cross-reference

All facial mechanisms are settled in `FACIAL-RIGGING.md` (evidence:
`VERIFY-facial.md`, `VERIFY-facial-runs.md`); this guide does not
re-derive them. Unity facts it depends on: AR Foundation 6.6.2
(`ARFace`, `ARFaceManager`, `XRFaceBlendShape`) and 2D Animation
16.0.1 ship as installable packages in the Editor distribution;
neither was in the Strobe manifest on 2026-11-02 (**S**).
Blendshape weights are 0–100 and `SetBlendShapeWeight`
round-tripped 0 / 50 / 100 (**R**, Probe 3).
`HumanBodyBones.LeftEye` = 21, `RightEye` = 22, `Jaw` = 23 (**R**;
enum **S**, AnimationModule.xml:5389-5424). `LookAtConstraint`
(**S**, AnimationModule.xml:2339-2343), `RotationConstraint`
(**S**), and Animator `SetLookAtWeight` with `eyesWeight` (**S**)
exist. `Mesh.AddBlendShapeFrame` / `Mesh.GetBlendShapeName` are
run-verified (**R**; signatures **S**, CoreModule.xml:26549,
:26743). `ModelImporter.importBlendShapes` /
`importBlendShapeNormals` / `importBlendShapeDeformPercent`
exist (**S**, UnityEditor.CoreModule.xml:36368-36383); blendshape
normals need FBX smoothing groups [A].
`SpriteRenderer.maskInteraction` with `SpriteMaskInteraction`
{None, VisibleInsideMask, VisibleOutsideMask} is the 2D aperture
mechanism (**S**); one `SpriteRenderer` draws exactly one sprite
at a time (**S**) — the single-slot basis for hard swaps to
painted extremes.

The Prima avatar rig v2 takes are **not** Owner-approved (the
approval signal was an accidental tap, corrected 2026-11-02; the
Owner's verdict stands as "still wrong"). Nothing in this guide
cites or uses them as a reference.

## RE alignment — summary

Full treatment, including what Torogao adopts item by item, is in
`unity-re-alignment.md`. Sources: `sources/TOROGAO-UNIFIED-ENGINE-MAP.md`
and `sources/PHASE1-REPORT.md` in the engine-tiger-guides workdir.
Torogao is the singular build engine (D-457); Unity is a study
target and a build/measurement tool for estate projects that
still live in Unity (Strobe Track B), never a Torogao dependency.

Rules for every Unity study:

- **Static RE only; nothing executed.** Studied games are never
  run. Census tooling reads files; it does not load the game.
- **Provenance at birth.** Every study record carries origin,
  `content_label`, and evidence from birth (lane law). Unity
  pilots in Phase 1 are NTRanch-lane material.
- **Spec-level translation only.** fathom census → STUDY.md
  (measured facts) → BUILD-BRIEF (spec) → authored Torogao
  records → `project_validate` → `game_simulate` evidence. No
  importer reads a source game's scripts, dialogue, or assets
  into a Torogao project (unified map §4) — for either Unity
  class. A future importer proposal needs a new ruling, not a
  converter.
- **Unmeasured stays unmeasured.** A dynamic the census cannot
  reach is recorded as unmeasured, permanently, until a route
  measures it. It is never reconstructed from feel.

Two classes: **Mono** (pilot RJ318915) — Full: `monodis` census
over `Assembly-CSharp.dll` gives the entire state model in
minutes. **IL2CPP** (pilot Hypnosis Master) — Partial: a
hand-built `global-metadata.dat` v29 parser censused 12,261
types, but content/logic ship in 3,804 encrypted hot-update
bundles, statically unreachable — a recorded negative. Parity is
two-tier (D-470): structural from type/field measurement,
behavioural only after a dynamic-evidence route; no behavioural
claims from metadata alone.

## Tiger Style treatment

Safety > performance > developer experience.

- **Assets are untrusted input.** Inspect before import (`unity
  assets inspect`), import only into a scratch copy, census after.
  Studied-game material is never imported (RE boundary).
- **Bounded work.** Outer wall-clock bound, named outputs, and a
  log for every Editor run; timeout and capture cap for every CLI
  call. An unbounded run is the known diver failure mode: as read
  on 2026-11-02, `lua/games/shared/output.lua` had no wall-clock
  timeout and decided success by exit code alone (detail file);
  the fix is Pax's lane.
- **Deterministic converters.** Named, versioned, golden-tested,
  GUID-pinned; a conversion that cannot state its converter
  version has not happened yet.
- **Explicit contracts.** A batchmode method validates inputs,
  writes declared outputs, logs `OK <name>` last, exits explicitly
  (contract in `SKILL.md`). Builds name target/profile, tests
  name platform/mode; "last used configuration" is a banned
  hidden default (**D** [A]: an unspecified target loads it).
- **No hidden behaviour.** No `--allow-install` side effects,
  registry reliance, `-password` on argv, configuration-writing
  verbs outside staging, deprecated in-Editor MCP server, or test
  retries masking flakes (estate `--retries` default 0; raw
  `-retry` banned in gates, `-repeat` hunts flakes, **D** [A]).
- **No surface shaders; URP for new content** (Owner ruling
  2026-10-19; Platform floor in `SKILL.md`). A cel look needs a
  custom shader on either pipeline; building on the deprecated
  pipeline builds it twice.
- **Play-mode state is explicit.** Statics reset on subsystem
  registration or asserted fresh (**D** [A] mechanism, estate
  rule); domain-reload behaviour is a readable project setting,
  never an assumption.
- **Secrets stay off argv.** `unity auth` interactively; Android
  signing through the Owner (CLI help warns argv leaks into
  history and CI logs, **R**).
- **Shutdown crashes are a named outcome.** SHUTDOWN-CRASH is
  recorded with its evidence and counted separately — never
  reclassified as success, never as work failure (that sends the
  next run debugging the wrong thing).

## USE — the Owner

You almost never need to open Unity to check on it: the CLI tells
you which Editors exist, whether a project is healthy, and what a
build or census produced; batchmode runs the Editor windowless
and writes a log. A *project* is a folder whose
`ProjectSettings/ProjectVersion.txt` names its Editor version;
the CLI launches the matching Editor; `-executeMethod` calls one
static C# method and stops; `-logFile` decides where evidence
goes. Trap: an Editor that did its work can still crash shutting
down — judge by log and outputs first, exit code second.

First commands in order, each with its check (CLI/Editors, verify
build-target Editor, registry + running instances, facial census
on a scratch copy, headless build, tests):
`unity-owner-diver-unverified.md`.

## UNVERIFIED — summary

Each item is marked **U** at its point of use; reasons are in the
register in `unity-owner-diver-unverified.md`. The items:
`-consistencyCheck` as a run; Azoth U-1…U-7 (lost with his
draft, recorded as such, not silently dropped); batchmode
rendering reliability on primo (Arch, pinned NVIDIA ICD); the
D-505 graphics-enhancement pass convention; the raw Editor
exit-code table; Pipeline package presence in a "tackle project"
(Azoth U-10) beyond the Track B negative; Pipeline localhost
HTTP authentication (Azoth U-9) — until settled, lab-only,
scratch projects, no long-lived pipeline; the SHUTDOWN-CRASH →
CLI exit-code mapping (Azoth U-8); `unity doctor` / `unity
changelog` timing and output shape; Unity 6000.6.7f1's release
date and "latest supported" status; unity CLI beta.14's
changelog claims (primo runs beta.13; the self-update check
reported beta.15 as latest, **R**).

## Detail Files

- `unity-census-and-converters.md` — full CLI census table, five
  converter specifications, golden case list. Open when
  classifying an operation, specifying a converter, or citing a
  golden case, with `muse.read`.
- `unity-re-alignment.md` — full RE alignment: rules, Mono/IL2CPP
  classes and pilots, Torogao adoptions with parity gates, and
  what it does not take. Open when studying a Unity game, with
  `muse.read`.
- `unity-owner-diver-unverified.md` — Owner's first commands with
  checks, diver wiring as read 2026-11-02, full UNVERIFIED
  register. Open for the walkthrough, a diver fix, or a **U**
  reason, with `muse.read`.
- `unity-cli.md` — CLI/Editor command tables, options, exit
  codes. Open for exact argv, with `muse.read`.
- `unity-editor-api.md` — Editor/runtime API tables with
  file:line evidence. Open for exact signatures, with `muse.read`.
