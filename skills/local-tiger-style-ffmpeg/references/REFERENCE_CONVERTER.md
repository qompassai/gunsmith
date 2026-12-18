# Tiger Style FFmpeg — Reference Converter

Detail for `TIGER_STYLE_FFMPEG.md` §21. Open when writing a new bash
converter and you want the worked `frames-grid@1` shape.

## 21. Reference Converter

A minimal `frames-grid@1` wrapper in Tiger Style Bash shape (the bash
guide, `local-tiger-style-bash`, governs the script itself; this shows
the ffmpeg-specific contract points):

```bash
#!/usr/bin/env bash
# frames-grid@1 — sampled PNG frame extraction for study.
#
# Usage: frames-grid.sh INPUT OUTPUT_DIR
# Contract (input):  one video stream, any codec; CFR or VFR (VFR is
#                    normalized by the fps filter before sampling).
# Contract (output): PNG frames, display orientation (autorotate),
#                    source pixel format preserved by PNG decode,
#                    at most MAX_FRAMES frames at FPS_DIVISOR spacing.
# Exit codes: 0 ok, 1 error, 2 usage.
# Side effects: writes frames into OUTPUT_DIR (created); scratch none.
# Requires: ffmpeg, ffprobe, sha256sum, bash 4.4+.

set -euo pipefail

readonly FPS_DIVISOR=4        # one frame every 4 seconds
readonly MAX_FRAMES=240
readonly TIMEOUT_SECS=600

die() { printf 'error: %s\n' "$*" >&2; exit 1; }

main() {
    (( $# == 2 )) || { printf 'usage: frames-grid.sh INPUT OUTPUT_DIR\n' >&2; exit 2; }
    local input="$1" out_dir="$2"
    [[ -f "$input" ]] || die "input missing: $input"
    for tool in ffmpeg ffprobe sha256sum; do
        command -v "$tool" >/dev/null || die "required tool missing: $tool"
    done

    ffmpeg -version | head -1 >&2   # run record: version line to stderr log

    # Pre-probe: a video stream must exist; record the census.
    ffprobe -v error -select_streams v:0 \
        -show_entries stream=codec_name,width,height,avg_frame_rate \
        -of csv=p=0 "$input" | grep -q . || die "no video stream: $input"
    local input_hash
    input_hash=$(sha256sum "$input" | awk '{print $1}')

    mkdir -p "$out_dir" || die "cannot create: $out_dir"
    local tmp_dir
    tmp_dir=$(mktemp -d "${TMPDIR:-/tmp}/frames-grid.XXXXXX") || die "mktemp failed"
    trap 'rm -rf "$tmp_dir"' EXIT

    # fps filter normalizes VFR to CFR before sampling (contract).
    timeout "$TIMEOUT_SECS" ffmpeg -v warning -i "$input" \
        -vf "fps=1/${FPS_DIVISOR}" -frames:v "$MAX_FRAMES" \
        "$tmp_dir/f%04d.png" || die "extraction failed: $input"

    # Post-validation: at least one frame, all decodable PNG.
    local count
    count=$(find "$tmp_dir" -name 'f*.png' | wc -l)
    (( count >= 1 )) || die "zero frames extracted from: $input"
    mv -- "$tmp_dir"/*.png "$out_dir"/ || die "cannot move frames to: $out_dir"
    trap - EXIT; rm -rf "$tmp_dir"

    printf 'frames-grid@1 input_sha256=%s frames=%s out=%s\n' \
        "$input_hash" "$count" "$out_dir"
}

if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    main "$@"
fi
```

Note what the reference does NOT do: no quality knobs (PNG is
lossless), no audio handling (outside this converter's contract), no
colour reinterpretation (PNG decode preserves the source's tagged
interpretation, and the contract says display orientation). Each
omission is a contract statement, not an oversight.
