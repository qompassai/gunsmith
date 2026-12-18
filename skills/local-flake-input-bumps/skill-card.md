# skill-card: local-flake-input-bumps

Move one Nix flake input, most often nixpkgs, to a new revision across many repositories. Ships a read-only tool that shows which lock files disagree with the shared pin and prints the order to bump them in. Use when the fleet's pin moves, when two repositories build against different nixpkgs, or when a flake picks up an old input through another repository. Not for how to write or lint Nix code (local-tiger-style-nix).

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
    "skill_md_sha256": "a485831ae73e009503ab3108e7b0746fa700d873589e182278a664d3c9a83e7e"
  },
  "files": [
    {
      "digest": "sha256:9e3a60f1e6ec4ae60215c11d54b171392745ec25e9dded433d5bd921363af316",
      "size": 35,
      "uri": "skill://local-flake-input-bumps/.ruff_cache/.gitignore"
    },
    {
      "digest": "sha256:38f9e3ced87441d8e67e7e0a8e4ce8a9f16b0f4929ae2cb214028df659557161",
      "size": 204,
      "uri": "skill://local-flake-input-bumps/.ruff_cache/0.17.8/4904308529674882446"
    },
    {
      "digest": "sha256:597bd58540eb454363fcbef9d8a89c549f791c43cea20c4cf5513a88b519700a",
      "size": 212,
      "uri": "skill://local-flake-input-bumps/.ruff_cache/0.17.8/9585649127601577641"
    },
    {
      "digest": "sha256:5953156d7e0c564a427251316eaf26f8870e6483ae2197f916b630e4f93e31ae",
      "size": 43,
      "uri": "skill://local-flake-input-bumps/.ruff_cache/CACHEDIR.TAG"
    },
    {
      "digest": "sha256:a485831ae73e009503ab3108e7b0746fa700d873589e182278a664d3c9a83e7e",
      "size": 4480,
      "uri": "skill://local-flake-input-bumps/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-flake-input-bumps/flake.lock"
    },
    {
      "digest": "sha256:041ff8e81ffd8e8962510352a4940d3396861caaccf7c94bc6bae49e5c0cfba3",
      "size": 1087,
      "uri": "skill://local-flake-input-bumps/flake.nix"
    },
    {
      "digest": "sha256:d5f3a2adbe84f5d8fbb86611c07d193090b0d3be3f0a45649957cc991235b154",
      "size": 1435,
      "uri": "skill://local-flake-input-bumps/references/CENSUS.md"
    },
    {
      "digest": "sha256:5ba8896353096fc1585b574ef2adf91869438e3f6b914d866d6bd4d25046b8dc",
      "size": 7007,
      "uri": "skill://local-flake-input-bumps/scripts/flake_fleet.py"
    },
    {
      "digest": "sha256:9c309db998497918bcea4b1ed3e6bfbb01fab82bc9c143218b01cc246d4cc291",
      "size": 4382,
      "uri": "skill://local-flake-input-bumps/tests/test_flake_fleet.py"
    }
  ],
  "frontmatter": {
    "description": "Move one Nix flake input, most often nixpkgs, to a new revision across many repositories. Ships a read-only tool that shows which lock files disagree with the shared pin and prints the order to bump them in. Use when the fleet's pin moves, when two repositories build against different nixpkgs, or when a flake picks up an old input through another repository. Not for how to write or lint Nix code (local-tiger-style-nix).",
    "license": "Apache-2.0",
    "name": "local-flake-input-bumps"
  },
  "uri": "skill://local-flake-input-bumps/SKILL.md"
}
```
