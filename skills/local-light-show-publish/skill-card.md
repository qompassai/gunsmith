# skill-card: local-light-show-publish

Publish the Owner's Light Show game (ai.qompass.lightshow) to Google Play, F-Droid, and Windows: the release build, artifact-level verification, signing split, and the F-Droid channel split. Use when asked to publish, release, ship, or check the release readiness of light-show / the game on any of the three channels.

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
    "skill_md_sha256": "812b95204014aff74ffe0af881c039eee53f4b91230c335acc69305433a4d0f4"
  },
  "files": [
    {
      "digest": "sha256:812b95204014aff74ffe0af881c039eee53f4b91230c335acc69305433a4d0f4",
      "size": 11839,
      "uri": "skill://local-light-show-publish/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-light-show-publish/flake.lock"
    },
    {
      "digest": "sha256:4a974a94dd07e361c028f6de04ed6e06807e5c1f8dc1b336d02e16006add5416",
      "size": 1107,
      "uri": "skill://local-light-show-publish/flake.nix"
    },
    {
      "digest": "sha256:1a661dacbb6ae04443f626bf43d4d0537a79ae25f6823fd00924c17553c2184b",
      "size": 5624,
      "uri": "skill://local-light-show-publish/references/gates.md"
    },
    {
      "digest": "sha256:550108d927af73d31394ecc18169b26e94799dfa719b5b7ebcdc84b680d73285",
      "size": 538,
      "uri": "skill://local-light-show-publish/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Publish the Owner's Light Show game (ai.qompass.lightshow) to Google Play, F-Droid, and Windows: the release build, artifact-level verification, signing split, and the F-Droid channel split. Use when asked to publish, release, ship, or check the release readiness of light-show / the game on any of the three channels.",
    "name": "local-light-show-publish"
  },
  "uri": "skill://local-light-show-publish/SKILL.md"
}
```
