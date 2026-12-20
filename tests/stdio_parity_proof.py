#!/usr/bin/env python3
"""Two-face parity proof for the gunsmith stdio snapshot build.

The stdio face and the bearer remote (HTTP) face must serve
the SAME snapshot bytes for the same snapshot store:

- both faces' skills/list names the same snapshot id (the pin)
  and returns entries byte-equal to each other and to the
  snapshot manifest;
- skills/get returns the identical entry on both faces;
- every file's resources/read payload is byte-identical
  across the faces and verifies against the manifest digest;
- the label gate is identical: the nsfw-labelled skill is
  unknown (-32602) on both faces;
- a stored file tampered after load is refused at read on
  BOTH faces (integrity error, no forged bytes served);
- a snapshot tampered before load is refused by BOTH faces
  (stdio: the skills methods error; HTTP: serve-remote exits
  before binding).

Usage: stdio_parity_proof.py --bin <gunsmith binary> [--port N]
Prints one line per check and a JSON summary; exit 1 on any
failure.
"""

import argparse
import base64
import hashlib
import json
import os
import shutil
import socket
import subprocess
import sys
import tempfile
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from remote_consumer import Consumer, Refusal  # noqa: E402
from remote_proof import raw_post, run_cli, skill, write  # noqa: E402

ERA = "2026-07-28"
CHECKS = []


def check(name, ok, detail=""):
    CHECKS.append({"check": name, "ok": bool(ok), "detail": str(detail)[:400]})
    print(f"{'PASS' if ok else 'FAIL'} {name} {detail if not ok else ''}")


