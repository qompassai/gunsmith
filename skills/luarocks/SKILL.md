---
name: "luarocks"
description: "Upload and manage LuaRocks packages on luarocks.org using the Owner's stored API key via the custom.luarocks connector: pack, upload (moonrocks protocol), and verify public listings. Use when asked to publish, upload, or check rocks on luarocks.org."
metadata:
  content_label: sfw
---

# LuaRocks

## Purpose
Publish the Owner's diver-* rocks (and future rocks) to luarocks.org through the authenticated API without ever handling the raw API key.

## Tooling
Add service-specific CLIs under `~/workspace/custom-skills/luarocks/bin/`.

Python CLIs must import `/opt/hatch/skills/skill-creator/bin/dynamic_credentials.py` and call `add_surrogate_to_request(...)`, `url_with_surrogate_query_param(...)`, or `url_with_surrogate_path_segment(...)` before authenticated requests, matching where the provider reads the key. If they use `urllib`, read JSON responses with `read_json_response(resp)` from the same helper instead of calling `resp.read()` directly. They must send only `hsurr:*` values, and only to the hosts below.

## Auth
The credential is already stored; nothing here collects one. Never ask the user to paste a raw key in chat, set a secret environment variable, pass a secret flag, or write an auth file.

A 401 or 403 is a question about the request before it is a question about the key. Check that the credential was attached at all: a request built without the helpers named under Tooling carries nothing, and that looks exactly like a wrong or under-scoped token. Only once a request that did carry the credential is still rejected, call `credentials.request_api_access` with `reconnect` to replace it. The connector is stored as `custom.luarocks`.

**Live identifier, probed 2026-12-01:** the credential name is
`custom.luarocks` — its entry resolves with `url_path_segment`
placement, and an authenticated probe POST to
`/api/1/<key>/upload` with no file returned HTTP 400 "Missing file"
(past auth, per the probe semantics in the Workflow below; a bad key
returns 401). The connector directory's `connector.yaml` carries the
registry id `custom.legacy-luarocks`, but **no credential answers
under that name**. Do not "fix" this skill or `bin/upload.py` to the
legacy id: `CREDENTIAL = "custom.luarocks"` is the live side, proven
by the probe.

## Workflow
1. Gate first: a rock is uploaded only after a standalone test pass on primo
   (fresh scratch tree, install in dependency order, every declared module
   required in bare `nvim -u NONE`, shipped tests run). See the gate pattern
   in `~/luarocks-gate2/gate.sh` on primo.
2. Pack on primo from the repo root layout: `luarocks pack <group>/<spec>`
   (rockspecs use `source.dir = 'luarocks/<group>'` — the git-clone layout;
   plain `'<group>'` only works with `luarocks make` and fails fetch/pack).
3. Upload with `bin/upload.py <rockspec> <src.rock>` — moonrocks two-step
   (rockspec, then rock file against the returned version id). Probe ONE
   rock and verify its public listing before batch-uploading the rest.
   Placement history: luarocks.org reads the API key ONLY as a URL path
   segment — `POST /api/1/<key>/upload` (query-param keys are ignored:
   HTML 404). The connector was originally provisioned with query-param
   placement; the Owner re-provisioned it with url_path_segment placement on
   2026-10-09. ENCODING FINDING (2026-10-10, the real cause of the
   repeated 401s): the helper `url_with_surrogate_path_segment(...)`
   percent-encodes the surrogate's ':' (`hsurr%3A...`), and Sentinel's
   substitution matches the issued `hsurr:...` byte sequence literally,
   so it never fired and moonrocks received the surrogate itself as the
   key. Proven by probe: byte-for-byte surrogate in the path returned
   400 "Missing file" (past auth) vs 401 for a fake surrogate and for
   the encoded form. The stored key was valid all along. `bin/upload.py`
   therefore inserts the surrogate byte-for-byte (':' literal) via
   `dynamic_credential_entry(...)`. All 10 diver-* rocks uploaded and
   verified live on 2026-10-10 (account `phaedrusflow`).
4. Verify each rock publicly after upload:
   `https://luarocks.org/modules/<account>/<package>` returns 200 and
   `luarocks search <package>` (against the live manifest) finds it.

## Operating Rules
1. Use this skill when the user asks for LuaRocks or this provider's API.
2. Restrict authenticated requests to: luarocks.org.
3. Do not print, log, or persist raw credentials.
4. If auth is missing or rejected, follow the Auth section rather than asking for a key.
