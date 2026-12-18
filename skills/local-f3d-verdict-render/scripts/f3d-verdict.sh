#!/bin/bash
# f3d-verdict.sh — render verdict-pack stills of a mesh with F3D presets.
#
# The wrapper exists because raw f3d lies by omission: it can exit 0
# having written nothing (GL init failure, proven on primo 2026-12-06).
# Every render here is verified by pngcheck.py (decoded pixels, not the
# exit code) before it counts as produced. Any failure is loud:
# non-zero exit, reason on stderr, no silent empty images.
#
# Usage:
#   f3d-verdict.sh MESH PRESET OUTDIR
#   f3d-verdict.sh MESH turntable OUTDIR        (8 stills)
#   f3d-verdict.sh --list                       (preset names)
#
# Env:
#   F3D_BIN   f3d binary (default: the primo seat's upstream 4.0.1)
#   F3D_RES   square resolution in px (default: 1000)
#
# Presets are content-free: camera, debug view, background. They name
# no asset, character, or project. See the skill's SKILL.md for the
# preset table and what each view is for.
set -euo pipefail

F3D_BIN="${F3D_BIN:-$HOME/.local/share/pax/f3d-20261206/upstream/bin/f3d}"
RES="${F3D_RES:-1000}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PNGCHECK="$SCRIPT_DIR/pngcheck.py"

# Common, pinned render surface: no user config (a stray f3d config on
# the host changes framing/overlays — proven on primo), EGL headless
# backend, fixed background, FXAA.
COMMON=(--no-config --rendering-backend=egl
        --resolution="${RES},${RES}"
        --background-color=#303030
        --anti-aliasing=fxaa)

preset_args() {
  case "$1" in
    front)         echo "--camera-azimuth-angle=0 --camera-elevation-angle=0" ;;
    three-quarter) echo "--camera-azimuth-angle=-35 --camera-elevation-angle=12" ;;
    profile-l)     echo "--camera-azimuth-angle=90 --camera-elevation-angle=0" ;;
    profile-r)     echo "--camera-azimuth-angle=-90 --camera-elevation-angle=0" ;;
    back)          echo "--camera-azimuth-angle=180 --camera-elevation-angle=0" ;;
    top)           echo "--camera-azimuth-angle=0 --camera-elevation-angle=75" ;;
    edges)         echo "--camera-azimuth-angle=0 --camera-elevation-angle=0 --edges --line-width=2" ;;
    normals)       echo "--camera-azimuth-angle=0 --camera-elevation-angle=0 --coloring-mode=direct --coloring-array=NORMAL" ;;
    normal-glyphs) echo "--camera-azimuth-angle=0 --camera-elevation-angle=0 --normal-glyphs" ;;
    depth)         echo "--camera-azimuth-angle=0 --camera-elevation-angle=0 --display-depth" ;;
    armature)      echo "--camera-azimuth-angle=-35 --camera-elevation-angle=12 --armature" ;;
    *) return 1 ;;
  esac
}

PRESETS="front three-quarter profile-l profile-r back top edges normals normal-glyphs depth armature turntable"

die() { echo "f3d-verdict: ERROR: $*" >&2; exit 1; }

if [[ "${1:-}" == "--list" ]]; then
  echo "$PRESETS" | tr ' ' '\n'
  exit 0
fi

[[ $# -eq 3 ]] || die "usage: f3d-verdict.sh MESH PRESET OUTDIR"
MESH="$1"; PRESET="$2"; OUTDIR="$3"

[[ -f "$MESH" ]] || die "mesh not found: $MESH"
[[ -x "$F3D_BIN" ]] || die "f3d binary not found/executable: $F3D_BIN (set F3D_BIN)"
[[ -f "$PNGCHECK" ]] || die "pngcheck.py missing beside this script: $PNGCHECK"
mkdir -p "$OUTDIR"

STEM="$(basename "$MESH")"
STEM="${STEM%.*}"

render_one() {
  local name="$1"; shift
  local out="$OUTDIR/${STEM}-${name}.png"
  rm -f "$out"
  # f3d's own exit code is NOT trusted; the PNG check below is the gate.
  "$F3D_BIN" "$MESH" "${COMMON[@]}" "$@" --output="$out" >/dev/null 2>&1 || true
  [[ -s "$out" ]] || die "render produced no file (f3d failed silently?): preset=$name mesh=$MESH out=$out"
  python3 "$PNGCHECK" "$out" >/dev/null || die "render failed pixel check: preset=$name out=$out"
  echo "$out"
}

if [[ "$PRESET" == "turntable" ]]; then
  for az in 000 045 090 135 180 225 270 315; do
    render_one "turn-${az}" --camera-azimuth-angle=$((10#$az)) --camera-elevation-angle=10
  done
else
  args="$(preset_args "$PRESET")" || die "unknown preset: $PRESET (known: $PRESETS)"
  # shellcheck disable=SC2086
  render_one "$PRESET" $args
fi
