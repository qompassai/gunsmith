#!/usr/bin/env python3
"""Gate harness for gunsmith remote-consumers step 1.

Runs both commissioned gates against a real `serve-remote`
process on a fixture corpus, plus the adversarial set:

Gate 1 — the serve-skills §5 two-session protocol proof,
re-run over HTTP: session 1 discovers (skills extension
advertised, resources capability present, NO tools
capability), lists (entries byte-equal to the snapshot
manifest's), gets, and reads every file of one skill with
digests recomputed; session 2 (fresh connection) lists
identically. Between them: body-first fetching (SKILL.md
alone, then one reference).

Gate 2 — the two-sided V5 pinning check: the reference
consumer (remote_consumer.py) accepts the real server under
the out-of-band pin from the build report; against a stub
serving a tampered-but-self-consistent manifest it REFUSES
on the pin; against a stub serving the true manifest with
one tampered body it REFUSES on the per-file digest.

Adversarial: no token -> 401, bad token -> 401, scoped
client's list excludes the unscoped skill and its get of it
is -32602, unknown skill is -32602, a traversal URI is
refused with no contents. The journal is verified afterwards
(hash chain recomputed in Python; server-assigned identities;
no credential material).

Usage: remote_proof.py --bin <gunsmith binary> [--port N]
Prints one line per check and a JSON summary; exit 1 on any
failure.
"""

import argparse
import hashlib
import json
import os
import socket
import ssl
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from remote_consumer import Consumer, HttpError, Refusal, snapshot_digest  # noqa: E402

ERA = "2026-07-28"
CHECKS = []


def check(name, ok, detail=""):
    CHECKS.append({"check": name, "ok": bool(ok), "detail": str(detail)[:400]})
    print(f"{'PASS' if ok else 'FAIL'} {name} {detail if not ok else ''}")


def write(path, data, binary=False):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb" if binary else "w") as f:
        f.write(data)


def skill(corpus, name, frontmatter, files):
    write(
        os.path.join(corpus, name, "SKILL.md"),
        f"---\n{frontmatter}\n---\n\n# {name}\n",
    )
    for rel, data in files.items():
        write(os.path.join(corpus, name, rel), data, binary=isinstance(data, bytes))


def run_cli(bin_path, env, *args):
    proc = subprocess.run(
        [bin_path, *args], env=env, capture_output=True, text=True, timeout=120
    )
    if proc.returncode != 0:
        raise RuntimeError(f"{args} failed rc={proc.returncode}: {proc.stderr}")
    return json.loads(proc.stdout)


def raw_post(url, token, method, params, cafile):
    params = dict(params or {})
    params["_meta"] = {
        "io.modelcontextprotocol/protocolVersion": ERA,
        "io.modelcontextprotocol/clientInfo": {"name": "proof-raw", "version": "0"},
        "io.modelcontextprotocol/clientCapabilities": {},
    }
    body = json.dumps(
        {"jsonrpc": "2.0", "id": 1, "method": method, "params": params}
    ).encode()
    headers = {
        "Content-Type": "application/json",
        "Accept": "application/json, text/event-stream",
        "MCP-Protocol-Version": ERA,
        "Mcp-Method": method,
    }
    if isinstance(params.get("uri"), str):
        headers["Mcp-Name"] = params["uri"]
    elif isinstance(params.get("name"), str):
        headers["Mcp-Name"] = params["name"]
    if token is not None:
        headers["Authorization"] = f"Bearer {token}"
    req = urllib.request.Request(url, data=body, method="POST", headers=headers)
    ctx = ssl.create_default_context(cafile=cafile)
    try:
        with urllib.request.urlopen(req, context=ctx, timeout=30) as resp:
            return resp.status, json.loads(resp.read().decode())
    except urllib.error.HTTPError as e:
        text = e.read().decode(errors="replace")
        try:
            return e.code, json.loads(text)
        except json.JSONDecodeError:
            return e.code, {"raw": text}


