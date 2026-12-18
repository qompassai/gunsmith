# skill-card: local-tiger-style-gdscript

Write or review GDScript code in the Owner's Tiger Style: safety-first GDScript standard with explicit contracts, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging GDScript - especially gameplay logic, tools, and data code in Godot 4 projects that must behave identically in the editor and in exported builds. Toolchain pairing: the Godot editor's built-in language server for LSP (TCP, port from GDScript_Port, default 6005), gdformat for formatting and gdlint for linting (both from the godot-gdscript-toolkit; neither is installed on the reference machine, so format/lint gates there are honestly absent), and the Godot editor's built-in DAP server (default port 6006) for debugging. Covers static-typing discipline, assert-is-debug-only validation, bounded frame work and loops, signal and scene-tree ownership, and half-adversarial test splits. Trigger keywords: GDScript, Godot 4, class_name, signals, _process, typed arrays, gdformat, queue_free.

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
    "skill_md_sha256": "759096c646e0c670a82fa939871b215596577a036aaa01e541e6487d3ab28d92"
  },
  "files": [
    {
      "digest": "sha256:759096c646e0c670a82fa939871b215596577a036aaa01e541e6487d3ab28d92",
      "size": 10858,
      "uri": "skill://local-tiger-style-gdscript/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-gdscript/flake.lock"
    },
    {
      "digest": "sha256:d53b51fad8742c7928a5c0bf4b0d6304a08ad1235a64d6d1403e431b60e899a3",
      "size": 1068,
      "uri": "skill://local-tiger-style-gdscript/flake.nix"
    },
    {
      "digest": "sha256:6644ae24a06b93b674eb20d067ba9562f417a0ae0654622457127059df503a0a",
      "size": 19351,
      "uri": "skill://local-tiger-style-gdscript/references/TIGER_STYLE_GDSCRIPT.md"
    },
    {
      "digest": "sha256:da5d7faddaa298a5ecb29c112bb4105d6cd1dbeb3f5ec88da1a657082bb50f5d",
      "size": 5230,
      "uri": "skill://local-tiger-style-gdscript/references/performance-process-style-detail.md"
    },
    {
      "digest": "sha256:064c28fc541237f4c5c451bca816239229f09bca3f3065c0e79993dd0c07c73d",
      "size": 3930,
      "uri": "skill://local-tiger-style-gdscript/references/reference-module.md"
    },
    {
      "digest": "sha256:2208d491d987557303d048a57a15a9dc5742a1a479b3df5b541bf0550a925f69",
      "size": 4174,
      "uri": "skill://local-tiger-style-gdscript/references/toolchain-arch-sources.md"
    },
    {
      "digest": "sha256:69d5600573b6fe47693d0aaba14ebf581fdc624742e889dbf28ceb7b03e6e2b6",
      "size": 1315,
      "uri": "skill://local-tiger-style-gdscript/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review GDScript code in the Owner's Tiger Style: safety-first GDScript standard with explicit contracts, bounded work, and disciplined ownership. Use when writing, regenerating, refactoring, reviewing, or debugging GDScript - especially gameplay logic, tools, and data code in Godot 4 projects that must behave identically in the editor and in exported builds. Toolchain pairing: the Godot editor's built-in language server for LSP (TCP, port from GDScript_Port, default 6005), gdformat for formatting and gdlint for linting (both from the godot-gdscript-toolkit; neither is installed on the reference machine, so format/lint gates there are honestly absent), and the Godot editor's built-in DAP server (default port 6006) for debugging. Covers static-typing discipline, assert-is-debug-only validation, bounded frame work and loops, signal and scene-tree ownership, and half-adversarial test splits. Trigger keywords: GDScript, Godot 4, class_name, signals, _process, typed arrays, gdformat, queue_free.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-gdscript"
  },
  "uri": "skill://local-tiger-style-gdscript/SKILL.md"
}
```
