---
name: local-primo-dispatch
description: Dispatch one primo Claude worker at a time with preflight uptake, phase signalling, drift checks and checkpoint handover so chained build work does not die silently or burn the session limit.
metadata:
  evidence:
    strength: reviewer
    supporting-families: 1
    maturity: provisional
  content_label: sfw
---

# Primo Worker Dispatch

## Lane-killers of record (added 2026-12-01, U-DIVER; source: `~/AGENTS.md`)

Three rules proven by lanes that actually died; none was in this skill
before. Check all three at preflight, before the traps below in
"Run preflight" are even reachable.

- **Turn budget — set `PAX_MAX_TURNS` explicitly on every dispatch
  path.** Proven 2026-11-25 ("integfix killed twice"): primo-dispatch's
  default was 25 and silently capped build lanes mid-work. The wrapper
  default is now **150**, and every dispatch path — manual, wave, and
  queue driver — sets the budget explicitly; never rely on the
  default. Diagnostic for a lane that "finished" suspiciously fast:
  check the tail of its output file (`/tmp/pax-<name>-out.txt`) for
  **"Reached max turns"** before any other diagnosis.
- **Heavy lanes need a bespoke settings profile at a literal path.**
  Proven 2026-11-25 ("two lanes lost to it"): the stock `worker`
  profile (worker-settings.json) is a narrow cargo/Lua profile and
  `orchestrator` is cargo + read/write + tmux-readonly — **NEITHER
  runs a Blender/Python/Unity lane**. Heavy lanes dispatch with
  `PAX_CLAUDE_SETTINGS` set to a **literal path** to a bespoke
  per-lane settings file (of record: factory-v3-settings.json for
  Blender/Python lanes, rig-smoke-settings.json for Unity lanes,
  vivienne-proof-settings.json for GPU-eval lanes). Check the profile
  against the brief's tools **before** dispatch; a heavy lane under a
  stock profile strands at pre-flight.
