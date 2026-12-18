---
name: local-moonwalk-debug
description: 'Debug any Lua work with Moonwalk (the Owner''s Lua DAP debugger) inside headless Neovim nightly running his latest diver config. Includes the self-improvement loop: fix Moonwalk itself when it is at fault, rebuild, reinstall, and re-run.'
metadata:
  content_label: sfw
---

# Moonwalk Debug

## Purpose

Moonwalk is the default debugger for **all** Lua work: diver modules, test
suites, debuggees, anything Lua. No ad-hoc print-debugging as a substitute —
use probe mode (below) instead, so even cheap debugging is captured and
verifiable. Debug sessions always run the Lua under test inside headless
Neovim nightly with the Owner's most up-to-date diver config, so `vim.*` is real
and the code under test is the code he will run.

## Probe mode vs full DAP sessions

Two gears, chosen by the shape of the bug:

- **Probe mode** (`python3 ~/workspace/moonwalk-live/probe.py --name NAME
  --snippet '...'` or `--script file.lua`): one-shot headless run under the
  real nightly + current diver config, no DAP adapter involved. Use it when
  the failure boundary is already known — a failing test case, a traceback
  naming file:line, a deterministic pure-function bug. This is the sanctioned
  form of "print state at the failure boundary."
- **Full DAP session** (the `Session` harness in `session.py`, breakpoints,
  stepping, scope inspection): use it when state evolution is unknown — the
  failure location is not yet localized, or wrong behavior needs watching
  variables change over time.

Probe mode is not a lesser tool; for localized/deterministic failures a DAP
session adds cost and zero information. Pick the lightest gear that answers
the question.

### Probe mode contract

- Snippets must use `io.write`/`io.stdout:write` for output: Lua `print()`
  is swallowed by `nvim -l` on the nightly.
- Uncaught Lua errors in `-l` scripts are swallowed (exit 0) once the full
  diver config loads; the probe runner executes every snippet through a
  generated xpcall/os.exit wrapper, so failures surface as real results
  (exit 1 runtime, 2 load error) with the traceback on stderr.
- Every run writes a transcript to `~/workspace/moonwalk-live/logs/` and
  appends one JSON line to `logs/attestations.jsonl` (timestamp, mode,
  target, result, transcript path). Full DAP sessions attest the same way
  via `SessionLog.save_transcript`.
- The probe never refreshes or disturbs the diver checkout; it records the
  commit (and dirty state) it ran against.

## Workflow

1. **Refresh the config first.** Before any session, bring the local diver
   clone to the Owner's latest: `~/workspace/repos/refresh.sh` (or
   `git -C ~/workspace/repos/diver pull --ff-only`). Never validate against a
   stale clone. Never disturb a builder's dirty tree — validate against the
   committed HEAD or a clean `git worktree`, never by stashing someone's WIP.
2. **Run inside Neovim nightly, headless.** The debuggee executes under
   `~/workspace/tools/neovim-nightly/bin/nvim --headless` with the diver repo
   on the runtimepath. Standalone `lua`/`luac` is for syntax only; behavior is
   proven under nvim. See `references/debug-session.md` for the session recipe.
3. **Drive Moonwalk over DAP.** Adapter binary:
   `~/workspace/repos/moonwalk/publish/bin/moonwalk` — **renamed**
   (corrected 2026-12-01, U-DIVER; verified by light read of both the
   sandbox tree and primo `~/.GH/Qompass/moonwalk/publish/bin/`
   @ `adf5682`: both contain `moonwalk`, `main.lua` — primo also
   `launcher.so` — and **no `lua-debug` exists in either tree**).
   Harness: `~/workspace/moonwalk-live/dapclient.py` (`Session`),
   debuggees under `~/workspace/moonwalk-live/debuggees/`. Set
   breakpoints, continue, inspect scopes — assert on variable values,
   not on vibes.
   **Harness adapter path — LANDED 2026-12-01** (Owner ruling;
   supersedes the earlier "remainder, not yet landed" note):
   `dapclient.py:21` and `probe_stream_repro.py:17` now point at
   `publish/bin/moonwalk`, and `restart_autopsy.py`'s pgrep pattern
   matches `moonwalk`. The fix landed as
   `~/workspace/skill-library-audit-20261201/buildout/dapclient-adapter-path.patch`
   applied to `~/workspace/moonwalk-live/`, and the live DAP
   re-proof PASSED the same evening (driver
   `~/workspace/moonwalk-live/reproof_adapter_path.py`, transcript
   in `~/workspace/moonwalk-live/logs/`, attested). Full DAP
   sessions start as documented; if a future upstream rename breaks
   the path again, the re-proof driver is the regression check.
4. **Blame order when a session misbehaves.** The 2026-09-27 lesson: a
   breakpoint that never fires is guilty debuggee until proven otherwise.
   First, run the debuggee standalone and assert the probed lines actually
   execute (complete `vim` stubs — `vim.deepcopy`, `vim.log`, `stat.size`,
   and friends — before suspecting the debugger). Only when the debuggee is
   proven correct does Moonwalk become the suspect.
5. **Self-improvement loop.** When Moonwalk is genuinely at fault (missed
   breakpoint, wrong values, crash, hang):
   - Fix it in `~/workspace/repos/moonwalk` (tiger-style-lua for Lua,
     tiger-style-c / cpp for the C/C++ core; read the repo's own AGENTS.md).
   - Rebuild via the repo's documented build (`make.lua` / luamake) and
     re-publish the adapter binary so the next session uses the fix.
   - Re-run the debug session that exposed the bug; it must now pass.
   - Commit locally. The Owner granted standing authorization to push
     **Moonwalk-only** fixes to `qompassai/moonwalk@test` — report the SHA and
     file list every time, never force-push, never bundle unrelated changes.
6. **Diver-failure rule.** If Moonwalk genuinely fails while validating
   diver: pause diver work, repair and fully validate Moonwalk, rebuild it,
   then rerun the diver validation. A broken debugger invalidates every
   result it produced.

## Output Contract

Every Moonwalk session ends with: what was debugged, the config commit it ran
against, breakpoint/variable assertions with PASS/FAIL counts, and — if the
loop ran — the Moonwalk fix commit SHA and push report. Red is reported red.
Every probe run ends with: the result (pass/fail/timeout), exit code,
elapsed time, transcript path, and its attestation line. The progress
tracker reads `~/workspace/moonwalk-live/logs/attestations.jsonl`; if a
debugging act isn't in that log, it didn't happen.

## Operating Rules

1. Lua under test runs in headless nvim nightly with current diver — no
   stub-`vim` sessions presented as validation.
2. Debuggee correctness is established before Moonwalk is blamed.
3. Moonwalk fixes follow the repo's own build and style rules; the rebuilt
   binary is re-published before the session re-runs.
4. Pushes are Moonwalk-repo-only and always reported; diver pushes still need
   the Owner's per-push confirmation.
5. Half the tests adversarial, half validation — including tests that prove
   the Moonwalk fix (a regression probe that failed before, passes after).
6. Keep `~/workspace/moonwalk-live/` harnesses: a session worth running once
   is worth keeping as a probe script.
## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
