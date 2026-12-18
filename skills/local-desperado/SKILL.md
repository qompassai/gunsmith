---
name: local-desperado
description: >-
  Work on Desperado, the Godot 4.7 space-western arena-duel jam
  title for GitHub Game Off 2026: its headless gates
  (tests/selftest.gd full-loop playthrough, tools/smoke.gd
  scroller-slice smoke), the tools/*.py generation and gate
  toolchain (gen_art, gen_music, gen_sfx, grade_plates,
  flash_gate, build_records), the single Linux export preset,
  La Forma / Shift design law, and jam submission and
  AI-disclosure discipline. Use when building, testing,
  generating assets for, exporting, or submitting Desperado.
  Trigger keywords: desperado, La Forma, selftest.gd, smoke.gd,
  Game Off 2026, San Aurelia, grade_plates, flash_gate.
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: ntranch
  content_label: sfw
---

# Desperado — Godot jam title

Repo `NTRanch/desperado`. A space-western arena-duel game for
**GitHub Game Off 2026** (theme **SHIFT**, ruled as the design
itself, D-403): one town block (San Aurelia) visited at dusk /
midnight / dawn, four duels, four endings, NG+ "High Noon",
25–35 min jam cut. **Godot 4.7**, GDScript, GL Compatibility,
main scene `res://scenes/scroller/level.tscn`. Design of record:
`DESIGN.md` owns fiction/mechanic; `DESIGN-ADDENDUM-20261109.md`
owns deltas. Version: **0.2.0** — `config/version` in `project.godot`,
stamped 2026-12-02 (development register); the git tag
`v0.1.0-dusk-slice` is the earlier jam-cut stamp.

## La Forma (the mechanic is the theme)

A last-instant dodge/parry earns a **Beat**; Beats are spent to
**Shift** — morph the gun Desperado mid-combo between
**Vengeance** (dual pistols → Gatling pressure), **Truth** (rifle:
exposes weak points and hidden caches), **Freedom** (burst
movement, route-opening). The town Shifts too: each duel's
climax triggers the next pass state on one geometry skeleton.
Six hidden Deseo caches; a no-kill boss route exists. Code style
for the GDScript itself: `local-tiger-style-gdscript` /
`local-tiger-style-godot`.

## Headless gates — run these, cite their output

Both gates drive the **real game** (the only concession is
`Player.test_damage_mult` in selftest, scaling damage numbers so
duels resolve in bounded time); both print PASS/FAIL per check
and quit 0/1.

```sh
# Full-loop playthrough: title -> dialogue -> exploration ->
# testimony -> duels 1..3 -> flashbacks -> boss phases ->
# stance choice -> ending; asserts NG+ save exists
godot --headless --audio-driver Dummy res://tests/selftest.tscn

# Scroller-slice smoke: run, Vengeance fire, roll-through Beat,
# Shift in chain window, Truth shot, Freedom shot (5 pellets),
# boss duel through the real damage path, gates open, clear screen
godot --headless --path . --script res://tools/smoke.gd
```

A change is not gated until the relevant gate's own output says
so — `SELFTEST RESULT: N checks, 0 failures` / the SMOKE PASS
lines are the evidence, never a summary claim.

## tools/*.py — generation + gate toolchain

All generation is files-only (AUDIO SILENCE RULE: music/SFX are
written, never played). Every generated asset is born
`candidate`; keeper status is the Owner's eye/ear only.

| Tool | What it does |
| --- | --- |
| `gen_art.py` | Still art via the estate ComfyUI (:8191), Illustrious-XL-v1.1, euler_ancestral/normal, 30 steps, CFG 6.0; prints one JSON provenance line per asset; prompts obey the art-bible wording laws (name structures concretely, no text anywhere) |
| `gen_music.py` | Tracks via ACE-Step 1.5 turbo on ComfyUI :8191; prints one JSON provenance line per track |
| `gen_sfx.py` | Procedural SFX (numpy synthesis, no samples), 22050 Hz mono 16-bit WAV, one seeded RNG — deterministic |
| `grade_plates.py` | Dawn/midnight are palette-and-light **re-grades of ONE plate**, never new paintings; pure PIL maths, byte-identical for same input + constants |
| `flash_gate.py` | Effect-record flash gate (lumen-fx/1 discipline): samples luminance at 120 Hz at worst-case repeat; a flash is ±0.10 rise/fall; cap **≤3.0 flashes/s** (OE-1b posture). Exit 1 is a refusal |
| `build_records.py` | Writes `assets/ASSET-RECORDS.json` — the D-865 provenance record (Describe → Propose → Freeze → Emit → Prove): frozen prompts, named model + seed, per-file SHA-256 plus a frozen record hash |

Per-keeper record discipline (from DESIGN.md): record prompt /
model / kept / fixed for every keeper. Style of record:
`docs/art/STYLE.md`; descriptor packs: `docs/lessons/**`.

## Export and jam discipline

- **One export preset only:** Linux → `../build/desperado.x86_64`
  (`export_presets.cfg`, x86_64, embed_pck=false). Don't add
  presets speculatively; a new platform is a named decision.
- Jam obligations are deliverables, not paperwork: **public
  source** (the repo is the submission's source; licence in
  `LICENSE.md`, all rights reserved) and an **honest AI-use
  disclosure** at submission — AI tools are used in development
  with human direction, and the disclosure says so plainly.
- The iteration record is part of the deliverable: keep gate
  outputs and asset records with the build they describe.
- Submission itself (upload, disclosure filing, deadline acts
  against the Game Off window) is an Owner act; this skill
  prepares the gated build and the records.

## Engine capture recipes

For Godot headless capture recipes and silent-failure traps (owner
chain, pack validation, `SCRIPT ERROR` gating), use
`local-engine-capture-traps`.
