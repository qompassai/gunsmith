# skill-card: local-router-fingerprint

Route estate skills by project fingerprint: declare a project's engine, languages, pipeline stages and Bloch lane in a project-fingerprint.toml (schema estate-project-fingerprint/1), scope the 250+ skill corpus to the candidates that can apply to that project before ranking, and fall back to the unscoped ranking when the scoped signal is weak. Use when starting work in a project tree and choosing which skills apply, when a lane brief needs its fingerprint admission block, when authoring or amending a project fingerprint, or when skill search returns skills that cannot apply to the project in front of you (Neovim skills inside a game title, RE skills inside an editor config). The router fingerprint is a deterministic pre-filter in front of skill search + skill-trust, never a replacement ranker.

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
    "skill_md_sha256": "50bf20146b89086560c2dcb2f624a90a67c20a440322869ef6eaf28eaedd4792"
  },
  "files": [
    {
      "digest": "sha256:50bf20146b89086560c2dcb2f624a90a67c20a440322869ef6eaf28eaedd4792",
      "size": 7894,
      "uri": "skill://local-router-fingerprint/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-router-fingerprint/flake.lock"
    },
    {
      "digest": "sha256:27ff3e77e8703c88a222a6118fbc42e123b86ee69dad070966d18758b0818d39",
      "size": 985,
      "uri": "skill://local-router-fingerprint/flake.nix"
    },
    {
      "digest": "sha256:6a0a57ce0c6f0208f65c80aa8ae048f666841f35bc661e24819225a3fc73d4bf",
      "size": 9213,
      "uri": "skill://local-router-fingerprint/references/SPEC.md"
    },
    {
      "digest": "sha256:a4b567b55afbb79e33e4a1784f3f9e003daae2472d55fa77f755d5f0c023a371",
      "size": 278,
      "uri": "skill://local-router-fingerprint/references/examples/diver.project-fingerprint.toml"
    },
    {
      "digest": "sha256:147d6f28a409e3681439cde1abea06257ab9e06d134398c7fda72a411fa83a17",
      "size": 1001,
      "uri": "skill://local-router-fingerprint/references/examples/light-show.project-fingerprint.toml"
    },
    {
      "digest": "sha256:5d37016e3a8010111deb4d0cba8cd569f5f1b60e44f5c3bf0ac1477691fdfd01",
      "size": 14457,
      "uri": "skill://local-router-fingerprint/scripts/__pycache__/route.cpython-312.pyc"
    },
    {
      "digest": "sha256:32bf83e31b1862815c17b02da728e624baf84af0194796120567e0d3ec7da368",
      "size": 7776,
      "uri": "skill://local-router-fingerprint/scripts/__pycache__/run_probes.cpython-312.pyc"
    },
    {
      "digest": "sha256:f6b4985009f6c22fae4def2bed6c5014a115b40461ec02cb86dc2139cc78198c",
      "size": 1812,
      "uri": "skill://local-router-fingerprint/scripts/probes.json"
    },
    {
      "digest": "sha256:a9cda679aecd9f8fe5cfe498088149ebed38a3b7bc29385f6379721baed91e19",
      "size": 11168,
      "uri": "skill://local-router-fingerprint/scripts/route.py"
    },
    {
      "digest": "sha256:1d9fc4c468e7f0e537efaaab56c1bfb810517b8caf0b5c4d58fe87855097b043",
      "size": 5951,
      "uri": "skill://local-router-fingerprint/scripts/run_probes.py"
    }
  ],
  "frontmatter": {
    "description": "Route estate skills by project fingerprint: declare a project's engine, languages, pipeline stages and Bloch lane in a project-fingerprint.toml (schema estate-project-fingerprint/1), scope the 250+ skill corpus to the candidates that can apply to that project before ranking, and fall back to the unscoped ranking when the scoped signal is weak. Use when starting work in a project tree and choosing which skills apply, when a lane brief needs its fingerprint admission block, when authoring or amending a project fingerprint, or when skill search returns skills that cannot apply to the project in front of you (Neovim skills inside a game title, RE skills inside an editor config). The router fingerprint is a deterministic pre-filter in front of skill search + skill-trust, never a replacement ranker.",
    "name": "local-router-fingerprint"
  },
  "uri": "skill://local-router-fingerprint/SKILL.md"
}
```
