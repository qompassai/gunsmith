#!/usr/bin/env bash
# reframe@1 — fit a clip to an exact frame size, by pad, crop, or
# blurred fill, with optional constant-fps conform.
#
# Adapted in shape from kajisho5/ffmpeg-skill's fit.py (MIT; see
# references/UPSTREAM.md): one named tool for aspect/size fitting,
# plan-before-encode with fingerprinted inputs, destination
# protection. This is the estate's bash reference implementation of
# guide sections 22-24.
#
# Usage: reframe.sh [--mode pad|crop|blur] [--size WxH] [--fps N]
#                   [--plan FILE | --execute-plan FILE] [--overwrite]
#                   INPUT OUTPUT
# Contract (input):  one video stream, any codec; audio optional
#                    (its absence is recorded, not silently dropped).
# Contract (output): MP4, H.264 High, yuv420p, BT.709 tv, exactly
#                    WxH at the stated fps (source fps if --fps is
#                    omitted); audio AAC stereo 48 kHz when present.
#                    Quality is explicit: CRF/PRESET constants below.
# Plan mode:         --plan writes the plan (argv + input SHA-256)
#                    and runs NO ffmpeg; --execute-plan re-checks the
#                    fingerprint and refuses if the input changed.
# Protection:        OUTPUT equal to INPUT is refused; an existing
#                    OUTPUT is refused without --overwrite.
# Exit codes: 0 ok, 1 error/refusal, 2 usage.
# Requires: ffmpeg, ffprobe, sha256sum, bash 4.4+.

set -euo pipefail

readonly CRF=18
readonly PRESET=medium
readonly AUDIO_BITRATE=160k
readonly TIMEOUT_SECS=600

die() { printf 'error: %s\n' "$*" >&2; exit 1; }

usage() {
    printf 'usage: reframe.sh [--mode pad|crop|blur] [--size WxH] [--fps N]\n' >&2
    printf '                    [--plan FILE | --execute-plan FILE] [--overwrite]\n' >&2
    printf '                    INPUT OUTPUT\n' >&2
    exit 2
}

# build_vf MODE W H FPS — the -vf chain for pad/crop.
build_vf() {
    local mode="$1" w="$2" h="$3" fps="$4" chain=""
    case "$mode" in
        pad)
            chain="scale=${w}:${h}:force_original_aspect_ratio=decrease"
            chain+=",pad=${w}:${h}:(ow-iw)/2:(oh-ih)/2"
            ;;
        crop)
            chain="scale=${w}:${h}:force_original_aspect_ratio=increase"
            chain+=",crop=${w}:${h}"
            ;;
        *) die "build_vf: mode not a -vf chain: $mode" ;;
    esac
    chain+=",setsar=1"
    [[ -n "$fps" ]] && chain="fps=${fps},${chain}"
    chain+=",format=yuv420p"
    printf '%s' "$chain"
}

# build_fc W H FPS — the -filter_complex graph for blur fill; the
# result is labelled [vout].
build_fc() {
    local w="$1" h="$2" fps="$3" head="[0:v]"
    [[ -n "$fps" ]] && head="[0:v]fps=${fps},"
    local graph="${head}split[a][b]"
    graph+=";[a]scale=${w}:${h}:force_original_aspect_ratio=increase"
    graph+=",crop=${w}:${h},gblur=sigma=20[bg]"
    graph+=";[b]scale=${w}:${h}:force_original_aspect_ratio=decrease[fg]"
    graph+=";[bg][fg]overlay=(W-w)/2:(H-h)/2,setsar=1,format=yuv420p[vout]"
    printf '%s' "$graph"
}

