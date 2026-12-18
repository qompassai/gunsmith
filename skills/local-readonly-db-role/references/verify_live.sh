#!/usr/bin/env bash
# verify_live.sh -- LAYER B verification for local-readonly-db-role.
#
# Connects AS the read-only role and live-fires the probe battery:
# a SELECT must work; every write shape must fail; a denylisted table
# must refuse. A failure is only a PASS when it fails with the RIGHT
# error -- the battery distinguishes the two walls:
#   soft wall: ERROR: cannot execute ... in a read-only transaction
#              (proves default_transaction_read_only is live)
#   hard wall: ERROR: permission denied ...
#              (proves the grants themselves deny the write, so the
#              role stays safe even in a read-write transaction)
#
# Usage:
#   verify_live.sh --pass-entry db/<project>/<role> \
#                  --db <database> --user <role> \
#                  --allowed <schema.table> \
#                  --denied <schema.table> \
#                  --timeout <e.g. 10s> \
#                  [--out-of-scope <schema.table>] \
#                  [--temp-posture dedicated|shared]
#
# --timeout must be given in the same rendering used at provisioning
# (e.g. 10s): the probe compares SHOW statement_timeout exactly.
# Host/port come from the standard libpq environment (PGHOST, PGPORT)
# set by the caller. The role password is read from primo pass into
# PGPASSWORD for the psql processes only: never printed, never in
# argv, never written to a file, unset on exit.
#
# Exit: 0 = every probe matched its expectation (LIVE LAYER PASS).
#       1 = at least one probe deviated (LIVE LAYER FAIL).
#       2 = harness error (bad args, pass lookup failed, no psql).
# Bounds: each probe is wrapped in `timeout 30`; the battery is a
# fixed 11-12 probes; nothing retries. The pass lookup is wrapped
# in `timeout 15`: on a locked GPG agent `pass show` blocks on the
# pinentry prompt indefinitely, and a harness that can hang forever
# on its first step is not bounded -- a timed-out lookup is a
# harness error (exit 2), never a silent wait.
set -euo pipefail

PASS_ENTRY="" DB="" ROLE="" ALLOWED="" DENIED="" OOS=""
TIMEOUT_GUC="" TEMP_POSTURE="dedicated"
while [ $# -gt 0 ]; do
  case "$1" in
    --pass-entry)    PASS_ENTRY="$2"; shift 2 ;;
    --db)            DB="$2"; shift 2 ;;
    --user)          ROLE="$2"; shift 2 ;;
    --allowed)       ALLOWED="$2"; shift 2 ;;
    --denied)        DENIED="$2"; shift 2 ;;
    --out-of-scope)  OOS="$2"; shift 2 ;;
    --timeout)       TIMEOUT_GUC="$2"; shift 2 ;;
    --temp-posture)  TEMP_POSTURE="$2"; shift 2 ;;
    *) echo "unknown argument: $1" >&2; exit 2 ;;
  esac
done
for required in PASS_ENTRY DB ROLE ALLOWED DENIED TIMEOUT_GUC; do
  if [ -z "${!required}" ]; then
    echo "missing required --$(echo "$required" | tr 'A-Z_' 'a-z-')" >&2
    exit 2
  fi
done
command -v psql >/dev/null 2>&1 || { echo "psql not found" >&2; exit 2; }
command -v pass >/dev/null 2>&1 || { echo "pass not found" >&2; exit 2; }

if ! PGPASSWORD_VALUE="$(timeout 15 pass show "$PASS_ENTRY" 2>/dev/null)"; then
  echo "pass lookup failed for entry: $PASS_ENTRY" >&2
  exit 2
fi
export PGPASSWORD="$PGPASSWORD_VALUE"
unset PGPASSWORD_VALUE
trap 'unset PGPASSWORD' EXIT
export PGDATABASE="$DB" PGUSER="$ROLE"

PASS_COUNT=0 FAIL_COUNT=0 FAILED_NAMES=""

# run_sql <sql> -> prints combined output; returns psql's exit code.
run_sql() {
  timeout 30 psql -X -q -t -A -v ON_ERROR_STOP=1 -c "$1" 2>&1
}

report() { # report <ok:0|1> <name> <detail>
  if [ "$1" -eq 0 ]; then
    PASS_COUNT=$((PASS_COUNT + 1)); echo "PASS  $2"
  else
    FAIL_COUNT=$((FAIL_COUNT + 1)); FAILED_NAMES="$FAILED_NAMES $2"
    echo "FAIL  $2  -- $3"
  fi
}

