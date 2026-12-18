<!-- TIGER_STYLE_NGINX.md — Independent language adaptation; no active scripts. -->
# Tiger Style for Nginx

> **Safety first. Performance second. Developer experience third.**

**Version:** 1.0 · **Target:** nginx 1.30 stable (1.30.5 on primo, census 2026-10-17) · Arch emphasis — config portable, module set not; declare it (§2). One role per file; a server a reviewer cannot trace by hand is split. Semantics never yield to formatter width.

## 1. The Tiger Style Contract

Independent TigerBeetle Tiger Style adaptation, not official (sources: Detail Files). Order: correctness/invariants/bounds/authority, predictable resources at measured cost, readability/testability. **MUST** = safety requirement; **SHOULD** = default, changeable with documented reason.

A config is a **published exposure contract**: which bytes the network may reach, at what rate and size, with what identity headers. It reveals permitted requests, failures, max work, resource owners, reload behaviour. Parsing ≠ reading `nginx -T` and tracing requests. Per server record **listen → name → locations → bounds → upstream → failure**, including answers for unmatched, oversized, and backend-outage requests.

## 2. Language and Runtime Assumptions

Primo census 2026-10-17: `nginx/1.30.5`, Arch `nginx 1.30.5-1`. The **module set** is part of the language — an unloaded module's directive is unknown at `nginx -t`; record `nginx -V` (§25), write only against it. Defaults/syntax move between branches (`http2` directive replaced `listen … http2` in 1.25.1); state branch facts relied on. OSS only here (active health checks are Plus) — say so where Plus tempts. Toolchain: Diver LSP `nginx`, nginxfmt (absent on primo at census), **no linter catalogued** — gate is `nginx -t`/`-T`; no DAP, use error log + `curl` (§28). Missing tool = missing gate.

## 3. File and Include Layout

Order: main (`error_log`, `pid`, worker bounds), `events`, `http` (shared policy, upstreams, servers most-public first), server (`listen`, `server_name`, TLS, bounds, locations in traced order). `include` is textual assembly, not namespacing: order is semantics for regex locations and once-only directives; the effective file is `nginx -T`. Snippets header their required context (`# context: http`) — one parsing in two contexts means two things.

## 4. Assertions: `nginx -t` Is the Compiler

1. **`nginx -t`, real file set and prefix:** unknown directives, duplicate single-value directives, unresolvable zones, missing certificates, bad values. It binds no sockets, touches no backends — not a smoke test (§28).
2. **`nginx -T` read by a human:** inheritance/include surprises live there. Output changing outside the intended block is not the change reviewed.
3. **Contract comments** for what the tool cannot check (§5, §18), verified by §28 probes.

A gate that cannot fail is a comment: wrappers test before reload (§20).

## 5. Bound Everything

Bound with units at the owning context; examples only — derive from the service:

| Resource | Example | Exhaustion |
| --- | --- | --- |
| Workers | `worker_processes 2;` (not `auto` by reflex) | Fixed capacity |
| Connections | `worker_connections 512;` + `worker_rlimit_nofile` | Refused/queued at cap |
| Body | `client_max_body_size 1m;` | 413 |
| Body/header wait | `client_body_timeout 10s;` `client_header_timeout 10s;` | Slow-loris dies |
| Proxy waits | `proxy_connect_timeout 2s;` `proxy_read_timeout 10s;` | 502/504 (§7), not hangs |
| Rate | `limit_req_zone … rate=10r/s;` + `limit_req` | 503/configured code |
| Zone memory | `zone=api_rate:10m` (≈160k states) | Oldest evicted — sizing is policy |
| Cache | `proxy_cache_path … max_size=1g inactive=60m` | Eviction, not disk-full |

`client_max_body_size 0;` only with a comment naming the other bounding layer. Factory timeouts (60s proxy family) are undecided decisions: set at the claiming context or claim inheritance deliberately (§8). A proxied request uses **two** connections plus fds (§21).