main() {
    local mode="pad" size="720x1280" fps="" plan_file="" exec_plan=""
    local overwrite=0 input="" output=""
    while (( $# > 0 )); do
        case "$1" in
            --mode) mode="$2"; shift 2 ;;
            --size) size="$2"; shift 2 ;;
            --fps) fps="$2"; shift 2 ;;
            --plan) plan_file="$2"; shift 2 ;;
            --execute-plan) exec_plan="$2"; shift 2 ;;
            --overwrite) overwrite=1; shift ;;
            --) shift; break ;;
            -*) printf 'error: unknown option: %s\n' "$1" >&2; usage ;;
            *) break ;;
        esac
    done
    (( $# == 2 )) || usage
    input="$1"; output="$2"

    for tool in ffmpeg ffprobe sha256sum; do
        command -v "$tool" >/dev/null || die "required tool missing: $tool"
    done

    if [[ -n "$exec_plan" ]]; then
        [[ -f "$exec_plan" ]] || die "plan missing: $exec_plan"
        [[ -f "$input" ]] || die "input missing: $input"
        # Fingerprint first: a plan executes only against the input
        # it was planned on (plan_inputs_changed refusal, section 24).
        local planned_hash current_hash
        planned_hash=$(awk -F= '$1=="input_sha256"{print $2}' "$exec_plan")
        current_hash=$(sha256sum "$input" | awk '{print $1}')
        [[ "$current_hash" == "$planned_hash" ]] \
            || die "plan_inputs_changed: input hash differs from the plan's fingerprint"
        mode=$(awk -F= '$1=="mode"{print $2}' "$exec_plan")
        size=$(awk -F= '$1=="size"{print $2}' "$exec_plan")
        fps=$(awk -F= '$1=="fps"{print $2}' "$exec_plan")
    fi

    [[ "$size" =~ ^[0-9]+x[0-9]+$ ]] || die "size must be WxH: $size"
    local width="${size%x*}" height="${size#*x}"
    (( width % 2 == 0 && height % 2 == 0 )) \
        || die "yuv420p needs even dimensions: $size"
    case "$mode" in pad|crop|blur) ;; *) die "unknown mode: $mode" ;; esac

    [[ -f "$input" ]] || die "input missing: $input"

    # Source protection (section 24): never write onto a declared
    # input; never replace an existing output without consent.
    local in_abs out_abs
    in_abs=$(readlink -f "$input")
    out_abs=$(readlink -f "$output" 2>/dev/null || printf '%s' "$output")
    [[ "$in_abs" != "$out_abs" ]] \
        || die "destination matches a declared input: refused"
    if [[ -e "$output" && "$overwrite" != 1 && -z "$plan_file" ]]; then
        die "output exists (pass --overwrite to replace it): $output"
    fi

    # Pre-probe: a video stream must exist; audio is optional.
    ffprobe -v error -select_streams v:0 \
        -show_entries stream=codec_name -of csv=p=0 "$input" \
        | grep -q . || die "no video stream: $input"
    local has_audio=0
    if ffprobe -v error -select_streams a:0 \
            -show_entries stream=codec_name -of csv=p=0 "$input" \
            | grep -q .; then
        has_audio=1
    fi
    local input_hash
    input_hash=$(sha256sum "$input" | awk '{print $1}')

    # Build the full argv once; plan mode prints exactly this array.
    local -a argv=(ffmpeg -v warning -i "$input")
    if [[ "$mode" == "blur" ]]; then
        argv+=(-filter_complex "$(build_fc "$width" "$height" "$fps")"
               -map "[vout]")
    else
        argv+=(-map 0:v:0 -vf "$(build_vf "$mode" "$width" "$height" "$fps")")
    fi
    if (( has_audio == 1 )); then
        argv+=(-map "0:a:0?")
    fi
    argv+=(
        -c:v libx264 -profile:v high -crf "$CRF" -preset "$PRESET"
        -colorspace bt709 -color_primaries bt709 -color_trc bt709
        -color_range tv
    )
    if (( has_audio == 1 )); then
        argv+=(-c:a aac -b:a "$AUDIO_BITRATE" -ac 2 -ar 48000)
    fi
    argv+=(-movflags +faststart -y "$output")

    if [[ -n "$plan_file" ]]; then
        # Plan mode: fingerprint + argv, and NO ffmpeg run, NO output.
        {
            printf 'tool=reframe@1\n'
            printf 'input=%s\n' "$input"
            printf 'input_sha256=%s\n' "$input_hash"
            printf 'output=%s\n' "$output"
            printf 'mode=%s\n' "$mode"
            printf 'size=%s\n' "$size"
            printf 'fps=%s\n' "$fps"
            printf 'argv='
            printf '%q ' "${argv[@]}"
            printf '\n'
        } > "$plan_file" || die "cannot write plan: $plan_file"
        printf 'reframe@1 plan written: %s (no ffmpeg run, no output written)\n' \
            "$plan_file"
        return 0
    fi

    # Write to scratch, validate, then move into place (section 15):
    # a failed run never leaves a partial file at the deliverable path.
    # The scratch name keeps the real extension: ffmpeg picks the
    # muxer from it, and an extensionless scratch name is refused.
    ffmpeg -version | head -1 >&2   # run record: version line
    local tmp_out
    case "$output" in
        *.*) tmp_out="${output%.*}.partial.$$.${output##*.}" ;;
        *)   tmp_out="${output}.partial.$$.mp4" ;;
    esac
    local -a run_argv=("${argv[@]}")
    run_argv[$((${#run_argv[@]} - 1))]="$tmp_out"
    timeout "$TIMEOUT_SECS" "${run_argv[@]}" \
        || { rm -f "$tmp_out"; die "reframe failed: $input"; }

    # Post-probe against the output contract, field by field
    # (ffprobe's csv field order is its own; never string-compare it).
    local probe_out
    probe_out=$(ffprobe -v error -select_streams v:0 \
        -show_entries stream=codec_name,width,height,pix_fmt,color_space,color_range \
        -of default=noprint_wrappers=1 "$tmp_out") \
        || { rm -f "$tmp_out"; die "post-probe failed"; }
    local field
    for field in "codec_name=h264" "width=${width}" "height=${height}" \
                 "pix_fmt=yuv420p" "color_space=bt709" "color_range=tv"; do
        grep -qx "$field" <<< "$probe_out" \
            || { rm -f "$tmp_out"; die "output off-contract: want ${field}; probe: ${probe_out}"; }
    done
    mv -- "$tmp_out" "$output" || die "cannot move output into place: $output"

    local output_hash
    output_hash=$(sha256sum "$output" | awk '{print $1}')
    printf 'reframe@1 input_sha256=%s output_sha256=%s mode=%s size=%s audio=%s out=%s\n' \
        "$input_hash" "$output_hash" "$mode" "$size" "$has_audio" "$output"
}

if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
    main "$@"
fi
