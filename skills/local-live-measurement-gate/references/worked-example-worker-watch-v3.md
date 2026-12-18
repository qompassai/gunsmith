# Worked example — worker-watch v2 → v3 verdict rules

**RETROSPECTIVE RECONSTRUCTION.** The v3 fix (D-1153, 2026-11-10)
was built and fixture-gated the night it shipped, before this
skill existed. This example re-runs that change through the
gate's record shape after the fact, to show what the gate
produces. Every number below traces to an artifact: the watch
log (`~/workspace/primo-link/worker-watch.log`) or the fix
record (`~/workspace/worker-watch-fix-20261110/REPORT.md`).
Nothing is re-measured or re-run for this example.

## Change

- **What changes:** worker-watch's verdict rules — how a
  registered lane's liveness is judged (v2: tmux activity +
  file-exists-at-report-path; v3: heartbeat-file liveness,
  WAITING state, DONE only on a terminal marker, REGISTERED
  grace). A rule/verdict-logic change: squarely in this gate's
  scope, because its failure mode is a *rate* — how often it
  cries wolf or misses a death — not a binary.
- **Ship owner:** the gating agent (Pax), under the Owner's GO.
- **Failure classes:**
  1. **False alarm** — DEAD or STALLED declared against a lane
     that is alive, waiting, or legitimately finished.
  2. **False completion** — DONE declared while the lane is
     still running (v2 removed a live line's coverage this way).
  3. **Missed death** — a genuinely dead lane read as alive.

## Assumptions

| Assumption | Status | Evidence |
|---|---|---|
| Wait-loop drivers write nothing per poll cycle, so tmux activity cannot judge them | evidenced | Wan + Strobe drivers' logs frozen at start time while armed (fix record; checkpoint state) |
| Every estate driver pane is `bash /path/driver.sh` | evidenced | primo probe of the three live driver panes (fix record) |
| A plain login shell's children signal a busy lane | **refuted by measurement** | fixture run: persistent steam-prefix + `pass show` hook children are startup residue, not a driver (fix record) |

## Case set

- **Size:** 7 real incident cases + 8 supplementary fixtures.
- **Provenance:** verdict situations drawn from
  `~/workspace/primo-link/worker-watch.log`, 2026-11-09 →
  2026-11-10 (the v2 failure night), ground truth per the
  D-1153 fix record. **Drawn:** 2026-11-10. **Sampling:** every
  distinct DEAD/STALLED/DONE incident against a registered lane
  in the window, plus one true-death and one healthy-running
  control from the same log.
- **Fixtures:** the 8 primo fixture cases (fx-wait, fx-frozen,
  fx-dead, fx-done, fx-grace, fx-nohup, fx-prog, fx-hung) —
  supplementary only; they test corners the live night produced
  only some of. The verdict below does not rest on them.

| # | Case (ground truth) | v2 verdict | Class |
|---|---|---|---|
| 1 | MoonDeep pilot — alive, writing gen.log (log 2026-11-10T06:33:41Z says DEAD) | DEAD | false alarm |
| 2 | MoonDeep programme — runner live, programme.log is a progress log | DEAD, and DONE from the live log | false alarm + false completion |
| 3 | Rig-completion — lane finished, report in the sandbox not on primo (log 06:48:40Z) | DEAD | false alarm |
| 4 | Wan attempt-7 — armed, waiting on its memory floor (log 07:03:39Z, 07:18:40Z, 07:33:38Z) | STALLED ×3 sweeps | false alarm |
| 5 | Strobe art — armed, third in queue, waiting | STALLED | false alarm |
| 6 | coin-android-spike — worker genuinely dead (log 2026-11-09T04:03:40Z; Pax takeover followed) | DEAD | correct (control) |
| 7 | capture-watch2 — healthy, running | RUNNING | correct (control) |

## Measurement (dry mode)

v2's rates are read off the log it actually produced — the
purest dry measurement there is: its verdicts, replayed against
ground truth, with zero live effect. v3's rates come from its
fixture battery and its first live sweep on the deployed file
(fix record, 2026-11-10 02:10 PST) — a shadow reading: the sweep
judges but does not act on lanes.

| Failure class | Before (v2) | After (v3) |
|---|---|---|
| False alarm | 5/5 incident cases (cases 1–5) | 0/5 — first live sweep: wan WAITING, strobe WAITING, both MoonDeep lines RUNNING |
| False completion | 1/5 (case 2; the live line's coverage was removed) | 0/5 — DONE now requires a terminal marker |
| Missed death | 0/2 controls (case 6 caught) | 0/2 — fx-dead → DEAD; the true-death path is unchanged |

Supplementary fixtures: 8/8 both directions (a WAITING case does
not fire DONE on a fresh report; a hung driver under a
compressed threshold still reads STALLED — the alarm path was
not cured by silencing it).

## Ship decision

- **Accepted rates:** false alarm 0/5 and false completion 0/5
  on the incident set, missed death 0/2 on controls, fixtures
  8/8 — with the explicit caveat that the incident set is one
  night's evidence, so the re-measure below carries the weight.
- **Accepted by:** Pax, under the Owner's GO (2026-11-10 02:05).
- **Decision:** ship — v3 deployed over v2 the same night
  (v2 preserved as `worker-watch.sh.bak-20261110-v3pre`).

## Re-measure (the obligation this gate adds)

- **Window:** the 24 h of cron sweeps after deploy (15-min
  cadence, each sweep stamped `v3-d1153`).
- **Method:** audit every DEAD/STALLED verdict in the window
  against the lane's ground truth; the accepted false-alarm
  rate is 0 — a single false DEAD/STALLED re-opens the change.
- **Status at this writing:** the window is still open (deploy
  was 02:10 PST; this example was written the same morning).
  First sweep reading: 5 registered lines, 5 correct verdicts,
  0 alarms. The completed 24 h audit belongs in the fix record
  when the window closes — under this gate, the ship is not
  fully evidenced until it lands.