## 6. Control Flow: Matching Order and Inheritance

Server selection (`listen`, then `server_name` vs Host/SNI, then `default_server`) → location selection (§31) → phases (access, content, logging), with `if` smuggling rewrite-phase behaviour in (§32). Inheritance flows outside-in unless replaced (§8). Know which mechanism you are editing; write so the next reader can replay it.

## 7. Error Handling: Status Codes as a Contract

Generated codes are API. Unmatched hosts: 444 (hostile scans) or 404 (lost clients) from the default server — pick in writing. Denied: 403, or 404 where existence is information. Keep distinct: 413, 429/503 `limit_req`, 502 refused/reset, 504 timeout. Catch-all `error_page` is presentation; remapping via `proxy_intercept_errors` changes the contract. Mark targets `internal;`. Log status/upstream status/time (§24). A failed request may have reached the backend: `proxy_next_upstream` retries are deliberate, never default on non-idempotent APIs (§12).

## 8. Absence, Defaults, and Inheritance

Set here, inherited, or factory default — indistinguishable without `nginx -T`. **Scalars** inherit nearest value; restate §5 bounds at the claiming context. **Array directives** (`add_header`, `proxy_set_header`, `error_page`, `access_log`, `rewrite` family, `limit_except` contents) inherit **only if the level defines none**: one `add_header` in a location deletes the server's security headers (§32). A child touching an array family defines its complete set, with a comment. Defaults are unwritten policy (body 1m, proxy 60s, `server_tokens` on); unset ≠ off (no `limit_req` = unlimited, no `ssl_prefer_server_ciphers` = library's choice). State the safe state (§33).

## 9. Numbers, Counts, and Units

Unsuffixed values take the directive's own unit. **Time:** bare = **milliseconds** in most timeouts (`keepalive_timeout 15` = 15 ms); always suffix (`10s`, `200ms`). **Size:** bare = bytes, `k`/`m`/`g` scale (`1024` = 1 KiB body). **Rates:** `10r/s`/`r/m`, suffix is part of the value. **Counts** (`worker_connections`, `burst`, upstream `keepalive`) multiply by workers (§21) — state checkably. Weights imply totals from siblings; comment contractual shares.

## 10. Contexts, Directives, and Data Shapes

Contexts (`main`, `events`, `http`, `server`, `location`, `upstream`, `if`, `limit_except`, `types`, `mail`/`stream`) nest by fixed rules: illegal context fails `-t`; legal-but-unintended is §3's accident. Simple directives end `;`; blocks own a context; `if` is neither (§32). Variables are lazy per-request strings: `$uri` decoded/normalised/rewritten vs `$request_uri` raw (§26); a variable in `proxy_pass` changes resolution entirely (§26). `map` is the function value — lazy, hash/regex-keyed — and replaces most `if` chains.

## 11. State and Mutation: Reloads and Worker Generations

Reload (SIGHUP/service manager) starts a new worker generation, drains the old; set `worker_shutdown_timeout` or a stuck long-poll pins the old config. Limit zones and cache survive reload (config-time allocation, cache-manager policy) — expecting a zone reset needs a restart, a different blast radius (§20). In-flight requests serve old behaviour through the drain; intolerant changes (public → denied) deploy closed-first: deny, then remove. Certificates are config-time reads: rotate file, reload; nothing watches the path.

## 12. Directive and Block Design

One policy per location (serve/proxy/refuse/redirect). `proxy_pass` without URI passes it whole; with URI replaces the prefix — trailing slash is semantics, comment non-identity mappings. `try_files` ends in a named location or `=code`, parameters checked per request; `open_file_cache` (§16), not longer chains, answers habitual misses. Redirects: `return 301 https://…`, not `rewrite` regex tax; health `return`s carry honest `default_type`. Upstreams name balancing (`least_conn`, varying lifetimes), passive `max_fails`/`fail_timeout`, rate-sized `keepalive`. No `proxy_next_upstream` on non-idempotent requests unless the app contract allows (§7).

