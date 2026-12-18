---
name: local-tiger-style-unity
description: "Drive Unity from the CLI and Editor batchmode in the Owner's Tiger Style: the unity CLI (1.0.0-beta.13) and Editor 6000.6.6f1 routes with explicit contracts, the batchmode shutdown-crash discipline (judge by logs and outputs, never exit code alone), named deterministic converters with deterministic .meta GUIDs, URP-only content, static-only RE rules for Unity Mono and IL2CPP games, and honest broker reality (tackle IDEA-0003 and the custom.unity connector; no Seahawk for Unity). Use when working with Unity projects, .unitypackage files, batchmode builds or tests, Editor C# scripts, blendshapes and facial rigs, or studied Unity games. See references/TIGER_STYLE_UNITY.md for the full guide and references/unity-cli.md and references/unity-editor-api.md for the command and API tables."
metadata:
  evidence:
    strength: independent
    supporting-families: 1
    maturity: provisional
  content_label: sfw
---

# Tiger Style Unity

> **Prerequisite:** `tiger-style-csharp` (sibling skill) — apply it
> first to every C# file this skill produces or reviews, including
> `-executeMethod` entry points and Editor scripts.
>
> **Terminology:** platform terms follow the estate register at
> `~/workspace/engine-terminology-20261103/TERMINOLOGY.md` (D-655) —
> Unity's words in Unity text, crosswalks resolved there.

## Purpose

Automate Unity the way its installed tooling supports it: the `unity`
CLI for project, Editor, build, and test management, and Editor
batchmode for everything inside a project. Clicking the Editor is the
last resort, never the pipeline. Safety order, always: **Safety >
Performance > Developer Experience.**

Version basis: **unity CLI 1.0.0-beta.13** (`~/.local/bin/unity`,
run-verified 2026-11-02) and **Unity Editor 6000.6.6f1** (the build
target; installed and verified). Editor **7000.0.0a10** is also
installed; it is a 7.0 alpha and is **not** a build target — never
route work to it. Every claim carries an evidence mark. **R** means
verified by run on primo on 2026-11-02 (the command is named at the
point of use). **S** means static read of an installed file on
2026-11-02 (the file is named). **D** means official documentation —
for Unity this is usually Azoth's verbatim citation of the 6000.6
offline manual or the CLI text the installed CLI itself ships
(`unity skill show`); the staged offline-docs tree Azoth cited no
longer exists on primo, so those citations cannot be re-read there
and stay **D**, never **S**. **A** means an Azoth draft claim kept
with attribution. **U** means UNVERIFIED. The full reasoning is in
[references/TIGER_STYLE_UNITY.md](references/TIGER_STYLE_UNITY.md).
The verified tables are in `references/unity-cli.md` and
`references/unity-editor-api.md`. This file is the operational core.
When it and the full guide disagree, the full guide wins.

Official sources (alphabetical):

- CLI reference and exit codes: the installed CLI itself —
  `unity --help`, `unity <command> --help`, `unity commands --json`,
  and `unity skill show` (all beta.13, read on primo).
- Editor scripting API: the installed Editor's XML docs under
  `~/Unity/Hub/Editor/6000.6.6f1/Editor/Data/Managed/UnityEngine/`.
- Facial mechanisms: `FACIAL-RIGGING.md` in the engine-tiger-guides
  workdir — settled there; this skill cross-references it and never
  re-derives it.

## Workflow

These steps are sequential, so they are not alphabetical.

1. Detect the CLI and the Editors. Never assume either is installed,
   on PATH, or the right version (see Binary detection below).
2. Classify the job with the CLI census (full guide). If the job is
   GUI-ONLY, hand it to the Owner by name. Unity has the largest
   GUI-only share of the five engines in this programme — expect
   this branch to fire often.
3. Prefer the `unity` CLI when it covers the job (`build`, `test`,
   `projects`, `editors`, `assets inspect`). Reach for raw Editor
   batchmode (`-executeMethod`) only when the job lives inside the
   project (censuses, imports, captures).
