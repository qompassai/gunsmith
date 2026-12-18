# skill-card: local-flake-foundry

Scaffold a new test/build/project dir with the estate's Tiger Style Nix flake — pinned nixpkgs, committed lock, nixfmt formatter, checks wired to the project battery (+ clippy for Rust kinds) — by hand or through the flake-foundry MCP server (scaffold_flake / verify_flake; server deployment pending), and verify an existing dir's flake against the same conventions. Trigger keywords: flake scaffold, new test dir, nix flake template, flake foundry, verify flake, nixpkgs pin.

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
      "flake": "absent",
      "lock": "absent",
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
    "skill_md_sha256": "7bcbe4244f7e24de2159f9d170bc77391eb045de310ce7d0f0737f6a794920a3"
  },
  "files": [
    {
      "digest": "sha256:7bcbe4244f7e24de2159f9d170bc77391eb045de310ce7d0f0737f6a794920a3",
      "size": 7687,
      "uri": "skill://local-flake-foundry/SKILL.md"
    },
    {
      "digest": "sha256:cebf0893634bd5e80eb4bb955d374371927c7c54dbc8e330674186e4059b11fb",
      "size": 2314,
      "uri": "skill://local-flake-foundry/references/kinds.json"
    },
    {
      "digest": "sha256:57dcf5c6e002bdb403b4414567d69f6727070dcff6fbadbb8fe1d2d9b98492e9",
      "size": 696,
      "uri": "skill://local-flake-foundry/references/templates/blender-python.drive.py.tmpl"
    },
    {
      "digest": "sha256:04ff596f8c8bd1a0694bc052328157d3d941fca56b9ced562f8eb150d1341386",
      "size": 1549,
      "uri": "skill://local-flake-foundry/references/templates/blender-python.flake.nix.tmpl"
    },
    {
      "digest": "sha256:665a1860681199ab201115dcdf2bd8d5397f6c2e2f7cbb23bb95faa5120fe0bc",
      "size": 170,
      "uri": "skill://local-flake-foundry/references/templates/python.__init__.py.tmpl"
    },
    {
      "digest": "sha256:f462d2b6c058c5caccc7161e776bfd1c971f8dd1a9975f00043ea9d9b5a33149",
      "size": 1127,
      "uri": "skill://local-flake-foundry/references/templates/python.flake.nix.tmpl"
    },
    {
      "digest": "sha256:d3c5394f84b42f9a78d1bbd8652a7df7eacaaddfbfe8f80cf0660e9c8acfe917",
      "size": 263,
      "uri": "skill://local-flake-foundry/references/templates/python.pyproject.toml.tmpl"
    },
    {
      "digest": "sha256:f95716404ce88f9b9ac63bdcc7da52d9166de90330b4845e016e52e7e7f4bd9b",
      "size": 223,
      "uri": "skill://local-flake-foundry/references/templates/python.test_smoke.py.tmpl"
    },
    {
      "digest": "sha256:f1e1122bcd2be88236c35082b48160e952a494c6163190f35c617f74da0116e3",
      "size": 152,
      "uri": "skill://local-flake-foundry/references/templates/rust-crate.Cargo.lock.tmpl"
    },
    {
      "digest": "sha256:d7916c0c530a58c67b70cbd93a12c49e351347569947cc9496f37418fa9cb012",
      "size": 79,
      "uri": "skill://local-flake-foundry/references/templates/rust-crate.Cargo.toml.tmpl"
    },
    {
      "digest": "sha256:30a14c3487aaf938da011e41b6f74ebe0315ecc159c3f5b7db94c49984575d18",
      "size": 1836,
      "uri": "skill://local-flake-foundry/references/templates/rust-crate.flake.nix.tmpl"
    },
    {
      "digest": "sha256:acf98f58328e74af13a55347cf688f1de0ae7b903400b3254ac10a912b1c26c2",
      "size": 496,
      "uri": "skill://local-flake-foundry/references/templates/rust-crate.lib.rs.tmpl"
    },
    {
      "digest": "sha256:a87b09b3ab18e6fb2908693870453a139fcba764c3bd65328e75e426f8144b40",
      "size": 243,
      "uri": "skill://local-flake-foundry/references/templates/rust-workspace.Cargo.lock.tmpl"
    },
    {
      "digest": "sha256:86d806cea9f7305812b5e59b7da9f7e89f1e36745c9c18a1751235111355a1b8",
      "size": 142,
      "uri": "skill://local-flake-foundry/references/templates/rust-workspace.Cargo.toml.tmpl"
    },
    {
      "digest": "sha256:42a0bda1809c9c8354ab4b6308bcae4adb2fadc351bd14f608015817dbf41c23",
      "size": 158,
      "uri": "skill://local-flake-foundry/references/templates/rust-workspace.app.Cargo.toml.tmpl"
    },
    {
      "digest": "sha256:762787dba0adbe844c6feadf459ab9116e5d86097bb64f7495b31136365754c1",
      "size": 168,
      "uri": "skill://local-flake-foundry/references/templates/rust-workspace.app.main.rs.tmpl"
    },
    {
      "digest": "sha256:1462f04c88464246c796d7830dbf47484ecf3cd9bedf6718dfefe6530e4079c5",
      "size": 117,
      "uri": "skill://local-flake-foundry/references/templates/rust-workspace.core.Cargo.toml.tmpl"
    },
    {
      "digest": "sha256:171de809a62b3b337b3c2c6a23a4d5536b836d3a778cf635242449ff605346e3",
      "size": 356,
      "uri": "skill://local-flake-foundry/references/templates/rust-workspace.core.lib.rs.tmpl"
    },
    {
      "digest": "sha256:8ef165bfaffcefebdcfa94738b4bc34eac5723b8121ad9718b1c8106d4e79b83",
      "size": 1862,
      "uri": "skill://local-flake-foundry/references/templates/rust-workspace.flake.nix.tmpl"
    }
  ],
  "frontmatter": {
    "description": "Scaffold a new test/build/project dir with the estate's Tiger Style Nix flake — pinned nixpkgs, committed lock, nixfmt formatter, checks wired to the project battery (+ clippy for Rust kinds) — by hand or through the flake-foundry MCP server (scaffold_flake / verify_flake; server deployment pending), and verify an existing dir's flake against the same conventions. Trigger keywords: flake scaffold, new test dir, nix flake template, flake foundry, verify flake, nixpkgs pin.",
    "name": "local-flake-foundry"
  },
  "uri": "skill://local-flake-foundry/SKILL.md"
}
```
