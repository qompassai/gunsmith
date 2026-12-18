#!/usr/bin/env python3
"""Thin authenticated wrapper around the GitHub REST API.

Uses the user-connected ``custom.github-personal`` connector via the
dynamic-credential surrogate helper: the real token is injected by
Sentinel/authd on approved egress and never appears in this process's
output, logs, or arguments.

Usage:
    gh.py METHOD /path [--data JSON] [--paginate]

METHOD is GET, POST, PATCH, PUT, or DELETE. /path is the API path,
e.g. /user or /repos/OWNER/REPO. With --paginate, GET follows
Link headers and prints a JSON array of concatenated page items.
"""

from __future__ import annotations

import json
import sys
import urllib.parse
import urllib.request

sys.path.insert(0, "/opt/hatch/skills/skill-creator/bin")
import dynamic_credentials as dc

CREDENTIAL_NAME = "custom.github-personal"
API_BASE = "https://api.github.com"
ALLOWED_HOSTS = ("api.github.com",)
TIMEOUT_SECONDS = 30


def _build_request(method: str, path: str, data: object | None) -> urllib.request.Request:
    url = API_BASE + path
    body: bytes | None = None
    if data is not None:
        body = json.dumps(data, separators=(",", ":")).encode("utf-8")
    req = urllib.request.Request(url, data=body, method=method)
    req.add_header("Accept", "application/vnd.github+json")
    req.add_header("X-GitHub-Api-Version", "2022-11-28")
    req.add_header("User-Agent", "muse-github-personal-skill/1.0")
    if body is not None:
        req.add_header("Content-Type", "application/json")
    dc.add_surrogate_to_request(
        req, CREDENTIAL_NAME, allowed_hosts=ALLOWED_HOSTS
    )
    return req


def _read_error(resp) -> str:
    try:
        payload = dc.read_json_response(resp)
        message = payload.get("message", "")
        errors = payload.get("errors") or []
        detail = "; ".join(
            str(e.get("message", e)) for e in errors if isinstance(e, dict) or e
        )
        return f"{message} {detail}".strip()
    except Exception:
        return ""


def _parse_args(argv: list[str]) -> tuple[str, str, object | None, bool]:
    if len(argv) < 2:
        raise SystemExit("usage: gh.py METHOD /path [--data JSON] [--paginate]")
    method = argv[0].upper()
    if method not in ("GET", "POST", "PATCH", "PUT", "DELETE"):
        raise SystemExit(f"unsupported method: {argv[0]}")
    path = argv[1]
    if not path.startswith("/"):
        raise SystemExit("path must start with /, e.g. /user")
    data: object | None = None
    paginate = False
    rest = argv[2:]
    i = 0
    while i < len(rest):
        flag = rest[i]
        if flag == "--data":
            i += 1
            if i >= len(rest):
                raise SystemExit("--data needs a JSON value")
            try:
                data = json.loads(rest[i])
            except json.JSONDecodeError as exc:
                raise SystemExit(f"--data is not valid JSON: {exc}") from exc
        elif flag == "--paginate":
            paginate = True
        else:
            raise SystemExit(f"unknown flag: {flag}")
        i += 1
    if paginate and method != "GET":
        raise SystemExit("--paginate only applies to GET")
    return method, path, data, paginate


def _next_link(link_header: str | None) -> str | None:
    if not link_header:
        return None
    for part in link_header.split(","):
        segments = part.split(";")
        if len(segments) != 2:
            continue
        url_part, rel_part = segments[0].strip(), segments[1].strip()
        if rel_part == 'rel="next"' and url_part.startswith("<") and url_part.endswith(">"):
            return url_part[1:-1]
    return None


def main() -> None:
    method, path, data, paginate = _parse_args(sys.argv[1:])
    items: list[object] = []
    url = API_BASE + path
    headers: dict[str, str] = {}
    while True:
        req = urllib.request.Request(url, data=None, method=method, headers=headers)
        req.add_header("Accept", "application/vnd.github+json")
        req.add_header("X-GitHub-Api-Version", "2022-11-28")
        req.add_header("User-Agent", "muse-github-personal-skill/1.0")
        if data is not None:
            req.data = json.dumps(data, separators=(",", ":")).encode("utf-8")
            req.add_header("Content-Type", "application/json")
        dc.add_surrogate_to_request(req, CREDENTIAL_NAME, allowed_hosts=ALLOWED_HOSTS)
        try:
            with urllib.request.urlopen(req, timeout=TIMEOUT_SECONDS) as resp:
                payload = dc.read_json_response(resp)
                status = resp.status
                rate_remaining = resp.headers.get("x-ratelimit-remaining")
                next_url = _next_link(resp.headers.get("link")) if paginate else None
        except urllib.error.HTTPError as exc:
            detail = _read_error(exc)
            print(
                json.dumps(
                    {"ok": False, "status": exc.code, "error": detail or exc.reason},
                    indent=2,
                )
            )
            raise SystemExit(1) from None
        except urllib.error.URLError as exc:
            print(json.dumps({"ok": False, "status": None, "error": str(exc.reason)}, indent=2))
            raise SystemExit(1) from None
        if paginate and isinstance(payload, list):
            items.extend(payload)
        if not next_url:
            envelope = {
                "ok": True,
                "status": status,
                "ratelimit_remaining": rate_remaining,
                "data": items if paginate else payload,
            }
            print(json.dumps(envelope, indent=2))
            return
        url = next_url
        headers = {}


if __name__ == "__main__":
    main()
