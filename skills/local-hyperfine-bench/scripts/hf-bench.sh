#!/bin/sh
# hf-bench.sh — the estate bench convention, executable form.
# Usage: hf-bench.sh NAME OUTDIR -- COMMAND [ARGS...]
# Runs hyperfine with the convention flags (--warmup 3 --min-runs 10,
# JSON export with per-run peak memory) and writes OUTDIR/NAME.json
# (the evidence) plus OUTDIR/NAME.txt (the console summary).
# Env: HYPERFINE_BIN (binary override), HF_FLAKE (flake ref for
# `nix run`, default: the primo seat flake), HF_WARMUP, HF_MIN_RUNS.
# A benchmarked command that exits non-zero fails the bench (exit != 0,
# no JSON) — that is the convention, never pass --ignore-failure here.
set -eu

if [ $# -lt 4 ]; then
  echo "usage: hf-bench.sh NAME OUTDIR -- COMMAND [ARGS...]" >&2
  exit 2
fi
name=$1; outdir=$2; shift 2
[ "$1" = "--" ] || { echo "hf-bench: expected -- before COMMAND" >&2; exit 2; }
shift
# hyperfine takes the benchmarked command as ONE string argument.
cmd="$*"
mkdir -p "$outdir"

if [ -n "${HYPERFINE_BIN:-}" ]; then
  hf=$HYPERFINE_BIN
else
  flake=${HF_FLAKE:-"$HOME/.local/share/pax/hyperfine-20261206/flake"}
  hf="nix run $flake#hyperfine --"
fi

# No pipe to tee: the bench's exit code must survive (a failing command
# fails the bench). Write the summary, then print it.
rc=0
# shellcheck disable=SC2086
$hf --warmup "${HF_WARMUP:-3}" --min-runs "${HF_MIN_RUNS:-10}" \
  --export-json "$outdir/$name.json" -- "$cmd" > "$outdir/$name.txt" 2>&1 || rc=$?
cat "$outdir/$name.txt"
exit $rc
