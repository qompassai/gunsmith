# skill-card: local-egui

Work on egui 0.38.0 native/desktop apps in the estate shape: a framework-free core crate holding the domain store, and a surface crate that alone pins egui at =0.38.0 (arriving through eframe =0.38.0), owns the eframe::App implementation and the CentralPanel content, and is exercised headlessly through egui's documented Context::run_ui route (RawInput::default(), no viewport, no GPU) in tests. Covers the immediate-mode frame model, the eframe App shape (required method ui, not update), the feature graph (egui defaults off; eframe enables default_fonts), and checked procedures for creating a desktop app from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing an egui app, an eframe App, a Context frame, or a Ui widget tree. Trigger keywords: egui, eframe, Context, run_ui, run_pass, CentralPanel, immediate mode, desktop-app.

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
    "skill_md_sha256": "ec4661a271fdda9f5deaf966b58e9afeaf0004089e0cc882986b160a52902506"
  },
  "files": [
    {
      "digest": "sha256:ec4661a271fdda9f5deaf966b58e9afeaf0004089e0cc882986b160a52902506",
      "size": 11197,
      "uri": "skill://local-egui/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-egui/flake.lock"
    },
    {
      "digest": "sha256:0beeeae6ec35b59ec0d749ceaeb908e3269645aa433089031717e09aa99d634c",
      "size": 1181,
      "uri": "skill://local-egui/flake.nix"
    },
    {
      "digest": "sha256:8fde93a573a5e9268775b33dc2786630558de9786706cfbfe970da59868a226d",
      "size": 12376,
      "uri": "skill://local-egui/references/docs-digest.md"
    },
    {
      "digest": "sha256:adac43285b1ec3b06ad3994110e59ef9886f141cf3ef42303ba4d682ecc7d702",
      "size": 834,
      "uri": "skill://local-egui/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Work on egui 0.38.0 native/desktop apps in the estate shape: a framework-free core crate holding the domain store, and a surface crate that alone pins egui at =0.38.0 (arriving through eframe =0.38.0), owns the eframe::App implementation and the CentralPanel content, and is exercised headlessly through egui's documented Context::run_ui route (RawInput::default(), no viewport, no GPU) in tests. Covers the immediate-mode frame model, the eframe App shape (required method ui, not update), the feature graph (egui defaults off; eframe enables default_fonts), and checked procedures for creating a desktop app from the ardor scaffold / wannier cell, adding a surface unit, and upgrading the pinned version. Use when writing or reviewing an egui app, an eframe App, a Context frame, or a Ui widget tree. Trigger keywords: egui, eframe, Context, run_ui, run_pass, CentralPanel, immediate mode, desktop-app.",
    "name": "local-egui"
  },
  "uri": "skill://local-egui/SKILL.md"
}
```
