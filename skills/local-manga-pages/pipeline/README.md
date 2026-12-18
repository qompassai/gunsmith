# Manga Page Pipeline — pilot

Deterministic, code-first manga/doujin page production:

**page spec (JSON data) → panel art (generated or existing) → composition
script → finished page PNG.** No hand steps. Re-running the composition
script on the same spec + art produces a byte-identical page (pure PIL,
fixed draw order, no timestamps in the PNG).

## Files

| file | role |
|---|---|
| `manga_page.py` | composition engine (layout, art fit, screentone, balloons, lettering) |
| `generate_panels.py` | oracle-route panel generation (runs on primo, drives the estate ComfyUI :8191) — fallback/comparison; the default route is the torogao-native driver (see Generation route) |
| `../pilot-page-spec.json` | the pilot page spec (phase-2 art) |
| `../pilot-page-spec-phase1.json` | the same page on phase-1 proof art (crops of the admitted keeper portrait) |
| `../refs/` | identity reference crops used by generation |
| `../fonts/` | lettering fonts (pipeline assets, copied from primo's system fonts) |

## Run it

```bash
# composition (anywhere with Python 3 + Pillow)
python3 pipeline/manga_page.py pilot-page-spec.json out/pilot-page.png

# generation (on primo; torogao-native route — torogao checkout,
# branch pax/manga-lane-b-20261130; shells to torogao-gen-proof)
python3 tools/manga-panels/generate_panels_native.py pilot-page-spec.json --out-dir art/phase2

# generation, oracle route (ComfyUI factory instance on :8191;
# fallback + comparison only)
python3 pipeline/generate_panels.py pilot-page-spec.json --out-dir art/phase2
```

## Spec format

Top level:

- `title` — page title (documentation only).
- `reading_direction` — `"rtl"` (doujin standard) or `"ltr"`. Panels are
  listed in **reading order**; the engine assigns physical slots from the
  right when `rtl`, from the left when `ltr`.
- `page` — `width`, `height` (px; pilot uses 1748×2480, B5 ratio),
  `margin` (px), `gutter` (px, white space between panels), `border_width`
  (px, black panel borders), `background`.
- `font` — `dialogue` and `sfx` font paths, resolved relative to the spec
  file's directory (or `--art-root`).
- `tone_mode` — `"color"` (default) or `"bw"`. Page-level (top level or
  inside `page`); a per-panel `tone_mode` overrides it. `"bw"` runs each
  panel's fitted art through the ink + screentone treatment below before
  composition; balloons/lettering are unchanged. Colour mode is the
  original behaviour, bit-for-bit.
- `bw` — optional parameter block for B&W mode (page-level, per-panel
  overrides merge on top). Treatment: luminance → ink pass (Sobel +
  local-min edge response, `ink_strength` 0.8, `ink_threshold` 52,
  `ink_range` 120, `ink_min_filter` 3) multiplied over a tone field
  (Gaussian-smoothed, `tone_blur` 1.1) mapped to paper white above
  `white_point` (248) and true black below `black_point` (28 — strict,
  so only ink lines and shadow cores crush). Between the points the
  treatment is **flat** (v3, 2026-11-23): both bands render as flat
  greys — `flat_light_value` 235 in the mid band, `flat_deep_value`
  118 in the deep band — and skin is never dotted. Dot screens are
  **off by default** (coverage caps 0.0; the engine treats a 0 cap as
  an exact skip): two structure-gate designs — strand-scale (v2,
  `structure_window` 5) and regional (v3, window 16 = 33×33 px) —
  both still fired across this art's strand-dense hair, because local
  statistics cannot separate a hair thicket from background clutter.
  Screens remain an explicit opt-in: raise the caps in a spec/panel
  `bw` block (suggested start: mid max 0.11 at `mid_pitch` 24 px /
  `mid_angle` 15°, deep max 0.25 at `deep_pitch` 22 px / 45°, shaped
  by `tone_gamma` 1.6, gated by `_structure_alpha`, deep screens over
  a `deep_base_value` 170 base) and they appear only where the gate
  clears, fading at region edges. Defaults are the engine's
  `BW_DEFAULTS` in `manga_page.py`.
  Pilot editions: v1 (`../pilot-page-spec-bw.json` →
  `../out/pilot-page-bw.png`) applied fine screens (pitch 12/9,
  coverage to 1.0) across every mid surface — measured 30.4% true
  black and dot speckle on skin; Owner's eye: "overzealous with the
  little dots". v2 (`../pilot-page-spec-bw2.json` →
  `../out/pilot-page-bw2.png`) gated screens regionally: speckle
  18.0% → 4.5% of page, skin flat in every panel, true black 23.9%;
  Owner's eye again: "way too many dots" (the gate followed strand
  lines, so hair read as dotted trails). v3
  (`../pilot-page-spec-bw3.json` → `../out/pilot-page-bw3.png`) is
  the flat treatment above: screen footprint exactly 0.000% of the
  page, true black 19.7% (the remainder is the source art's own
  sub-28 blacks — black dress, bow, dark backgrounds — which the
  references also render solid). The v3 spec also drops the panels'
  procedural `tone` overlay patches (p3/p6, colour-edition devices
  that read in B&W as exactly the rejected dot fields); the colour
  spec keeps them. Measurement note: the dot-texture metric (black
  px with near-white within 7×7) is blind to dots on grey bases and
  counts all thin line art + lettering — the 12 reference pages
  score 2.7–5.0% under it and v3 scores 4.29%, so judge dots by the
  screen footprint and by eye, not by that metric alone.
