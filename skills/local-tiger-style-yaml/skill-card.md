# skill-card: local-tiger-style-yaml

Write or review YAML documents in the Owner's Tiger Style: safety-first YAML standard with explicit schemas, disciplined quoting, bounded anchors, and deterministic structure. Use when writing, regenerating, refactoring, reviewing, or debugging YAML - especially GitHub Actions workflows, Kubernetes and Compose manifests, and application configuration. Toolchain pairing: yaml-language-server for LSP (schema-aware diagnostics and completion), yamlfmt for formatting (prettier where yamlfmt is not the stack), yamllint for linting; no debug adapter applies to a data format. Covers the YAML 1.2 core schema as the house dialect, schema validation as the assertion system, duplicate-key rejection, safe loaders only, Actions expression-injection discipline, and half-adversarial test splits. Trigger keywords: Norway problem, duplicate keys, anchors, merge keys, script injection, kubeconform, yamllint, safe_load. See references/TIGER_STYLE_YAML.md for the full guide.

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
    "skill_md_sha256": "54b9567e663fc9c130b487e5b4c91c1f1b64bdc49046fd9b1c852401875ab128"
  },
  "files": [
    {
      "digest": "sha256:54b9567e663fc9c130b487e5b4c91c1f1b64bdc49046fd9b1c852401875ab128",
      "size": 8621,
      "uri": "skill://local-tiger-style-yaml/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-yaml/flake.lock"
    },
    {
      "digest": "sha256:cac4079a9a892e6b13f46d9bf9cd342e2b445efb986fdd98f3dd0213196fe0d5",
      "size": 1327,
      "uri": "skill://local-tiger-style-yaml/flake.nix"
    },
    {
      "digest": "sha256:864517ac0c5854cb1cf857c97e361b75260285c377d8cbdedc918a20366cffbb",
      "size": 20000,
      "uri": "skill://local-tiger-style-yaml/references/TIGER_STYLE_YAML.md"
    },
    {
      "digest": "sha256:dfda57f70503b4911831f8f9b1a1defa71de2ee87491de34eb9ed546623945c6",
      "size": 2105,
      "uri": "skill://local-tiger-style-yaml/references/actions-kubernetes-compose.md"
    },
    {
      "digest": "sha256:1e119b99b56e27b7df3f2d29475586fa54a8ea68c8b9d451fc12934ab8f147c8",
      "size": 3998,
      "uri": "skill://local-tiger-style-yaml/references/parser-matrix-and-consumers.md"
    },
    {
      "digest": "sha256:ad93fd21c5fd00697423be33f7aa18d49beb9eac8a89fea948c7c1c5cee00a30",
      "size": 4870,
      "uri": "skill://local-tiger-style-yaml/references/reference-document-and-tests.md"
    },
    {
      "digest": "sha256:8e42284e42eb091c1d08b9bd529c525e634d610b52d0cb9a7e77f911c8cd51bf",
      "size": 4225,
      "uri": "skill://local-tiger-style-yaml/references/sources-and-documentation.md"
    },
    {
      "digest": "sha256:87bd8e1fe407577637eff8104e025824127a993415d0d2e9bb0da4f72f2ed511",
      "size": 2103,
      "uri": "skill://local-tiger-style-yaml/references/state-security-filesystem.md"
    },
    {
      "digest": "sha256:60cc6447fe61c17d46142f7347754862a3d3694c30ed24f8bcdcb6965db9a5b1",
      "size": 1185,
      "uri": "skill://local-tiger-style-yaml/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review YAML documents in the Owner's Tiger Style: safety-first YAML standard with explicit schemas, disciplined quoting, bounded anchors, and deterministic structure. Use when writing, regenerating, refactoring, reviewing, or debugging YAML - especially GitHub Actions workflows, Kubernetes and Compose manifests, and application configuration. Toolchain pairing: yaml-language-server for LSP (schema-aware diagnostics and completion), yamlfmt for formatting (prettier where yamlfmt is not the stack), yamllint for linting; no debug adapter applies to a data format. Covers the YAML 1.2 core schema as the house dialect, schema validation as the assertion system, duplicate-key rejection, safe loaders only, Actions expression-injection discipline, and half-adversarial test splits. Trigger keywords: Norway problem, duplicate keys, anchors, merge keys, script injection, kubeconform, yamllint, safe_load. See references/TIGER_STYLE_YAML.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-yaml"
  },
  "uri": "skill://local-tiger-style-yaml/SKILL.md"
}
```
