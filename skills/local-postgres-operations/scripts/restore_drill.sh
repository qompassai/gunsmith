#!/usr/bin/env bash
# Prove point-in-time recovery on a throwaway PostgreSQL cluster.
# Builds a primary, archives its log, takes a base backup, makes a mistake,
# and restores to the moment before it. Touches nothing outside its own folder.
set -euo pipefail

if (( $# != 1 )); then
  printf 'usage: restore_drill.sh EMPTY_OR_NEW_FOLDER\n' >&2
  exit 2
fi
mkdir -p -- "$1"
root=$(cd -- "$1" && pwd -P)
if [[ -n $(ls -A -- "$root") || $root == *[\'\"%\\\ ]* || ${#root} -gt 80 ]]; then
  printf 'refused: %s must be empty, under 80 characters, without spaces or quotes\n' "$root" >&2
  exit 2
fi
unset PGHOST PGPORT PGDATA PGSERVICE PGUSER PGDATABASE PGOPTIONS PGPASSWORD
umask 077
mkdir "$root/archive" "$root/sock"
export PGHOST=$root/sock PGDATABASE=postgres PGUSER=drill

stop_all() {
  local data
  for data in "$root/primary" "$root/restored"; do
    if [[ -f $data/postmaster.pid ]]; then
      pg_ctl -D "$data" -m immediate -w stop >/dev/null 2>&1 || true
    fi
  done
}
trap stop_all EXIT

query() { psql -XqAt -v ON_ERROR_STOP=1 -p "$1" -c "$2"; }

initdb -D "$root/primary" -U drill -A trust --no-sync >/dev/null
cat >>"$root/primary/postgresql.conf" <<CONF
listen_addresses = ''
unix_socket_directories = '$root/sock'
archive_mode = on
archive_command = 'test ! -f "$root/archive/%f" && cp "%p" "$root/archive/%f"'
CONF
pg_ctl -D "$root/primary" -o '-p 55431' -l "$root/primary.log" -w start >/dev/null

query 55431 'CREATE TABLE dive (id int PRIMARY KEY, depth int NOT NULL CHECK (depth >= 0))'
query 55431 'INSERT INTO dive SELECT n, n % 40 FROM generate_series(1, 1000) n'
pg_basebackup -p 55431 -D "$root/restored" -X none -c fast --no-sync 2>/dev/null
pg_verifybackup --no-parse-wal "$root/restored" >/dev/null
printf 'backup taken and verified\n'

query 55431 'INSERT INTO dive VALUES (1001, 12)'
query 55431 "SELECT pg_create_restore_point('before_mistake')" >/dev/null
query 55431 'DELETE FROM dive WHERE depth < 30'
segment=$(query 55431 'SELECT pg_walfile_name(pg_switch_wal())')
for (( tries = 0; tries < 100; tries++ )); do
  if [[ -f $root/archive/$segment ]]; then break; fi
  sleep 0.1
done
[[ -f $root/archive/$segment ]] || { printf 'the log never reached the archive\n' >&2; exit 1; }
printf 'rows after the mistake:  %s\n' "$(query 55431 'SELECT count(*) FROM dive')"

cat >>"$root/restored/postgresql.conf" <<CONF
archive_mode = off
restore_command = 'cp "$root/archive/%f" "%p"'
recovery_target_name = 'before_mistake'
recovery_target_action = 'promote'
CONF
touch "$root/restored/recovery.signal"
started=$SECONDS
pg_ctl -D "$root/restored" -o '-p 55432' -l "$root/restored.log" -w start >/dev/null
for (( tries = 0; tries < 300; tries++ )); do
  if [[ $(query 55432 'SELECT pg_is_in_recovery()') == f ]]; then break; fi
  sleep 0.1
done
rows=$(query 55432 'SELECT count(*) FROM dive')
last=$(query 55432 'SELECT count(*) FROM dive WHERE id = 1001')
printf 'rows after the restore:  %s\n' "$rows"
if [[ $rows != 1001 || $last != 1 ]]; then
  printf 'FAIL: the restore did not reach the moment before the mistake\n' >&2
  exit 1
fi
printf 'PASS: recovered, with the last good write, in %ss\n' "$(( SECONDS - started ))"