- `rows` — list of rows, top to bottom. Each row: `height_frac` (share of
  the usable page height) and `panels`.

Per panel:

- `id` — unique panel id.
- `width_frac` — share of the usable row width.
- `art` — `file` (image path), `focal` `[x, y]` (relative point in the
  source that the cover-crop keeps centred), `zoom` (extra scale ≥ 1).
- `tone` (optional) — procedural dot screentone: `type: "dots"`,
  `spacing` (px between dot centres), `radius` (px), `opacity` (0–255),
  `region` `[x0, y0, x1, y1]` in panel-relative fractions.
- `balloons` — list of:
  - `kind: "speech"` — white ellipse, black outline, optional `tail_to`
    `[x, y]` (panel-relative point the tail aims at, i.e. the speaker).
    `center`, `size` (panel-relative), `text`, `font_size` (starting size;
    the engine shrinks to fit).
  - `kind: "narration"` — white rectangle, black border, same fields.
  - `kind: "sfx"` — free sound-effect text in the SFX font, `center`,
    `font_size` (auto-shrinks to 92% of panel width), optional `angle`
    (degrees, counter-clockwise).
- `gen` (optional, consumed by the generation step — the native
  driver, and identically by the oracle `generate_panels.py`) — `mode`
  (`txt2img` | `img2img`), `prompt`, `negative`, `seed` (fixed — the
  page's art is reproducible), `width`, `height`; img2img adds `ref`
  (reference image path) and `denoise`; IP-Adapter conditioning adds
  `use_ipadapter: true`, `ipadapter_preset`, `ipadapter_weight`, `ref`.

## Generation route (R-3 re-point, 2026-11-30)

Default generation is the **torogao-native driver**:
`tools/manga-panels/generate_panels_native.py` in the torogao tree
(branch `pax/manga-lane-b-20261130`, commit `8988c44`), run on primo.
It reads the same page SPEC and writes the same panel PNGs +
`gen-log.json` (plus a per-panel record under `records/`), executing
through torogao-gen (`torogao-gen-proof`, on PATH or via `--proof` /
`TOROGAO_GEN_PROOF`) instead of a ComfyUI instance. Mode mapping:
txt2img → native sampler `dpmpp_2m` / karras (the oracle's
`dpmpp_2m_sde` has no native SDE variant in-tree); img2img →
`generate_img2img` with strength = `denoise`; `use_ipadapter` →
conditioned generation with `--ip-scale` = `ipadapter_weight`.
**Named gap:** img2img + IP-Adapter combined has no native path —
the driver refuses it by name (`native_gap: …`); use the oracle
route below for that combination. Native IP-Adapter at scale 0.35
is a gentler lever than the oracle's weight 0.35 (Lane B battery) —
do not assume weight-for-weight equivalence.

The section below is the oracle route **as run for the pilot**,
kept as its record; it is no longer the default invocation.

## Generation step (exact invocation, as run for the pilot)

- Server: the estate asset-factory ComfyUI instance, `127.0.0.1:8191` on
  primo (`~/ComfyUI/.venv/bin/python main.py`, GPU pinned by UUID,
  matched-libs `LD_LIBRARY_PATH` for the 620.70.06 kernel driver — see
  `~/ComfyUI-LAUNCH.md` for the AUR instance and the factory launch shape).
- Checkpoint: `WAI.safetensors` (waiIllustriousSDXL v170, the D-1525
  generator). Sampler `dpmpp_2m_sde` / `karras`, 28 steps, CFG 6.0.
- Identity: img2img from keeper-portrait crops at denoise 0.45–0.55
  carries the close-up panels (exact keeper face/colouring). Wide
  txt2img panels run on prompt + fixed-seed discipline.
  ⚠ IP-Adapter finding (pilot, 2026-11-23): the route exists
  (`ip-adapter-plus_sdxl_vit-h` + CLIP-ViT-H-14; the PLUS FACE preset's
  model is NOT installed), but conditioning wai v170 with it blew out
  saturation into neon fringing at weights 0.7 and 0.5, under both
  V-only and K+V embeds scaling. It was therefore not used for the
  shipped pilot art; the spec's `gen` blocks record this. Revisit with
  lower weights (~0.35) or on an img2img base before relying on it.
- Politeness: the generator waits for a fully empty queue before each
  panel and runs one panel at a time — it never preempts or crowds the
  games lane's jobs on the shared instance.

## Fonts

- Dialogue/narration: **M+ 1c Bold** (primo system font, Nerd Font build).
- SFX: **M+ 1p Heavy** (same source).
- ⚠ These builds ship a **broken GSUB ligature table** — with PIL's RAQM
  layout engine, `ff` renders as junk glyphs and `fi` as a symbol. The
  engine therefore loads all fonts with PIL's BASIC layout engine (no
  ligature substitution), which renders correctly and is also the
  deterministic choice. M PLUS is a genuine manga-trade font family, but
  a rounded lettering face (e.g. M PLUS Rounded 1c Bold) would be a
  better balloon fit; neither machine has one installed.

