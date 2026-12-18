# skill-card: local-pixelfx

Deterministic code-authored pixel effects asset-free: pure/fixed-step functions of t into colour (hard ramp-stepped, dithered/truly translucent alpha) + additive light (glow, pools, impact), composited over scene: colour + light. `act` block (bodies): pose keys, wind-up pre-t=0, release pose, hits {t, stop, shake, amp, push} (hitstop freeze, target reaction), readable sans effect code. Loop (1-line direction, draft, contact sheet, look, fix worst, rerender; 3+ rounds); lint (spills, seams, unseeded randomness, slow frames, act order); quality (lines/light not fills, translucent volumes, phased choreography, reads at 1x); sprite-sheet export: transparent grid + Aseprite JSON (rects, durations, fps, loop, pivot, act). Use creating/reviewing pixel, impact/spell/weather/UI effects, chained moves, or game juice for torogao/lumen. Trigger keywords: pixel VFX, pixel effects, act model, hitstop, wind-up recovery, two-buffer compositing, light buffer, contact sheet, sprite sheet export.

- content_label: sfw
- audit: unaudited
- eval: dataset=absent benchmark=none
- signature: oms=absent
- category_state: pre-spine

```json
{
  "estate": {
    "audit": {
      "date": "2026-12-18",
      "verdict": "unaudited"
    },
    "category_state": "pre-spine",
    "content_label": "sfw",
    "environment": {
      "flake": "present",
      "lock": "committed",
      "verification": "unverified"
    },
    "eval": {
      "benchmark": "none",
      "dataset": "absent"
    },
    "served_from": "qompass-skill-index/2",
    "signature": {
      "oms": "absent"
    },
    "skill_md_sha256": "0f12e1914bda2d0a3030bf5f34cfeb738585f57596eb1c4b55136deeff1541c9"
  },
  "files": [
    {
      "digest": "sha256:0f12e1914bda2d0a3030bf5f34cfeb738585f57596eb1c4b55136deeff1541c9",
      "size": 14771,
      "uri": "skill://local-pixelfx/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-pixelfx/flake.lock"
    },
    {
      "digest": "sha256:20276223d7c63ac1d4a2181b6f142f21247845c4a670332846e7d72a910703b1",
      "size": 788,
      "uri": "skill://local-pixelfx/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Deterministic code-authored pixel effects asset-free: pure/fixed-step functions of t into colour (hard ramp-stepped, dithered/truly translucent alpha) + additive light (glow, pools, impact), composited over scene: colour + light. `act` block (bodies): pose keys, wind-up pre-t=0, release pose, hits {t, stop, shake, amp, push} (hitstop freeze, target reaction), readable sans effect code. Loop (1-line direction, draft, contact sheet, look, fix worst, rerender; 3+ rounds); lint (spills, seams, unseeded randomness, slow frames, act order); quality (lines/light not fills, translucent volumes, phased choreography, reads at 1x); sprite-sheet export: transparent grid + Aseprite JSON (rects, durations, fps, loop, pivot, act). Use creating/reviewing pixel, impact/spell/weather/UI effects, chained moves, or game juice for torogao/lumen. Trigger keywords: pixel VFX, pixel effects, act model, hitstop, wind-up recovery, two-buffer compositing, light buffer, contact sheet, sprite sheet export.",
    "name": "local-pixelfx"
  },
  "uri": "skill://local-pixelfx/SKILL.md"
}
```
