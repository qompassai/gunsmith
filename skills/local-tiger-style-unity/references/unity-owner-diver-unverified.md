# Unity Owner walkthrough, diver wiring, and UNVERIFIED register — detail

Detail for `TIGER_STYLE_UNITY.md`. Open this file for the Owner's first commands with their checks, the diver wiring as read on 2026-11-02, or the reason behind any **U** mark. Evidence marks are defined in the main guide.

## USE — the Owner

Mechanism and shutdown-crash trap: USE — the Owner in `TIGER_STYLE_UNITY.md`.

First commands (each with its check). Run them in order; the
order carries meaning.

**1. Confirm the CLI and the installed Editors.**

```bash
~/.local/bin/unity version --json
~/.local/bin/unity editors list -i --json
```

Check: the first prints `"version": "1.0.0-beta.13"`; the second
lists exactly `6000.6.6f1` and `7000.0.0a10`, each with a
`location`. (Drop the `-i` and the list also shows versions you
could download — that list is a catalogue, not your machine.)

**2. Verify the build-target Editor is intact.**

```bash
~/.local/bin/unity editors verify 6000.6.6f1 --json
```

Check: `"ok": true`. This is a structural check of the install;
it launches nothing.

**3. See what projects Hub knows, and what is running.**

```bash
~/.local/bin/unity projects list --json
~/.local/bin/unity status --json
```

Check: `projects list` is the registry (a convenience — real
work always names a path). `status` on 2026-11-02 answered with exit
code 6 and `STATUS_NO_INSTANCES`: no Editor with the Pipeline
package is running. That is a normal, healthy answer, and a
good first lesson in reading the envelope (`success: false`
with a named code) instead of fearing it.

**4. Run the facial census on a scratch copy.** (The full
script and its checks live in `FACIAL-RIGGING.md`, Unity —
USE — the Owner; it ran green in Probe 3.) The shape:

```bash
timeout --kill-after=30s 600s \
  ~/Unity/Hub/Editor/6000.6.6f1/Editor/Unity \
  -batchmode -nographics -projectPath /abs/scratch/proj-copy \
  -executeMethod FaceCensus.Run \
  -logFile /abs/scratch/facial/unity.log -quit; echo "exit=$?"
```

Check: `grep -c 'OK face_census' /abs/scratch/facial/unity.log`
is ≥ 1, and the TSV holds one row per blendshape. A non-zero
`exit=` with both present is a shutdown crash, not a failed
census. An empty TSV with the sentinel present means the
project simply has no blendshape-bearing mesh.

**5. Build headlessly through the CLI.**

```bash
~/.local/bin/unity build /abs/scratch/proj-copy \
  --target StandaloneLinux64 --output-path /abs/scratch/build/out
```

Check: the player exists at the output path and the build log
(default `<project>/Logs/build-<target>-<timestamp>.log`) ends
clean. `StandaloneLinux64` is one of the zero-code targets —
most other targets need `--execute-method` or a build profile
(`unity build --list-targets` shows which, and was run for this
guide).

**6. Run tests through the CLI.**

```bash
~/.local/bin/unity test /abs/scratch/proj-copy \
  --mode EditMode --output /abs/scratch/test-results.xml
```

Check: exit 0 and the NUnit XML exists. Exit 8 means the tests
ran and some failed — read the XML; do not re-run hoping, and
never add `--retries` to a gate.

## Diver wiring (games/unity + games/shared)

Read from the live tree on 2026-11-02, read-only. Proposals go
to Pax's lane; diver was not edited.

- **Shape.** `~/.config/nvim/lua/games/unity/` holds `actions`,
  `character`, `commands`, `config`, `init`, `util` (1,006 lines
  total, **S**). Its actions already use the estate's batchmode
  argv shape: `-batchmode -nographics -quit -projectPath <root>
  -executeMethod <M> -logFile <path>` (**S**, `actions.lua`
  throughout, e.g. the refresh action at :355).