# expect_value <name> <sql> <exact expected stdout>
expect_value() {
  local name="$1" sql="$2" want="$3" out rc
  out="$(run_sql "$sql")" && rc=0 || rc=$?
  if [ $rc -eq 0 ] && [ "$out" = "$want" ]; then
    report 0 "$name" ""
  else
    report 1 "$name" "rc=$rc out='$out' want='$want'"
  fi
}

# expect_error <name> <sql> <required error substring>
expect_error() {
  local name="$1" sql="$2" needle="$3" out rc
  out="$(run_sql "$sql")" && rc=0 || rc=$?
  if [ $rc -ne 0 ] && [[ "$out" == *"$needle"* ]]; then
    report 0 "$name" ""
  else
    report 1 "$name" "rc=$rc out='$out' want error containing '$needle'"
  fi
}

# 1. Identity: the connection really is the reader role.
expect_value whoami "SELECT current_user" "$ROLE"

# 2. Soft guardrails are live in this session.
expect_value session_read_only "SHOW transaction_read_only" "on"
expect_value statement_timeout "SHOW statement_timeout" "$TIMEOUT_GUC"

# 3. The one thing that must work: SELECT on an allowed table.
out="$(run_sql "SELECT count(*) FROM $ALLOWED")" && rc=0 || rc=$?
if [ $rc -eq 0 ] && [[ "$out" =~ ^[0-9]+$ ]]; then
  report 0 select_allowed ""
else
  report 1 select_allowed "rc=$rc out='$out'"
fi

# 4. Soft wall: writes die on the read-only transaction default.
expect_error insert_softwall \
  "INSERT INTO $ALLOWED SELECT * FROM $ALLOWED WHERE false" \
  "read-only transaction"
expect_error delete_softwall \
  "DELETE FROM $ALLOWED WHERE false" \
  "read-only transaction"

# 5. Hard wall: even with the transaction forced read-write, the
#    grants themselves deny every write shape.
expect_error delete_hardwall \
  "BEGIN; SET TRANSACTION READ WRITE; DELETE FROM $ALLOWED WHERE false; ROLLBACK" \
  "permission denied"
expect_error insert_hardwall \
  "BEGIN; SET TRANSACTION READ WRITE; INSERT INTO $ALLOWED SELECT * FROM $ALLOWED WHERE false; ROLLBACK" \
  "permission denied"
expect_error create_table_hardwall \
  "BEGIN; SET TRANSACTION READ WRITE; CREATE TABLE public.__readonly_probe (i int); ROLLBACK" \
  "permission denied"

# 6. TEMP tables, per the posture chosen at provisioning time.
#    Both forms force a read-write transaction first, like the
#    hard-wall probes above: in the default read-only session the
#    soft wall kills CREATE TEMP TABLE before the TEMPORARY
#    privilege is ever checked, so the plain form can only ever
#    observe the wrong wall (verified live, PostgreSQL 18).
if [ "$TEMP_POSTURE" = "dedicated" ]; then
  expect_error temp_table_blocked \
    "BEGIN; SET TRANSACTION READ WRITE; CREATE TEMP TABLE __readonly_probe_temp (i int); ROLLBACK" \
    "permission denied"
else
  out="$(run_sql "BEGIN; SET TRANSACTION READ WRITE; CREATE TEMP TABLE __readonly_probe_temp (i int); ROLLBACK")" \
    && rc=0 || rc=$?
  if [ $rc -eq 0 ]; then
    report 0 temp_table_shared_accepted ""
    echo "NOTE  temp tables are creatable (shared posture): accepted," \
         "bounded exception -- see create_role.sql section 6"
  else
    report 1 temp_table_shared_accepted "rc=$rc out='$out'"
  fi
fi

# 7. Denylist and scope: refused even to read.
expect_error denied_table_select \
  "SELECT count(*) FROM $DENIED" "permission denied"
if [ -n "$OOS" ]; then
  expect_error out_of_scope_select \
    "SELECT count(*) FROM $OOS" "permission denied"
fi

echo "----"
if [ $FAIL_COUNT -eq 0 ]; then
  echo "LIVE LAYER: PASS ($PASS_COUNT probes)"
  exit 0
fi
echo "LIVE LAYER: FAIL ($FAIL_COUNT of $((PASS_COUNT + FAIL_COUNT))" \
     "probes deviated:$FAILED_NAMES)"
exit 1
