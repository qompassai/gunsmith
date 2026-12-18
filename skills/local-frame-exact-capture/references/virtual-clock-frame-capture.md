# Virtual-Clock Frame-Exact Capture — estate spec of record

Status: SPEC OF RECORD, landed 2026-12-13 by the X-review adoptions
bundle lane (Owner commission 2026-12-13 06:00 PT), items D-3 + Q-2a.
Implementation: `../scripts/frame_capture.mjs` (estate-written, fresh).

## Attribution

The technique is adapted from **Moh4696/open-3d-skills** (MIT),
HEAD `abb53d23`, `skills/frame-capture/`, as re-derived in the X
tier-list review (`~/workspace/x-tier-list-review-20261213/drafts/virtual-clock-frame-capture.md`).
The estate implementation is written fresh; no source code is copied.

> MIT License — Copyright (c) the open-3d-skills contributors.
> Permission is hereby granted, free of charge, to any person
> obtaining a copy of this software and associated documentation
> files (the "Software"), to deal in the Software without
> restriction, including without limitation the rights to use, copy,
> modify, merge, publish, distribute, sublicense, and/or sell copies
> of the Software, and to permit persons to whom the Software is
> furnished to do so, subject to the following conditions: the above
> copyright notice and this permission notice shall be included in
> all copies or substantial portions of the Software. THE SOFTWARE IS
> PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED.

## Problem

Estate clip export and verdict packs are built on deterministic
frames, but capturing a *web-adjacent surface* (a page, a web view, a
browser-rendered scene) at an exact frame rate by wall-clock screen
recording is not frame-exact: dropped and duplicated frames are
silent, and the artefact cannot be gated against a frozen spec.

## Technique

### 1. Replace the clocks before anything runs

The capture driver injects a virtual clock into the page **before
any of the page's own scripts execute**, via CDP
`Page.addScriptToEvaluateOnNewDocument`. The clock overrides every
time source the page can observe:

- `performance.now()` → virtual time in milliseconds;
- `Date.now()` → a fixed epoch base + virtual time;
- `requestAnimationFrame(cb)` → callbacks are queued, never fired by
  the browser's real frame loop;
- `setTimeout` / `setInterval` (and their clear counterparts) →
  timers scheduled against virtual time, fired by the stepper.

Virtual time is kept as an **integer step count**; the observable
time is `steps × (1000 / fps)` milliseconds. Frame *k* therefore sits
at exactly *k*/fps seconds — there is no floating-point accumulation
drift across a long capture.

The injected clock exposes:

```js
window.__vc = {
  now(),          // virtual milliseconds (steps * 1000/fps)
  timeSeconds(),  // virtual seconds
  step(n = 1),    // advance n steps, firing due timers + queued rAF
  tick(),         // fire due timers + queued rAF at the current time
  fps,            // the capture rate
  steps,          // current step count
  pendingRaf,     // queued rAF callbacks not yet fired
};
```

### 2. Step exactly; gate on the ready flag

One step = one frame, by construction:

1. Frame 0: `__vc.tick()` fires the page's initial timers/rAF at
   virtual t = 0.
2. Each later frame: `__vc.step(1)` advances the clock by exactly
   1/fps, fires timers due at the new time, then fires the queued
   rAF callbacks with the new timestamp.
3. After each step the driver waits for the page's **ready flag**,
   `window.__frameReady === true` (polled, with a timeout — a page
   that never readies fails the capture loudly, never silently).
4. Only then is one PNG captured (`Page.captureScreenshot`).

**Page-side contract.** A page signals that it has finished rendering
a frame by setting `window.__frameReady = true` after its render.
Pages that render inside `requestAnimationFrame` callbacks need no
code: the clock's auto-ready sets the flag at the end of any tick
that fired at least one rAF callback. A page that renders outside
rAF (e.g. after an async decode) manages the flag itself:

```html
<script>
  // Client snippet for hand-managed pages: render, then signal.
  function renderFrame() {
    drawScene(window.__vc ? window.__vc.timeSeconds() : performance.now() / 1000);
    window.__frameReady = true; // capture driver may now take the frame
  }
</script>
```

