---
name: local-mature-avatar-pipeline
description: >-
  Build mature-appearance full-body sprite variants with Aseprite-native
  Lua: write and gate the Lua helpers first, trial on one character with
  pixel-identical round-trip and adversarial cases, compare honestly
  against the reference implementation with pixel-diff stats, and run the
  fleet only after explicit user approval. Trigger when the Owner asks for
  mature variants of the Light Show companions or to run/extend the mature
  pipeline.
---



# Mature-Avatar Pipeline

> **Terminology (the Owner's directive 2026-10-05):** the current companion
> art is **chibi** (character picker, title screen, wherever that style
> fits). The "mature" variants are **young adult** — early 20s, clearly
> adult but NOT aged up. Target the apparent age of Séraphine's mature
> sheet, never older.

Produce drop-in young-adult-appearance variants of the companion sprite sheets
— same outfits, accessories, palettes, hairstyles, and atlas grid; adult
proportions and faces — using Aseprite-native Lua instead of an external
pixel pipeline. The pipeline exists because a variant that is 99% right
but shifts one pixel row breaks the game's atlas indexing; helpers are
proven on one character before the fleet ever runs.

> **Prerequisites:** `tiger-style-aseprite` first (batch contract, CLI flag
> order, Lua script contract), then `tiger-style-lua` for the helpers.

> **Status 2026-09-30:** the helper script and the Séraphine trial are
> complete and verified. The fleet run on lattice, linka, and ondine is
> **still pending the Owner's explicit go-ahead** — do not start it on your own
> authority.
>
> **Update 2026-11-30 (fleet run + helper promotion):** the fleet ran
> under the Owner's D26 ruling and all three characters PASS every gate
> (record: `~/workspace/light-show-mature/fleet-20261130/FLEET-RECORD.md`).
> The fleet run found the trial-era helper **degraded on primo** (see §1)
> and repaired it in a fleet copy; on the Owner's ruling (2026-11-30, decision
> walk item 5) that repaired build is now the **canonical helper** at
> `~/workspace/mature_variant_aseprite.lua`, sha256
> `c600e9d8015bb3e20e0815c32b21c698d955bd8103a57f1b9db97cdaac080202`.
> The degraded trial-era helper (sha256
> `6e665d7921be43c607158bf0a2b6933a4f15b737e5ca8bfcc9fd0b1b37f07896`) is
> preserved beside it as `mature_variant_aseprite.lua.bak-20261130-degraded`
> — evidence of the defect; never restore it as the working helper.

Plain-English version: you write the pixel-morphing scripts first and
prove they are safe, test them end to end on one character, measure exactly
how close the result is to the old pipeline's output, show a comparison the
user can read on his phone — and only then, with his word, run the rest.

## 1. Write the Lua helpers first

No character is touched until the helpers exist. Every helper script must
satisfy the `tiger-style-aseprite` Lua script contract (batch mode, no UI,
`app.params` input, transactions, version guards).

- **Gate:** `luac5.3 -p` (Lua 5.3, matching Aseprite's embedded runtime)
  must be clean on every script before it ever runs under Aseprite.
- **Known platform finding (Aseprite 1.3.18.6-dev, API 41):**
  `Image:resize()` behaved as nearest-neighbor regardless of the method
  string passed. Do not trust the method parameter — if you need bicubic or
  Lanczos-3, implement the filter in Lua and verify the output against a
  reference. Re-probe on newer Aseprite before assuming this is fixed.
  **This trap bit in production (2026-11-30 fleet run):** the trial-era
  helper resampled via `Image:resize{method="bilinear"}` and silently
  produced nearest-neighbor output on primo — a Séraphine control re-run
  measured 22.6% exact / max 176 against the trial standard (53.813% /
  max 10). The canonical helper (see Status) therefore resamples
  **hand-rolled**: separable PIL-style resampling, Keys bicubic (a=−0.5)
  for the body, Lanczos-3 for the head, support widened by the downscale
  factor — and it writes the mood bar **per pixel** (`drawPixel` replaces;
  `drawImage` alpha-composites and erases stored RGB under transparent
  bar rows). Re-trialling the repaired build on Séraphine measured
  95.220% exact / max 9, exceeding the trial standard. Any future helper
  change re-runs that Séraphine control before touching a character.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-mature-avatar-pipeline/SKILL.md (~1835 est. tokens)
- skill.yaml — 663 bytes
