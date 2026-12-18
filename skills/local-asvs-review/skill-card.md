# skill-card: local-asvs-review

Plan and commission an external application security review against OWASP ASVS: set the target level (L2 for healthcare data, L3 selectively for authentication, access control, cryptography and audit logging), make the developer's evidence pack and self-assessment an entry criterion, run the review method mix (design review, authenticated dynamic testing, code review of auth/session/crypto paths, hosting configuration review), and operate a go-live gate on the findings. Use for pre-go-live EMR reviews and point-in-time reviews of client-data applications. Companion to bacchetta curriculum Module 04.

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
    "skill_md_sha256": "212f72048e32de6836cb89075d58103f6e7af4e628e3fc10acaa76056361be52"
  },
  "files": [
    {
      "digest": "sha256:212f72048e32de6836cb89075d58103f6e7af4e628e3fc10acaa76056361be52",
      "size": 5372,
      "uri": "skill://local-asvs-review/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-asvs-review/flake.lock"
    },
    {
      "digest": "sha256:82d0aa7937b526c48d311fa5d97071162aee19854f5187bb8ac093aa0b457fac",
      "size": 800,
      "uri": "skill://local-asvs-review/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Plan and commission an external application security review against OWASP ASVS: set the target level (L2 for healthcare data, L3 selectively for authentication, access control, cryptography and audit logging), make the developer's evidence pack and self-assessment an entry criterion, run the review method mix (design review, authenticated dynamic testing, code review of auth/session/crypto paths, hosting configuration review), and operate a go-live gate on the findings. Use for pre-go-live EMR reviews and point-in-time reviews of client-data applications. Companion to bacchetta curriculum Module 04.",
    "name": "local-asvs-review"
  },
  "uri": "skill://local-asvs-review/SKILL.md"
}
```
