#!/usr/bin/env python3
"""Reference consumer for gunsmith's bearer remote mode.

The consumer half of the two-sided pinning contract
(determination V5; docs/remote-serving.md):

1. The snapshot digest (`snapshot_id` from the snapshot
   build report) reaches the consumer OUT OF BAND, at
   enrolment. It is the pin.
2. `verify_catalogue` fetches `skills/list`, recomputes the
   snapshot digest from the served entries — SHA-256 over
   canonical `<uri> <digest> <size>` lines, skills sorted by
   entry URI, files sorted by URI — and refuses the
   catalogue unless it equals the pin.
3. `fetch_skill` verifies every fetched body against its
   manifest digest before returning it.

Manifest-only verification (step 3 without step 2) is NOT
the contract: a substituted server can serve a fully
self-consistent forged manifest. This module is the
artefact the build's gate 2 exercises — including its
refusals against a tampered-manifest fixture.

Usage as a library is primary; a small CLI is at the bottom
(`--url --token --pin --cafile [--skill NAME]`).
"""

import argparse
import base64
import hashlib
import json
import ssl
import sys
import urllib.error
import urllib.request

ERA = "2026-07-28"
META = {
    "io.modelcontextprotocol/protocolVersion": ERA,
    "io.modelcontextprotocol/clientInfo": {
        "name": "gunsmith-remote-consumer",
        "version": "1",
    },
    "io.modelcontextprotocol/clientCapabilities": {},
}


class Refusal(Exception):
    """The consumer refuses: pinning or digest verification
    failed, or the server answered in a shape the contract
    does not carry."""


class HttpError(Exception):
    def __init__(self, status, body):
        super().__init__(f"HTTP {status}: {body[:200]}")
        self.status = status
        self.body = body


def snapshot_digest(entries):
    """Recompute the snapshot digest from served entries."""
    lines = []
    for entry in sorted(entries, key=lambda e: e["uri"]):
        for f in sorted(entry["resources"], key=lambda f: f["uri"]):
            lines.append(f"{f['uri']} {f['digest']} {f['size']}\n")
    return hashlib.sha256("".join(lines).encode()).hexdigest()


class Consumer:
    def __init__(self, base_url, token, pin, cafile=None):
        self.url = base_url.rstrip("/") + "/mcp"
        self.token = token
        self.pin = pin
        self.ctx = ssl.create_default_context(cafile=cafile)
        self._id = 0

    def call(self, method, params=None):
        self._id += 1
        params = dict(params or {})
        params["_meta"] = META
        body = json.dumps(
            {"jsonrpc": "2.0", "id": self._id, "method": method, "params": params}
        ).encode()
        headers = {
            "Authorization": f"Bearer {self.token}",
            "Content-Type": "application/json",
            "Accept": "application/json, text/event-stream",
            "MCP-Protocol-Version": ERA,
            "Mcp-Method": method,
        }
        # SEP-2243: methods carrying a name/uri parameter
        # (resources/read, skills/get, tools/call) also carry
        # it as the Mcp-Name header.
        if isinstance(params.get("uri"), str):
            headers["Mcp-Name"] = params["uri"]
        elif isinstance(params.get("name"), str):
            headers["Mcp-Name"] = params["name"]
        req = urllib.request.Request(
            self.url, data=body, method="POST", headers=headers
        )
        try:
            with urllib.request.urlopen(req, context=self.ctx, timeout=30) as resp:
                raw = resp.read().decode()
                ctype = resp.headers.get_content_type()
        except urllib.error.HTTPError as e:
            raise HttpError(e.code, e.read().decode(errors="replace")) from e
        if ctype == "text/event-stream":
            payload = None
            for line in raw.splitlines():
                if line.startswith("data:"):
                    payload = json.loads(line[5:])
            if payload is None:
                raise Refusal("event-stream response carried no message")
            return payload
        return json.loads(raw)

    def result(self, method, params=None):
        message = self.call(method, params)
        if "error" in message:
            err = message["error"]
            raise Refusal(f"{method}: JSON-RPC error {err['code']}: {err['message']}")
        return message["result"]

    def discover(self):
        return self.result("server/discover", {})

    def list_entries(self):
        entries = []
        cursor = None
        while True:
            params = {} if cursor is None else {"cursor": cursor}
            page = self.result("skills/list", params)
            entries.extend(page["skills"])
            cursor = page.get("nextCursor")
            if cursor is None:
                return entries

    def verify_catalogue(self):
        """Step 2 of the contract: the pin check. Returns the
        verified entries; raises Refusal on any mismatch."""
        entries = self.list_entries()
        digest = snapshot_digest(entries)
        if digest != self.pin:
            raise Refusal(
                f"snapshot pin mismatch: pinned {self.pin}, "
                f"served manifest recomputes to {digest}"
            )
        return entries

    def fetch_skill(self, entry):
        """Step 3: fetch one skill's entry and every file,
        verifying each body against its manifest digest.
        Returns {rel: bytes}."""
        got = self.result("skills/get", {"uri": entry["uri"]})
        served = got["skill"]
        if served != entry:
            raise Refusal(
                f"skills/get entry differs from the verified list entry for {entry['uri']}"
            )
        bodies = {}
        for f in entry["resources"]:
            read = self.result("resources/read", {"uri": f["uri"]})
            contents = read["contents"][0]
            if "text" in contents:
                data = contents["text"].encode()
            else:
                data = base64.b64decode(contents["blob"])
            digest = "sha256:" + hashlib.sha256(data).hexdigest()
            if digest != f["digest"] or len(data) != f["size"]:
                raise Refusal(
                    f"digest mismatch for {f['uri']}: manifest {f['digest']}, "
                    f"served bytes recompute to {digest}"
                )
            prefix = entry["uri"][: -len("SKILL.md")]
            rel = f["uri"][len(prefix):] if f["uri"].startswith(prefix) else f["uri"]
            bodies[rel] = data
        return bodies


def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--url", required=True)
    ap.add_argument("--token", required=True)
    ap.add_argument("--pin", required=True)
    ap.add_argument("--cafile")
    ap.add_argument("--skill", help="also fetch this skill's files")
    args = ap.parse_args()
    consumer = Consumer(args.url, args.token, args.pin, args.cafile)
    try:
        entries = consumer.verify_catalogue()
        print(f"pin verified: {len(entries)} skills under snapshot {args.pin}")
        if args.skill:
            entry = next(e for e in entries if e["uri"] == args.skill)
            bodies = consumer.fetch_skill(entry)
            print(f"fetched {len(bodies)} files, all digests verified")
    except Refusal as e:
        print(f"REFUSED: {e}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
