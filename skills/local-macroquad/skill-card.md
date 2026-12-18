# skill-card: local-macroquad

Work on macroquad 0.4.16 game loops in the estate shape: a framework-free core crate holding the game state (validated, bounded entity store with a per-frame step transition), and a surface crate that alone pins macroquad at =0.4.16, owns the #[macroquad::main] entry, the window_conf, the frame loop and all draw calls, and is exercised headlessly by driving its factored step_frame method (which delegates every state transition to the core) in tests — macroquad documents no headless test route, and window creation is the named headless limit. Covers the immediate per-frame loop model, the Conf / miniquad::Conf pair, the feature graph (6 flags, 0 default), and checked procedures for creating a game from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a macroquad game loop, a #[macroquad::main] entry, or macroquad draw code. Trigger keywords: macroquad, miniquad, game loop, next_frame, window_conf, draw_circle, game-loop.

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
    "skill_md_sha256": "e722a81698d7f38769ab33c6503fa308c35494112002ff9e0eb05a09dc9eb89e"
  },
  "files": [
    {
      "digest": "sha256:e722a81698d7f38769ab33c6503fa308c35494112002ff9e0eb05a09dc9eb89e",
      "size": 11391,
      "uri": "skill://local-macroquad/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-macroquad/flake.lock"
    },
    {
      "digest": "sha256:bb8291802bedd1b815700857ee715d027df7b5cf8b99bda0938a7f79a7121394",
      "size": 1248,
      "uri": "skill://local-macroquad/flake.nix"
    },
    {
      "digest": "sha256:ce32ac48267e889a50cddfe45dbe09d1adc815cb05d21d3063872a98090bc141",
      "size": 11213,
      "uri": "skill://local-macroquad/references/docs-digest.md"
    },
    {
      "digest": "sha256:2ecacafe3533d9b17a9f52a702edf6aec849afec09efd3f4f3a2f5def68dbb99",
      "size": 940,
      "uri": "skill://local-macroquad/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on macroquad 0.4.16 game loops in the estate shape: a framework-free core crate holding the game state (validated, bounded entity store with a per-frame step transition), and a surface crate that alone pins macroquad at =0.4.16, owns the #[macroquad::main] entry, the window_conf, the frame loop and all draw calls, and is exercised headlessly by driving its factored step_frame method (which delegates every state transition to the core) in tests — macroquad documents no headless test route, and window creation is the named headless limit. Covers the immediate per-frame loop model, the Conf / miniquad::Conf pair, the feature graph (6 flags, 0 default), and checked procedures for creating a game from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing a macroquad game loop, a #[macroquad::main] entry, or macroquad draw code. Trigger keywords: macroquad, miniquad, game loop, next_frame, window_conf, draw_circle, game-loop.",
    "name": "local-macroquad"
  },
  "uri": "skill://local-macroquad/SKILL.md"
}
```
