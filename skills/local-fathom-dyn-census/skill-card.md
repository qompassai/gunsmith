# skill-card: local-fathom-dyn-census

Run fathom's dynamic census over a core file: the scripted plain-gdb lane (dyn_census.py driver + fathom-dyn.sh wrapper on primo) that censuses a core's regions and searches declared patterns, emitting fathom-dyn-census 1 JSON where NT_FILE is the mapping truth and PT_LOAD is the content truth, elided regions are first-class, and every hit is stamped via core or backing-file. Use when a core file needs a dynamic census for fathom RE work, when setting up or re-running the fathom-dyn gate battery, or when asked about launch/attach routes for a title (those are refusals without a per-title Owner execution ruling). Trigger keywords: fathom-dyn, dynamic census, dyn_census.py, core file census, NT_FILE, PT_LOAD, elided region, FATHOMDYN-ENV, FATHOMDYN-RULING, ptrace_scope, gcore.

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
    "skill_md_sha256": "c65ca31bd7b98be801955d8f9486d88253b25699cffcb08d5faa8becc28068e8"
  },
  "files": [
    {
      "digest": "sha256:c65ca31bd7b98be801955d8f9486d88253b25699cffcb08d5faa8becc28068e8",
      "size": 9283,
      "uri": "skill://local-fathom-dyn-census/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-fathom-dyn-census/flake.lock"
    },
    {
      "digest": "sha256:9f8086377bc4e62630f65a620659adfcfa3f391e57d8dbe030cb07bddb0d1507",
      "size": 1129,
      "uri": "skill://local-fathom-dyn-census/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Run fathom's dynamic census over a core file: the scripted plain-gdb lane (dyn_census.py driver + fathom-dyn.sh wrapper on primo) that censuses a core's regions and searches declared patterns, emitting fathom-dyn-census 1 JSON where NT_FILE is the mapping truth and PT_LOAD is the content truth, elided regions are first-class, and every hit is stamped via core or backing-file. Use when a core file needs a dynamic census for fathom RE work, when setting up or re-running the fathom-dyn gate battery, or when asked about launch/attach routes for a title (those are refusals without a per-title Owner execution ruling). Trigger keywords: fathom-dyn, dynamic census, dyn_census.py, core file census, NT_FILE, PT_LOAD, elided region, FATHOMDYN-ENV, FATHOMDYN-RULING, ptrace_scope, gcore.",
    "name": "local-fathom-dyn-census"
  },
  "uri": "skill://local-fathom-dyn-census/SKILL.md"
}
```
