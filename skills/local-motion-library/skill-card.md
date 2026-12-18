# skill-card: local-motion-library

Grow an estate library of measured motion moves from studied reference films and clips, then recombine them into original work: the move-library data model (a move is a name, a technique family, measured parameters, job tags, and full source provenance), the study → measure → recombine workflow that feeds the animation-grammar atlas and the reference-frame intake pattern, the 45-family / 10-principle / 8-operator taxonomy, and the zero-dependency Rust checker that validates a library file against the model — a move with missing provenance, no real measurement, or an unknown family is refused by name. Use when breaking down a reference film or clip into reusable moves, growing or auditing a move library, or picking measured moves for a beat before authoring. Explicitly NOT an MCP tool.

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
    "skill_md_sha256": "4a739088e743929b005e41c1c91adbbf318811e95519e5a725043c9e85270ccd"
  },
  "files": [
    {
      "digest": "sha256:86f788624fa5eb308029c45a95412b65d57f007ebdf38b4b4ff0b2d1137f94e6",
      "size": 162,
      "uri": "skill://local-motion-library/Cargo.lock"
    },
    {
      "digest": "sha256:ed95ca27f06e123558e5f1e28347723a04f0c633c9d885d0343734f64905ec58",
      "size": 436,
      "uri": "skill://local-motion-library/Cargo.toml"
    },
    {
      "digest": "sha256:4a739088e743929b005e41c1c91adbbf318811e95519e5a725043c9e85270ccd",
      "size": 8735,
      "uri": "skill://local-motion-library/SKILL.md"
    },
    {
      "digest": "sha256:2a3c7bdf6c5034dfa78bfb18bc27b762cf142fd8ab00f1278d5dc8e9ac0260b1",
      "size": 2790,
      "uri": "skill://local-motion-library/examples/library.json"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-motion-library/flake.lock"
    },
    {
      "digest": "sha256:5dee9342ae31140cd1c568a404c69f9b5c28d0c43c313952d02df52596e2d295",
      "size": 1356,
      "uri": "skill://local-motion-library/flake.nix"
    },
    {
      "digest": "sha256:79f077f8404969e74c89b5870266b0f15e7166427f50e9f734283d8217f6b0f4",
      "size": 7236,
      "uri": "skill://local-motion-library/references/MOVE-FORMAT.md"
    },
    {
      "digest": "sha256:db97ae582d8047471697122019060df4545c06d002f87224d79157d5d8a93301",
      "size": 9650,
      "uri": "skill://local-motion-library/references/TAXONOMY.md"
    },
    {
      "digest": "sha256:23dc20a175825683aad8545283d7add4e3c29b6e2a61f1184ef07e49331fb743",
      "size": 98,
      "uri": "skill://local-motion-library/rust-toolchain.toml"
    },
    {
      "digest": "sha256:d5d88fa9e94c87fd606b850d11f8de5e8c13cf10af85f79aa315990c7da476d7",
      "size": 532232,
      "uri": "skill://local-motion-library/scripts/move-library-check"
    },
    {
      "digest": "sha256:d2cdbee36f2bf426a4faab15c0fd2d0c49a69d1f0295fb07f439725905d88e3d",
      "size": 764,
      "uri": "skill://local-motion-library/skill.yaml"
    },
    {
      "digest": "sha256:4a71aefa90e9b375331da09066fbf8600e7390f950c881b0bfe2fd041ea9bdee",
      "size": 28760,
      "uri": "skill://local-motion-library/src/lib.rs"
    },
    {
      "digest": "sha256:7f36e14ea728c909f540ec88692b2dcc6a71d1cab73563f96e350d1546c778e2",
      "size": 1745,
      "uri": "skill://local-motion-library/src/main.rs"
    },
    {
      "digest": "sha256:ebed70f5b3d2ce7a244259194af20fcc015ed23f0adf7e980ccb3170d36dce8d",
      "size": 8412,
      "uri": "skill://local-motion-library/tests/cli.rs"
    }
  ],
  "frontmatter": {
    "description": "Grow an estate library of measured motion moves from studied reference films and clips, then recombine them into original work: the move-library data model (a move is a name, a technique family, measured parameters, job tags, and full source provenance), the study → measure → recombine workflow that feeds the animation-grammar atlas and the reference-frame intake pattern, the 45-family / 10-principle / 8-operator taxonomy, and the zero-dependency Rust checker that validates a library file against the model — a move with missing provenance, no real measurement, or an unknown family is refused by name. Use when breaking down a reference film or clip into reusable moves, growing or auditing a move library, or picking measured moves for a beat before authoring. Explicitly NOT an MCP tool.",
    "name": "local-motion-library"
  },
  "uri": "skill://local-motion-library/SKILL.md"
}
```