class StdioClient:
    """A line-delimited JSON-RPC client over a serve process's
    stdio, speaking the modern era (as tests/skills_serve.rs)."""

    def __init__(self, bin_path, env, *args):
        self.proc = subprocess.Popen(
            [bin_path, *args],
            env=env,
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.DEVNULL,
            text=True,
        )
        self._id = 0

    def call(self, method, params=None):
        self._id += 1
        params = dict(params or {})
        params["_meta"] = {
            "io.modelcontextprotocol/protocolVersion": ERA,
            "io.modelcontextprotocol/clientInfo": {"name": "parity-proof", "version": "0"},
            "io.modelcontextprotocol/clientCapabilities": {},
        }
        frame = {"jsonrpc": "2.0", "id": self._id, "method": method, "params": params}
        self.proc.stdin.write(json.dumps(frame) + "\n")
        self.proc.stdin.flush()
        deadline = time.time() + 60
        while time.time() < deadline:
            line = self.proc.stdout.readline()
            if not line:
                raise RuntimeError(f"stdio server closed stdout waiting for {method}")
            value = json.loads(line)
            if value.get("id") == self._id:
                return value
        raise RuntimeError(f"timeout waiting for {method}")

    def result(self, method, params=None):
        message = self.call(method, params)
        if "error" in message:
            err = message["error"]
            raise Refusal(f"{method}: JSON-RPC error {err['code']}: {err['message']}")
        return message["result"]

    def list_entries(self):
        entries = []
        cursor = None
        snapshot = None
        while True:
            params = {} if cursor is None else {"cursor": cursor}
            page = self.result("skills/list", params)
            snapshot = page.get("snapshot", snapshot)
            entries.extend(page["skills"])
            cursor = page.get("nextCursor")
            if cursor is None:
                return entries, snapshot

    def read_bytes(self, uri):
        read = self.result("resources/read", {"uri": uri})
        content = read["contents"][0]
        if "text" in content:
            return content["text"].encode()
        return base64.b64decode(content["blob"])

    def close(self):
        try:
            self.proc.stdin.close()
        except Exception:
            pass
        try:
            self.proc.wait(timeout=5)
        except subprocess.TimeoutExpired:
            self.proc.kill()


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--bin", required=True)
    ap.add_argument("--port", type=int, default=0)
    args = ap.parse_args()

    port = args.port
    if not port:
        for candidate in range(8931, 8945):
            with socket.socket() as s:
                if s.connect_ex(("127.0.0.1", candidate)) != 0:
                    port = candidate
                    break
    assert port, "no free fixture port"

    work = tempfile.mkdtemp(prefix="gunsmith-parity-proof-")
    home = os.path.join(work, "home")
    corpus = os.path.join(home, "workspace", "custom-skills")
    skill(
        corpus,
        "skill-alpha",
        "name: skill-alpha\ndescription: Alpha fixture skill.",
        {"references/guide.md": "# Guide\n", "blob.bin": bytes(range(256))},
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
    data_dir = os.path.join(work, "data")

    # Snapshot build through the real CLI.
    report = run_cli(
        bin_path, env, "--data-dir", data_dir,
        "remote", "snapshot", "--out", os.path.join(work, "snapshots"),
    )
    pin = report["snapshot_id"]
    snap_dir = report["snapshot_dir"]
    check("snapshot builds with the label gate applied", report["skills"] == 2, report)
    manifest = json.load(open(os.path.join(snap_dir, "manifest.json")))
    manifest_entries = manifest["skills"]

    # TLS fixture + enrolment (the remote_proof pattern).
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
    cfg_path = os.path.join(work, "remote.json")
    enrol = run_cli(bin_path, env, "remote", "enrol", "--remote-config", cfg_path, "--id", "client-a")
    token = enrol["token"]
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
        stdout=open(os.path.join(work, "http.out"), "w"),
        stderr=open(os.path.join(work, "http.err"), "w"),
    )
    stdio = StdioClient(
        bin_path, env, "--data-dir", data_dir, "--skills-snapshot", snap_dir, "serve"
    )
    try:
        deadline = time.time() + 20
        while True:
            try:
                raw_post(base + "/mcp", None, "server/discover", {}, cert)
                break
            except Exception:
                if time.time() > deadline:
                    raise RuntimeError(
                        "http server did not come up: "
                        + open(os.path.join(work, "http.err")).read()
                    )
                time.sleep(0.25)

        http = Consumer(base, token, pin, cafile=cert)

        # Discover parity: the stdio face advertises the skills
        # extension (its tools surface is its own business; the
        # remote face advertises no tools by design).
        discover = stdio.result("server/discover", {})
        check(
            "stdio discover advertises the skills extension",
            "io.modelcontextprotocol/skills"
            in discover["capabilities"].get("extensions", {}),
            discover["capabilities"],
        )

        # List parity: same pin, same entries, both equal to
        # the manifest's.
        stdio_entries, stdio_pin = stdio.list_entries()
        http_page = http.result("skills/list", {})
        http_entries = http.list_entries()
        check("stdio list names the pinned snapshot", stdio_pin == pin, stdio_pin)
        check("http list names the pinned snapshot", http_page.get("snapshot") == pin, http_page.get("snapshot"))
        check(
            "list entries identical across faces and manifest",
            stdio_entries == http_entries == manifest_entries,
            f"stdio {len(stdio_entries)}, http {len(http_entries)}, manifest {len(manifest_entries)}",
        )
        verified = http.verify_catalogue()
        check("http consumer accepts the catalogue under the pin", verified == http_entries)

        # Get parity for every entry.
        get_ok = True
        for entry in manifest_entries:
            s = stdio.result("skills/get", {"uri": entry["uri"]})["skill"]
            h = http.result("skills/get", {"uri": entry["uri"]})["skill"]
            get_ok = get_ok and s == h == entry
        check("skills/get identical across faces for every entry", get_ok)

        # Payload parity: every file, both faces, byte-equal
        # and digest-verified.
        payload_ok = True
        detail = ""
        for entry in manifest_entries:
            for f in entry["resources"]:
                s_bytes = stdio.read_bytes(f["uri"])
                read = http.result("resources/read", {"uri": f["uri"]})
                content = read["contents"][0]
                h_bytes = (
                    content["text"].encode()
                    if "text" in content
                    else base64.b64decode(content["blob"])
                )
                digest = "sha256:" + hashlib.sha256(s_bytes).hexdigest()
                if not (s_bytes == h_bytes and digest == f["digest"] and len(s_bytes) == f["size"]):
                    payload_ok = False
                    detail = f["uri"]
        check("every file payload byte-identical across faces and digest-verified", payload_ok, detail)

        # Label gate parity: the withheld skill is unknown on
        # both faces, with the same code.
        for face, call in (
            ("stdio", lambda: stdio.call("skills/get", {"uri": "skill://skill-nsfw/SKILL.md"})),
            ("http", lambda: raw_post(base + "/mcp", token, "skills/get", {"uri": "skill://skill-nsfw/SKILL.md"}, cert)[1]),
        ):
            msg = call()
            check(
                f"label gate: nsfw skill is -32602 on the {face} face",
                msg.get("error", {}).get("code") == -32602,
                msg,
            )

        # Tamper after load: forge a stored body on disk. Both
        # faces loaded and verified the clean snapshot already;
        # the read must now refuse on both.
        guide_path = os.path.join(snap_dir, "files", "skill-alpha", "references", "guide.md")
        true_guide = open(guide_path, "rb").read()
        with open(guide_path, "wb") as fh:
            fh.write(b"# Forged guide\n")
        try:
            for face, read in (
                ("stdio", lambda: stdio.call("resources/read", {"uri": "skill://skill-alpha/references/guide.md"})),
                ("http", lambda: raw_post(base + "/mcp", token, "resources/read", {"uri": "skill://skill-alpha/references/guide.md"}, cert)[1]),
            ):
                msg = read()
                check(
                    f"tampered stored body refused at read on the {face} face",
                    "error" in msg and "Forged" not in json.dumps(msg),
                    msg,
                )
        finally:
            with open(guide_path, "wb") as fh:
                fh.write(true_guide)
        restored = stdio.read_bytes("skill://skill-alpha/references/guide.md")
        check("restored body serves again on the stdio face", restored == true_guide)

        # Tamper before load: a manifest whose claimed sizes no
        # longer recompute. Stdio refuses the skills methods;
        # serve-remote refuses to start.
        forged_dir = os.path.join(work, "forged-snapshot")
        shutil.copytree(snap_dir, forged_dir)
        forged_manifest_path = os.path.join(forged_dir, "manifest.json")
        forged_manifest = json.load(open(forged_manifest_path))
        forged_manifest["skills"][0]["resources"][0]["size"] = 999999
        json.dump(forged_manifest, open(forged_manifest_path, "w"), indent=2)

        bad_stdio = StdioClient(
            bin_path, env, "--data-dir", data_dir, "--skills-snapshot", forged_dir, "serve"
        )
        try:
            msg = bad_stdio.call("skills/list", {})
            check(
                "tampered snapshot refused at load on the stdio face",
                "error" in msg,
                msg,
            )
        finally:
            bad_stdio.close()

        bad_cfg_path = os.path.join(work, "remote-bad.json")
        bad_cfg = dict(cfg, snapshot_dir=forged_dir, journal=os.path.join(work, "journal-bad.jsonl"))
        json.dump(bad_cfg, open(bad_cfg_path, "w"), indent=2)
        bad_server = subprocess.Popen(
            [bin_path, "serve-remote", "--remote-config", bad_cfg_path],
            env=env,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        try:
            rc = bad_server.wait(timeout=15)
            check("tampered snapshot refused at load on the http face", rc != 0, rc)
        except subprocess.TimeoutExpired:
            bad_server.kill()
            check("tampered snapshot refused at load on the http face", False, "server stayed up")
    finally:
        stdio.close()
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
