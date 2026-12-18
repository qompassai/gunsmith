#!/usr/bin/env python3
# /qompassai/skills/luarocks/bin/upload.py
# Qompass AI LuaRocks Upload
# SPDX-License-Identifier: Apache-2.0
# Copyright (c) 2026 Qompass AI
#
# Upload one rock to luarocks.org via the moonrocks API (the protocol the
# `luarocks upload` CLI speaks):
#   1. POST the .rockspec  -> /api/1/<key>/upload          (field: rockspec_file)
#   2. POST the .src.rock  -> /api/1/<key>/upload_rock/<id> (field: rock_file)
# Auth: the custom.luarocks connector's API key, attached ONLY as a URL
# path segment — the only placement moonrocks reads (query-param keys
# are ignored). The raw key never exists in this process; the surrogate
# value is never printed or logged.
#
# ENCODING FINDING (2026-10-10, proven by probe): the helper
# url_with_surrogate_path_segment percent-encodes the surrogate's ':'
# ("hsurr%3A..."), and Sentinel's substitution — which matches the
# issued "hsurr:..." byte sequence literally — then never fires, so
# moonrocks receives the surrogate itself as the key and answers
# 401 "Invalid key". With the surrogate inserted byte-for-byte
# (colon unencoded), the same stored key authenticates (probe reached
# moonrocks' "Missing file" check, i.e. past auth). authed_url below
# therefore inserts the surrogate with ':' kept literal.
#
# Usage: upload.py <rockspec-file> <src.rock-file>
# Exit codes: 0 ok, 2 usage, 3 auth rejected, 4 server/protocol error.

import json
import sys
import urllib.error
import urllib.parse
import urllib.request
import uuid
from pathlib import Path

sys.path.insert(0, "/opt/hatch/skills/skill-creator/bin")
from dynamic_credentials import (  # noqa: E402
    DynamicCredentialError,
    dynamic_credential_entry,
    read_json_response,
)

CREDENTIAL = "custom.luarocks"
ALLOWED_HOSTS = ["luarocks.org"]
SERVER = "https://luarocks.org"
# Moonrocks routes embed the key as a path segment: /api/1/<key>/upload
# ("/api/v1/..." is not a live route). "{}" in the templates below is
# replaced by the surrogate token via url_with_surrogate_path_segment.
MAX_RESPONSE_BYTES = 1 << 20


def multipart_body(field: str, path: Path) -> tuple[bytes, str]:
    """Build a one-file multipart/form-data body. Bounded by file size."""
    boundary = "----luarocks-upload-" + uuid.uuid4().hex
    data = path.read_bytes()
    head = (
        f"--{boundary}\r\n"
        f'Content-Disposition: form-data; name="{field}"; filename="{path.name}"\r\n'
        "Content-Type: application/octet-stream\r\n\r\n"
    ).encode()
    tail = f"\r\n--{boundary}--\r\n".encode()
    return head + data + tail, boundary


def authed_url(path_template: str) -> str:
    """Attach the connector credential as the <key> URL path segment.

    path_template must contain exactly one "{}" where the key goes,
    e.g. "/api/1/{}/upload". The surrogate is inserted byte-for-byte
    (only characters outside the URL path set are encoded; ':' stays
    literal) — see the ENCODING FINDING in the file header.
    """
    if "{}" not in path_template:
        raise DynamicCredentialError("path template must contain {} placeholder")
    entry = dynamic_credential_entry(CREDENTIAL)
    placement = entry.get("placement")
    if not (isinstance(placement, dict) and "url_path_segment" in placement):
        raise DynamicCredentialError(f"credential is not url_path_segment: {placement!r}")
    surrogate = str(entry["surrogate"]).strip()
    return SERVER + path_template.replace(
        "{}", urllib.parse.quote(surrogate, safe=":"), 1
    )


def post_file(path: str, field: str, file_path: Path) -> dict:
    body, boundary = multipart_body(field, file_path)
    req = urllib.request.Request(
        authed_url(path),
        data=body,
        method="POST",
        headers={"Content-Type": f"multipart/form-data; boundary={boundary}"},
    )
    try:
        with urllib.request.urlopen(req, timeout=120) as resp:
            return read_json_response(resp)
    except urllib.error.HTTPError as exc:
        detail = exc.read(MAX_RESPONSE_BYTES).decode("utf-8", "replace")
        if exc.code in (401, 403):
            raise SystemExit(f"AUTH REJECTED http={exc.code} body={detail[:400]}")
        raise SystemExit(f"SERVER ERROR http={exc.code} body={detail[:800]}")
    except urllib.error.URLError as exc:
        raise SystemExit(f"TRANSPORT ERROR {exc.reason}")


def check_errors(res: dict, stage: str) -> None:
    errors = res.get("errors")
    if isinstance(errors, list) and errors:
        raise SystemExit(f"API ERRORS at {stage}: " + ", ".join(str(e) for e in errors))


def main(argv: list[str]) -> int:
    if len(argv) != 3:
        print("usage: upload.py <rockspec-file> <src.rock-file>", file=sys.stderr)
        return 2
    rockspec, rock = Path(argv[1]), Path(argv[2])
    for p in (rockspec, rock):
        if not p.is_file():
            print(f"missing file: {p}", file=sys.stderr)
            return 2
    try:
        res = post_file("/api/1/{}/upload", "rockspec_file", rockspec)
    except DynamicCredentialError as exc:
        print(f"CREDENTIAL ERROR: {exc}", file=sys.stderr)
        return 3
    check_errors(res, "upload")
    version = res.get("version") or {}
    version_id = version.get("id")
    module_url = res.get("module_url")
    if version_id is None:
        print(f"PROTOCOL ERROR: no version.id in response: {json.dumps(res)[:400]}",
              file=sys.stderr)
        return 4
    print(f"rockspec accepted: version_id={version_id} module_url={module_url} "
          f"is_new={res.get('is_new')}")
    try:
        res2 = post_file(
            f"/api/1/{{}}/upload_rock/{int(version_id)}", "rock_file", rock
        )
    except DynamicCredentialError as exc:
        print(f"CREDENTIAL ERROR: {exc}", file=sys.stderr)
        return 3
    check_errors(res2, "upload_rock")
    print(f"rock uploaded: {json.dumps(res2)[:300]}")
    print(f"DONE module_url={module_url}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
