#!/bin/bash
# run-queue.sh — sequential queue driver for guarded local-model jobs.
# Adapted (parameterized) from the proven night-20261116 driver
# (D-1667 + D-1668); semantics unchanged.
#
# Configuration (edit these, or pass via env):
#   QUEUE_ROOT      root holding <job>/STATUS.md and job-<job>.sh wrappers
#   GLOBAL_STOP     clock time of the queue-wide hard stop (default 07:00)
#   ORDER           job names in priority order (last job yields first:
#                   its envelope is clipped to the time remaining)
#   TB[<job>]       per-job timebox envelope in seconds (a cap, never a
#                   reservation — later jobs get what remains)
#   STOP5[<job>]    optional per-job earlier hard-stop clock (e.g. gauntlet
#                   05:00 on 2026-11-16)
# Contract: one job at a time (sequential for-loop + blocking wait);
# restart cap 2 per job from checkpoint; rc 0 ends a job; rc 77 (disk
# trip) and rc 78 (endpoint-pause exhaustion) end a job without restart;
# rc 124 (timebox expiry) advances the queue. Every transition is logged
# to queue.log and appended to the job's STATUS.md. A background waiter
# refreshes queued jobs' STATUS.md "waiting" lines every 600 s so
# worker-watch reads them as WAITING, never STALLED.
ROOT="${QUEUE_ROOT:-$HOME/.local/share/pax/queue}"
LOG="$ROOT/queue.log"
GLOBAL_STOP="${GLOBAL_STOP:-07:00}"
declare -A TB=( [job-a]=10800 [job-b]=7200 )
declare -A STOP_EARLY=()   # e.g. ( [job-a]="05:00" )
ORDER=(job-a job-b)

echo $$ > "$ROOT/queue.pid"
GLOBAL_DEADLINE=$(date -d "tomorrow $GLOBAL_STOP" +%s)
log() { echo "[$(date '+%F %T %Z')] $*" >> "$LOG"; }
for j in "${ORDER[@]}"; do
  mkdir -p "$ROOT/$j"
  if [ ! -f "$ROOT/$j/STATUS.md" ]; then
    { echo "# queue job: $j"; echo "[$(date '+%F %T %Z')] waiting — queued"; } > "$ROOT/$j/STATUS.md"
  fi
done
waiter() { # $1 = first waiting index; refresh waiting STATUS lines every 600s
  while :; do
    sleep 600
    local i
    for ((i=$1; i<${#ORDER[@]}; i++)); do
      echo "[$(date '+%F %T %Z')] waiting — queue position $((i+1)) of ${#ORDER[@]}; earlier jobs running" >> "$ROOT/${ORDER[$i]}/STATUS.md"
    done
  done
}
log "queue start; global deadline $(date -d @"$GLOBAL_DEADLINE" '+%F %T %Z')"
for idx in "${!ORDER[@]}"; do
  j="${ORDER[$idx]}"
  now=$(date +%s); remain=$((GLOBAL_DEADLINE-now))
  if [ "$remain" -le 0 ]; then
    log "global deadline reached; $j never started"
    echo "[$(date '+%F %T %Z')] SKIPPED — global $GLOBAL_STOP deadline reached before start" >> "$ROOT/$j/STATUS.md"
    continue
  fi
  env=${TB[$j]}; [ "$env" -gt "$remain" ] && env=$remain
  if [ -n "${STOP_EARLY[$j]:-}" ]; then
    e=$(date -d "tomorrow ${STOP_EARLY[$j]}" +%s); r=$((e-now)); [ "$r" -lt "$env" ] && env=$r
  fi
  if [ "$env" -le 0 ]; then log "$j envelope <= 0; skipped"; continue; fi
  waiter $((idx+1)) & WPID=$!
  restarts=0
  while :; do
    log "starting $j (envelope ${env}s, restart $restarts)"
    echo "[$(date '+%F %T %Z')] starting — envelope ${env}s, restart $restarts" >> "$ROOT/$j/STATUS.md"
    JOB_DEADLINE=$(( $(date +%s) + env )) timeout --signal=TERM --kill-after=60 "${env}s" nice -n 10 "$ROOT/job-$j.sh"
    rc=$?
    log "$j wrapper exited rc=$rc"
    if [ "$rc" -eq 0 ] || [ "$rc" -eq 77 ] || [ "$rc" -eq 78 ]; then break; fi
    if [ "$rc" -eq 124 ]; then
      echo "[$(date '+%F %T %Z')] TIMEBOX EXPIRED — job ended by envelope; queue advances" >> "$ROOT/$j/STATUS.md"
      break
    fi
    restarts=$((restarts+1))
    if [ "$restarts" -gt 2 ]; then
      echo "[$(date '+%F %T %Z')] DOWN — restart cap (2) exhausted; stays down, queue advances" >> "$ROOT/$j/STATUS.md"
      log "$j DOWN after 2 restarts"
      break
    fi
    echo "[$(date '+%F %T %Z')] restart $restarts/2 from checkpoint" >> "$ROOT/$j/STATUS.md"
    now=$(date +%s); remain=$((GLOBAL_DEADLINE-now)); [ "$remain" -le 60 ] && break
    env=${TB[$j]}; [ "$env" -gt "$remain" ] && env=$remain
  done
  kill "$WPID" 2>/dev/null
done
log "queue complete"
