# skill-card: local-review-ui-motion

Block/Approve gate for application-UI motion in Slint: review .slint diffs (menus, panels, sheets, toasts, drawers, in torogao apps, MoonDeep mobile, the rig editor, the desktop workbench) against ten motion standards with exact Slint values — frequency gate (never animate keyboard-initiated actions), sub-300ms duration budgets, strong ease-out cubic-bezier tokens, no ease-in on UI, no transform-scale from 0%, trigger-anchored transform-origin, interruptible animate blocks over Timer loops, render-only properties, reduced-motion honoured, OE-1b flicker safety. Also judges realised-motion evidence when supplied: frame-burst contact sheets compared against the motion the diff declares (realised duration, dropped frames, drift tails, luminance swings). Trigger when the Owner asks to review UI animation, check a Slint transition or easing, gate motion in an app screen, or audit durations in a diff. NOT character animation — that is local-animate-a-character; NOT animated text — that is local-kinetic-ui.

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
    "skill_md_sha256": "c7ba2fee25e31f5fed72ce844cb1ca17124e68a187f0a2b936f2c93a442ad6b6"
  },
  "files": [
    {
      "digest": "sha256:c7ba2fee25e31f5fed72ce844cb1ca17124e68a187f0a2b936f2c93a442ad6b6",
      "size": 20811,
      "uri": "skill://local-review-ui-motion/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-review-ui-motion/flake.lock"
    },
    {
      "digest": "sha256:900d7fca045f38f7d17058347c18647944c7e3706d5113d0a832dbade7583570",
      "size": 945,
      "uri": "skill://local-review-ui-motion/flake.nix"
    },
    {
      "digest": "sha256:337df234810338c02cab88301dd26cfb73f69607ec032d117e5c3bca37a0de4d",
      "size": 4018,
      "uri": "skill://local-review-ui-motion/references/CONTROLS.md"
    },
    {
      "digest": "sha256:568601aa0a87255950202f2ea3fe95b66b43c3ff918f249e80591ed7862be10b",
      "size": 5317,
      "uri": "skill://local-review-ui-motion/references/REALISED-EVIDENCE.md"
    },
    {
      "digest": "sha256:2306b58bfb3c3e1264ae8cc9c750af2d1aba76c89200767bf327190572b6c93f",
      "size": 17725,
      "uri": "skill://local-review-ui-motion/references/STANDARDS-SLINT.md"
    },
    {
      "digest": "sha256:db8210cbb46af8326961753e234ebae8dfc75f70b88ab26c6ab143d9166b2bc7",
      "size": 1263,
      "uri": "skill://local-review-ui-motion/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Block/Approve gate for application-UI motion in Slint: review .slint diffs (menus, panels, sheets, toasts, drawers, in torogao apps, MoonDeep mobile, the rig editor, the desktop workbench) against ten motion standards with exact Slint values — frequency gate (never animate keyboard-initiated actions), sub-300ms duration budgets, strong ease-out cubic-bezier tokens, no ease-in on UI, no transform-scale from 0%, trigger-anchored transform-origin, interruptible animate blocks over Timer loops, render-only properties, reduced-motion honoured, OE-1b flicker safety. Also judges realised-motion evidence when supplied: frame-burst contact sheets compared against the motion the diff declares (realised duration, dropped frames, drift tails, luminance swings). Trigger when the Owner asks to review UI animation, check a Slint transition or easing, gate motion in an app screen, or audit durations in a diff. NOT character animation — that is local-animate-a-character; NOT animated text — that is local-kinetic-ui.",
    "name": "local-review-ui-motion"
  },
  "uri": "skill://local-review-ui-motion/SKILL.md"
}
```