4. Run batchmode only against a **scratch copy** of a project, never
   against a project the GUI or tackle has open, and never against a
   real project tree you cannot afford to lose. Copy `Assets/`,
   `Packages/`, and `ProjectSettings/`; exclude `Library/` and let
   it regenerate.
5. Wrap every Editor run in an outer wall-clock bound, pass
   `-logFile <path>`, and judge the run by its log sentinel and its
   declared output files — never by the exit code alone (the
   shutdown-crash discipline, below).
6. Pin the GPU on primo (`VK_ICD_FILENAMES` to the NVIDIA ICD) for
   any run that renders; a `-nographics` run cannot render at all.
7. Record the run (CLI/Editor version, project path, argv, log path,
   output SHA-256, sentinel line) in the task report. The record is
   the evidence; a screenshot is not.
8. Never run `unity mcp configure` or `unity skill install` outside
   staging: both write AI-client configuration files, which are
   live-tree changes and need the Owner's approval.

## Operating Rules

Subsections are alphabetical.

### Agent route

- **Deterministic routes beat GUI clicking, always.** The order of
  preference is: `unity` CLI verb → Editor batchmode
  `-executeMethod` → tackle (live Editor, read-only today) → Owner's
  hands in the GUI.
- **No Seahawk for Unity.** Seahawk fronts Unreal Engine 5.8's
  built-in MCP server and nothing else. Its `gui.observe` /
  `gui.ground` / `gui.act_verified` tools have no Unity target.
- **`unity command` / `eval` execute arbitrary code in a connected
  Editor.** The `custom.unity` connector deliberately does not wrap
  them. They run only on the Owner's explicit command for that call,
  against a scratch project, with the same run record as batchmode.
- **The Pipeline localhost surface is lab-only until its auth is
  verified.** Whether the Pipeline package's local HTTP API requires
  a per-session token is **U**. Treat it the way the estate treats
  any unauthenticated localhost bridge: no long-lived pipeline on
  primo, scratch projects only.

### Batchmode contract

- **Always pass `-logFile <path>`.** Without it the log goes to the
  global Editor log and a failed run can leave no usable evidence.
  With `-nographics`, Azoth's manual citation says output logs are
  turned off in that mode (**D** [A]) — another reason `-logFile`
  is not optional.
