# skill-card: local-live-measurement-gate

Measure a risky change against the live system before it ships, then re-measure after. Use when shipping a config flip, a gate or threshold change, a rule or verdict-logic change, a filter, a migration, or a new default — any change whose failure mode is probabilistic rather than binary, where tests can pass while the change is wrong on real data. Assemble 10 to 20 real cases from the live surface, run the change in shadow or dry mode, record occurrence rates per failure class, ship only with the measured rates in the report, and re-measure on the same case set within a day of shipping. The live-measurement half of D-713.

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
    "skill_md_sha256": "0afb78c325acc6491aa04e67836e8080472c9880ed02d15370ad01d5b1d4f222"
  },
  "files": [
    {
      "digest": "sha256:0afb78c325acc6491aa04e67836e8080472c9880ed02d15370ad01d5b1d4f222",
      "size": 9260,
      "uri": "skill://local-live-measurement-gate/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-live-measurement-gate/flake.lock"
    },
    {
      "digest": "sha256:4ee070266b9c4fb8e866d958cc2044638a64d4ffefda542bd8b7f174ee7380b9",
      "size": 957,
      "uri": "skill://local-live-measurement-gate/flake.nix"
    },
    {
      "digest": "sha256:f28317ef44477b7ad2ea9bdf641ea16827dda62a3520e8745fe47ca1e56b615d",
      "size": 2458,
      "uri": "skill://local-live-measurement-gate/references/gate-record-template.md"
    },
    {
      "digest": "sha256:b722ba5a88e40f55643f2b8e120e115b8c510f0a9df2ac0eef069c2d10f7ad43",
      "size": 5648,
      "uri": "skill://local-live-measurement-gate/references/worked-example-worker-watch-v3.md"
    }
  ],
  "frontmatter": {
    "description": "Measure a risky change against the live system before it ships, then re-measure after. Use when shipping a config flip, a gate or threshold change, a rule or verdict-logic change, a filter, a migration, or a new default — any change whose failure mode is probabilistic rather than binary, where tests can pass while the change is wrong on real data. Assemble 10 to 20 real cases from the live surface, run the change in shadow or dry mode, record occurrence rates per failure class, ship only with the measured rates in the report, and re-measure on the same case set within a day of shipping. The live-measurement half of D-713.",
    "name": "local-live-measurement-gate"
  },
  "uri": "skill://local-live-measurement-gate/SKILL.md"
}
```
