# skill-card: local-agent-guardrails

Deterministic pre-execution guard for catastrophic shell commands, built from one ERE denylist of estate incident patterns covering destructive git, recursive deletes of root or home, disk and device writes, credential store reads and exfiltration shapes, self-matching process kills, and fork bombs. The guard fails closed when its patterns file is missing or invalid. Use when asked to guard this command, when asked whether a command is safe to run, when writing worker briefs that include destructive or destructive-adjacent steps, and alongside local-git-wip-guard as its deterministic complement.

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
    "skill_md_sha256": "29ebdfa4f5f3c3fd1a8bb60798a7c113ca6ef3a1c99c71eba75c7d77f2245eed"
  },
  "files": [
    {
      "digest": "sha256:29ebdfa4f5f3c3fd1a8bb60798a7c113ca6ef3a1c99c71eba75c7d77f2245eed",
      "size": 12656,
      "uri": "skill://local-agent-guardrails/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-agent-guardrails/flake.lock"
    },
    {
      "digest": "sha256:28c3dba7c7934a39217bb5772d90c77e165412f005ec30752d5fd3427f38d396",
      "size": 1359,
      "uri": "skill://local-agent-guardrails/flake.nix"
    },
    {
      "digest": "sha256:22b86a93ab2feead672bc1f3e2c26e8f9a3c27a7f88222dbcad86bc756f6f05a",
      "size": 18327,
      "uri": "skill://local-agent-guardrails/references/__pycache__/guard_check.cpython-312.pyc"
    },
    {
      "digest": "sha256:bf998d72bd07b82fa2daad24484287eca88b2660ab345e0405d3d46a966a7c74",
      "size": 18992,
      "uri": "skill://local-agent-guardrails/references/__pycache__/test_guard.cpython-312.pyc"
    },
    {
      "digest": "sha256:d98273b32dc89fa509cae0c95de793a04520c56cc672f96d29d44a4d74f890a2",
      "size": 15674,
      "uri": "skill://local-agent-guardrails/references/guard_check.py"
    },
    {
      "digest": "sha256:68eda656f78b7c9d66a1fe9c3c664e89875ea405a2ea3f3e1330f924b5aa96e2",
      "size": 3616,
      "uri": "skill://local-agent-guardrails/references/patterns-tainted.txt"
    },
    {
      "digest": "sha256:ad3c1de68cf78ce4a0ffe4c9c69564cc9611846301511a7f9aa0209104088c73",
      "size": 3631,
      "uri": "skill://local-agent-guardrails/references/patterns.txt"
    },
    {
      "digest": "sha256:c6f7016dd5d1e6494cd7fe42112322eadb4f01c1d3748bb94f4f38aa72fa178c",
      "size": 18171,
      "uri": "skill://local-agent-guardrails/references/test_guard.py"
    },
    {
      "digest": "sha256:1d45b8adcb6c2984109ecc2dad1e173bb5c2956157f8e5e86856449a1280c418",
      "size": 8259,
      "uri": "skill://local-agent-guardrails/references/wiring.md"
    }
  ],
  "frontmatter": {
    "description": "Deterministic pre-execution guard for catastrophic shell commands, built from one ERE denylist of estate incident patterns covering destructive git, recursive deletes of root or home, disk and device writes, credential store reads and exfiltration shapes, self-matching process kills, and fork bombs. The guard fails closed when its patterns file is missing or invalid. Use when asked to guard this command, when asked whether a command is safe to run, when writing worker briefs that include destructive or destructive-adjacent steps, and alongside local-git-wip-guard as its deterministic complement.",
    "name": "local-agent-guardrails"
  },
  "uri": "skill://local-agent-guardrails/SKILL.md"
}
```
