# WASM binary size — the book's checklist, the estate's numbers

Sources: The Leptos Book, *Deployment → Optimizing WASM Binary
Size* (including its *Code Splitting* section), as ingested by
the Leptos review (`~/workspace/leptos-review-20261209/REVIEW.md`,
findings F2–F5, plan S1–S4). Estate numbers measured 2026-12-09.

## Measurement protocol

- The number of record is **raw bytes** of the built bundle:
  `dist/pkg/qompass-ai.wasm` (site) or the cell demo's bundle.
- Compression ratios are measured, not assumed: on the hatch
  copy of the site bundle, gzip = 0.368× raw, brotli = 0.263×
  raw. A compressed figure quoted without its raw base is not
  a measurement.
- Build-time claims (profile split) are measured on primo —
  the build of record — as the median of 3 runs of
  `cargo leptos build --release`. No honest baseline exists on
  hatch, where the tree carries no `target/`.

## Baseline (2026-12-09)

| Measure | Value |
|---|---|
| Site WASM, hatch `dist/` | 3,829,997 B raw |
| Site WASM, live build | 4,380,676 B, **no Content-Encoding** |
| gzip / brotli of the hatch copy | 1,408,766 B / 1,005,612 B |
| First load of `/` (live) | ≈ 4.41 MB, 99.4% of it the WASM |
| Cell demo gate (Owner-ruled) | ≤ 250 KB raw |
| Site islands-adoption gate (S2) | ≤ 800 KB raw + e2e green |

## The checklist

1. **Islands mode** — the structural lever; see
   `references/islands.md`. The book's example: 24 KB static
   page vs 274 KB fully hydrated.
2. **Split the WASM profile** (book item 2): a dedicated
   `[profile.wasm-release]` —

   ```toml
   [profile.wasm-release]
   opt-level = 'z'
   lto = true
   codegen-units = 1
   ```

   wired via `lib-profile-release = "wasm-release"` in
   `[package.metadata.leptos]`, "while keeping your server
   build optimized for speed." Estate state: one shared
   `[profile.release]` (`opt-level = 'z'`, fat LTO) covers both
   artefacts; the `recursion_limit = "256"` workarounds in
   `main.rs`/`lib.rs` blame the fat-LTO server build. Site
   adoption is S3, gated on the primo build-time protocol
   above; expected (a) server build time improves, (b) WASM
   neutral-to-slightly-better, (c) workaround retirement
   plausible but unproven until a build without them passes.
3. **Always serve compressed WASM** (book item 3: "typically
   shrinking to less than 50%"). Estate state: the edge gzips
   HTML/CSS/JS but not the WASM — the single largest asset
   goes out raw. Fix is S1, a serving-config (vongola) act,
   Owner-gated; expected wire size ≈1.61 MB gzip / ≈1.15 MB
   brotli by the measured ratios.
4. **Nightly build-std + `panic=immediate-abort`** (book
   item 4): rebuild std under the size profile. Preconditions
   already met (dated nightly pin with `rust-src`). The book
   gives **no number** — this is S4, a pilot-measured
   experiment that earns adoption only on a measured reduction
   with the e2e suite green.
5. **Code splitting** (`--split`, `#[lazy]`, `#[lazy_route]`):
   per-route WASM chunks, released summer 2025, with the
   book's own caveat that "we may still be ironing out bugs."
   For this SSG it is the weaker lever — routes are files
   scraped by the prerender script, and lazy chunks
   reintroduce per-route client loads that islands mode
   avoids entirely for static pages. Recorded as the S2
   fallback, not a first move (SKILL.md §7).

## Order of operations

Compression (S1, config) → islands (S2, shape) → profile split
(S3, build) → build-std (S4, only on S3's evidence). Each step
is re-measured with the protocol above before the next is
argued for; a step that does not move its metric is reported
as measured, not argued around.
