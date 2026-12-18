# skill-card: local-studio-start

Detect where a game project stands in the studio pipeline and onboard it if it is not set up yet. Reads the project's pipeline catalog, resolved project config, gate registry, and state file, verifies the artifacts on disk against the catalog, and reports the current phase, what exists, what is missing, and the next step. Use when starting or resuming studio work on a game ("where are we on Strobe", "start the studio workflow", "resume the game project"), after a context reset or compaction, or before running any other studio skill on an unfamiliar project. Do NOT use for day-to-day story work on a project whose stage was detected this session.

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
    "skill_md_sha256": "64b78d630a08dba4f7c427b29307f44f1a271743fdea2a6302ed471564f41a52"
  },
  "files": [
    {
      "digest": "sha256:64b78d630a08dba4f7c427b29307f44f1a271743fdea2a6302ed471564f41a52",
      "size": 4543,
      "uri": "skill://local-studio-start/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-studio-start/flake.lock"
    },
    {
      "digest": "sha256:9dd399d6a54d317bcea17f01016f15a39a6be5ef4f3a5f9d362d6e8ca87cb776",
      "size": 803,
      "uri": "skill://local-studio-start/flake.nix"
    },
    {
      "digest": "sha256:a6fe5c8f5939bad3a736765b72a1a5a607796b7e15f9b8a14f2d017452592c19",
      "size": 8074,
      "uri": "skill://local-studio-start/references/artefact-schemas.md"
    }
  ],
  "frontmatter": {
    "description": "Detect where a game project stands in the studio pipeline and onboard it if it is not set up yet. Reads the project's pipeline catalog, resolved project config, gate registry, and state file, verifies the artifacts on disk against the catalog, and reports the current phase, what exists, what is missing, and the next step. Use when starting or resuming studio work on a game (\"where are we on Strobe\", \"start the studio workflow\", \"resume the game project\"), after a context reset or compaction, or before running any other studio skill on an unfamiliar project. Do NOT use for day-to-day story work on a project whose stage was detected this session.",
    "name": "local-studio-start"
  },
  "uri": "skill://local-studio-start/SKILL.md"
}
```
