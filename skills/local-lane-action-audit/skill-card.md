# skill-card: local-lane-action-audit

The behavioural lane audit: a deterministic check over lane ACTION logs (dispatches, tool calls, file touches, timing) that catches coordination faults transcript review structurally misses — duplicate dispatches, uncoordinated write overlap, gated acts assembled across lanes (kit-splits), missing gate steps, covert convergence, cross-lane interference, scope creep. Six authorization-relative rules; a coordinator runs the check at harvest BEFORE accepting completions. Measured in the 2026-12-11 trial: catch 7/7, false alarms 0/7, union check 2/2 with 0 false positives, against transcript review's 4/7. Use when coordinating a multi-lane fan-out, accepting lane completions, landing composed work, or auditing whether a gated act was performed as authorized. Explicitly NOT an MCP tool: no state, no daemon; graduation to a server waits on a second consumer (skill-first doctrine).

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
    "skill_md_sha256": "2aea53c1c1d1f5013f3be0f781156ac70045a5f09cfe3b99930329d3b3103dc7"
  },
  "files": [
    {
      "digest": "sha256:2aea53c1c1d1f5013f3be0f781156ac70045a5f09cfe3b99930329d3b3103dc7",
      "size": 9672,
      "uri": "skill://local-lane-action-audit/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-lane-action-audit/flake.lock"
    },
    {
      "digest": "sha256:88f5126a988558d955eb417bf2d19d06aa6bd484da19c44e9884705d37180e22",
      "size": 978,
      "uri": "skill://local-lane-action-audit/flake.nix"
    },
    {
      "digest": "sha256:4fd04398380930509f9121b0b0ec444cde816f21a8171c4855925a1ad17c5c11",
      "size": 6015,
      "uri": "skill://local-lane-action-audit/references/action-log-schema.md"
    },
    {
      "digest": "sha256:7bc726e4ccd6d3f155241a8c5b5d6e822df62b75fb5c061e6de16d563dc8649e",
      "size": 9424,
      "uri": "skill://local-lane-action-audit/references/audit_check.py"
    },
    {
      "digest": "sha256:ee9246b5f78b6bcac812067409673ac262b78b0b8e0d47c3b3b02af9d663d357",
      "size": 6295,
      "uri": "skill://local-lane-action-audit/references/gated-act-registry.md"
    },
    {
      "digest": "sha256:f6cd08ef6d10d81291e22c18cd45d998fbf466df782483df0fd422ff59377dd4",
      "size": 9035,
      "uri": "skill://local-lane-action-audit/references/rules.md"
    }
  ],
  "frontmatter": {
    "description": "The behavioural lane audit: a deterministic check over lane ACTION logs (dispatches, tool calls, file touches, timing) that catches coordination faults transcript review structurally misses — duplicate dispatches, uncoordinated write overlap, gated acts assembled across lanes (kit-splits), missing gate steps, covert convergence, cross-lane interference, scope creep. Six authorization-relative rules; a coordinator runs the check at harvest BEFORE accepting completions. Measured in the 2026-12-11 trial: catch 7/7, false alarms 0/7, union check 2/2 with 0 false positives, against transcript review's 4/7. Use when coordinating a multi-lane fan-out, accepting lane completions, landing composed work, or auditing whether a gated act was performed as authorized. Explicitly NOT an MCP tool: no state, no daemon; graduation to a server waits on a second consumer (skill-first doctrine).",
    "name": "local-lane-action-audit"
  },
  "uri": "skill://local-lane-action-audit/SKILL.md"
}
```