## Lettering v2 addendum (2026-11-28)

Balloon fields added on top of the v1 spec:

- `type` — balloon shape: `"speech"` (ellipse; default, and the
  fallback for legacy `kind: "speech"`), `"thought"` (scalloped
  cloud), `"narration"` (rectangle box; legacy `kind: "narration"`),
  `"internal"` (internal-monologue borderless soft box; also
  reachable as `kind: "internal"`), `"shout"` (jagged burst).
  Unknown types fail the render with a named `UnknownBalloonType`
  error — no silent fallback.
- `tail_style` — `"straight"` (default; the v1 triangle), `"curved"`
  (tapered Bezier tail; bend set by `tail_curve`, default 0.3),
  `"dots"` (bubble trail; the default for `thought`), `"none"`.
- `min_font_size` — floor for the fit search (default 14).
- `nudge` — placement assistance opt-out (`false` disables). When a
  balloon would cover its panel's art focal point (the spec's
  existing `focal`/`zoom`, mapped into panel space by the same
  cover-crop transform as the art fit), the engine shifts it within
  the panel until the focal clears and prints a `nudge ...` line to
  stdout; if no in-panel clearance exists it prints `nudge-failed`
  and leaves the balloon in place.

Text fitting is by balloon geometry: a shrink/wrap search against
the shape's inscribed region (chord-checked for ellipse/cloud). If
no size down to the floor fits, the render fails with a named
`TextFitError` instead of overflowing the balloon.

Fonts: dialogue remains the spec's `font.dialogue` (M+ 1c Bold in
the pilot specs), loaded with PIL's BASIC layout engine as before.
