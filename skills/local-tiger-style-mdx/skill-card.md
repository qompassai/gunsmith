# skill-card: local-tiger-style-mdx

Write or review MDX documents in the Owner's Tiger Style: safety-first standard treating an .mdx file as code that renders - bounded ESM, contracted components, and prose that survives the parser. Use when writing, regenerating, reviewing, or debugging MDX for documentation sites, content pages, or component-driven articles. Toolchain pairing: mdxana for LSP (per Diver's LANG_TODO tracker - the MDX analyzer entry), prettier for formatting (Diver: prettierd then prettier), markdownlint-cli2 and rumdl for linting (Diver registers both for markdown.mdx; its alex linter carries an explicit MDX mode); no DAP - a document format has no debugger. Covers MDX 3 format discipline (blank-line interleaving, escapes, ESM placement), frontmatter as a plugin-owned contract, component contracts and prop bounds, the rule that MDX is code and never a safe container for untrusted text, and half-adversarial test splits. Trigger keywords: MDX, JSX, frontmatter, components prop, mdx-analyzer, remark, rehype, expression.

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
    "skill_md_sha256": "65b2480f5d0bf9c9a612b0855a4304e69d4e1430800b4dd361eb3c3b8b747993"
  },
  "files": [
    {
      "digest": "sha256:65b2480f5d0bf9c9a612b0855a4304e69d4e1430800b4dd361eb3c3b8b747993",
      "size": 7510,
      "uri": "skill://local-tiger-style-mdx/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-mdx/flake.lock"
    },
    {
      "digest": "sha256:bf1189e577c8dc7c4066795252ff55bf595a638e1d36b15bb9eab26237d1c471",
      "size": 985,
      "uri": "skill://local-tiger-style-mdx/flake.nix"
    },
    {
      "digest": "sha256:1c3cd75064092828a3483fdfff4397e1550aae770735af360b96f5581d4b21a8",
      "size": 3911,
      "uri": "skill://local-tiger-style-mdx/references/CENSUS_SOURCES_AND_VALIDATION.md"
    },
    {
      "digest": "sha256:9106b85948ca46fcf853da8c9cae177a3e202da28bb0fe3815e6a8b8b1e78576",
      "size": 17615,
      "uri": "skill://local-tiger-style-mdx/references/CONTRACTS_BOUNDS_AND_SECURITY.md"
    },
    {
      "digest": "sha256:c6649d013e2bd5b1c17af572e1df0497278bdf3dd7917bc7ff15ba510ac0619e",
      "size": 13827,
      "uri": "skill://local-tiger-style-mdx/references/PIPELINE_COMPONENTS_AND_OPERATIONS.md"
    },
    {
      "digest": "sha256:358bcb0c02e94c1c3b023d11c1f6ec8699da41b70a798b22c05463224d30ea74",
      "size": 3912,
      "uri": "skill://local-tiger-style-mdx/references/REFERENCE_MODULE_AND_LAYOUT.md"
    },
    {
      "digest": "sha256:5507e396789322a6f92cc89794c35e0366821f0e6abe9030bfd7d77a8167c256",
      "size": 3433,
      "uri": "skill://local-tiger-style-mdx/references/TESTING_REVIEW_AND_ANTI_PATTERNS.md"
    },
    {
      "digest": "sha256:bf26c7fe5bcd4f6cabf6ee15fe14010accf7f8e6236816d5d81ccad89d78f924",
      "size": 20173,
      "uri": "skill://local-tiger-style-mdx/references/TIGER_STYLE_MDX.md"
    },
    {
      "digest": "sha256:7ba4317eff5b68339adeaa05897f56e9ffc0f4bdc5a4923ac635db4fc1fe5f00",
      "size": 1339,
      "uri": "skill://local-tiger-style-mdx/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review MDX documents in the Owner's Tiger Style: safety-first standard treating an .mdx file as code that renders - bounded ESM, contracted components, and prose that survives the parser. Use when writing, regenerating, reviewing, or debugging MDX for documentation sites, content pages, or component-driven articles. Toolchain pairing: mdxana for LSP (per Diver's LANG_TODO tracker - the MDX analyzer entry), prettier for formatting (Diver: prettierd then prettier), markdownlint-cli2 and rumdl for linting (Diver registers both for markdown.mdx; its alex linter carries an explicit MDX mode); no DAP - a document format has no debugger. Covers MDX 3 format discipline (blank-line interleaving, escapes, ESM placement), frontmatter as a plugin-owned contract, component contracts and prop bounds, the rule that MDX is code and never a safe container for untrusted text, and half-adversarial test splits. Trigger keywords: MDX, JSX, frontmatter, components prop, mdx-analyzer, remark, rehype, expression.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-mdx"
  },
  "uri": "skill://local-tiger-style-mdx/SKILL.md"
}
```
