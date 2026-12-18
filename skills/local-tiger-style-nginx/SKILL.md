---
name: local-tiger-style-nginx
description: >
  Write or review nginx configuration in the Owner's Tiger Style: safety-first standard treating nginx.conf as a declarative program with explicit matching order, bounded workers and buffers, and deny-by-default exposure. Use when writing, regenerating, reviewing, or debugging nginx configuration - especially reverse proxies, static serving, and TLS termination. Toolchain pairing: nginx for LSP (per Diver's LANG_TODO tracker), nginxfmt for formatting (Diver catalogues nginxfmt for the nginx filetype), no linter is catalogued for nginx in Diver and the server's own nginx -t is the gate; no DAP - a configuration language has no debugger. Covers context and inheritance discipline (including the array-directive trap), location matching order, the if-is-evil rule, upstream and rate-limit bounds with units, TLS floors, and half-adversarial test splits. Trigger keywords: nginx.conf, location, proxy_pass, upstream, limit_req, try_files, server_tokens, reload. See references/TIGER_STYLE_NGINX.md for the full guide.
license: Apache-2.0
compatibility: >
  Requires nginx (1.30.5 on primo at census) for the nginx -t gate; nginxfmt is catalogued in Diver and its own availability is probed per machine (§2 of the guide records the primo result). Built for Neovim with the Owner's diver config (formatters/nginxfmt; LSP per LANG_TODO); usable by any coding agent that can read the guide and invoke the toolchain.
metadata:
    language: nginx
    lsp: nginx
    formatter: nginxfmt
    dap: not-applicable
    scip_indexer: not-configured
    content_label: sfw
allowed-tools: Read Edit Bash
---

# Tiger Style Nginx

## Purpose

Apply the Owner's Tiger Style standard to nginx configuration. Priority
order, always: **Safety > Performance > Developer Experience.** The full
guide lives in
[references/TIGER_STYLE_NGINX.md](references/TIGER_STYLE_NGINX.md);
this file is the operational core. When the two disagree, the full
guide wins. An nginx config is a program that decides what the public
internet can reach: its failure modes are exposure, silent inheritance
surprises, and unbounded resource commitments — so the config states
its contracts the way code does.

## Workflow

1. Declare the deployment up front: nginx version (1.30.5 at census),
   the module set (`nginx -V`), which file is the main config, what it
   includes, and which prefix all relative paths resolve against.
   A snippet reviewed outside its include context is not reviewed.
2. Lay the config out in canonical order: main context (user, worker
   bounds, error log, pid), `events`, then `http` with its shared
   policy (logging, limits, maps, upstreams) before `server` blocks,
   servers ordered most-public first within a file.
3. State the exposure contract per server: what is public, what is
   denied, what is proxied where, and the bound on every resource the
   server can commit (body size, timeouts, rate, connections).
4. Bound everything with units in the value: timeouts in `s`/`ms`,
   sizes in `k`/`m`, rates in `r/s`, zone memory in `m`. A bare number
   where nginx expects a time is milliseconds by surprise — never
   leave the unit to the default.
5. Review against the checklist below, then run the gates:
   `nginx -t` against the exact file set and prefix that will run,
   and `nginx -T` to read the config as nginx assembled it.

## Operating Rules

- **Contracts first.** Every server block answers: which names and
  ports it owns, which locations are public, which are denied, where
  each proxied path goes, and the maximum work one request can cause.
- **Matching order is semantics.** Exact `=` beats longest prefix,
  `^~` stops the regex search, regexes run in file order, plain
  prefixes are the fallback. Order location blocks so a reader can
  replay the match; never depend on a regex you have not traced.
- **Inheritance is override for scalars, replacement for arrays.**
  Array directives (`add_header`, `proxy_set_header`, `error_page`,
  `rewrite` family) defined in a child context *replace* the parent's
  whole set — the classic vanished-security-headers bug. Restate the
  full set in the child, or do not define any there.
- **`if` is a last resort.** Inside `location`, `if` evaluates at a
  phase most authors do not expect. Prefer `map`, `try_files`,
  separate locations, and `return`. An `if` that survives review
  carries a comment naming the phase behaviour it relies on.
- **Deny by default.** Servers expose exactly their stated locations;
  dotfile paths, VCS directories, and config backups are denied
  explicitly; unknown `server_name` traffic lands on a `default_server`
  that returns 444 or a harmless page — never on a real application.
- **Names:** config files `lower_snake_case.conf` by role
  (`edge.conf`, `api_proxy.conf`); zone, upstream, and variable names
  state their content and unit where numeric (`api_rate`, `body_1m`).
- **Timeouts and sizes are set, never inherited by accident:** every
  server states its `client_max_body_size`, body/header timeouts, and
  proxy timeouts, or the http block states them once with a comment
  claiming the inheritance deliberately.
- **Formatting:** nginxfmt is the catalogued formatter (Diver:
  `formatters/nginxfmt`, stdin mode); four-space indentation by the
  tool's output. One formatter; the gate is `nginx -t`, not style —
  but a config nobody can diff is a config nobody can review.
- **Security:** `server_tokens off`; TLS floors stated per server
  (§33 of the guide); request IDs propagated, credentials never logged
  (log formats are reviewed as data flows); `proxy_set_header` sets
  the full trusted set per location (§ inheritance).
- **Determinism:** the effective config is `nginx -T` output — review
  that, especially after `include` refactors. Reload is the deployment
  verb (`nginx -t && reload`); a config that only works after a full
  restart is hiding state.
- **Comments explain why**: the exposure decision, the odd timeout,
  the inherited set — never a restatement of the directive in English.

## Output Contract

nginx configuration you produce for the Owner must: pass `nginx -t` as the
exact file set that will run, state bounds with units for workers,
connections, bodies, timeouts, and rates, resolve every request through
a traced location match, deny by default outside stated locations,
restate array directives completely where children define them, avoid
`if` outside the §32 exceptions, and pass the review checklist.

## Review Checklist

- [ ] Deployment, version, modules, and include tree declared.
- [ ] Every server states its exposure contract and bounds with units.
- [ ] Location order traced by hand for the public paths and the traps.
- [ ] Array directives complete in every child that defines any.
- [ ] No load-bearing `if`; exceptions carry phase comments.
- [ ] Default server catches unknown names safely; dotfiles denied.
- [ ] Timeouts/sizes/rates set deliberately at the claiming context.
- [ ] Log format contains no credentials or secrets; IDs propagated.
- [ ] `nginx -t` clean on the real file set; `nginx -T` read after.
- [ ] TLS servers meet the §33 floor (protocols, stapling, headers).
