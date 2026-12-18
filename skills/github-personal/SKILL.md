---
name: "github-personal"
description: "Call the GitHub REST API on the user's personal account: read and write repos, files, PRs, and issues."
metadata:
  content_label: sfw
---

# GitHub Personal

## Purpose
Use GitHub Personal with the user-connected `custom.github-personal` credential.

## Tooling
`bin/gh.py METHOD /path [--data JSON] [--paginate]` is the authenticated
GitHub REST client. METHOD is GET, POST, PATCH, PUT, or DELETE; /path is the
API path, e.g. `/user` or `/repos/OWNER/REPO`. `--data` takes a JSON body;
`--paginate` follows Link headers on GET and concatenates list pages.
It prints `{"ok": true, "status", "ratelimit_remaining", "data": ...}` or
`{"ok": false, "status", "error": ...}` and exits non-zero on failure.

Python CLIs must import `/opt/hatch/skills/skill-creator/bin/dynamic_credentials.py` and call `add_surrogate_to_request(...)`, `url_with_surrogate_query_param(...)`, or `url_with_surrogate_path_segment(...)` before authenticated requests, matching where the provider reads the key. If they use `urllib`, read JSON responses with `read_json_response(resp)` from the same helper instead of calling `resp.read()` directly. They must send only `hsurr:*` values, and only to the hosts below.

## Auth
The credential is already stored; nothing here collects one. Never ask the user to paste a raw key in chat, set a secret environment variable, pass a secret flag, or write an auth file.

A 401 or 403 is a question about the request before it is a question about the key. Check that the credential was attached at all: a request built without the helpers named under Tooling carries nothing, and that looks exactly like a wrong or under-scoped token. Only once a request that did carry the credential is still rejected, call `credentials.request_api_access` with `reconnect` to replace it. The connector is stored as `custom.github-personal`.

**Live identifier, probed 2026-12-01:** the credential name is
`custom.github-personal` — `bin/gh.py GET /user` returned HTTP 200,
login `PhaedrusFlow` (id 70476764). The connector directory's
`connector.yaml` carries the registry id `custom.legacy-github-personal`,
but **no credential answers under that name** (the surrogate lookup
returns "credentials are not available" for it). Do not "fix" this
skill or `bin/gh.py` to the legacy id: the code's
`CREDENTIAL_NAME = "custom.github-personal"` is the live side, proven
by the probe.

## Operating Rules
1. Use this skill when the user asks for GitHub Personal or this provider's API.
2. Restrict authenticated requests to: api.github.com.
3. Do not print, log, or persist raw credentials.
4. If auth is missing or rejected, follow the Auth section rather than asking for a key.
5. **Push discipline (D-1304, Owner restated 2026-11-11).** No pushes
   to the Owner's repos without explicit per-push confirmation naming the
   exact scope (repo, branch, and the files/content being pushed).
   Each authorization is one-time and consumed on that scope. Never
   force-push. Verify every push byte-identical by remote read-back
   and report it. The only standing exceptions are exactly two:
   (1) moonwalk-only fixes to moonwalk's test branch, and (2) phlow
   main only when the exact tree is build-green and test-passing on
   primo. The broader "gated MCP/app/game commit-and-push authority"
   is VOID — not a standing grant, and it never absorbs this boundary.
   Any future standing authority must be granted deliberately, in
   words, with scope named.

## Push route — Git Data API

The proven push route for this account is the Git Data API through
this helper (the `api_push_branch.py` pattern): create blobs and the
tree via the API at their exact local SHAs, create the commit, then
update the ref non-force, and verify by independent read-back that the
remote tree/commit are byte-identical to local before reporting the
push landed. It is the standing answer to primo's gitconfig
insteadOf trap (`url.git@github.com:.insteadOf https://github.com/`),
which silently rewrites plain HTTPS push URLs to SSH — pushes then
authenticate as primo's read-only SSH identity and fail; the API
route never touches that rewrite. Recent proven
uses of record: the ache fast-forward merge to main (remote verified
at the target SHA) and the boudoir description cure — both landed via
Git Data API, read-back byte-identical. The route changes nothing
about authorization: rule 5 above governs whether a push may happen
at all.
