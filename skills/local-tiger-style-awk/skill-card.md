# skill-card: local-tiger-style-awk

Write or review AWK code in the Owner's Tiger Style: safety-first AWK standard with explicit contracts, bounded record processing, and disciplined field handling. Use when writing, regenerating, refactoring, reviewing, or debugging AWK - especially one-pass log filters, report generators, and text pipelines that must behave identically under gawk and portable awks. Toolchain pairing: awk-language-server for LSP, gawk --lint (Diver's catalogued linter) for diagnostics; no formatter is catalogued in Diver for AWK and no DAP exists. Covers contract-first pattern-action design, FS/RS discipline, numeric-string conversion traps, bounded getline and record counts, deterministic output ordering, and half-adversarial test splits. Trigger keywords: gawk, mawk, pattern-action, FS, RS, getline, OFMT, sorted_in, --lint. See references/TIGER_STYLE_AWK.md for the full guide.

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
    "skill_md_sha256": "97971e2108974aa1f1c4f2916136e28d38b47945fb1deedc8b8296eabf36355a"
  },
  "files": [
    {
      "digest": "sha256:97971e2108974aa1f1c4f2916136e28d38b47945fb1deedc8b8296eabf36355a",
      "size": 6857,
      "uri": "skill://local-tiger-style-awk/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-awk/flake.lock"
    },
    {
      "digest": "sha256:0fd527b743209e89de4efdcbbc8e160afbb3bdd4b2fdcf35834670b62cc33e35",
      "size": 1126,
      "uri": "skill://local-tiger-style-awk/flake.nix"
    },
    {
      "digest": "sha256:73388b9b13a729ac4e6bccc41073633da17db12272946843a50ed386c4b9b180",
      "size": 40055,
      "uri": "skill://local-tiger-style-awk/references/TIGER_STYLE_AWK.md"
    },
    {
      "digest": "sha256:5f30b7c28f0c973be25f360236b98e44a1e44c16ca5653a17f8fdabc0d828758",
      "size": 1088,
      "uri": "skill://local-tiger-style-awk/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review AWK code in the Owner's Tiger Style: safety-first AWK standard with explicit contracts, bounded record processing, and disciplined field handling. Use when writing, regenerating, refactoring, reviewing, or debugging AWK - especially one-pass log filters, report generators, and text pipelines that must behave identically under gawk and portable awks. Toolchain pairing: awk-language-server for LSP, gawk --lint (Diver's catalogued linter) for diagnostics; no formatter is catalogued in Diver for AWK and no DAP exists. Covers contract-first pattern-action design, FS/RS discipline, numeric-string conversion traps, bounded getline and record counts, deterministic output ordering, and half-adversarial test splits. Trigger keywords: gawk, mawk, pattern-action, FS, RS, getline, OFMT, sorted_in, --lint. See references/TIGER_STYLE_AWK.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-awk"
  },
  "uri": "skill://local-tiger-style-awk/SKILL.md"
}
```
