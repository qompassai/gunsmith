---
name: local-godot-pipeline
description: >-
  Run a Godot title through the estate pipeline: re-home census
  and inventory gates, PCK extraction, GST2 texture transcode to
  PNG via fathom decode_godot_textures under a seat config, the
  res://-path remap index, the three-target skeleton battery
  (Linux + Windows PE32+ + Android aarch64) with the
  freshness-no-op trap named, and the callable form of every
  step via the gantry MCP tools (pipeline_census,
  pipeline_transcode_textures, pipeline_skeleton_build,
  pipeline_inventory_validate). Proven end-to-end on
  Modification App 0.12.3 (6,999/6,999 textures, battery 9/9,
  checker --full CLEAN). Use when a Godot title enters the
  one-game-at-a-time pipeline, when a rung needs re-running, or
  when wiring a title's extraction outputs into its clean-room
  build. Trigger keywords: godot pipeline, GST2, ctex,
  scaledtex, decode_godot_textures, re-home, skeleton battery,
  remap index, check_game_home.
metadata:
  origin_lane: modapp-skills-mcp-20261217
  content_label: sfw
---

# Godot pipeline — census, transcode, skeleton, inventory

## Shape of the run

One title at a time, in rung order: census → extraction →
texture transcode → game-logic reimplementation → scene
runtime → behavioural parity → removal (Owner-gated). This
skill covers the mechanical rungs; each rung's outputs land in
the title's re-home at primo `/mnt/bulk2/re-homes/<key>/` and
are validated by the inventory checker before the next rung
starts.

## Census before anything

- Two independent enumerations of every population you will
  quote (files, bytes), reconciled before the number is
  reported. A count from one walk is a draft, not a fact.
- The re-home's `game.toml` part pins are the inventory
  contract: parts, extent bytes, file counts. Sum them
  mechanically and compare against the walk.
- Gantry form: `pipeline_census {root}` returns totals, counts
  by extension, and the game.toml pin sums.

## Texture transcode (GST2 → PNG)

- Godot textures extract as GST2 containers (`.ctex`,
  `.scaledtex`). Census them from the header bytes (data/image
  format fields), never from the extension alone: on the proven
  title the population was 5,117 + 1,882 files, all WebP
  payloads (data_format 2), RGBA8 with an RGB8 minority.
- Decode with fathom's `decode_godot_textures`, driven through
  fathom's CLI tool mode under a **seat config**: the config
  names a state dir, the target roots the tool may touch, and
  an allow-list with exactly that one tool. No config, no run.
- The decode emits a manifest (per-file source → PNG, digests)
  and the lane derives a **remap index**: source `res://` path
  → container → PNG. The clean-room build consumes the remap,
  never the raw extraction tree.
- Sentinel discipline: before the full decode, run one known
  file and one engineered-refusal file through the same path;
  the pair must behave as engineered or the full run is void.
- Gate: decoded + refused = population, byte counts stated,
  manifest hash filed. Gantry form:
  `pipeline_transcode_textures {config, target, output_dir}`
  returns fathom's envelope verbatim plus the exit code.

## The three-target skeleton battery

- The skeleton is the title's clean-room crate compiling for
  Linux (host), Windows (PE32+ x86-64), and Android (aarch64),
  with an inventory step (`rc=0` on all three) — the minimum
  proof the build route is real before logic lands.
- **Freshness-no-op trap (proven 2026-12-17):** a cross-target
  cargo step that reports rc=0 may have compiled nothing —
  cargo freshness can no-op a step whose sources did not
  change, and a pinned toolchain may be missing the target's
  std entirely (found live: nightly-2026-09-25 with only the
  host target installed). A green cross step is a compile proof
  only when (a) the target std is verified installed
  (`rustup target list --installed`) and (b) the step's inputs
  changed or the build was forced. The consolidation step owns
  turning this into a tooling check; until then, verify by hand
  and say which kind of green you have.
- Run the battery as an explicit step file (name, argv, cwd per
  step; no shell). Gantry form: `pipeline_skeleton_build
  {steps_file}` reports every step's exit code and stops
  scheduling after the first failure.

## Inventory validation

- The checker of record is `check_game_home.py` in the
  re-homes `_meta/` (full mode: `--full`). It is the gate; no
  lane re-implements it, and a rung is not done until the
  checker says CLEAN in the mode the rung requires.
- Gantry form: `pipeline_inventory_validate {home, full}`
  returns the checker's exit code and output verbatim.

## Failure classes (named in advance)

- FC-1 census disagreement: two enumerations differ → stop,
  find the walk that is wrong; never average.
- FC-2 decode refusal inside the population: count it, name
  the file and the reason from the envelope; a silent skip
  voids the rung.
- FC-3 cross-target green-but-no-op: see the trap above.
- FC-4 checker not CLEAN: the rung is open; downstream rungs
  do not start on an unclean home.
