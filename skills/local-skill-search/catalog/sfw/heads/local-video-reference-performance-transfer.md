---
name: local-video-reference-performance-transfer
description: "Transfer a dance/performance from a reference video onto an estate character rig as a frozen torogao-motion-clip/2: BlazePose stage extraction + guarded leg patch, RTMW/DWPose donor for hands and face (MediaPipe is a measured zero on stylized footage), rig extension-to-parity with its census gates, cleanup/retarget, VRMC-discipline spring secondary motion for hair/cloth, the estate face-binding map (mocapface -> Fac_), epsilon-decimation for the 16 MiB envelope, twin-run freeze, the F_b-law Blender bake, a hoyo_toon presentation build, and the hand-finishing op set (torso/root instruments first). All scripts parameterized by a per-character config. Use when asked to mocap a video onto a character, close fidelity gaps in an existing transfer, hand-finish a frozen clip, or run this route for a new character. For code-authored (not extracted) animation see local-animate-a-character."
content_label: sfw
---


# Video-Reference Performance Transfer

## Purpose

Take a performance that exists as video — typically a hand-authored
MMD dance — and land it on an estate rig as **frozen deterministic
curve data** (torogao-motion-clip/2), rendered in a toon
presentation, with every gap measured and named. Wrenna's dance
(2026-12-03) is the proving case and the worked example throughout;
its full record is `~/workspace/wrenna-dance-20261203/FIDELITY-RECORD.md`.

The governing law is the reference→freeze law: **the reference
proposes; the frozen clip is the shipped artefact.** Unobserved
spans are held and flagged, never silently invented; authored
reconstructions are logged as reconstructions.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-video-reference-performance-transfer/SKILL.md (~3095 est. tokens)
- examples/char_wrenna.json — 2225 bytes
- scripts/assemble_v2.py — 10419 bytes
- scripts/bake_compute3.py — 9925 bytes
- scripts/bake_render2.py — 25425 bytes
- scripts/build_extended_rig.py — 3730 bytes
- scripts/donor_rtmw.py — 10926 bytes
- scripts/extract_v2.py — 12450 bytes
- scripts/facebind.py — 4597 bytes
- scripts/finish_v3.py — 22862 bytes
- scripts/secondary.py — 14605 bytes
