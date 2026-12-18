# skill-card: local-tiger-style-graphql

Write or review GraphQL schemas and operations in the Owner's Tiger Style: safety-first standard treating the schema as the contract (GraphQL specification, October 2021) with schema-first discipline, bounded execution, and deliberate nullability. Use when writing, regenerating, reviewing, or debugging GraphQL SDL, executable documents (queries, mutations, subscriptions), persisted operations, or client-generated types. Toolchain pairing: graphql-lsp (graphql-language-service-server) for LSP with .graphqlrc schema association, prettier for formatting; no DAP - a schema language has no debugger. Covers non-null-by-meaning nullability, bounded pagination with enforced page-size ceilings, depth and complexity limits at the server, input objects over argument sprawl, deprecation over deletion, error payloads as data, introspection policy, and half-adversarial test splits. Trigger keywords: SDL, schema, resolver, nullability, pagination, persisted query, introspection, federation, codegen, @deprecated.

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
    "skill_md_sha256": "c91519fd52fac59737bae9e02ce3f49300810aa03b6524689911bce7f3d38971"
  },
  "files": [
    {
      "digest": "sha256:c91519fd52fac59737bae9e02ce3f49300810aa03b6524689911bce7f3d38971",
      "size": 7042,
      "uri": "skill://local-tiger-style-graphql/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-graphql/flake.lock"
    },
    {
      "digest": "sha256:74bb3b4c0470489b08661471236b723dba3e75fe91db653653c0f082e5079f20",
      "size": 1220,
      "uri": "skill://local-tiger-style-graphql/flake.nix"
    },
    {
      "digest": "sha256:c2c0cbec82751a635b59cec75b7d39ce38e2701a4f12c384f11ad15459e3e505",
      "size": 7748,
      "uri": "skill://local-tiger-style-graphql/references/OPERATIONS_AND_COMPOSITION.md"
    },
    {
      "digest": "sha256:19b0bd626ee69c8b1865ca572ef4bfbf74923d7df639964d283791ef513104da",
      "size": 4855,
      "uri": "skill://local-tiger-style-graphql/references/REFERENCE_MODULE.md"
    },
    {
      "digest": "sha256:05c08008cefa3114772dc9f8fa6de710e00e449e50becca9b965071bbcfc1256",
      "size": 20125,
      "uri": "skill://local-tiger-style-graphql/references/TIGER_STYLE_GRAPHQL.md"
    },
    {
      "digest": "sha256:ee651b961de06e75e107a01df9b2fdd5686b6d616040eda81a76984ffb9b152c",
      "size": 5683,
      "uri": "skill://local-tiger-style-graphql/references/TOOLCHAIN_AND_TESTING.md"
    },
    {
      "digest": "sha256:ff6616bbf041d07436607b1c0fb781c8af40beb839b42f4725aba73a09121170",
      "size": 1362,
      "uri": "skill://local-tiger-style-graphql/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review GraphQL schemas and operations in the Owner's Tiger Style: safety-first standard treating the schema as the contract (GraphQL specification, October 2021) with schema-first discipline, bounded execution, and deliberate nullability. Use when writing, regenerating, reviewing, or debugging GraphQL SDL, executable documents (queries, mutations, subscriptions), persisted operations, or client-generated types. Toolchain pairing: graphql-lsp (graphql-language-service-server) for LSP with .graphqlrc schema association, prettier for formatting; no DAP - a schema language has no debugger. Covers non-null-by-meaning nullability, bounded pagination with enforced page-size ceilings, depth and complexity limits at the server, input objects over argument sprawl, deprecation over deletion, error payloads as data, introspection policy, and half-adversarial test splits. Trigger keywords: SDL, schema, resolver, nullability, pagination, persisted query, introspection, federation, codegen, @deprecated.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-graphql"
  },
  "uri": "skill://local-tiger-style-graphql/SKILL.md"
}
```
