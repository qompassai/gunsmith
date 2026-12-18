# Tiger Style Nginx — Arch Census, Testing Probes, and Sources

Detail for `TIGER_STYLE_NGINX.md` §§2, 27, 28, and 36. Open when setting up a scratch instance on Arch, running the validation/adversarial probes, checking the dated primo census, or following a source. Section numbers match the main guide.

---

## 2. Toolchain Pairing

The tools this guide assumes, with the role each one carries:

- **LSP:** Diver's LANG_TODO tracker names the server entry `nginx`
  for the nginx filetype. Editor support is a navigation convenience;
  the server binary is the authority.
- **Formatting:** nginxfmt (Diver: `formatters/nginxfmt.lua`, stdin
  mode; `formatters/init.lua` registers it as the nginx filetype's
  only formatter). nginxfmt is a small Python tool whose presence is
  per-machine; the §27 census records whether this machine has it.
- **Lint:** no linter is catalogued for nginx in Diver. The gate is
  the server's own: `nginx -t` (syntax + semantics of the assembled
  config) and `nginx -T` (read the assembly). Inventing a style gate
  that does not exist would be worse than naming the gap.
- **Debugging (DAP):** not applicable — a configuration language has
  no debugger. Runtime diagnosis is the error log at a stated level
  and targeted `curl` probes (§28).

A missing tool is a missing gate, not a passed one.

---

## 27. Arch Linux Development

Use a supported Arch installation and a coherent full-system update;
avoid partial upgrades. Census (primo, 2026-10-17): nginx 1.30.5,
Arch package `nginx 1.30.5-1`, prefix `/etc/nginx` per its configure
line; the Arch build compiles with OpenSSL 3.6.x and TLS SNI. The
system service is the deployment's business; this guide's recipes run
the binary directly against a scratch prefix so the machine's live
config is never the test fixture.

```sh
nginx -v                    # nginx/1.30.5 at census
nginx -V                    # the module manifest (§2): record it

# The gate, run exactly as §4 prescribes: real file set, real prefix.
nginx -t -p "$PWD/scratch" -c nginx.conf

# Read the assembly after any include or inheritance change.
nginx -T -p "$PWD/scratch" -c nginx.conf

# A live smoke check happens only against a scratch instance (§28),
# never against the system service:
nginx -p "$PWD/scratch" -c nginx.conf -g 'daemon off;'   # separate shell
```

Scratch prefixes carry their own `logs/`, temp, and `html/` trees; a
recipe that needs the live `/etc/nginx` to pass is testing the wrong
thing. nginxfmt's presence is per-machine (§2): it was **absent on
primo at census** (`command -v nginxfmt` empty, 2026-10-17), so §23's
manual discipline applies there and the absence is recorded, not
papered over. Validation found one portability consequence the hard
way: the Arch build's compiled-in temp paths live outside any scratch
prefix, so the reference module declares its temp paths explicitly
(§34) — a scratch `-t` fails without them.

---

## 28. Testing

Configuration testing is about half validation, half adversarial:

Validation (against a scratch instance on a loopback port, §27):
- `nginx -t` clean; `nginx -T` diff reviewed (§4).
- Happy paths: each public location answers as contracted (200 with
  the right body class), the health endpoint returns its fixed
  response, proxied paths reach the upstream (a stub backend counts).
- Keepalive works: two requests, one connection, upstream pool in use
  (§16's trio is actually assembled).

Adversarial:
- Host attacks: unknown Host lands on the default server (§7);
  a Host naming a real server reaches only that server.
- Path attacks: `/../`, `//`, encoded slashes, dot-paths (`/.git/…`),
  backup suffixes (`.bak`, `~`) — denied or 404 per §18, and none of
  them reach the upstream (stub backend's log is empty).
- Size/rate attacks: a body one byte over `client_max_body_size`
  (413), a slow-drip header (dies at `client_header_timeout`), a
  burst past the limit zone (the configured limit status).
- Inheritance probes: request an error response from a child location
  that defines one `add_header` — the parent's security headers are
  present because §32's rule was followed, or the test fails and
  finds the bug the rule exists for.
- Reload drill: break the config in a copy, prove the wrapper's `-t`
  stops the reload and the old generation keeps serving (§20).

---

## 36. Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities. Its language-specific rules are
adapted, not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-17; use documentation matching
your pinned version):

- **[S1]** [nginx documentation](https://nginx.org/en/docs/) — the
  directive references this guide's defaults and semantics come from
  (`add_header` inheritance wording, location selection in
  [ngx_http_core_module](https://nginx.org/en/docs/http/ngx_http_core_module.html),
  limit zone state sizes, the 75 s `proxy_connect_timeout` ceiling).
- **[S2]** ["If is Evil" (nginx wiki)](https://wiki.nginx.org/IfIsEvil) —
  the phase analysis §32 restates as policy.
- **[S3]** [nginxfmt](https://github.com/nginxfmt/nginxfmt) — the
  formatter Diver catalogues; its README is the spec for its output.
- **[S4]** Diver catalogs in this workspace: LANG_TODO (nginx LSP
  entry), `formatters/nginxfmt.lua` (stdin invocation, extension
  `conf`), `formatters/init.lua` (nginx formatter registration).

The numeric limits, the no-`if` posture, and the header-set rule are
this guide's policy choices, not claims that nginx mandates them.
