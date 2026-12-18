---
name: local-frame-exact-capture
description: "Use when capturing a web surface — a page, web view, or browser-rendered scene — as an exact frame sequence: frame-exact capture at a fixed rate (60 fps recording by construction, not by wall clock), driven by a virtual clock injected before page scripts run. Applies to verdict pack frames, clip export from web-adjacent surfaces, parity checks of browser-rendered material, and any capture whose frames must be gated against a frozen spec. Replaces wall-clock screen recording, which drops and duplicates frames silently."
license: MIT
metadata:
  content_label: sfw
---

# Frame-Exact Capture (virtual clock)

## References index

- `references/virtual-clock-frame-capture.md` — the estate spec of
  record for the technique: clock replacement before page scripts,
  exact 1/60 s stepping, ready-flag gating, the Range-capable server
  requirement, the page-side ready-flag contract and client snippet,
  and the labelled comparison builder. Read it before changing the
  tool or writing a page meant to be captured.

## When to use

- A verdict pack or clip export needs frames from a web-adjacent
  surface (lumen/torogao web views, browser-rendered scenes, HTML
  fixtures) at an exact frame rate.
- A capture must be reproducible: the same page captured twice must
  yield byte-identical frames so a gate can compare against a frozen
  spec.
- Wall-clock recording is the current route. It is not frame-exact —
  in this skill's gate, the wall-clock control captured 9 frames in
  the nominal 1 s where the virtual-clock run captured exactly 60
  (see the reference spec for the measured interval stats).

Do not use it for native (non-web) surfaces; those go through the
native deliverable path, not a browser.

## Technique summary

1. Serve the page from a Range-capable static server (the tool's
   built-in server answers Range requests with a correct 206; a
   Range-ignoring server silently breaks media loading/seeking).
2. Inject a virtual clock **before any page script runs**
   (`Page.addScriptToEvaluateOnNewDocument`): it overrides
   `performance.now`, `Date.now`, `requestAnimationFrame` scheduling
   and timers, so the page cannot observe real time. Time is kept as
   an integer step count — `now = steps × (1000/fps)` — so frame *k*
   sits at exactly *k*/fps seconds with no accumulation drift.
3. Step exactly 1/fps per frame. After each step, wait for the page
   ready flag (`window.__frameReady`), then capture one PNG via
   `Page.captureScreenshot`. One step = one frame, by construction.
4. Emit `capture-manifest.json` (frame index, exact virtual timestamp
   as numerator/denominator, the page-observed `performance.now()`,
   wall timestamps for comparison, per-frame SHA-256) and, on
   request, a labelled comparison strip against a source sequence.

The page contract: a page signals readiness per frame by setting
`window.__frameReady = true` after rendering. Pages that render
inside `requestAnimationFrame` callbacks need no code — the clock
auto-readies after each tick that fired a rAF callback. The full
contract and a client snippet for hand-managed pages are in the
reference spec.

## Tool usage

```sh
node scripts/frame_capture.mjs --page <file-or-url> --frames N --out DIR \
    [--fps 60] [--mode virtual|wall] [--width 800] [--height 600] \
    [--compare-dir DIR] [--chrome PATH]
```

- `--page`: an HTML file (served from its own directory by the
  built-in Range-capable server) or an `http(s)://` URL (used as-is).
- `--mode wall` is the positive control: no clock injection,
  screenshots in a tight loop for the same nominal duration. Use it
  to demonstrate — with measured interval stats in the manifest —
  that the manual workflow fails the exactness the tool achieves.
- `--compare-dir DIR` builds `comparison.png` in the output dir:
  labelled source-vs-captured pairs via `scripts/compare_sheet.py`
  (also runnable standalone: `python3 scripts/compare_sheet.py
  --a DIR --b DIR --out FILE [--count K]`).
- Runtime: Node ≥ 22 (global WebSocket drives CDP; zero npm
  dependencies) and chrome-headless-shell (default path
  `~/.cache/ms-playwright/chromium_headless_shell-1248/chrome-headless-shell-linux64/chrome-headless-shell`;
  override with `--chrome`). The comparison builder needs python3
  with PIL.

## Worked example / gate

`fixtures/virtual-clock-fixture.html` is the standing fixture: a
canvas animation whose drawn state is a pure function of
`performance.now()` (rotating bar, orbiting dot, frame counter). The
gate, run 2026-12-13:

