# skill-card: local-ontrack-publish

Publish the Owner's ONTrack app (ai.qompass.ontrack) to Google Play and F-Droid: build/sign flow, its networked-app Data Safety posture, and its fdroiddata recipe. Use when asked to publish, release, ship, or check release readiness for ONTrack / ontrack. Companion to light-show-publish; generic F-Droid mechanics live in fdroid-publish.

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
    "skill_md_sha256": "bd6011d25270c5613f1fde0091582192494e3b62b5d65bdee9399a91f5cde38e"
  },
  "files": [
    {
      "digest": "sha256:bd6011d25270c5613f1fde0091582192494e3b62b5d65bdee9399a91f5cde38e",
      "size": 10880,
      "uri": "skill://local-ontrack-publish/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-ontrack-publish/flake.lock"
    },
    {
      "digest": "sha256:8371334db5264d57efa65f04d4769179aebcd825860d155bc3da98d789a6b3ef",
      "size": 1234,
      "uri": "skill://local-ontrack-publish/flake.nix"
    },
    {
      "digest": "sha256:b3561a3adf856cb5dc09619e04667f660cb24e27966756bf1f2d478f6a886621",
      "size": 552,
      "uri": "skill://local-ontrack-publish/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Publish the Owner's ONTrack app (ai.qompass.ontrack) to Google Play and F-Droid: build/sign flow, its networked-app Data Safety posture, and its fdroiddata recipe. Use when asked to publish, release, ship, or check release readiness for ONTrack / ontrack. Companion to light-show-publish; generic F-Droid mechanics live in fdroid-publish.",
    "name": "local-ontrack-publish"
  },
  "uri": "skill://local-ontrack-publish/SKILL.md"
}
```
