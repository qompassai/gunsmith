# skill-card: local-vongola

Operate vongola-mcp, the read-only operator instrumentation for the vongola TLS gateway: cert_status, log_counters, routes_list, tls_stats, upstream_health. Use when checking gateway certificate state, route/upstream health, or TLS statistics, and when reasoning about the gateway itself (Pingora clean-room proxy, TLS 1.3 + ML-KEM hybrid, never a Tor exit). Trigger keywords: vongola, vongola-mcp, cert_status, upstream_health, tls_stats, gateway daemon, daemon.unavailable.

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
    "skill_md_sha256": "9a51a3ea9cccb4ad3b67847300d6ea4d0fcb6374f33fcca05164552215f9a2e7"
  },
  "files": [
    {
      "digest": "sha256:9a51a3ea9cccb4ad3b67847300d6ea4d0fcb6374f33fcca05164552215f9a2e7",
      "size": 2836,
      "uri": "skill://local-vongola/SKILL.md"
    },
    {
      "digest": "sha256:835855bf9ee53c877d8d00a14ad94bb1f1700d80276981fbe3bf46806b066b14",
      "size": 593,
      "uri": "skill://local-vongola/flake.lock"
    },
    {
      "digest": "sha256:ae8272b0fcf5bac69100978533da959a3999b7ff91b4846c41ffb5406a828653",
      "size": 917,
      "uri": "skill://local-vongola/flake.nix"
    }
  ],
  "frontmatter": {
    "description": "Operate vongola-mcp, the read-only operator instrumentation for the vongola TLS gateway: cert_status, log_counters, routes_list, tls_stats, upstream_health. Use when checking gateway certificate state, route/upstream health, or TLS statistics, and when reasoning about the gateway itself (Pingora clean-room proxy, TLS 1.3 + ML-KEM hybrid, never a Tor exit). Trigger keywords: vongola, vongola-mcp, cert_status, upstream_health, tls_stats, gateway daemon, daemon.unavailable.",
    "name": "local-vongola"
  },
  "uri": "skill://local-vongola/SKILL.md"
}
```