- **Always set an outer wall-clock bound** larger than any
  `-quitTimeout` in play. Azoth cites a documented default quit
  timeout of 300 s and warns `-quit` can hang (**D** [A]). Diver's
  shared runner has no wall-clock timeout at all (**S**, see the
  full guide's Diver wiring) — until that is fixed in Pax's lane,
  every caller wraps the run itself (e.g.
  `timeout --kill-after=30s <bound>s`).
- **Batchmode fails fast and single-instance.** Azoth cites: batch
  mode exits with return code 1 on failure, and a project open in
  the GUI cannot be opened in batch mode (**D** [A]). Probe for the
  lock before launching: a second Editor on the same project, or a
  stale `Temp/UnityLockfile` from a crashed run, blocks the run —
  the lockfile behaviour is estate-measured (Track B failure F4),
  not documented (**U** as a documented claim).
- **Judge by logs and outputs, never exit code alone.** An Editor
  that finished its work can still crash or hang in its shutdown
  path (estate-measured, Track B F3; the facial census ran three
  batchmode invocations judged exactly this way, **R**
  VERIFY-facial-runs.md Probe 3). Success = the log sentinel is
  present **and** every declared output exists and passes its
  content check. A non-zero exit with both present is a
  SHUTDOWN-CRASH, recorded as such — not a success, not a work
  failure. Whether a shutdown crash maps to any particular `unity`
  CLI exit code is **U**: CLI exit codes and Editor exit codes are
  two different surfaces and are never conflated in this skill.
- **Session environment is part of the contract on primo.** Without
  the desktop session variables (`DISPLAY`, `XDG_RUNTIME_DIR`) the
  Editor exits 1 with no error line (estate-measured, F4; the
  `custom.unity` connector's run-method helper exports both). Set
  them explicitly in every invocation; do not rely on inheritance.
- **The executeMethod failure contract.** Azoth cites: a method
  signals failure either by throwing (Editor exits 1) or by calling
  `EditorApplication.Exit` with a non-zero code (**D** [A];
  `EditorApplication.Exit(int)` itself is **S**,
  UnityEditor.CoreModule.xml:14407). Every estate executeMethod
  therefore: validates its inputs first, writes its outputs, logs
  an `OK <name>` sentinel last, and exits explicitly. A missing
  sentinel is a failure even when the exit code is 0.

### Binary detection and probing

- **CLI:** `~/.local/bin/unity`. Probe with an argv array:
  `{ bin, 'version', '--json' }`. Run-verified 2026-11-02: version
  `1.0.0-beta.13`, channel `beta`, runtime `.NET 10.0.12` (**R**).
  `unity self-update --check --format json` reports the latest as
  `1.0.0-beta.15` (**R**) — primo stays on beta.13; updating is an
  install and is not done from a guide or a pipeline.
- **Editors:** `unity editors list -i --json` lists **installed**
  Editors only. Run-verified 2026-11-02: exactly two —
  `6000.6.6f1` (modules include Windows; `upgradeTo: 6000.6.7f1`)
  and `7000.0.0a10` (no Windows module) (**R**). The unfiltered
  `unity editors list` mixes in available-but-not-installed
  releases (6000.6.7f1, 7000.0.0a12, and others appeared with no
  `location`) — never read it as an installed census.
- **Editor binary:** `~/Unity/Hub/Editor/6000.6.6f1/Editor/Unity`,
  verified structurally by `unity editors verify 6000.6.6f1`
  (`ok: true`, **R**) and exercised by the facial census runs
  (**R**, VERIFY-facial-runs.md Probe 3).
- **Project version wins.** Every route reads the Editor version
  from the project's `ProjectSettings/ProjectVersion.txt`
  (`m_EditorVersion: 6000.6.6f1` in the Strobe Track B project,
  **S**) unless the Owner names an override. A project pinned to
  an uninstalled version stops the run; `--allow-install` is never
  passed silently, because installing is out of bounds.

### CLI invocation contract

- **Always `--format json` (or `--json`) for machine consumption**,
  and branch on the envelope's `success` field and
  `errors[0].code`, never on `data` and never on stderr (the
  installed CLI's own guidance, **D** via `unity skill show`).
  Failures still write a complete JSON document to stdout.
- **Always `--non-interactive` in pipelines**, and `--no-banner`
  when output is captured. Long human listings page through a
  pager on a TTY; machine formats do not (**D**, `unity skill
  show`).
- **Exit codes are the CLI's, verified against beta.13.** The full
  table is in `references/unity-cli.md`. The load-bearing rows:
  `0` success; `2` bad arguments (run-verified: an unknown command
  exits 2 with `INVALID_COMMAND_ARGS`, **R**); `3` authentication
  failure; `6` command-specific failure (run-verified: `unity
  status` with no Pipeline instance exits 6, **R**); `8` is
  `unity test` only — tests ran and at least one failed, and it is
  the one code a gate must never retry as infrastructure.
- **Secrets never go on argv.** Azoth notes the manual's own
  examples put `-password` on the command line (**D** [A]); argv
  is visible in `/proc` and in shell history. The CLI makes the
  same warning about Android keystore passwords in `unity build
  --help` (**R**, help text read 2026-11-02). Use `unity auth`
  interactively, or do not run the operation.
- **Bound every CLI call.** Light verbs (`version`, `editors`,
  `env`, `license`, `projects list`) answer in seconds; give them
  a 30 s bound. `build` and `test` spawn the Editor and inherit
  the batchmode bounds instead. One probe batch in this leg
  (containing `unity doctor --json`) did not finish inside its
  batch window — treat `doctor` and `changelog` as
  slow/network-touching until probed alone (**U** timing).

### Converters and golden tests

- **Compare decoded content, not file bytes, and never trust a
  build's exit code.** A build or import is verified by censusing
  what it produced (asset census, output hash, log sentinel).
- **Deterministic `.meta` GUIDs are the identity system.** Every
  asset has a sibling `.meta` carrying a 32-hex `guid:` (format
  **S**, read from the Track B project). Rules: `.meta` files are
  checked in beside their assets; a converter never regenerates a
  GUID for an existing asset; a new asset's GUID is assigned once,
  deterministically from its checked-in `.meta`, never from
  `Guid.NewGuid()` at build time (Azoth's determinism citations
  ban exactly that in Editor scripts, **D** [A]); duplicate-GUID
  and missing-`.meta` findings fail the meta audit.
- **Every conversion is a named, versioned converter.** The set is
  `unity-asset-census@1`, `unity-build@1`, `unity-fbx-intake@1`,
  `unity-meta-audit@1`, and `unity-package-census@1` (full guide →
  Converters). Bump the version whenever the argv, the
  normalization, or the pinned Editor/CLI version changes.
- **Golden suites are half validation, half adversarial.** The
  case list is in the full guide. Fixtures are scratch copies of a
  real project shape, never a real project.
- **Sort everything an Editor script collects.** Azoth cites the
  manual: `AssetDatabase.FindAssets` and `Directory.GetFiles` do
  not guarantee sorted results, and deterministic output requires
  sorting by GUID or path (**D** [A]; `FindAssets` itself is
  **S**, UnityEditor.CoreModule.xml:3509). The facial census
  script sorts by path for exactly this reason.

### Facial work

Facial mechanisms are settled in `FACIAL-RIGGING.md`; this skill
only routes to them. In brief, with its evidence: blendshape
weights are **0–100** (**R**, Probe 3); `Mesh.GetBlendShapeName`
and `Mesh.AddBlendShapeFrame` are run-verified (**R**, Probe 3);
`HumanBodyBones.LeftEye` = 21, `RightEye` = 22, `Jaw` = 23 (**R**,
Probe 3); `LookAtConstraint` exists (**S**); `SpriteRenderer.
maskInteraction` and the `SpriteMask` sorting-range model are the
2D aperture mechanism (**S**); AR Foundation 6.6.2 and 2D
Animation 16.0.1 ship as installable packages in the Editor
distribution and are in no primo project's manifest (**S**). The
Prima avatar rig v2 takes are **not** Owner-approved and are never
cited as a reference anywhere in this package.

### Platform floor

- **Primo runs Arch; Unity supports Ubuntu 22.04 / 24.04**
  (Azoth's citation of the system-requirements page, **D** [A]).
  Primo is off the support matrix: treat an Editor crash on primo
  as possibly platform-caused before blaming project code.
- **Primo is a hybrid-GPU laptop.** Any Vulkan run that renders
  pins the NVIDIA ICD (`VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/
  nvidia_icd.json`, estate rule from Azoth's draft [A]); an
  unpinned run is how the iGPU got hung in the trellis incident.
  Whether batchmode rendering under the pin is reliable on this
  unsupported distro is **U** — captures are gated by their output
  files, not by the run completing.
- **Play mode does not reset state by default.** Azoth cites the
  configurable-enter-play-mode material: the default reloads the
  scene only, so static variables and static event subscribers
  survive between Play sessions (**D** [A]). Rule: every static
  gets a `[RuntimeInitializeOnLoadMethod(SubsystemRegistration)]`
  reset, or the test asserts fresh state. A test pass without
  this is not evidence.
- **URP-only for new content (Owner ruling, 2026-10-19).** Azoth
  cites the manual: the Built-In Render Pipeline is deprecated
  and URP does not support surface shaders (**D** [A]). The
  estate ruling (staged note, **S**) moves Track B to URP now,
  because the cel look needs a custom shader on either pipeline.
  Built-In assets are migration debt. Note the live Track B
  manifest still carries no render-pipeline package (**S**,
  2026-11-02) — the migration is ruled, not yet landed there.

### Desktop and Wine routes (primo; TOOLS.md of record)

- **Unity Hub Asset Store scheme fix.** The AUR unityhub desktop
  entry does NOT register the Asset Store's `com.unity3d.kharma:`
  scheme, so "Open in Unity" links die with "No Apps available".
  Verified fix (2026-10-19, TOOLS.md): a user-level override at
  primo `~/.local/share/applications/unityhub.desktop` (a copy of
  the system entry) adds `x-scheme-handler/com.unity3d.kharma;`
  to MimeType, plus `xdg-mime default unityhub.desktop
  x-scheme-handler/com.unity3d.kharma`; verified via `xdg-mime`
  query. A Hub package update won't touch the user override; if
  the system entry changes materially, re-copy and re-add. This
  is the route the GUI-only Asset Store workflow above depends
  on — without it, that route dead-ends.
- **GE-Proton route for DX12-only Unity 6 titles under Wine.**
  Plain Wine fails such titles (proven 2026-12-01 on Hypnosis2
  v1.017, Unity 6000.0.73f1, D3D12-only: bundled vkd3d fails
  D3D12 device creation `0x80004002`, Unity falls back to D3D11,
  URP pipeline construction throws, loader then permanent black
  screen; `-force-vulkan` is ignored by the build). Working
  route, verified to the language-select screen:
  `PLAY_WIN_RUNTIME=umu play-win <game>/launcher.exe` — name
  `launcher.exe` explicitly, because play-win given the
  directory picks `app.exe` and skips the launcher's patches.
  Pinned fallback:
  `PROTONPATH=/usr/share/steam/compatibilitytools.d/proton-ge-custom`.
  Diagnosis record: `~/workspace/hypnosis2-re-20261201/wine/language-select-verified.png`
  + the lane report 2026-12-01 (TOOLS.md).

### RE boundary

- **Static RE only; nothing studied is ever executed.** Unity
  games split into two classes with two proven routes (full guide
  → RE alignment): Mono (census `Assembly-CSharp.dll` with
  `monodis`; full state model in minutes) and IL2CPP (census
  `global-metadata.dat`; types/fields/literals only — content may
  ship in encrypted bundles and stay unreachable, a recorded
  negative, never filled in by invention).
- **Torogao adopts patterns, never imports.** Per the unified
  engine map: Unity classes earn **no importer** — census →
  study → authored Torogao records. The face-first progression
  readout (tier → expression binding) is the headline adoption
  from the Mono pilot.
- **Parity labels are two-tier for IL2CPP (D-470).** Structural
  parity from type/field measurement now; behavioural parity only
  after a dynamic-evidence route runs. No guide, gate, or report
  claims full IL2CPP parity before then.
- **D-505 obligation recorded as U.** The brief requires the
  graphics-enhancement pass convention wherever asset pipelines
  are described; its text is in no staged source (same finding as
  the Aseprite leg). This package records the obligation at its
  asset pipelines and does not invent the convention.

## Review checklist

Alphabetical:

- [ ] Argv is an array; no secret appears on any command line.
- [ ] Batchmode ran against a scratch copy, with `-logFile`, an
      outer wall-clock bound, and the session environment set.
- [ ] Build/test target is explicit (`--target` or `--profile`;
      `-testPlatform` / `--mode`); nothing relied on "last used".
- [ ] CLI calls used `--format json` + `--non-interactive`, and
      branching read `success` / `errors[0].code`.
- [ ] Editor version is 6000.6.6f1, read from `ProjectVersion.txt`
      or named by the Owner — never 7000.0.0a10.
- [ ] Facial claims cite `FACIAL-RIGGING.md` / VERIFY-facial
      evidence instead of re-deriving mechanisms.
- [ ] GUIDs: no regenerated `.meta`, no duplicate GUIDs, meta
      audit clean.
- [ ] Play-mode evidence holds only if statics are reset or
      asserted fresh.
- [ ] Run judged by sentinel + outputs; a shutdown crash is
      recorded as SHUTDOWN-CRASH, not as success.
- [ ] Run record appended: versions, project path, argv, log
      path, output SHA-256, sentinel line.
- [ ] URP: new content is URP; no surface shaders; Built-In use
      is named as migration debt.
- [ ] Asset Store route: the `com.unity3d.kharma:` scheme fix
      (user-level unityhub.desktop override) is in place before
      an "Open in Unity" hand-off is attempted.
- [ ] Studied DX12-only Unity 6 titles run via the GE-Proton
      route (`umu play-win <game>/launcher.exe`, launcher named
      explicitly), not plain Wine.
