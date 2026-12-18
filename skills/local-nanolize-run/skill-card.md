# skill-card: local-nanolize-run

Run a nano-freeze/1 rewrite: a repository rewritten from scratch into a compact implementation whose selected behavior is proven against checks frozen on the original, under a deterministic verifier neither the author nor the test designer can move. Covers the capability census and Owner feature selection, check strengthening with the per-capability knock-out census, the hash-bound freeze, blind author / blind test-designer roles, sentinel-pair verification with the paper's three-status delivery, and the refusal gates R-1 to R-7. Use when asked to nanolize a repo, shrink or rewrite a codebase while preserving behavior, freeze behavior checks before a rewrite, run a knock-out census on a test suite, or design a verified-compact rewrite of an estate tree.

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
    "skill_md_sha256": "0700047ed34e2a46bd305f2874b64cb96328b5c0f3bd1da9227f319f195c3945"
  },
  "files": [
    {
      "digest": "sha256:0700047ed34e2a46bd305f2874b64cb96328b5c0f3bd1da9227f319f195c3945",
      "size": 11358,
      "uri": "skill://local-nanolize-run/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-nanolize-run/flake.lock"
    },
    {
      "digest": "sha256:dda891d666ac47f47d90896e50bb02177b594c01fb9275e2469a9a03e3152aca",
      "size": 964,
      "uri": "skill://local-nanolize-run/flake.nix"
    },
    {
      "digest": "sha256:880160665d93be3c8d1b4e9d7b0a24e4f1178ba92fa2360f1ac3dc83c3ee0608",
      "size": 3816,
      "uri": "skill://local-nanolize-run/references/protocol.md"
    },
    {
      "digest": "sha256:309d88a62c4e69690df37b6fb4819a9eca66344ca917081aff1f102d64853386",
      "size": 1719,
      "uri": "skill://local-nanolize-run/references/provenance.md"
    },
    {
      "digest": "sha256:9e09ea5c3472243d1055c663a80b178cba2c68c3724e9f213e506228857ecb9c",
      "size": 10843,
      "uri": "skill://local-nanolize-run/scripts/__pycache__/nano_common.cpython-312.pyc"
    },
    {
      "digest": "sha256:a5243dbca00ed20282592121a0b8b549212f0b76ac837f957bdc52beb47d6699",
      "size": 5203,
      "uri": "skill://local-nanolize-run/scripts/freeze.py"
    },
    {
      "digest": "sha256:7201b322ad76d2397c5893b54c67e51f72e933cc938b545b8ac592efa399ffbc",
      "size": 3501,
      "uri": "skill://local-nanolize-run/scripts/knockout.py"
    },
    {
      "digest": "sha256:c517dcedf119a5f4ed5fe37e9e3ab715a0b995b558556efc8e7b35b8da9d3ae7",
      "size": 6837,
      "uri": "skill://local-nanolize-run/scripts/nano_common.py"
    },
    {
      "digest": "sha256:d6d351ab4ca70caf6ac5ac3aae1629a32ce11932e5824095b1d190543192914a",
      "size": 1867,
      "uri": "skill://local-nanolize-run/scripts/sizecensus.py"
    },
    {
      "digest": "sha256:3d5b57d2fc8bf9762ff790a4ce91af820e5bd1c768ce626b8c0f12ee7901c501",
      "size": 8018,
      "uri": "skill://local-nanolize-run/scripts/verify.py"
    }
  ],
  "frontmatter": {
    "description": "Run a nano-freeze/1 rewrite: a repository rewritten from scratch into a compact implementation whose selected behavior is proven against checks frozen on the original, under a deterministic verifier neither the author nor the test designer can move. Covers the capability census and Owner feature selection, check strengthening with the per-capability knock-out census, the hash-bound freeze, blind author / blind test-designer roles, sentinel-pair verification with the paper's three-status delivery, and the refusal gates R-1 to R-7. Use when asked to nanolize a repo, shrink or rewrite a codebase while preserving behavior, freeze behavior checks before a rewrite, run a knock-out census on a test suite, or design a verified-compact rewrite of an estate tree.",
    "name": "local-nanolize-run"
  },
  "uri": "skill://local-nanolize-run/SKILL.md"
}
```