def verify_journal(path, tokens):
    lines = [l for l in open(path).read().splitlines() if l.strip()]
    prev = "gunsmith-journal/1:genesis"
    for i, line in enumerate(lines):
        entry = json.loads(line)
        assert entry["seq"] == i, f"journal seq {entry['seq']} != {i}"
        assert entry["prev"] == prev, f"journal prev broken at {i}"
        claimed = entry.pop("hash")
        canonical = json.dumps(
            entry, sort_keys=True, separators=(",", ":"), ensure_ascii=False
        )
        assert hashlib.sha256(canonical.encode()).hexdigest() == claimed, (
            f"journal hash broken at {i}"
        )
        prev = claimed
    text = open(path).read()
    for token in tokens:
        assert token not in text, "credential material in journal"
    return [json.loads(l) for l in lines]


class Stub:
    """A TLS stub MCP server for gate 2's negative controls."""

    def __init__(self, entries, bodies, cert, key):
        self.entries = entries
        self.bodies = bodies
        outer = self

        class Handler(BaseHTTPRequestHandler):
            def log_message(self, *a):
                pass

            def do_POST(self):
                req = json.loads(self.rfile.read(int(self.headers["Content-Length"])))
                method = req["method"]
                params = req.get("params") or {}
                if method == "skills/list":
                    result = {
                        "resultType": "complete",
                        "skills": outer.entries,
                        "ttlMs": 300000,
                        "cacheScope": "public",
                    }
                elif method == "skills/get":
                    entry = next(
                        e for e in outer.entries if e["uri"] == params["uri"]
                    )
                    result = {"resultType": "complete", "skill": entry}
                elif method == "resources/read":
                    data = outer.bodies[params["uri"]]
                    try:
                        content = {
                            "uri": params["uri"],
                            "mimeType": "text/markdown",
                            "text": data.decode(),
                        }
                    except UnicodeDecodeError:
                        import base64

                        content = {
                            "uri": params["uri"],
                            "mimeType": "application/octet-stream",
                            "blob": base64.b64encode(data).decode(),
                        }
                    result = {"contents": [content]}
                else:
                    result = {}
                body = json.dumps(
                    {"jsonrpc": "2.0", "id": req["id"], "result": result}
                ).encode()
                self.send_response(200)
                self.send_header("Content-Type", "application/json")
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

        self.server = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
        ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        ctx.load_cert_chain(cert, key)
        self.server.socket = ctx.wrap_socket(self.server.socket, server_side=True)
        self.port = self.server.server_address[1]

    def __enter__(self):
        import threading

        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        return f"https://127.0.0.1:{self.port}"

    def __exit__(self, *a):
        self.server.shutdown()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", required=True)
    ap.add_argument("--port", type=int, default=0)
    args = ap.parse_args()

    port = args.port
    if not port:
        for candidate in range(8917, 8930):
            with socket.socket() as s:
                if s.connect_ex(("127.0.0.1", candidate)) != 0:
                    port = candidate
                    break
    assert port, "no free fixture port"

    work = tempfile.mkdtemp(prefix="gunsmith-remote-proof-")
    home = os.path.join(work, "home")
    corpus = os.path.join(home, "workspace", "custom-skills")
    skill(
        corpus,
        "skill-alpha",
        "name: skill-alpha\ndescription: Alpha fixture skill.",
        {
            "references/guide.md": "# Guide\n",
            "blob.bin": bytes(range(256)),
        },
    )
    skill(corpus, "skill-beta", "name: skill-beta\ndescription: Beta fixture skill.", {})
    skill(
        corpus,
        "skill-nsfw",
        "name: skill-nsfw\ndescription: Labelled.\ncontent_label: nsfw",
        {},
    )
    env = dict(os.environ, HOME=home)
    bin_path = os.path.abspath(args.bin)

    # Snapshot build through the real CLI.
    report = run_cli(
        bin_path,
        env,
        "--data-dir",
        os.path.join(work, "data"),
        "remote",
        "snapshot",
        "--out",
        os.path.join(work, "snapshots"),
    )
    pin = report["snapshot_id"]
    snap_dir = report["snapshot_dir"]
    check("snapshot builds", report["skills"] == 2, report)
    withheld = [w["name"] for w in report["withheld"]]
    check("label gate withholds nsfw", withheld == ["skill-nsfw"], withheld)
    manifest = json.load(open(os.path.join(snap_dir, "manifest.json")))
    manifest_entries = manifest["skills"]

    # TLS fixture (self-signed, SAN for 127.0.0.1 + localhost).
    cert = os.path.join(work, "cert.pem")
    key = os.path.join(work, "key.pem")
    subprocess.run(
        [
            "openssl", "req", "-x509", "-newkey", "rsa:2048",
            "-keyout", key, "-out", cert, "-days", "1", "-nodes",
            "-subj", "/CN=localhost",
            "-addext", "subjectAltName=DNS:localhost,IP:127.0.0.1",
        ],
        check=True, capture_output=True,
    )

    # Enrolment mechanism through the real CLI (fixture only).
    cfg_path = os.path.join(work, "remote.json")
    enrol_a = run_cli(bin_path, env, "remote", "enrol", "--remote-config", cfg_path, "--id", "client-a")
    enrol_b = run_cli(
        bin_path, env, "remote", "enrol", "--remote-config", cfg_path,
        "--id", "client-b", "--skills", "skill-alpha",
    )
    token_a, token_b = enrol_a["token"], enrol_b["token"]
    cfg = json.load(open(cfg_path))
    cfg.update(
        bind=f"127.0.0.1:{port}",
        tls_cert=cert,
        tls_key=key,
        snapshot_dir=snap_dir,
        journal=os.path.join(work, "journal.jsonl"),
    )
    json.dump(cfg, open(cfg_path, "w"), indent=2)

    base = f"https://127.0.0.1:{port}"
    server = subprocess.Popen(
        [bin_path, "serve-remote", "--remote-config", cfg_path],
        env=env,
        stdout=open(os.path.join(work, "server.out"), "w"),
        stderr=open(os.path.join(work, "server.err"), "w"),
    )
    try:
        deadline = time.time() + 20
        while True:
            try:
                status, _ = raw_post(base + "/mcp", None, "server/discover", {}, cert)
                break
            except Exception:
                if time.time() > deadline:
                    raise RuntimeError("server did not come up: " + open(os.path.join(work, "server.err")).read())
                time.sleep(0.25)
        check("unauthenticated discover refused at transport", status == 401, status)

        # ---- Gate 1, session 1 ----
        c1 = Consumer(base, token_a, pin, cafile=cert)
        discover = c1.discover()
        caps = discover["capabilities"]
        check(
            "discover advertises skills extension",
            "io.modelcontextprotocol/skills" in caps.get("extensions", {}),
            caps,
        )
        check("discover advertises resources", "resources" in caps)
        check("discover advertises NO tools capability", "tools" not in caps, caps)
        entries1 = c1.list_entries()
        check(
            "list entries equal the snapshot manifest's",
            entries1 == manifest_entries,
            f"{len(entries1)} vs {len(manifest_entries)}",
        )
        alpha = next(e for e in entries1 if e["uri"] == "skill://skill-alpha/SKILL.md")
        # Body-first: SKILL.md alone, then one reference.
        first = c1.result("resources/read", {"uri": alpha["uri"]})
        check("body-first: SKILL.md reads", "Alpha fixture skill" in json.dumps(first))
        bodies = c1.fetch_skill(alpha)
        check(
            "all alpha files digest-verified",
            set(bodies) == {"SKILL.md", "references/guide.md", "blob.bin"}
            and bodies["blob.bin"] == bytes(range(256)),
            sorted(bodies),
        )
        # ---- Gate 1, session 2 (fresh consumer/connection) ----
        c2 = Consumer(base, token_a, pin, cafile=cert)
        entries2 = c2.list_entries()
        check("session 2 list identical to session 1", entries2 == entries1)

        # ---- Adversarial ----
        status, _ = raw_post(base + "/mcp", "deadbeef" * 8, "skills/list", {}, cert)
        check("bad token refused at transport", status == 401, status)
        cb = Consumer(base, token_b, pin, cafile=cert)
        b_entries = cb.list_entries()
        check(
            "scoped client's list is exactly its scope",
            [e["uri"] for e in b_entries] == ["skill://skill-alpha/SKILL.md"],
            b_entries,
        )
        status, msg = raw_post(
            base + "/mcp", token_b, "skills/get",
            {"uri": "skill://skill-beta/SKILL.md"}, cert,
        )
        check(
            "scoped get of unscoped skill is -32602",
            msg.get("error", {}).get("code") == -32602,
            msg,
        )
        status, msg = raw_post(
            base + "/mcp", token_a, "skills/get",
            {"uri": "skill://skill-nope/SKILL.md"}, cert,
        )
        check("unknown skill is -32602", msg.get("error", {}).get("code") == -32602, msg)
        status, msg = raw_post(
            base + "/mcp", token_a, "resources/read",
            {"uri": "skill://skill-alpha/../skill-beta/SKILL.md"}, cert,
        )
        check(
            "traversal URI refused with no contents",
            "error" in msg and "Beta fixture" not in json.dumps(msg),
            msg,
        )

        # ---- Gate 2: two-sided pinning ----
        ok_entries = c1.verify_catalogue()
        check("consumer accepts the real server under the pin", ok_entries == entries1)
        # (a) Tampered-but-self-consistent manifest: digests
        # altered AND bodies matching them; manifest-only
        # verification would pass. The pin must refuse.
        forged = json.loads(json.dumps(manifest_entries))
        forged_alpha = next(e for e in forged if e["uri"] == alpha["uri"])
        guide = next(f for f in forged_alpha["resources"] if f["uri"].endswith("guide.md"))
        forged_body = b"# Forged guide\n"
        guide["digest"] = "sha256:" + hashlib.sha256(forged_body).hexdigest()
        guide["size"] = len(forged_body)
        bodies_a = {
            f["uri"]: (forged_body if f is guide else b"")
            for e in forged
            for f in e["resources"]
        }
        # Bodies for every other file: fetch the true bytes so
        # only the guide differs.
        true_bodies = {}
        for e in manifest_entries:
            for f in e["resources"]:
                r = c1.result("resources/read", {"uri": f["uri"]})
                content = r["contents"][0]
                true_bodies[f["uri"]] = (
                    content["text"].encode()
                    if "text" in content
                    else __import__("base64").b64decode(content["blob"])
                )
        bodies_a.update({k: v for k, v in true_bodies.items() if k != guide["uri"]})
        bodies_a[guide["uri"]] = forged_body
        with Stub(forged, bodies_a, cert, key) as stub_url:
            victim = Consumer(stub_url, token_a, pin, cafile=cert)
            try:
                victim.verify_catalogue()
                check("tampered manifest refused on the pin", False, "accepted")
            except Refusal as e:
                check("tampered manifest refused on the pin", "pin mismatch" in str(e), e)
        # (b) True manifest, one tampered body: the pin passes,
        # the per-file digest must refuse.
        bodies_b = dict(true_bodies)
        bodies_b[guide["uri"]] = b"# Tampered guide\n"
        with Stub(manifest_entries, bodies_b, cert, key) as stub_url:
            victim = Consumer(stub_url, token_a, pin, cafile=cert)
            victim.verify_catalogue()
            try:
                victim.fetch_skill(alpha)
                check("tampered body refused on its digest", False, "accepted")
            except Refusal as e:
                check("tampered body refused on its digest", "digest mismatch" in str(e), e)

        # ---- Journal ----
        entries = verify_journal(cfg["journal"], [token_a, token_b])
        gets = [
            e for e in entries
            if e["client"] == "client-a" and e["method"] == "skills/get" and e["outcome"] == "ok"
        ]
        refusals = [e for e in entries if e["client"] == "unauthenticated"]
        check("journal chain verifies; client-a gets journalled", len(gets) >= 1, len(entries))
        check("journal records unauthenticated refusals", len(refusals) >= 2, len(refusals))
    finally:
        server.terminate()
        try:
            server.wait(timeout=5)
        except subprocess.TimeoutExpired:
            server.kill()

    failed = [c for c in CHECKS if not c["ok"]]
    print(json.dumps({"checks": len(CHECKS), "failed": len(failed), "work": work}))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
