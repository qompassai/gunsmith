#!/bin/bash
# guard.sh — shared job guards for local-model jobs and queues.
# Adapted (parameterized) from the proven night-20261116 guard.sh
# (D-1667/D-1668); semantics unchanged except where a comment says NEW.
# Source this from a job wrapper. Required: JOBDIR, STATUS.
# Optional env: JOB_DEADLINE (epoch), HEARTBEAT_S (default 300),
# UNIT_POLL (default 60; set 180 for model-driven units).
#
# Provenance: ~/workspace/custom-skills/local-job-guards/references/EVIDENCE-20261116.md
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
HEARTBEAT_S="${HEARTBEAT_S:-300}"

ts() { date '+%Y-%m-%d %H:%M:%S %Z'; }
hb() { echo "[$(ts)] $*" >> "$STATUS"; }
unit_set() { echo "$1" > "$JOBDIR/.unit"; hb "unit: $1"; }

heartbeat_start() {
  ( while :; do sleep "$HEARTBEAT_S"; hb "alive — $(cat "$JOBDIR/.unit" 2>/dev/null || echo starting)"; done ) &
  echo $! > "$JOBDIR/.hb.pid"
}
heartbeat_stop() { kill "$(cat "$JOBDIR/.hb.pid" 2>/dev/null)" 2>/dev/null; }

# NEW (from the 2026-11-16 worker-watch misfire, see EVIDENCE-20261116.md):
# heartbeat alone cannot express "finished" — worker-watch flagged three
# completed jobs STALLED because their heartbeats simply stopped. A wrapper
# MUST call hb_terminal exactly once on every exit path, and the dispatcher
# retires the job's worker-watch registry line in the same act.
#   hb_terminal DONE   — job completed (rc 0 semantics)
#   hb_terminal DOWN   — job is down (restart cap / disk / endpoint exit)
hb_terminal() { hb "STATUS: $1 — $2"; touch "$JOBDIR/.done-$1" 2>/dev/null; }

cleanup_units() {
  [ -f "$JOBDIR/.unitpids" ] && while read -r p; do kill -TERM -"$p" 2>/dev/null; done < "$JOBDIR/.unitpids"
  heartbeat_stop
}
trap cleanup_units EXIT TERM INT
# Fresh unit-pid list per wrapper start: stale pids from a previous run could
# be reused by unrelated processes and must never be signalled.
: > "$JOBDIR/.unitpids" 2>/dev/null

disk_used_mb() { du -sm "$JOBDIR" 2>/dev/null | cut -f1; }
# disk_guard <cap_mb>: returns 1 (and logs the trip) when over cap.
# Point check only — call it at job start and before every unit.
disk_guard() {
  local used; used=$(disk_used_mb)
  if [ "${used:-0}" -gt "$1" ]; then hb "DISK-GUARD TRIP: workdir ${used}MB > cap $1MB — job pauses, queue advances"; return 1; fi
  return 0
}

endpoint_ok() { curl -s -m 8 -o /dev/null "$1"; }
# breaker <name> <url>: call before a unit. 3 consecutive failures -> pause
# loop (heartbeats continue) until recovery or JOB_DEADLINE (then exit 78).
breaker() {
  local name="$1" url="$2" fails=0
  while :; do
    if endpoint_ok "$url"; then
      [ "$fails" -gt 0 ] && hb "endpoint $name recovered after $fails failed checks"
      return 0
    fi
    fails=$((fails+1)); hb "endpoint $name health check failed ($fails/3)"
    if [ "$fails" -ge 3 ]; then
      hb "ENDPOINT BREAKER: $name down 3x — PAUSED (heartbeats continue); recheck every 120s until job deadline"
      while :; do
        sleep 120
        if endpoint_ok "$url"; then hb "endpoint $name back — resuming"; return 0; fi
        if [ "$(date +%s)" -ge "${JOB_DEADLINE:-9999999999}" ]; then hb "endpoint $name still down at job deadline — ending job"; exit 78; fi
      done
    fi
    sleep 20
  done
}

# run_unit <label> <timeout_s> <artifact_or_-> <cmd...>
# No-progress breaker: progress token = hash(artifact stat + log tail) plus
# the child's CPU ticks and /proc io byte counters (a process streaming
# model tokens advances io even when its log is quiet). Token fully
# unchanged across 3 successive checks (every UNIT_POLL seconds) -> kill
# process group, return 3.
# Wall budget exceeded -> kill, return 2 (callers log FAILED-BUDGET).
# Otherwise returns the command's rc.
run_unit() {
  local label="$1" tmo="$2" artifact="$3"; shift 3
  unit_set "$label"
  local log="$JOBDIR/units.log"
  setsid "$@" >> "$log" 2>&1 &
  local pid=$!
  echo "$pid" >> "$JOBDIR/.unitpids"
  local start; start=$(date +%s)
  local poll="${UNIT_POLL:-60}"
  local last_tok="" same=0
  while kill -0 "$pid" 2>/dev/null; do
    sleep "$poll"
    local now; now=$(date +%s)
    if [ $((now-start)) -ge "$tmo" ]; then
      kill -TERM -"$pid" 2>/dev/null; sleep 5; kill -KILL -"$pid" 2>/dev/null; wait "$pid" 2>/dev/null
      hb "FAILED-BUDGET: unit '$label' exceeded wall budget ${tmo}s — killed, advancing (no retry)"
      return 2
    fi
    local h cpu io tok
    if [ "$artifact" != "-" ] && [ -e "$artifact" ]; then
      h=$( (stat -c '%s-%Y' "$artifact" 2>/dev/null; tail -c 2000 "$log" 2>/dev/null) | md5sum | cut -d' ' -f1)
    else
      h=$(tail -c 2000 "$log" 2>/dev/null | md5sum | cut -d' ' -f1)
    fi
    cpu=$(awk '{print $14+$15}' "/proc/$pid/stat" 2>/dev/null || echo 0)
    io=$(awk '/^(rchar|wchar):/ {s+=$2} END {print s}' "/proc/$pid/io" 2>/dev/null || echo 0)
    tok="$h|$cpu|$io"
    if [ "$tok" = "$last_tok" ]; then same=$((same+1)); else same=0; fi
    last_tok=$tok
    if [ "$same" -ge 3 ]; then
      kill -TERM -"$pid" 2>/dev/null; sleep 5; kill -KILL -"$pid" 2>/dev/null; wait "$pid" 2>/dev/null
      hb "NO-PROGRESS BREAKER: unit '$label' output+CPU+IO unchanged across 3 checks — killed, advancing (no retry)"
      return 3
    fi
  done
  wait "$pid"; local rc=$?
  hb "unit '$label' exited rc=$rc"
  return $rc
}