The driver clears the flag before each step, so a stale flag can
never release a capture early.

### 3. Serve correctly — the Range requirement

The page is served over HTTP by a **Range-capable** static server.
A plain static server that ignores `Range` requests silently breaks
video seeking and media loading — the source technique's named
gotcha. The estate server (built into `frame_capture.mjs`) must:

- answer a bounded range (`Range: bytes=A-B`) with **206 Partial
  Content**, a correct `Content-Range: bytes A-B/SIZE` header, and
  exactly the requested bytes;
- answer a suffix range (`bytes=-N`) with the last N bytes, 206;
- answer an out-of-range request with 416 and
  `Content-Range: bytes */SIZE`;
- send `Accept-Ranges: bytes` on 200 and 206 responses.

Verified 2026-12-13 against the shipped server: `bytes=100-199` on a
1000-byte file → 206, `Content-Range: bytes 100-199/1000`, 100 bytes
returned; `bytes=-50` → 206, `bytes 950-999/1000`; no Range → 200
with `Accept-Ranges: bytes`.

### 4. Compare — the labelled comparison builder

A labelled comparison builder is part of the tool, not an
afterthought: `scripts/compare_sheet.py` pairs frame N of a source
sequence with frame N of a captured sequence (sorted `frame-*.png`
order, evenly spaced subset when the sequence is long) and renders a
contact sheet with per-pair labels (frame index + sequence label).
`frame_capture.mjs --compare-dir DIR` invokes it automatically and
records the sheet in the manifest. Use it to eyeball frame alignment
between a source and a capture — e.g. virtual-clock frames against
the wall-clock control's frames.

### 5. Manifest

Every capture writes `capture-manifest.json`:

- `mode` (`virtual` | `wall`), `fps`, page, viewport;
- per frame: `index`, `file`, `virtualSeconds` (k/fps) with
  `virtualNumerator`/`virtualDenominator` carrying the exact
  rational, `pageNowMs` (what the page itself observed via
  `performance.now()`), `wallMs` (host wall timestamp, for
  comparison), `sha256` of the PNG bytes;
- `intervalStatsMs` (count/min/max/mean/stddev of inter-frame wall
  intervals) — the numbers that convict the wall-clock control.

## Estate application

- lumen/torogao web-adjacent surfaces and any browser-rendered
  verdict material: frame-exact 60 fps capture for verdict packs and
  clip export, replacing wall-clock recording wherever it is used.
- Adjacent to the parity programme's AP-14 (presentation rate /
  deliverable-format): this technique is the capture-side complement
  for web surfaces; AP-14's native deliverable path is unaffected.

## Measured gate (2026-12-13, fixture `../fixtures/virtual-clock-fixture.html`)

Fixture: canvas animation whose drawn state is a pure function of
`performance.now()` (rotating bar at 1 rev/s, dot at 3 rev/s, frame
counter text). Runtime: Node v24.22.1, chrome-headless-shell
(chromium_headless_shell-1248), 800×600.

| Check | Result |
|---|---|
| Virtual run frame count | exactly 60 PNGs for `--frames 60` |
| Virtual timestamps | exactly k/60 — max deviation 1.1e-13 across `virtualSeconds` and page-observed `pageNowMs` (double representation of the exact rational) |
| Animation advanced | 60/60 unique frame hashes; all 59 consecutive pairs pixel-different (min sum-abs-diff 397158, grayscale) |
| Determinism | second identical run: 60/60 frames byte-identical (SHA-256) |
| Range server | 206 + correct `Content-Range` on bounded and suffix ranges (see §3) |
| **Positive control** (`--mode wall`, same page, nominal 1 s) | **9 frames** captured; inter-frame wall intervals min 81 ms, max 222 ms, mean 124.12 ms, stddev 40.61 ms — neither 60 frames nor uniform 16.67 ms spacing |

The control is the point: measured the same way, the manual
wall-clock workflow demonstrably fails the exactness the virtual
clock achieves by construction.
