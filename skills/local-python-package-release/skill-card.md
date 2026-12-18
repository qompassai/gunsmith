# skill-card: local-python-package-release

Build a Python library or command-line tool into a wheel and a source archive with uv, then check the files before anyone uploads them: right version, intact contents, licence included, no secrets or stray files, no moving build tool. Ships a template and a checker that installs nothing. Use before a PyPI release, or when a package installs but fails to import. Not for how the Python is written (local-tiger-style-python), Rust crates (local-crates-publish) or PowerShell modules.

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
    "skill_md_sha256": "bc3685319cd45474ac8f3931474f134d0219549a20a0f6eacad7b63253835941"
  },
  "files": [
    {
      "digest": "sha256:bc3685319cd45474ac8f3931474f134d0219549a20a0f6eacad7b63253835941",
      "size": 4062,
      "uri": "skill://local-python-package-release/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-python-package-release/flake.lock"
    },
    {
      "digest": "sha256:3553c9ab6752410c241b84ce070672cb6af8e19ad26e3238261feca57c27f057",
      "size": 1052,
      "uri": "skill://local-python-package-release/flake.nix"
    },
    {
      "digest": "sha256:2f6efb85aea1ff1ed5bdecb5e087787a066b25ce366d23819317fbd6a7b614ac",
      "size": 870,
      "uri": "skill://local-python-package-release/references/CENSUS.md"
    },
    {
      "digest": "sha256:08035c0e58b0ea780a385957f21f1c96f793bbb9330eb898c60a9ecbac36345c",
      "size": 6037,
      "uri": "skill://local-python-package-release/scripts/check_release.py"
    },
    {
      "digest": "sha256:13496c2edb687288c320525e378afde5b90c2b3edff0a5fedba91ed279315829",
      "size": 11341,
      "uri": "skill://local-python-package-release/templates/tide/LICENSE"
    },
    {
      "digest": "sha256:8ec5ae2b07c71c0f2e3ae783f03e6af1b14d84e4510ab043f45fa771801231da",
      "size": 43,
      "uri": "skill://local-python-package-release/templates/tide/README.md"
    },
    {
      "digest": "sha256:b8b1bf26a67bdc397cbbfcb064437517bde7b550872b8d64882528c1d2cecf5a",
      "size": 375,
      "uri": "skill://local-python-package-release/templates/tide/pyproject.toml"
    },
    {
      "digest": "sha256:43b11954b67928afe374d4763d5b9aaf033cd9ffced815ee35bafb99d6185054",
      "size": 361,
      "uri": "skill://local-python-package-release/templates/tide/src/tide/__init__.py"
    },
    {
      "digest": "sha256:e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
      "size": 0,
      "uri": "skill://local-python-package-release/templates/tide/src/tide/py.typed"
    },
    {
      "digest": "sha256:26cf65b16c1bce60d3a53d66b863b24ec314a391a478dcd0bf406ce031fb392f",
      "size": 3478,
      "uri": "skill://local-python-package-release/tests/test_check_release.py"
    }
  ],
  "frontmatter": {
    "description": "Build a Python library or command-line tool into a wheel and a source archive with uv, then check the files before anyone uploads them: right version, intact contents, licence included, no secrets or stray files, no moving build tool. Ships a template and a checker that installs nothing. Use before a PyPI release, or when a package installs but fails to import. Not for how the Python is written (local-tiger-style-python), Rust crates (local-crates-publish) or PowerShell modules.",
    "license": "Apache-2.0",
    "name": "local-python-package-release"
  },
  "uri": "skill://local-python-package-release/SKILL.md"
}
```