## 13. Scope: Prefixes, Roots, and Variables

Relative paths resolve against the **prefix** (`-p`), not the config's directory or cwd (`root html;` = `<prefix>/html`); unreviewed without its prefix. Prefer `root` mirroring the filesystem; `alias` (prefix replacement, different slash semantics) is a reviewed exception (§26). `set` variables evaluate in rewrite order (§32's swamp) — prefer http-scope `map` for derived values and allowlists (`geo`/`map`, §18).

## 14. Configuration and Worker Lifetime

Version/review/deploy config like code (§4, §28). Per-worker state resets on reload, lost on restart — warm-cache plans state warm-up. Required files are deployment preconditions (`-t` enforces certs, runbook the rest). Deprecate by removing DNS, watching logs quiet, then the block; traffic still arriving lands on the default server (§7).

## 15. Memory and Allocation

Zone sizing is capacity planning: limit ≈64 B/state (1m ≈ 16k), cache `keys_zone` ≈8000 keys/MB, `shared:SSL:10m` ≈4000 sessions. Buffers multiply by connections × workers (§21) — a bump is checkable arithmetic. `open_file_cache max=1000 inactive=20s` bounds fds/metadata; off trades memory for syscalls, stated either way. Oversized bodies spill to temp disk; the §5 bound keeps spills rare/small.

## 16. Performance

Measure `$request_time`/`$upstream_response_time` first. `sendfile`+`tcp_nopush` static, `tcp_nodelay` proxied — deliberate, not cargo-culted. `gzip` off if compressed/internal; else `gzip_min_length`, explicit `gzip_types` (default only `text/html`), low-middle level (reference: off, stated why). Keepalive only whole: client timeout + upstream `keepalive` + `proxy_http_version 1.1` + cleared `Connection` (§34), else pool silently idle. Tenth regex location is a smell; `^~` escapes hot prefixes. Log `buffer=64k flush=5s` when busy, `access_log off` on health, never a synchronous pipe.

## 17. Determinism

File order routes identically on every worker/reload (§31). DNS-dependent (variable `proxy_pass`) or health-dependent routing is state-dependent by design — the contract says so. `map` on `$request_uri` vs `$uri` is a different function; pin which. State hash-balancing keys: the key is failover behaviour. Fixed log format (§24) keeps machines comparable.

## 18. Security

Everything not public (§1) denies: dot-paths (`location ~ /\. { deny all; }`), backups, VCS dirs. Headers complete (§8): HSTS, `X-Content-Type-Options`, frame/referrer policy, `always`. `server_tokens off`. Never hand-roll `Content-Length`/`Transfer-Encoding`; complete `proxy_set_header`; `underscores_in_headers` knowingly (default drops `X_Custom` auth hints). No credentials in logs — `$request` carries the query; choose vs method+`$uri`. Login endpoints get stricter zones (§5). TLS §33; certs are disk secrets (§19).

## 19. Filesystem Safety

`root` trees never worker-writable; writable uploads outside served roots, execution locations denied. Keys 0600 root/master-owned, read at config/reload — `-t` passing for the wrong reader is a finding. Temp/cache paths under prefix or stated dir with headroom; a cache filling rootfs is an unset bound. Runbook names log rotator + USR1 reopen.

## 20. Processes and Signals

Master: config. Workers: requests. Cache manager/loader: cache. HUP reload, USR1 reopen logs, TERM/QUIT stop, USR2/WINCH upgrade; runbook states the unit's reload signal. Wrappers run `nginx -t -c <file> -p <prefix>` first (no `-g` in production); failure leaves the old generation serving — surface it, never fall through to restart. Distinguish test failure / workers failed / app broken (§28) / tool missing.

## 21. Concurrency: Workers, Connections, and Shared Zones

