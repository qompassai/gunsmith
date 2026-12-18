# skill-card: local-improve-ui-motion

Read-only audit of UI motion on Slint surfaces (torogao apps, MoonDeep mobile, rig editor, workbench) that emits brief-grade execution plans. Modes: audit (fix what is badly built), find (places that do not animate but should, via the frequency/purpose/speed/function gate; mandatory rejected-candidates section), remove (motion that should not exist — decorative, redundant, high-frequency, OE-1b-violating — never executed by the audit), measure (the record→recheck loop: capture realised motion as frame bursts and contact sheets, rank defects by frame cost, tune constants, re-measure to closure). Trigger when the Owner asks to "audit the UI motion", "improve the animations in this app", "what should animate here", "make this feel better", "this feels over-animated / tone down the motion", "measure the running app's motion", "how does this actually animate", or wants a roadmap of motion fixes across a Slint surface rather than a single-diff review (that gate is local-review-ui-motion).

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
    "skill_md_sha256": "c3bd958797a0ed47de56069004e7404968069b7063f6325c371be24e0caaba04"
  },
  "files": [
    {
      "digest": "sha256:c3bd958797a0ed47de56069004e7404968069b7063f6325c371be24e0caaba04",
      "size": 22150,
      "uri": "skill://local-improve-ui-motion/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-improve-ui-motion/flake.lock"
    },
    {
      "digest": "sha256:eace0634b9da7d714021e5fcd675208af9838dcec75b388c5657777b9f5a80e6",
      "size": 1046,
      "uri": "skill://local-improve-ui-motion/flake.nix"
    },
    {
      "digest": "sha256:237b141174308368814b5674480432ec7ba73e37a3606ae2ef612f9db000bb5b",
      "size": 12279,
      "uri": "skill://local-improve-ui-motion/references/AUDIT-SLINT.md"
    },
    {
      "digest": "sha256:c46153dda36681080f13596c6914918edf1e59ff93e5dc20742b3fea9101c392",
      "size": 5462,
      "uri": "skill://local-improve-ui-motion/references/PLAN-TEMPLATE.md"
    },
    {
      "digest": "sha256:3b95af6cb285a88e0231e1d76dceaa29a84b69aef1b7ab6bc17940a6dff52a8a",
      "size": 6099,
      "uri": "skill://local-improve-ui-motion/references/REALISED-CAPTURE.md"
    },
    {
      "digest": "sha256:9d7eb4e5d726730829d4fecaf6891bd134b6e5b7f7fd1e83d1dbd3cfbcbe98e3",
      "size": 7287,
      "uri": "skill://local-improve-ui-motion/references/RECORD-RECHECK.md"
    },
    {
      "digest": "sha256:ff839a07a66c390b035eede6c5afd63ed611bd7169bea3f7e7ad39ad47c92b9c",
      "size": 1432,
      "uri": "skill://local-improve-ui-motion/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Read-only audit of UI motion on Slint surfaces (torogao apps, MoonDeep mobile, rig editor, workbench) that emits brief-grade execution plans. Modes: audit (fix what is badly built), find (places that do not animate but should, via the frequency/purpose/speed/function gate; mandatory rejected-candidates section), remove (motion that should not exist — decorative, redundant, high-frequency, OE-1b-violating — never executed by the audit), measure (the record→recheck loop: capture realised motion as frame bursts and contact sheets, rank defects by frame cost, tune constants, re-measure to closure). Trigger when the Owner asks to \"audit the UI motion\", \"improve the animations in this app\", \"what should animate here\", \"make this feel better\", \"this feels over-animated / tone down the motion\", \"measure the running app's motion\", \"how does this actually animate\", or wants a roadmap of motion fixes across a Slint surface rather than a single-diff review (that gate is local-review-ui-motion).",
    "name": "local-improve-ui-motion"
  },
  "uri": "skill://local-improve-ui-motion/SKILL.md"
}
```