- **The runner gap, verified with line drift.** Azoth reported
  "output.lua:424 no-timeout / :430 exit-code-only" [A]. The tree as read
  then: the file is the *shared* runner,
  `lua/games/shared/output.lua` (462 lines); line 424 is its
  `vim.system(...)` call (**S**), and the completion callback
  branches on `result.code == 0` a few lines later (**S**,
  :430s). The timer in that file is a *progress* timer
  (`start_progress_timer`), not a wall-clock timeout: no
  timeout option reaches `vim.system` (**S**, grep of the
  file). Verdict: Azoth's finding stands in substance — no
  wall-clock bound, success decided by exit code alone — with
  the path corrected (shared, not unity-local) and the exact
  second line number drifted. Both halves contradict this
  batchmode contract in `../SKILL.md`; the fix (outer timeout + sentinel
  check) is Pax's lane.
- **GUI launch exists.** `actions.lua:215` starts the Editor
  with `jobstart({ editor, '-projectPath', root })` (**S**) —
  an Owner-surface convenience, not an agent route.

## UNVERIFIED register

Alphabetical. Each item is marked **U** at its point of use;
the reason names the missing evidence.

- `-consistencyCheck` as a run — Azoth's citation establishes
  the flag's documented purpose (**D** [A]); no run in this leg
  or the facial leg executed it.
- Azoth U-1…U-7 (carried from his v0.1) — his drafts reference a
  register whose items are not enumerated in the surviving
  v0.2 text; they cannot be settled or even restated from what
  survives. Recorded as lost-with-the-draft, not silently
  dropped.
- Batchmode rendering reliability on primo (Arch, pinned
  NVIDIA ICD) — captures are estate-measured on Track B, but
  no systematic reliability claim is verified; the platform is
  off Unity's support matrix.
- D-505 graphics-enhancement pass convention — its text is in
  no staged source (the same finding as the Aseprite leg: a
  grep of the whole workdir finds it only in the brief and the
  Aseprite records). Not invented.
- Editor-exit-code table (raw Editor argv, as opposed to CLI
  exit codes) — Azoth's citations give code 1 for batch failure
  / executeMethod failure (**D** [A]); a complete Editor code
  table was not verified against an installed source, and the
  shutdown-crash discipline exists precisely because this
  surface is not trustworthy alone.
- Pipeline package presence in a "tackle project" (Azoth
  U-10), as distinct from Track B — settled negatively for
  Strobe Track B by manifest (**S**: no `com.unity.pipeline`),
  and tackle's own bridge package is `com.qompass.tackle`, not
  Unity's pipeline; whether any other primo project carries
  `com.unity.pipeline` was not censused.
- Pipeline localhost HTTP authentication (Azoth U-9) — no
  Editor with the package was running to probe (`unity status`
  reports zero instances, **R**), and the staged CLI pages
  Azoth cited no longer exist on primo to re-read. Until
  settled: lab-only, scratch projects, no long-lived pipeline.
- SHUTDOWN-CRASH → CLI exit-code mapping (Azoth U-8) — no run
  connects the two surfaces; CLI code 6 ("command-specific
  failure", **D** + one **R** instance) is a CLI-surface fact,
  not evidence about an Editor crash under the CLI.
- `unity doctor` / `unity changelog` timing and output shape —
  a combined probe batch containing `doctor --json` did not
  finish inside its window; neither verb was re-probed alone.
  Their existence is **R** (`--help`); their behaviour is **U**.
- Unity 6000.6.7f1 release date and "latest supported" status
  (Azoth claim) — 6000.6.7f1's existence as an available
  release is **R** (`editors list`, `upgradeTo`); its release
  date (2026-10-21 per Azoth) and support status are web
  claims this leg did not re-verify.
- Unity CLI beta.14's changelog claims (Azoth, from beta.14
  release notes) — primo runs beta.13 and the self-update
  check reported beta.15 as latest on 2026-11-02 (**R**); beta.14's
  notes were not read, and nothing in this guide rests on
  them.
