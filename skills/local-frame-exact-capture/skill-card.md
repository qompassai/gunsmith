# skill-card: local-frame-exact-capture

Use when capturing a web surface — a page, web view, or browser-rendered scene — as an exact frame sequence: frame-exact capture at a fixed rate (60 fps recording by construction, not by wall clock), driven by a virtual clock injected before page scripts run. Applies to verdict pack frames, clip export from web-adjacent surfaces, parity checks of browser-rendered material, and any capture whose frames must be gated against a frozen spec. Replaces wall-clock screen recording, which drops and duplicates frames silently.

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
    "skill_md_sha256": "6c15b46970170345c816c0745fa5b85f712b7d6e8ea921cfa416d975a9b8f52a"
  },
  "files": [
    {
      "digest": "sha256:6c15b46970170345c816c0745fa5b85f712b7d6e8ea921cfa416d975a9b8f52a",
      "size": 8773,
      "uri": "skill://local-frame-exact-capture/SKILL.md"
    },
    {
      "digest": "sha256:024b52ee2b573a21c723bed0fb3434e63ecbcafd591a95975f1c4bc649ebd42a",
      "size": 2473,
      "uri": "skill://local-frame-exact-capture/fixtures/virtual-clock-fixture.html"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-frame-exact-capture/flake.lock"
    },
    {
      "digest": "sha256:04ddf35d99fc0092262c6b8e2004ffb2b67af8d59d55efaf79fd7b2a92facf75",
      "size": 1179,
      "uri": "skill://local-frame-exact-capture/flake.nix"
    },
    {
      "digest": "sha256:bdf709d64b3c62d013a84a93760c93b06f28ecfb04ad72a6407fcea0dabf134d",
      "size": 8081,
      "uri": "skill://local-frame-exact-capture/references/virtual-clock-frame-capture.md"
    },
    {
      "digest": "sha256:f139334feaaffe5f05c24db33ffc9030d942d86718e2e0937ae4796271daff46",
      "size": 3129,
      "uri": "skill://local-frame-exact-capture/scripts/compare_sheet.py"
    },
    {
      "digest": "sha256:dd54f645274ac0a7f5cc63e878f1402c029af717ea439aabe95c09036402f361",
      "size": 18937,
      "uri": "skill://local-frame-exact-capture/scripts/frame_capture.mjs"
    }
  ],
  "frontmatter": {
    "description": "Use when capturing a web surface — a page, web view, or browser-rendered scene — as an exact frame sequence: frame-exact capture at a fixed rate (60 fps recording by construction, not by wall clock), driven by a virtual clock injected before page scripts run. Applies to verdict pack frames, clip export from web-adjacent surfaces, parity checks of browser-rendered material, and any capture whose frames must be gated against a frozen spec. Replaces wall-clock screen recording, which drops and duplicates frames silently.",
    "license": "MIT",
    "name": "local-frame-exact-capture"
  },
  "uri": "skill://local-frame-exact-capture/SKILL.md"
}
```
