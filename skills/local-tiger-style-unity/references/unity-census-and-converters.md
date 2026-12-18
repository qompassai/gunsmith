# Unity census, converters, and golden tests — detail

Detail for `TIGER_STYLE_UNITY.md`. Version basis: unity CLI 1.0.0-beta.13 and Unity Editor 6000.6.6f1 on primo; evidence marks are defined in the main guide. Open this file when classifying an operation, specifying a converter, or citing a golden case.

## CLI census

Every operation class the estate needs, marked **CLI-NATIVE**
(a `unity` CLI verb does it), **SCRIPTABLE-HEADLESS** (an Editor
batchmode `-executeMethod` or a checked-in Editor script does it),
or **GUI-ONLY** (no terminal route; honest negative). Rows are
alphabetical. The exact flags live in `unity-cli.md`; the exact
APIs in `unity-editor-api.md`. Version basis for every row:
CLI 1.0.0-beta.13 / Editor 6000.6.6f1.

| Operation class | Class | Terminal route |
|---|---|---|
| Asset census (meshes, blendshapes, materials) | SCRIPTABLE-HEADLESS | Batchmode `-executeMethod` over `AssetDatabase` (the facial census pattern; **R** via Probe 3). |
| Asset Store purchase / download | GUI-ONLY | No CLI verb exists: `unity assets` has inspect / export / import only (**R**, `--help`). Downloads happen in the Editor's Package Manager / My Assets under the Owner's clicks (connector doc). |
| Blendshape / facial census | SCRIPTABLE-HEADLESS | `FaceCensus.Run` pattern from `FACIAL-RIGGING.md` (**R**, Probe 3). Cross-reference, do not re-derive. |
| Build (player) | CLI-NATIVE | `unity build --target <T> --output-path <P>` or `--profile <asset>` (**R**, `--help` + `--list-targets`). Raw-Editor fallback: batchmode + `BuildPipeline.BuildPlayer` (**S**, API exists). |
| Build profile creation / listing | CLI-NATIVE | `unity build --create-profile <T>` / `--list-profiles` (**R**, `--help`). Authoring a profile's *contents* is GUI-ONLY (below). |
| Build profile content authoring | GUI-ONLY | Profile assets are edited in the Build Profiles window; no CLI verb authors their settings. |
| Compile-error report (running Editor) | CLI-NATIVE (conditional) | `unity recompile` against a Pipeline-connected Editor (**R**, verb exists). Useless against a Safe-Mode Editor, where the package never loads (**D**). |
| Editor install / uninstall / upgrade | CLI-NATIVE | `unity install` / `uninstall` / `editors upgrade` (**R**, verbs exist). **Out of bounds for pipelines**: installing is an Owner act, never a side effect (`--allow-install` is never passed silently). |
| Editor state (running instances) | CLI-NATIVE | `unity status` / `unity pipeline list` (**R**; both reported zero instances on primo on 2026-11-02). |
| Editor verification (install integrity) | CLI-NATIVE | `unity editors verify 6000.6.6f1` → `ok: true` (**R**). |
| GameObject / scene editing (live Editor) | CLI-NATIVE (conditional, gated) | `unity command` / `eval` via the Pipeline package — arbitrary code in the Editor; connector-unwrapped, Owner-command-only (Agent use in `TIGER_STYLE_UNITY.md`). Headless alternative: an Editor script in batchmode. |
| GameObject / scene editing (no live Editor) | SCRIPTABLE-HEADLESS | A checked-in Editor script under `-executeMethod` on a scratch copy. |
| Hub project registry (list / add / remove) | CLI-NATIVE | `unity projects list / add / remove` (**R**). Registry membership is never load-bearing: batchmode always takes an explicit path. |
| Humanoid Avatar mapping (auto) | SCRIPTABLE-HEADLESS | Importer settings in a checked-in `.meta` / an `AssetPostprocessor`; the *visual* mapping editor is GUI-ONLY (below). |
| Humanoid Avatar mapping (visual editor) | GUI-ONLY | The Avatar Configuration window (muscle / bone mapping UI) has no terminal route. Gates use a checked-in Avatar (Copy From Other Avatar) instead (**D** [A]). |
| Inspector property editing (arbitrary) | GUI-ONLY | No general CLI verb edits an arbitrary serialized property. The headless substitute is a purpose-written Editor script per property class — a converter, not a click. |
| License list / status | CLI-NATIVE | `unity license list` → Unity Personal + Asset Store, Assigned (**R**). Activation / return are Owner acts. |
| Live Editor command discovery | CLI-NATIVE | `unity command` (bare, lists Pipeline commands) and `unity list` (**R**, verbs exist; no instance to list on 2026-11-02). |
| MCP client configuration | CLI-NATIVE (gated) | `unity mcp configure` — writes client config files; staging only, Owner approval (Agent use in `TIGER_STYLE_UNITY.md`). |
| Package inspection (`.unitypackage`) | CLI-NATIVE | `unity assets inspect <file>` — contents without importing (**R**, verb exists; connector-wrapped). |
| Package manifest census | SCRIPTABLE-HEADLESS | Static read of `Packages/manifest.json` + `packages-lock.json` — no Editor needed at all (`unity-package-census@1`). |
| Play mode (enter / exit / capture) | SCRIPTABLE-HEADLESS | A batchmode driver method that enters Play mode, steps deterministically, captures, and exits (Track B pattern, estate-measured). `unity command editor_play` exists for a live Editor (**D**, `unity skill show`) but is gated as above. |
| Play mode (interactive playtesting) | GUI-ONLY | Feel, timing, and input response are judged by a person playing. Headless captures are evidence about frames, not about feel. |
| Prefab authoring (visual) | GUI-ONLY | Prefab Mode's visual editing has no terminal route. Prefab *censuses* and scripted prefab edits are SCRIPTABLE-HEADLESS. |
| Project creation | CLI-NATIVE | `unity projects create` / `projects new` (non-interactive) (**R**, verbs exist). Creation is an Owner act in practice; pipelines consume existing projects. |
| Project integrity check | CLI-NATIVE | `unity projects verify` (**R**; correctly reported "not a project" for a non-project path). |
| Rendering / screenshot capture | SCRIPTABLE-HEADLESS | Batchmode with a GPU device (NVIDIA ICD pinned) + `ScreenCapture` / explicit `RenderTexture` + `ReadPixels` (Track B pattern). `-nographics` cannot render. Reliability on Arch is **U**. |
| Scene view navigation / gizmo work | GUI-ONLY | No terminal route exists, and none is needed: scene state is data, censused headlessly. |
| Script execution (arbitrary C#, live Editor) | CLI-NATIVE (conditional, gated) | `unity command eval` — see GameObject row. Never wrapped, never unattended. |
| Test run (EditMode / PlayMode) | CLI-NATIVE | `unity test --mode <M> --output <xml>` (**R**, `--help`). Raw-Editor route: `-runTests -testPlatform <P> -testResults <xml>` (**D** [A]). |
| Timeline / Animator window authoring | GUI-ONLY | Visual curve and state-machine authoring has no terminal route. The *data* (clips, controllers) is censused and converted headlessly. |
| Version / environment diagnosis | CLI-NATIVE | `unity version`, `unity env`, `unity editors list -i` (**R**). `unity doctor` exists (**R**, `--help`) but its JSON run did not finish inside this leg's probe batch — timing **U**. |

Summary and posture: CLI census summary in `TIGER_STYLE_UNITY.md`.

## Converters and golden tests

Doctrine, D-505 obligation, and determinism rules: Converters summary in `TIGER_STYLE_UNITY.md`.

### Converters

Alphabetical. Each converter pins Editor 6000.6.6f1 and CLI
1.0.0-beta.13; a version bump of either re-gates the set.

- **`unity-asset-census@1`** — project → census TSV/JSON. Route:
  batchmode `-executeMethod` over `AssetDatabase` on a scratch
  copy; output sorted by asset path, then by index within the
  asset. The facial census (`FaceCensus.Run`,
  `FACIAL-RIGGING.md`) is this converter's facial instance and
  its proof run (**R**, Probe 3 — including its caveat: a project
  with no blendshape-bearing mesh completes with a 0-byte TSV,
  so "non-empty" is a check only when such a mesh is expected).
- **`unity-build@1`** — project + target/profile → player +
  build report. Route: `unity build`. Two explicit modes (build
  vs test) exist because the raw-Editor test argv forbids
  `-quit` while the build argv requires an explicit target
  (**D** [A]) — the CLI wraps both, and the wrapper refuses a
  build with neither `--target` nor `--profile`.
- **`unity-fbx-intake@1`** — FBX (+ textures) → imported project
  assets with checked-in `.meta`. The importer contract answers
  Track B failure F1 structurally: embedded-texture and material
  mapping behaviour is set at import time by the converter
  (extract textures / asset postprocessor writes the atlas
  assignment), never by a post-hoc scene patch (estate ruling,
  staged note, **S**). Humanoid intake additionally enforces the
  T-pose / 4-bone-influence contract (**D** [A]; the 4-bone
  default and `SkinQuality` enum are **S**).
- **`unity-meta-audit@1`** — project → GUID report, no Editor
  needed. Static: every asset has a `.meta`, every `.meta` GUID
  is 32-hex and unique, no asset lacks a pair. This is the
  cheapest gate in the set and runs first.
- **`unity-package-census@1`** — project → package report, no
  Editor needed. Static read of `Packages/manifest.json` and
  `packages-lock.json`: package ids and versions, sorted. It is
  how "is the Pipeline package present?" was answered for Track
  B (**S**: it is not).

### Golden tests

Half validation, half adversarial. Fixtures are scratch copies;
every case is judged by sentinel + outputs. The set is
*specified* here; the facial census cases among them have run
(**R**, Probe 3), the rest are designed, not run, and are marked
as such wherever a report cites them.

Validation (alphabetical):

- `val-build-zero-code` — `unity build` for
  `StandaloneLinux64` (a zero-code target per `--list-targets`,
  **R**) produces a player at the named output path.
- `val-census-blendshapes` — the facial census on a project with
  a known blendshape mesh lists exactly its names, sorted
  (**R**, Probe 3 shape).
- `val-census-empty` — the same census on a project with no
  blendshape mesh completes with the sentinel and a 0-byte TSV
  (**R**, Probe 3 caveat) — an empty result is a valid result,
  not an error.
- `val-meta-audit-clean` — a well-formed fixture passes
  `unity-meta-audit@1` with zero findings.
- `val-package-census` — the package census reproduces a
  fixture's manifest exactly, sorted.
- `val-test-editmode` — `unity test --mode EditMode` on a
  fixture with passing tests exits 0 and writes NUnit XML.

Adversarial (alphabetical):

- `adv-bad-cli-verb` — an unknown CLI command exits 2 with
  `INVALID_COMMAND_ARGS` and a complete JSON envelope (**R**,
  run this leg).
- `adv-compile-error-project` — a project with broken C# boots
  the Editor toward Safe Mode; Pipeline verbs cannot connect
  (**D**) and the batchmode census fails by missing sentinel,
  not by a trusted exit code.
- `adv-duplicate-guid` — two `.meta` files sharing a GUID fail
  `unity-meta-audit@1`.
- `adv-locked-project` — batchmode against a project already
  open (lockfile present) fails fast and is reported as a lock,
  not retried blindly (mechanism **D** [A] + estate F4).
- `adv-missing-target` — `unity-build@1` with neither target
  nor profile refuses to run.
- `adv-shutdown-crash` — a run whose outputs and sentinel are
  complete but whose Editor dies in shutdown is recorded
  SHUTDOWN-CRASH: neither PASS nor work-FAIL (estate F3).
- `adv-static-state-leak` — a Play-mode test that passes only
  because a static survived from the previous session fails the
  reset rule (see Tiger Style treatment).
