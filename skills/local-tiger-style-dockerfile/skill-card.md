# skill-card: local-tiger-style-dockerfile

Write or review Dockerfiles in the Owner's Tiger Style: safety-first container build standard with digest-pinned inputs, multi-stage builds, and least-privilege runtime images. Use when writing, regenerating, refactoring, reviewing, or debugging Dockerfiles (Containerfiles) - especially images that ship, CI build definitions, and supply-chain-sensitive artifacts. Toolchain pairing: docker-language-server for LSP (BuildKit/Buildx linting, hover), hadolint as the lint gate, no dedicated formatter - style is convention enforced by hadolint and review. Covers digest pinning (never :latest), reproducibility, BuildKit secret and cache mounts, non-root numeric users, .dockerignore as a security boundary, and half-adversarial image testing (secret-leakage scans of history and layers, CVE gates with trivy/grype). Trigger keywords: Dockerfile, Containerfile, base image, digest pin, multi-stage, BuildKit, buildx, hadolint, layers, non-root, secret mount, dockerignore.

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
    "skill_md_sha256": "65a10970777c5eafa9618e40cb96a157dd19346d02f5f8175e3e1fec5870ed63"
  },
  "files": [
    {
      "digest": "sha256:65a10970777c5eafa9618e40cb96a157dd19346d02f5f8175e3e1fec5870ed63",
      "size": 7661,
      "uri": "skill://local-tiger-style-dockerfile/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-tiger-style-dockerfile/flake.lock"
    },
    {
      "digest": "sha256:e1d210f9833d77e6140284449d27d353a9b3f8187124be0d0bd6346312c8d371",
      "size": 1467,
      "uri": "skill://local-tiger-style-dockerfile/flake.nix"
    },
    {
      "digest": "sha256:36e515719ff35d1d73e8e34e2b396f3159c3d3ae9eec580479baf4f8a02a46c9",
      "size": 5179,
      "uri": "skill://local-tiger-style-dockerfile/references/BOUNDS_SCOPE_AND_MECHANICS.md"
    },
    {
      "digest": "sha256:c968bba1da580eb3f798d11c2d95bd3c991477a8aad1d25b9ba0fdf72e94e11c",
      "size": 6043,
      "uri": "skill://local-tiger-style-dockerfile/references/REFERENCE_AND_LAYOUT.md"
    },
    {
      "digest": "sha256:1aac011072eeecc90a2636a196ac837a5f7242f5d66553ddda51dff5a1ce32bb",
      "size": 8009,
      "uri": "skill://local-tiger-style-dockerfile/references/TESTING_AND_SOURCES.md"
    },
    {
      "digest": "sha256:9ace1391c5e5fb1741264d9d0f4eeb00345f39be69990db442fd920d7f684388",
      "size": 19155,
      "uri": "skill://local-tiger-style-dockerfile/references/TIGER_STYLE_DOCKERFILE.md"
    },
    {
      "digest": "sha256:fa3206987bbcae55bd2ef684c04dc2ee225403c4a12cb4db1487349cf2bd8a5c",
      "size": 1260,
      "uri": "skill://local-tiger-style-dockerfile/skill.yaml"
    }
  ],
  "frontmatter": {
    "description": "Write or review Dockerfiles in the Owner's Tiger Style: safety-first container build standard with digest-pinned inputs, multi-stage builds, and least-privilege runtime images. Use when writing, regenerating, refactoring, reviewing, or debugging Dockerfiles (Containerfiles) - especially images that ship, CI build definitions, and supply-chain-sensitive artifacts. Toolchain pairing: docker-language-server for LSP (BuildKit/Buildx linting, hover), hadolint as the lint gate, no dedicated formatter - style is convention enforced by hadolint and review. Covers digest pinning (never :latest), reproducibility, BuildKit secret and cache mounts, non-root numeric users, .dockerignore as a security boundary, and half-adversarial image testing (secret-leakage scans of history and layers, CVE gates with trivy/grype). Trigger keywords: Dockerfile, Containerfile, base image, digest pin, multi-stage, BuildKit, buildx, hadolint, layers, non-root, secret mount, dockerignore.",
    "license": "Apache-2.0",
    "name": "local-tiger-style-dockerfile"
  },
  "uri": "skill://local-tiger-style-dockerfile/SKILL.md"
}
```
