# skill-card: local-mesh-trial-repair-qa

Give an STL or 3MF file a fail-closed repairability verdict before any print or use decision: a full defect census (degenerate/duplicate faces, boundary edges, holes, non-manifold edges and vertices, winding conflicts, inside-out shells, stored-normal mismatches, self-intersections) plus a four-way verdict — ok / repairable / partly_repairable / needs_manual_review — derived from an in-memory trial repair that never touches the original. A gated repair step writes a new binary STL only for ok/repairable verdicts and refuses to overwrite its input. Stdlib-only Python, fully local. Use when an STL/3MF surfaces in an intake, a download, or a print side path and someone must decide whether it is sound, fixable, or manual-review material. NOT for rigged game assets or .blend bodies — those stay with the Blender checker-report/1 and A10.1/A10.2 route.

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
    "skill_md_sha256": "b92828af8f095106476aed0caa2cf0763ffe0fbbd164d8bed970c16cfc190ba7"
  },
  "files": [
    {
      "digest": "sha256:b92828af8f095106476aed0caa2cf0763ffe0fbbd164d8bed970c16cfc190ba7",
      "size": 15051,
      "uri": "skill://local-mesh-trial-repair-qa/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-mesh-trial-repair-qa/flake.lock"
    },
    {
      "digest": "sha256:9928752282f61ca197af24ac56bc7988e2351d0e92bd5d276302d70f0edd9d6d",
      "size": 1441,
      "uri": "skill://local-mesh-trial-repair-qa/flake.nix"
    },
    {
      "digest": "sha256:042c1c8e438f7fd665a3a94009a1ec59b33b2743cfed30fead0f7670fac8723a",
      "size": 1824,
      "uri": "skill://local-mesh-trial-repair-qa/references/UPSTREAM.md"
    },
    {
      "digest": "sha256:de3d9e12ada14784ca706980ed512febb3e22a330f3cc2ac134f99ea10ee6fff",
      "size": 33546,
      "uri": "skill://local-mesh-trial-repair-qa/scripts/meshcheck.py"
    },
    {
      "digest": "sha256:50ae5655663a3daacbd282e7de09c018786be88ae80a6d1e1569bfa16605e822",
      "size": 921,
      "uri": "skill://local-mesh-trial-repair-qa/skill.yaml"
    },
    {
      "digest": "sha256:a6afaafc0e0496ee4b55b9145e0808ec5892c7e49fa8c812cc3b0d3492374a81",
      "size": 155,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/Cargo.lock"
    },
    {
      "digest": "sha256:0465c1aee4ba374787954e6a7ad4a708735f7c8e85d47578c1a3e7198186841f",
      "size": 402,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/Cargo.toml"
    },
    {
      "digest": "sha256:f1a39ad19c5e8af71b6042c44b034d94663dc74afcf5a152eee1000f7b2161da",
      "size": 3413,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/README.md"
    },
    {
      "digest": "sha256:63acd6effcb6614daf1cdca507bc89917c2fcd93711994adcc577cb1c702c7f8",
      "size": 2109,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/expectations.json"
    },
    {
      "digest": "sha256:5364598db605cac3ba75702a6c0ca70d2e309ea06b55da18fe6b93291cbec12b",
      "size": 1985,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/fixtures/k_flat_assembly.3mf"
    },
    {
      "digest": "sha256:7fb7216fc019990b7cb18deaa5da1ed84e69b65641d03779df358b4c3ca1cedb",
      "size": 2084,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/fixtures/l_nested_assembly.3mf"
    },
    {
      "digest": "sha256:cc2261f8594299c4442de9d54ee942623955b2f0a6dec468b1c0a948ff8424e3",
      "size": 1859,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/fixtures/m_defect_through_component.3mf"
    },
    {
      "digest": "sha256:f085b5f030629174309cc2a544a2d92a7f73bca0eb47b3a1670d7986a10b0a3f",
      "size": 1304,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/fixtures/n_component_cycle.3mf"
    },
    {
      "digest": "sha256:62cb7e765c09be2aa825c113abaaa3b1e20f92e9637b7f8b78001431eb3fe3e7",
      "size": 1218,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/fixtures/o_dangling_reference.3mf"
    },
    {
      "digest": "sha256:2e1f3402a07d0f44ba104abb107500af4da635f2f19b8a1f7c019fc6efdce03c",
      "size": 1960,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/fixtures/p_mirror_transform.3mf"
    },
    {
      "digest": "sha256:fbe3a4a72c9faa94e5786951050c0f976b30fa04d3f541820896613c3600302a",
      "size": 43,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/rust-toolchain.toml"
    },
    {
      "digest": "sha256:4a547dc3d18eca18eb148d355238f53e65914d1928d502baf45946050956bcb3",
      "size": 12368,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/src/bin/mesh3mf-emit/assembly.rs"
    },
    {
      "digest": "sha256:78e40e8ec027888cc1f41ffa0e478a1210a4a6736be6e6f0918b2eeae8c1924c",
      "size": 3792,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/src/bin/mesh3mf-emit/emit.rs"
    },
    {
      "digest": "sha256:a5ea170e29ad88118cdc1af534a3b8f1849ef9e443f97b341bac8b2f8dfa18b3",
      "size": 8748,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/src/bin/mesh3mf-emit/errors.rs"
    },
    {
      "digest": "sha256:10395c0c5750621b75ac83cfe8268050d0f2ca85b5e9ba6e62d17f904c8b356c",
      "size": 12542,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/src/bin/mesh3mf-emit/json.rs"
    },
    {
      "digest": "sha256:4c025baacb856b06026e4d89838ecdf903e2cbafd29b3f8b743ad3a242a39ab9",
      "size": 3392,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/src/bin/mesh3mf-emit/main.rs"
    },
    {
      "digest": "sha256:72e8ee7d8ddd5c042b46928f7ae883e84c3332aa3bc24d2103e9625ea63d04a9",
      "size": 10348,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/src/bin/mesh3mf-emit/manifest.rs"
    },
    {
      "digest": "sha256:ae473049b258fe9d7ebfcf438abf35630e14650080528829cb441a310590ff6b",
      "size": 7393,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/src/bin/mesh3mf-emit/stl.rs"
    },
    {
      "digest": "sha256:4fd84efd803b10cab07af35b0ccca4b682a0204b2af3abab4ad31c150f395822",
      "size": 1521,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/src/crc32.rs"
    },
    {
      "digest": "sha256:995f4ee813426ab0657759345fb3fd88cd22d73107f282679bd65a4b39414fb1",
      "size": 6741,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/src/fixtures.rs"
    },
    {
      "digest": "sha256:97f6340dd6f1e55bd7cff3b0df1359fc7ded5756301a42f01acbb6dce41c7a6e",
      "size": 731,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/src/lib.rs"
    },
    {
      "digest": "sha256:a52bc199dec3d0c74bb111032172a15cddb9e82d2c268deef518827c2bcb11f6",
      "size": 3007,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/src/main.rs"
    },
    {
      "digest": "sha256:e1a43b82287d604a6aeef61bce0a31149a70304df75b7b2f5895bbdb6ca198b3",
      "size": 3169,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/src/model.rs"
    },
    {
      "digest": "sha256:3522b30c1252b257a8d283ec26461393c5c1df5f4987940cef39e00cd7569aed",
      "size": 1661,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/src/package.rs"
    },
    {
      "digest": "sha256:a09282589b5a7e8770f0c227c860cc3348bd45d2c876b05657680eed16459190",
      "size": 2714,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/src/xmlfmt.rs"
    },
    {
      "digest": "sha256:fe3db41f91a9b0af8eaa4cfc8c554697b778af70b8197e378bee70689b745b1f",
      "size": 6857,
      "uri": "skill://local-mesh-trial-repair-qa/tools/mesh3mf/src/zip.rs"
    }
  ],
  "frontmatter": {
    "description": "Give an STL or 3MF file a fail-closed repairability verdict before any print or use decision: a full defect census (degenerate/duplicate faces, boundary edges, holes, non-manifold edges and vertices, winding conflicts, inside-out shells, stored-normal mismatches, self-intersections) plus a four-way verdict — ok / repairable / partly_repairable / needs_manual_review — derived from an in-memory trial repair that never touches the original. A gated repair step writes a new binary STL only for ok/repairable verdicts and refuses to overwrite its input. Stdlib-only Python, fully local. Use when an STL/3MF surfaces in an intake, a download, or a print side path and someone must decide whether it is sound, fixable, or manual-review material. NOT for rigged game assets or .blend bodies — those stay with the Blender checker-report/1 and A10.1/A10.2 route.",
    "name": "local-mesh-trial-repair-qa"
  },
  "uri": "skill://local-mesh-trial-repair-qa/SKILL.md"
}
```
