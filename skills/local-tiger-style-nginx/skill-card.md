# skill-card: local-tiger-style-nginx

Write or review nginx configuration in the Owner's Tiger Style: safety-first standard treating nginx.conf as a declarative program with explicit matching order, bounded workers and buffers, and deny-by-default exposure. Use when writing, regenerating, reviewing, or debugging nginx configuration - especially reverse proxies, static serving, and TLS termination. Toolchain pairing: nginx for LSP (per Diver's LANG_TODO tracker), nginxfmt for formatting (Diver catalogues nginxfmt for the nginx filetype), no linter is catalogued for nginx in Diver and the server's own nginx -t is the gate; no DAP - a configuration language has no debugger. Covers context and inheritance discipline (including the array-directive trap), location matching order, the if-is-evil rule, upstream and rate-limit bounds with units, TLS floors, and half-adversarial test splits. Trigger keywords: nginx.conf, location, proxy_pass, upstream, limit_req, try_files, server_tokens, reload. See references/TIGER_STYLE_NGINX.md for the full guide.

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
    "skill_md_sha256": "0569dcd31cfe91485eee9e65eaad442a05130c527c261ca9bb24cd37d9f5a968"
  },
  "files": [
    {
      "digest": "sha256:0569dcd31cfe91485eee9e65eaad442a05130c527c261ca9bb24cd37d9f5a968",
      "size": 7230,
      "uri": "skill://local-tiger-style-nginx/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-nginx/flake.lock"
    },
    {
      "digest": "sha256:a870ca7331af9c9748be2f919a501c147f54d04817fac50551363c3b99e62697",
      "size": 1000,
      "uri": "skill://local-tiger-style-nginx/flake.nix"
    },
    {
      "digest": "sha256:e6d3e12502368e864f28e0a30a050ba6597186ea360ccc22c0549bad52343f65",
      "size": 5728,
      "uri": "skill://local-tiger-style-nginx/references/ARCH_TESTING_AND_SOURCES.md"
    },
    {
      "digest": "sha256:083b0dafe46e031f84a0255d456cbeaee0b4fe3736d110e2407a367e80db0211",
      "size": 5397,
      "uri": "skill://local-tiger-style-nginx/references/OPERATIONS_DETAIL.md"
    },
    {
      "digest": "sha256:0a0681ac52893ea9cae4a5d297a0dda67eec941ab637d5531fd3180721b5d17c",
      "size": 5488,
      "uri": "skill://local-tiger-style-nginx/references/REFERENCE_MODULE.md"
    },
    {
      "digest": "sha256:ec987cea0f9f640449799d9d1610f2ea41df94953d50ff29f6c0768dd8100681",
      "size": 19599,
      "uri": "skill://local-tiger-style-nginx/references/TIGER_STYLE_NGINX.md"
    },
    {
      "digest": "sha256:7c274cacb8c0d62863bfeec90defc9d245b8a6c2ed8679546c3b243fe4488c2f",
      "size": 3756,
      "uri": "skill://local-tiger-style-nginx/references/WORKED_EXAMPLES.md"
    },
    {
      "digest": "sha256:bf8f2e93b5ebbb86298d7107699a6fc54d84504b6ff390e80211dcf48a80b9fd",
      "size": 1239,
      "uri": "skill://local-tiger-style-nginx/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review nginx configuration in the Owner's Tiger Style: safety-first standard treating nginx.conf as a declarative program with explicit matching order, bounded workers and buffers, and deny-by-default exposure. Use when writing, regenerating, reviewing, or debugging nginx configuration - especially reverse proxies, static serving, and TLS termination. Toolchain pairing: nginx for LSP (per Diver's LANG_TODO tracker), nginxfmt for formatting (Diver catalogues nginxfmt for the nginx filetype), no linter is catalogued for nginx in Diver and the server's own nginx -t is the gate; no DAP - a configuration language has no debugger. Covers context and inheritance discipline (including the array-directive trap), location matching order, the if-is-evil rule, upstream and rate-limit bounds with units, TLS floors, and half-adversarial test splits. Trigger keywords: nginx.conf, location, proxy_pass, upstream, limit_req, try_files, server_tokens, reload. See references/TIGER_STYLE_NGINX.md for the full guide.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-nginx"
  },
  "uri": "skill://local-tiger-style-nginx/SKILL.md"
}
```