Max clients ≈ `worker_processes × worker_connections`; fds ≥ workers × connections × (1 + proxy factor). Proxied = client + upstream (+ temp fds, §15): factor 2, and `worker_rlimit_nofile` must clear it or the cap arrives early, logging confusingly. Upstream `keepalive 32` is per worker — backend must clear workers × 32. Limit zones are shared/global; per-worker stats read as per-worker. Reload overlap is bounded by shutdown timeout (§11).

## 22. Naming

Files lower-snake + role (`edge.conf`); servers by hostname; upstreams by role (`api_backend`); zones content+scope (`api_rate`); map variables by derived fact (`$api_key_ok`); snippets context+purpose (`tls_floor.conf`). Names are read in incidents and `rg`'d in logs: `backend2` forces a 3 a.m. lookup, a role name doesn't.

## 23. Formatting

nginxfmt output where adopted; absent (primo census), manual equivalent: four-space indent by depth, one directive per line, no drifting eye-aligned columns. Formatting gates review, not deployment (§4) — whitespace-noise diffs hide the line that opened a path. One formatter only; no generic reindent of a pinned config.

## 24. Comments and Documentation

Main header = deployment contract (§1): owner, role, prefix, bounds home. Block comments state why (exposure, odd timeout, inherited completeness). `log_format` executes — changing it is consumer-facing downstream. No credentials, sensitive hostnames, or undated "temporary" exceptions in comments. Guide limits are policy, not nginx mandates.

## 25. Dependencies: Modules and Includes

Directive = module dependency; `nginx -V` is the manifest (§2). Third-party modules: pinned, distro/reviewed build, update path recorded. `load_module` paths stated, set reviewed in `-T`. Snippet changes hit every includer; cross-file expectations (prefer none, §13) go in snippet headers. Cert chains, DH files, resolvers have owners and renewal paths (§33).

## 26. Language-Specific Engineering

- **`$uri` vs `$request_uri`:** normalised vs raw. Routing/security use `$uri`; forensics may log raw. `merge_slashes` (on) folds `//` in `$uri` only.
- **Variable `proxy_pass`:** no upstreams, request-time `resolver`, URI unmodified; state resolver/TTL (`valid=`)/failure contract. Static is default.
- **`alias`:** slash errors change mapping class (traversal). `root` default; alias needs slash discipline + test.
- **PCRE regexes** in order; named captures scope to the rewrite cycle — later reads are stale.
- **Named locations** (`@app`) don't inherit full semantics (method, headers); test as first-class (§28).
- **HTTP/2/3:** module-preconditioned (`http2 on;`) — per server, never copy unchecked.

## 27. Arch Linux Development

Supported Arch, full updates, no partial upgrades. Census 2026-10-17: nginx 1.30.5, `nginx 1.30.5-1`, prefix `/etc/nginx`, OpenSSL 3.6.x, SNI, nginxfmt absent. Run recipes against a scratch prefix (own `logs/`, temp, `html/`); live `/etc/nginx` is never the fixture. Arch compiled-in temp paths sit outside scratch prefixes — declare temp paths (§34) or scratch `-t` fails. Commands: Detail Files.

## 28. Testing

Half validation, half adversarial, scratch loopback instance (§27; probes: Detail Files). Validation: `-t`/`-T`, contracted locations, stub upstream, keepalive proven. Adversarial: unknown Host → default; `/../`, `//`, encoded slashes, `/.git/…`, backups denied, never upstream; body +1 → 413; slow-drip header dies at `client_header_timeout`; burst → limit status; inheritance probe (§8); broken-copy reload drill.

## 29. Review Checklist

- [ ] Version, `nginx -V` modules, include tree declared; exposure contract per server, safe default.
- [ ] Bounds with units: workers, connections + fd math, bodies, timeouts, rates, zones.
- [ ] Matching traced for public and §28 attack paths; array families complete in children.
- [ ] No `if` outside §32 exceptions (phase comments); log format credential-free, IDs propagated.
- [ ] `-t` clean on real files, `-T` read; TLS meets §33; exceptions carry owner/reason/evidence/review date.

