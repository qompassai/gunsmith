#!/bin/bash
# job-<name>.sh — per-job wrapper template for a guarded local-model queue.
# Pattern generalized from the night-20261116 wrappers (reviewer/gauntlet
# shape). Copy, rename, and fill in: JOBDIR, endpoint, disk cap, units.
# Exit-code contract with the queue driver: 0 = done; 77 = disk trip
# (no restart); 78 = endpoint-pause exhaustion (no restart); anything
# else = restartable failure (driver restarts from checkpoint, cap 2).
JOBDIR="$HOME/.local/share/pax/queue/<name>"
STATUS="$JOBDIR/STATUS.md"
. "$HOME/.local/share/pax/queue/guard.sh"   # references/guard.sh, deployed beside the driver
MODEL="<rose-model-tag>"
mkdir -p "$JOBDIR"
cd "$JOBDIR"
heartbeat_start
hb "job start — checkpoint rule: <the artifact whose presence skips a unit>"

# Per unit, in order:
#   1. checkpoint skip — if the unit's success artifact exists, log and skip.
#   2. breaker <name> <health-url>   (endpoint circuit breaker)
#   3. disk_guard <cap_mb> || { hb_terminal DOWN "disk trip"; exit 77; }
#   4. UNIT_POLL=180 run_unit "<unit-label>" <budget_s> <artifact> <cmd...>
#   5. record the outcome in STATUS with its reason; on rc 2/3 log
#      FAILED-BUDGET / no-progress and ADVANCE — never retry in place.
#
# Example unit:
#   if [ -f "$JOBDIR/result-<unit>.md" ]; then
#     hb "unit <unit> already has result — skipped (checkpoint)"
#   else
#     breaker rose http://127.0.0.1:11434/api/tags
#     disk_guard 500 || { hb_terminal DOWN "disk cap trip"; exit 77; }
#     UNIT_POLL=180 run_unit "work:<unit>" 4500 "$JOBDIR/result-<unit>.md" \
#       <runner> run "<the unit's prompt>"
#     rc=$?
#     # success is the ARTIFACT's presence, not the runner's rc, when the
#     # runner's exit code is unreliable (proven 2026-11-16: phlow exits
#     # rc=1 on success when no named checks are configured).
#     [ -f "$JOBDIR/result-<unit>.md" ] \
#       && hb "unit <unit>: result written" \
#       || hb "unit <unit>: runner exited rc=$rc without result — advancing"
#   fi

hb "job complete"
hb_terminal DONE "job complete"
exit 0
