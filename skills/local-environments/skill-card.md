# skill-card: local-environments

Build game backgrounds/environments through Route E (env-plate/1): lock a palette + light + framing record first (env-lock/1), build the place as five scroll-factored depth bands, gate it hard on BG-UNIFY-1 (one palette and one light field over room, characters, and UI together, so the scene reads as one volume), add a deterministic ambient layer, freeze it as an environment-package/1 with a sha256 manifest, and hand it to a game shell under a fail-closed playback contract. Plate/band route only — no 3D set profile exists yet. Use when authoring, reviewing, or integrating a background, room, vista, world plate, or living backdrop for any estate game (MoonDeep, Niflheim, torogao, lumen). Trigger keywords: environment route, Route E, background plate, env-lock, environment package, unified light, BG-UNIFY-1, parallax bands, living backdrop.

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
    "skill_md_sha256": "3d36821a202728b1be4ea8e9f06263a6e62ec3cac157dfaef20738a1994db914"
  },
  "files": [
    {
      "digest": "sha256:3d36821a202728b1be4ea8e9f06263a6e62ec3cac157dfaef20738a1994db914",
      "size": 10746,
      "uri": "skill://local-environments/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-environments/flake.lock"
    },
    {
      "digest": "sha256:df1f0671ec7150226f0149a4728800d24838f37d5ba91f85afe4c14fe9282ac1",
      "size": 803,
      "uri": "skill://local-environments/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Build game backgrounds/environments through Route E (env-plate/1): lock a palette + light + framing record first (env-lock/1), build the place as five scroll-factored depth bands, gate it hard on BG-UNIFY-1 (one palette and one light field over room, characters, and UI together, so the scene reads as one volume), add a deterministic ambient layer, freeze it as an environment-package/1 with a sha256 manifest, and hand it to a game shell under a fail-closed playback contract. Plate/band route only — no 3D set profile exists yet. Use when authoring, reviewing, or integrating a background, room, vista, world plate, or living backdrop for any estate game (MoonDeep, Niflheim, torogao, lumen). Trigger keywords: environment route, Route E, background plate, env-lock, environment package, unified light, BG-UNIFY-1, parallax bands, living backdrop.",
    "name": "local-environments"
  },
  "uri": "skill://local-environments/SKILL.md"
}
```