- Virtual run: exactly 60 PNGs for `--frames 60`; manifest virtual
  timestamps exactly k/60 (max deviation 1.1e-13, i.e. double
  representation of the exact rational); all 60 frames pairwise
  distinct and every consecutive pair pixel-different.
- Determinism: a second identical run produced byte-identical frames
  — 60/60 SHA-256 matches.
- Positive control (`--mode wall`, same page, same nominal 1 s):
  9 frames captured, inter-frame wall intervals min 81 ms / max
  222 ms / mean 124.12 ms / stddev 40.61 ms — neither the count nor
  the spacing is the exact 60 × 16.67 ms the tool achieves.

Re-run the gate after any edit to the tool: two virtual runs plus
one wall run against the fixture, then compare manifests and hashes.

## GPU device pinning — Blender/GPU jobs on primo (standing, 2026-12-16)

Any GPU job on primo (brokered or not) pins itself to its admitted
card **inside the job**; the broker's class admission alone does not
choose the device a renderer actually opens. Primo's cards, PCI
order: GPU0 = GeForce RTX 4070 Laptop (PCI 01:00.0, 10de:2820 —
**the desktop card; a render job must never take it**) and GPU1 =
RTX A6000 (PCI 04:00.0, 10de:2230). An unpinned Eevee job takes the
first GPU its Vulkan context sees — the 4070 — and faulted the
driver twice on 2026-12-16 (NVRM GPU0 vaspace assertions, desktop
wedge, reboot). Record: hatch
`~/workspace/gpu-wedge-prevention-20261216/RECORD.md`; worked
example: the TRELLIS render seat's `run_turntable.sh` /
`run_stills_survey.sh` + the `gpu.init()` assertion in its render
scripts.

Pinning is the second half of the discipline. The first half is
routing — whether a GPU render happens at all: verdict/QA stills
default to F3D or Cycles CPU, GPU0 is never a render target, and
a GPU render runs only as a named exception in the lane brief
([BLOCK: GPU-RENDER-ROUTING]; evidence: hatch
`~/workspace/gpu-wedge-cure-20261216/RECORD.md`, which adds the
third 2026-12-16 wedge — an unpinned Eevee job brokered as
gpu-a6000 that faulted GPU0 the same way, in a seat this
section's cures had not reached). This section governs the jobs
that legitimately remain.

The pin is layered — each layer covers a different consumer, and
the empirical notes below are measured on primo's Blender 5.3.0,
not assumed:

1. **Env mask (for CUDA consumers):** export
   `CUDA_DEVICE_ORDER=PCI_BUS_ID` and `CUDA_VISIBLE_DEVICES=<the
   admitted card's PCI index>` (A6000 = 1). Necessary, **not
   sufficient**: measured — with this mask alone, an Eevee render
   still ran on the 4070. Never present the mask as the pin.
2. **Renderer device (for Blender's Vulkan context):** pass
   `--gpu-device <vendor/device/index> --gpu-device-no-fallback`.
   The no-fallback flag makes a wrong or drifted triple fail fast
   instead of silently rendering on the wrong GPU.
3. **Resolve the triple by name, never hardcode the index:** the
   enumeration index **drifts with the job's own env** (the A6000
   enumerated as `10de/2230/2` with no mask set, `10de/2230/1` with
   the CUDA mask set). Pre-flight under the job's final env:
   `blender -b --factory-startup -noaudio --gpu-device help`, take
   the Device-ID on the line whose PCI vendor/device matches the
   admitted card **and** whose name matches the card's name
   (`RTX A6000`); abort loudly if no line matches both.
4. **Assert by name in-process before the first frame:** after
   scene setup, `import gpu; gpu.init()` then require the admitted
   card's name in `gpu.platform.renderer_get()`; raise otherwise.
   A pin that is not asserted is a hope.
5. **Cycles jobs** pin through the same env mask plus the Cycles
   device preferences (`compute_device_type` + per-device `use`
   flags set from the mask) — never Blender's default enumeration.

Companions from the same package: the heavy broker's nvidia-smi
probes run under a hard timeout with the class-lock fd closed, and
a timed-out probe marks the GPU class WEDGED (admissions refuse by
name until a probe succeeds); `gpu-unwedge <broker-job-id>` (primo
`~/.local/bin/`) kills a job's process tree by the broker-recorded
pgid after cmdline verification — never pattern-kill GPU jobs.

