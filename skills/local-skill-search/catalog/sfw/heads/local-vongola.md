---
name: local-vongola
description: >-
  Operate vongola-mcp, the read-only operator instrumentation
  for the vongola TLS gateway: cert_status, log_counters,
  routes_list, tls_stats, upstream_health. Use when checking
  gateway certificate state, route/upstream health, or TLS
  statistics, and when reasoning about the gateway itself
  (Pingora clean-room proxy, TLS 1.3 + ML-KEM hybrid, never a
  Tor exit). Trigger keywords: vongola, vongola-mcp,
  cert_status, upstream_health, tls_stats, gateway daemon,
  daemon.unavailable.
origin_lane: qompass
content_label: sfw
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
---


# Vongola — gateway operator instrumentation

Sources of record: primo `~/.GH/Qompass/vongola` (main
`ad06ef68`, verified 2026-12-02); census SERVERS.md §vongola.
The MCP server is `vongola-mcp`, read-only operator
instrumentation for the vongola gateway (Qompass AI's
clean-room Pingora-based reverse proxy hosting qompass.ai).

## Surface (5 tools, all read class)

`cert_status`, `log_counters`, `routes_list`, `tls_stats`,
`upstream_health`. Smoke of record is **suspended**
(2026-11-11): no vongola gateway daemon is deployed on
primo — no daemon binary, no config anywhere — so the former
`log_counters` / `daemon.unavailable` expectation was
unsatisfiable there and manufactured a false FAIL.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-vongola/SKILL.md (~705 est. tokens)
