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
metadata:
  evidence:
    strength: self-reported
    supporting-families: 0
    maturity: unrated
  origin_lane: qompass
  content_label: sfw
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

## Rules

- **`daemon.unavailable` is an environment fact, not a
  server defect.** Until a daemon is deployed with a real
  `--config` launch line, report the smoke as NOT RUN /
  suspended, never as a vongola failure. Restore the smoke
  only with the daemon deployment.
- Version care: SERVERS.md's line of record is **0.2.0**
  (D-656 semver ruling; the date-tag line is retired as the
  line of record, tags kept as historical snapshots). The
  tree's `server.json` reads **0.1.1** — drift on record;
  name the surface for every version claim. Publish note
  (D-302): `vongola-ech` must be declared a workspace member
  with its own version and published before vongola itself.
- Not wired in diver `declared_servers` or rose
  `mcpservers` (checked 2026-11-03) — a caller failure is
  wiring until proven otherwise.
- Gateway invariants that are config-validation law, not
  documentation: TLS 1.3 only with ML-KEM hybrid key
  exchange; **never a Tor exit node** (enforced in config
  validation); proxy chains fail closed (a dead hop is a
  502, never a direct fallback). Builds must link system
  OpenSSL ≥ 3.5 (vendored-OpenSSL trap — see the tree's
  book TLS chapter).

## Gates

- Gates at the 0.2.0 cut are in
  `~/workspace/mcp-currency-20261103/V1-VONGOLA-REPORT.md`.
- Any instrumentation reading is only as live as the daemon
  behind it: state the daemon's deployment state in every
  report that cites a tool answer.
