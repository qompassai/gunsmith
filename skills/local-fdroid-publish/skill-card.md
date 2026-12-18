# skill-card: local-fdroid-publish

Take an Android app from source repo to a merged F-Droid submission: eligibility, fastlane metadata, fdroiddata recipe, deterministic validation gates, and the GitLab MR. Use when the user asks to publish or submit an app to F-Droid, write fdroiddata metadata, or check F-Droid readiness.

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
    "skill_md_sha256": "33238c07011b4831ad9e63e7bea8daa8e6e59c3aaa554adb9732fef6bd6b4fa5"
  },
  "files": [
    {
      "digest": "sha256:33238c07011b4831ad9e63e7bea8daa8e6e59c3aaa554adb9732fef6bd6b4fa5",
      "size": 7082,
      "uri": "skill://local-fdroid-publish/SKILL.md"
    },
    {
      "digest": "sha256:41d4011ca5dadbc25ad9206a7e5ebdccfa624af1ef6037a54302286c0472713d",
      "size": 1438,
      "uri": "skill://local-fdroid-publish/assets/metadata-template.yml"
    },
    {
      "digest": "sha256:45016becd07ce9418c2781080a3f5b2283461104186bca040e706bbcfc06e643",
      "size": 16689,
      "uri": "skill://local-fdroid-publish/bin/fdroid-publish-check"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-fdroid-publish/flake.lock"
    },
    {
      "digest": "sha256:5d236ce2a7d59aea16c84b444136bf08ce51939f2c88dae63f5c5f4bc467cd8f",
      "size": 1117,
      "uri": "skill://local-fdroid-publish/flake.nix"
    },
    {
      "digest": "sha256:8482ca9a7815caa7593e30c6a3957f1c271a5c34201805888bae3484bca19fba",
      "size": 7849,
      "uri": "skill://local-fdroid-publish/references/categories.md"
    },
    {
      "digest": "sha256:374c230e513206b6475d3679dba4b53553269ebcad740b905c83d63951077623",
      "size": 2525,
      "uri": "skill://local-fdroid-publish/references/fastlane-tree.md"
    },
    {
      "digest": "sha256:1f48e91cb73d25cd0cea05a1418d8955548758d0c82c90ad728805c3c11a4b4f",
      "size": 5620,
      "uri": "skill://local-fdroid-publish/references/metadata-fields.md"
    },
    {
      "digest": "sha256:49f39ab83a875b1ca5bc7da1e777e6df48fd8a459df5e2e5b85fb5fdee3728b9",
      "size": 499,
      "uri": "skill://local-fdroid-publish/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Take an Android app from source repo to a merged F-Droid submission: eligibility, fastlane metadata, fdroiddata recipe, deterministic validation gates, and the GitLab MR. Use when the user asks to publish or submit an app to F-Droid, write fdroiddata metadata, or check F-Droid readiness.",
    "name": "local-fdroid-publish"
  },
  "uri": "skill://local-fdroid-publish/SKILL.md"
}
```