- **Lane-start traps — folder trust and the cold-agent pinentry.**
  (a) Folder trust (proven 2026-11-17): the Claude Code folder-trust
  prompt's default focus is "No, exit" — a bare Enter kills the lane
  instantly and looks like a crash. Confirm with **Down then Enter**,
  then verify the prompt shell is live before pasting the cue.
  (b) Cold-agent pinentry (proven 2026-11-17): a fresh tmux pane's
  shell startup runs `pass` lookups; with the GPG agent cold,
  pinentry-tty grabs the pane before Claude starts and **eats a pasted
  lane cue as a passphrase attempt**. Recovery: Ctrl+C the pinentry
  (never enter a passphrase for a lane; unlocking is the Owner's act), get a
  clean prompt, launch Claude manually, Down+Enter the trust prompt,
  verify the input shell is live, paste the cue only then. A second
  pinentry can spawn after Claude starts from the same startup call —
  kill that pinentry PID directly; its gpg call fails harmlessly.
  Post-exit variant (2026-11-21): a pinentry prompt on a dead lane's
  pane may be launcher debris (`exec bash` startup lookups), not the
  cause of death — diagnose from the lane's audit/output record
  before blaming the visible prompt; launching unattended harnesses
  with `PASSWORD_STORE_GPG_OPTS="--pinentry-mode error"` exported
  makes pass/gpg calls fail fast instead of prompting.

### Single-focus vs fan-out (D-1074) — the tension, reconciled

This skill's rule "Never dispatch a second worker while one is live"
(single-focus, below) sits against the **D-1074 fan-out doctrine**
(the Owner, 2026-11-07, MEMORY.md: "divide and conquer across ALL lanes in
parallel"; build-out #1 ran 46 worker lanes). Neither text, in those
words, states the reconciliation; practice is: **fan-out binds across
lanes under a coordinator that gates every lane; single-focus binds
within one primo worker seat** — per-lane fan-out under coordinator
gating. Do not read this skill's single-focus rule as a ban on
parallel lanes, and do not read D-1074 as permission to stack two
workers on one primo seat.

## Run preflight before dispatch

- Verify primo state fresh before writing the brief, using `~/workspace/bin/primo-ssh` for every primo check and never plain ssh.

- Check the target repo HEAD, worktree path and dirty state on primo, and confirm the dispatch workdir is the primo path rather than a sandbox path.

- Provision a per job permission profile before dispatch that allowlists the exact commands the brief needs, because the shared worker profile stops cleanly at the first unlisted command such as python3 or a release tool.

- Stage the brief in a durable workspace file rather than in /tmp, which can be cleared between turns.

- Confirm no other primo worker is live before dispatching, and check the single focus record described below for a current holder.

## Toolchain-of-record clause (added 2026-12-08, Night Hardening T-B)

Every brief that commissions writing or editing code in a language with a
`local-tiger-style-<lang>` skill carries, beside the style-guide load line,
an explicit **toolchain clause** naming that language's tools of record —
LSP, formatter, linter, SCIP indexer where the skill names one — taken from
the matrix of record at
`~/workspace/night-hardening-20261208/T-B/MATRIX.md` (per-language rows:
tool, host, installed version, live-probe verdict, upstream latest, drift).
The clause names the exact gate commands the lane must run before its work
is called done, of the shape: formatter check on the touched files
(e.g. `rustfmt --check`, `shfmt -d`, `ruff format --check`), the linter at
the guide's severity (e.g. `cargo clippy -- -D warnings`, `shellcheck`,
`ruff check`), and LSP diagnostics clean for the touched files where an
LSP is named. The lane's record states **what it actually ran** — command,
host, and verdict per gate — not merely that the style guide was loaded.
A brief for a language whose matrix row shows the named tool
NOT-INSTALLED or BROKEN on the dispatch host names that gap in the brief
itself (the lane then works without that gate and the record says so);
silently omitting the clause is a brief defect of the same class as an
unnamed verifier.

The matrix is kept honest by re-running the census harness at
`~/workspace/night-hardening-20261208/T-B/harness/` (`probe_versions.sh`
for presence/version on a host, `func_probe.sh` + `lsp_probe.py` for live
capability probes: formatter checks on the bundled samples and LSP
`initialize` handshakes) — fleet machinery verifying the fleet: skill-named
tools against live host surfaces, drift re-derived rather than remembered.
A lane that finds a matrix row wrong on the machine corrects its record
and flags the row for the coordinator; the matrix is amended from machine
evidence only, never from a tool's reputation.

## Missing-artefact clause (added 2026-12-08, Engram walk item 5)

Every brief that has a lane consume a frozen artefact — a statistics
table, a derived card or server.json, a corpus or census export, a
nano-freeze, a keeper/governing reference, any file another lane froze
and this lane treats as fixed — carries a **missing-artefact clause**
stating what the lane does when that artefact is missing, unreadable,
or replaced by a different version than the brief names: refuse and
stop, degrade along a named path (naming what quality or coverage is
lost), or proceed without it (naming what the work then cannot claim).
The behaviour is declared in the brief, never improvised mid-run; a
lane that meets a missing artefact its brief did not provide for stops
and reports it as a brief defect, of the same class as an unnamed
verifier. (Source: the channel-dropout lesson of the weights-as-code
preprint review, `~/workspace/engram-weights-as-code-review-20261208/REVIEW-AND-PLAN.md`
§B.3 — degradation designed and measured up front, not discovered.)

## Acquire the single focus

- Record one focus entry before dispatch that names the job, the holder, the declared phase and the next checkpoint, and append each change of holder or phase to a structured append only event log.

- Keep Pax on the cross cutting work the user kept in the split, namely deploys, fixes, verification and anything that depends on context only Pax holds, and give dispatched workers only big staged and self contained build outs from written briefs.

- Require the worker to signal back the HEAD, worktree and capabilities it actually observed at handover, and abort to preflight when any of them mismatch the brief.

- Never dispatch a second worker while one is live, and never re dispatch a whole queue at once after an interruption.

## Signal phases and watch for drift

- Require the worker to signal every declared phase change and checkpoint into the focus record as work proceeds.

- Check the focus record within minutes during a live rung rather than waiting for the worker to report, because silent deaths otherwise go undetected for hours.

- Investigate a missed signal as drift, and read the worker output file and the on machine state before concluding the rung failed or finished.

- Keep the file protocol authoritative for safety, and keep any experimental shared attention crate out of the dispatch path until staged offline and live trials earn a larger role on measured evidence.

## Confirm pickup, not just delivery

- Treat a cue, nudge or brief as undelivered until the lane itself proves pickup, with its status file, workdir or early output moving in a foreground check after the cue is sent.

- Verify pickup from the lane own surface rather than from a dispatch receipt, a sent message or a watcher run, and record the pickup evidence and its time in the focus record.

- Treat a successful burn watch, cron run or other monitor as evidence only that the monitor ran, never as evidence that the lane moved, and name the lane stalled when its own output has not moved.

- Re nudge once when pickup is not confirmed inside the declared checkpoint window, then escalate a second failed pickup as a stall rather than leaving the lane sitting at a prompt.

- Reroute the work or take it over personally on a confirmed stall, log how long the lane sat idle, and never report the lane as working or its allowance as burning on delivery alone.

## Detached processes

- Launch every long primo job detached on primo itself, with `setsid` and stdin redirected from `/dev/null`, and its output written to a log file in its workdir, so the job survives the launching channel closing and any agent side service restart instead of dying with the session that started it.

- Record the PID at launch and have the job write a done file when it finishes, then judge its state from the done file and the log output rather than from the launch receipt, because a detached start can report success after the payload has already failed.

- Verify the payload after any background launch, confirming the process exists and its first output or artifact is real before treating the launch as done.

- Stop and wait on a detached job by its recorded PID or its done file only, never by a `pkill -f` or `pgrep -f` pattern that appears in the caller own command line, because the pattern matches the caller own shell and kills it.

- Stop every daemon the session spawned, the GradleDaemon class included, before the session ends, and when a gated queue starves, check own residue first, because a worker own leftover daemons can starve its own queue for hours before any external cause is suspected.

## Hand over by checkpoint and verify every rung

- Close a rung only when the predecessor releases the focus with a checkpoint that names what landed, what gate numbers passed and what remains.

- Accept a rung as complete only when its record exists at the brief-named path carrying its gate verdicts: run the record gate (`local-lane-record-gate`) over the named record before accepting the checkpoint, because a lane can end with artefacts in its seat and no record anywhere — the TSYOFT schema hunt (2026-12-08) finished, was marked complete, and never wrote its record, so its gates are unclaimable. A verdict other than PRESENT leaves the rung INCOMPLETE: name it so in the accounting, never fold it in as done.

- Verify each rung personally before the next dispatch, running the repo gates and checking the pushed or deployed state rather than trusting the worker report.

- Start the successor from the released checkpoint, and let a rung schedule its successor only after the previous rung has landed and passed verification.

## Record-first, phase-sized rungs (added 2026-12-11, lane-completion integrity)

- **Record-first:** the worker's first act on a rung creates the rung's record skeleton (commission, success criteria, phase list) at the brief-named path; each phase appends to the record and re-seals before the next begins. A worker that dies mid-rung leaves a record naming exactly where it stopped — the takeover (below) starts from that record, not from artefact archaeology.
- **Phase-sized rungs:** no rung carries more than one phase or gate without reporting. Multi-phase commissions split into per-phase rungs gated by the coordinator; the two silent endings of 2026-12-11 (typed-plans corpus growth, the all-uncensored-ai build) were both multi-phase single-lane commissions, and neither lost work was in a per-phase programme.
- **Completion contract:** the worker's final message quotes the record path, its seal, and the gate numbers. A completion lacking any of the three is NO-RESULT, and the coordinator runs the record gate on **every** handoff before accepting it — on the handoff, not on memory.

## Take over when a worker dies

- Verify on the machine what a dead or session limited worker actually produced before deciding what remains, because artifacts can exist beyond its last report.

- Finish the remaining steps personally when Pax can do the work, run the gates, and deliver, rather than leaving the work stranded with the dead worker.

- Record the death, its cause and the takeover in the event log so later trial data can score whether signalling and drift checks predicted it.

## Available connectors

- Use `muse.connector_search` to find other connectors and `muse.skill_search` to find related skills.

- If nothing here fits, look on the web for a maintained API or MCP server and set it up with [Custom Connectors and MCPs](/opt/muse/skills/custom-connector-setup/SKILL.md), or build a custom connector.

## Alternatives for better results

- Split a long chain into smaller rungs with one verifiable gate each when a single brief keeps dying at the session limit.

- Trial shared attention tooling in stages, first as an offline shadow read of the event log, then live alongside the file protocol thresholds, and only as the registry if the measured evidence earns it.

- Do the work directly without a worker when the task is urgent, cross cutting or too small to survive a dispatch and verification cycle.
