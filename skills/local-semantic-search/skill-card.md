# skill-card: local-semantic-search

Estate-native semantic search over estate corpora: find the governing skill (or, later, record) when the asker's words are not the document's words. Per-side indexes under Bloch partitioning — an index is built from one side's corpus only, a query runs against exactly one index, indexes are never merged. Every hit carries a citation (source path + section location). Use when keyword search / muse.skill_search phrasing fails because the user describes the need instead of naming the thing — the paraphrase class, where this route scored 3/3 at rank 1 against rg's 0/3 in the founding spike. Keyword search is NOT broken: on standard questions both routes score identically; reach for this when the vocabulary gap is the problem.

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
    "skill_md_sha256": "3ccf18ddbbf8aa6cf3c5df8c8f849c7154cdfb5c656799dd20870a53e200ae4c"
  },
  "files": [
    {
      "digest": "sha256:3ccf18ddbbf8aa6cf3c5df8c8f849c7154cdfb5c656799dd20870a53e200ae4c",
      "size": 7670,
      "uri": "skill://local-semantic-search/SKILL.md"
    },
    {
      "digest": "sha256:4ba85d3f3e65f825e0534b1e527b80d76fb2cffe5f5bce75e0dd81214a182dfe",
      "size": 3648,
      "uri": "skill://local-semantic-search/fixtures/questions.json"
    },
    {
      "digest": "sha256:83a73ff4bd395f578c02ac8b38c3c7da53aa785c3ff1c1978198d7e21443567f",
      "size": 571,
      "uri": "skill://local-semantic-search/fixtures/zqx-probe/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-semantic-search/flake.lock"
    },
    {
      "digest": "sha256:7be9ce71089b92e86facb2a861be7edaf322543c984271e23c1b301e4325ee0b",
      "size": 1211,
      "uri": "skill://local-semantic-search/flake.nix"
    },
    {
      "digest": "sha256:86a2dddb419ad2f5fd19ebfbe0ae1e13b4b32759dc910d2a0591785bc435e399",
      "size": 6889,
      "uri": "skill://local-semantic-search/scripts/build_index.py"
    },
    {
      "digest": "sha256:0d3ff75c51101745cac52aae3507973eb9a83d7a46a6b3d23a8b12ae1c65d9f7",
      "size": 8813,
      "uri": "skill://local-semantic-search/scripts/embedder.py"
    },
    {
      "digest": "sha256:b5ae369cc2775ca2c9125345c39983fc98c7b8c287dc09a65234081cdb83be80",
      "size": 4716,
      "uri": "skill://local-semantic-search/scripts/query_index.py"
    },
    {
      "digest": "sha256:62795ae9cd5e96842cde1ea90be4f8d3f2898592d0635ac7633ab7cc85720d3b",
      "size": 33,
      "uri": "skill://local-semantic-search/scripts/requirements.txt"
    },
    {
      "digest": "sha256:b907f534bc9d047dd2145e09ddf0bca20914affd433b8735366604ea4265e111",
      "size": 7564,
      "uri": "skill://local-semantic-search/scripts/validate_index.py"
    }
  ],
  "frontmatter": {
    "description": "Estate-native semantic search over estate corpora: find the governing skill (or, later, record) when the asker's words are not the document's words. Per-side indexes under Bloch partitioning — an index is built from one side's corpus only, a query runs against exactly one index, indexes are never merged. Every hit carries a citation (source path + section location). Use when keyword search / muse.skill_search phrasing fails because the user describes the need instead of naming the thing — the paraphrase class, where this route scored 3/3 at rank 1 against rg's 0/3 in the founding spike. Keyword search is NOT broken: on standard questions both routes score identically; reach for this when the vocabulary gap is the problem.",
    "name": "local-semantic-search"
  },
  "uri": "skill://local-semantic-search/SKILL.md"
}
```
