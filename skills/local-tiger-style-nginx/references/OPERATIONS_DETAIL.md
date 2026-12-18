# Tiger Style Nginx — Operations Detail

Detail for `TIGER_STYLE_NGINX.md` §§14–15, 17, 19–20, 24–25. Open when planning worker/cache lifetime or memory, checking determinism, hardening filesystem paths, wiring signals/reload wrappers, or reviewing comments and module/include dependencies. Section numbers match the main guide.

---

## 14. Configuration and Worker Lifetime

Version, review, and deploy the config like code; the other languages' gates (parse, test, format) all have analogues here (§4, §28). Per-worker state (keepalive pools, cache indexes) resets on reload and is lost on restart — capacity plans assuming warm caches state the warm-up behaviour. Required files (certs, DH parameters, snippets) are deployment preconditions: `nginx -t` enforces cert presence (§33), the runbook the rest. Deprecating a server: remove DNS first, watch logs go quiet, then remove the block — removed while traffic arrives, those requests move to the default server (§7); sometimes that is the plan, written down if so.

## 15. Memory and Allocation

Zone sizing is capacity planning in the config file (§5): limit zones ≈64 bytes/state (1m ≈ 16k states), cache `keys_zone` ≈8000 keys/MB, session cache `shared:SSL:10m` ≈4000 sessions. Buffers (`client_body_buffer_size`, `proxy_buffer_size`/`proxy_buffers`, `large_client_header_buffers` count × size) are per-connection and multiply by `worker_connections` × workers — a buffer bump is a memory commitment with checkable arithmetic (§21). `open_file_cache max=1000 inactive=20s` bounds descriptors/metadata; leaving it off trades memory for syscalls — a stated trade either way (§16). Bodies over `client_body_buffer_size` spill to temp files: disk is a memory decision with slower failure modes, and the §5 body bound keeps spills rare and small.

## 17. Determinism

Location/regex order is file order (§31): the same assembled config routes identically on every worker and reload. Routing depending on DNS (variable `proxy_pass`, §26) or upstream health (§12) is state-dependent by design, and the contract says so. `map` is a pure function of its inputs — keyed on `$request_uri` (raw) vs `$uri` (normalised) it is a different function; pin which (§10). Hash balancing (`hash … consistent`, `ip_hash`) is stable per key — state the key, because the key is the failover behaviour. Log format is fixed in the config (§24) so machines produce comparable lines; timestamps are the format's stated content, never a locale accident.

## 19. Filesystem Safety

Workers read as the worker user: `root` trees world-readable or owned accordingly, never worker-writable. A worker-writable upload directory sits outside every served root, with execution-shaped locations denied (§18). Certificate/key paths are read at config/reload time (§11) at permissions excluding other users (0600 keys, root/master-owned) — `nginx -t` succeeding for the wrong reader is a finding. Temp paths (body, proxy, cache) live under the prefix or a stated directory with disk headroom (§15); a cache that can fill the root filesystem is an unset §5 bound. Log paths are rotation's contract: the runbook names the rotator and the USR1 reopen signal, or the config silently writes to deleted inodes.

## 20. Processes and Signals

Master owns config, workers own requests, cache manager/loader own the cache (§15). Signals: HUP reload (§11), USR1 log reopen (§19), TERM/QUIT stop, USR2/WINCH binary upgrade. The runbook names which signal the service manager sends for "reload" — `systemctl reload` and a hand HUP are the same only if the unit says so. Every wrapper tests first (`nginx -t -c <file> -p <prefix>`; `-g` overrides stay out of production wrappers); a failed test leaves the old generation serving — surface it, never fall through to a restart-that-might. Distinguish test failure, reload accepted but workers failed to start (rare, logged), reload fine + application broken (§28 probes), and tool-missing; collapsing them into "deploy returned nonzero" trains everyone to rerun it.

## 24. Comments and Documentation

The main config's header is the deployment contract (§1): owner, role, prefix assumption, where the bounds table lives. Block comments state why — the exposure decision (§18), the non-obvious timeout (§5), the inherited set's completeness (§8). `log_format` is documentation that executes: changing it is consumer-facing for every downstream log pipeline. Comments never carry real credentials, sensitive internal hostnames, or "temporary" exceptions without date and owner. This guide's limits are project policy, not nginx mandates; directive references state the defaults overridden.

## 25. Dependencies: Modules and Includes

A directive is a dependency on its module; the deployment's `nginx -V` (§2) is the manifest. Third-party modules are supply chain: pinned, from the distribution or a reviewed build, named in the deployment record with their update path. `load_module` loads at config time from stated paths (§19); the loaded set is part of `-T` review (§4). An included snippet that changes changes every includer; cross-file contracts (a snippet expecting a variable a server must `set` — prefer it not to, §13) are stated in its header (§3). Certificate chains, DH files, and resolver addresses are dependencies with owners and renewal paths (§33).