## 30. Anti-Patterns

`if` routing → `map`/locations/`return` · one child `add_header` → complete set · bare timeouts → suffixed units · unstated `client_max_body_size 0` → size or named bounding layer · regexes everywhere → prefix/`^~`, few ordered regexes · variable `proxy_pass` default → static upstreams · copied server block for a name → one complete server · testing via production reload → scratch probes · version disclosure → `server_tokens off` · query strings logged by habit → format as data flow.

## 31. Location Matching, Worked

Exact `=` match wins outright. Else longest prefix: with `^~` it wins, regexes skipped. Else regexes (`~`, `~*`) in file order, first match wins. Else longest prefix serves. Replay for every public and §28 attack path. Reordering regex vs prefix changes nothing (kind, then regex order); adding a regex above another re-routes its paths. Regexes: few, ordered, commented with paths caught. Trace table: Detail Files.

## 32. The `if` Problem and Array Inheritance

**`if` runs in the rewrite phase**, before the imagined content phase. Safe: `return`, `rewrite … last`, `set`. `proxy_pass`/`try_files` inside have caused wrong-handler/corruption bugs; conditions see pre-rewrite values. Safe subset only, phase comment required; else `map` + locations + `return`.

**Arrays replace, never merge** (§8): child `add_header`/`proxy_set_header`/`error_page` drops the parent's set (trusted-header loss is §18's spoofing hole). Restate the complete set; §28 probes it. Failure scene: Detail Files.

## 33. TLS Termination

`listen 443 ssl;`, `http2 on;` where offered, `ssl_protocols TLSv1.2 TLSv1.3;` (older = expiring exception). Complete chains, §19 permissions. `ssl_session_tickets off;`, cache sized (§15). Stapling + verify + full-chain trusted cert + `resolver` (else silently nothing; probe handshake). HSTS `max-age=31536000 always`, complete set (§32). HTTP→HTTPS: ACME if needed, `return 301 https://$host$request_uri;`, nothing else.

## 34. Reference Module

Complete main config, static site + proxied API, obeying the above: units, complete headers, refusing default server, whole keepalive trio, exact silent `/healthz`, explicit temp paths. Contract: body ≤1 MiB, API 10 r/s burst 20, proxy 2 s/10 s, 2 workers × 512. No TLS/cache claim — §33 adds that floor. Full config: Detail Files.

## 35. Suggested Repository Layout

`nginx.conf` + `servers/edge.conf` (context: http) + `test/run_probes.sh`, `test/html/` + `deploy.sh` (`-t`, then reload, never restart-first). Secrets never in repo (§19); paths point at the secret store. Tree: Detail Files.

## 36. Sources

Adapted from Tiger Style for Lua v1.0 and TigerBeetle Tiger Style; facts from nginx docs, "If is Evil", nginxfmt README (reviewed 2026-10-17), Diver catalogs, primo census. Limits, no-`if`, header rule are policy, not nginx mandates. Citations: Detail Files.

**Final rule:** a reviewer identifies exposure, bounds, matching, inheritance, and failure responses without reverse-engineering hidden conventions.

## Detail Files

- `references/WORKED_EXAMPLES.md` — §§31–32: trace table, `add_header` scene. Open with `muse.read` to trace matches/review `if`.
- `references/REFERENCE_MODULE.md` — §§34–35: reference config, validation, repo tree. Open with `muse.read` to start a config.
- `references/ARCH_TESTING_AND_SOURCES.md` — §2, §27–28, §36: toolchain, census/commands, probes, citations. Open with `muse.read` for scratch setup/probes.
- `references/OPERATIONS_DETAIL.md` — §§14–15, 17, 19–20, 24–25 in full. Open with `muse.read` for operations detail.
