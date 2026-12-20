# Gunsmith remote serving (bearer mode)

Remote-consumers determination §5, step 1: the skill
catalogue served over the network to enrolled off-box
consumers — today the aarch64 machine and off-box harnesses.
OpenShell sandboxes are a later step with a different
mechanism (the porta fold); this document is the bearer mode
only.

## The shape

- `gunsmith serve-remote --remote-config <file>` serves
  SEP-2640 `skills/list` + `skills/get` and the skill
  namespace's `resources/list` + `resources/read` over
  Streamable HTTP (modern era only, 2026-07-28) with TLS,
  at `https://<bind>/mcp`. Nothing else is served: no tools
  capability is advertised and `tools/list` answers empty.
  The registry surface stays local, forever.
- Serving reads a **digest-checked snapshot**, never the
  live skill tree. Build one with
  `gunsmith remote snapshot [--out DIR]` (default
  `<data-dir>/snapshots`); the build report names the
  `snapshot_id`, the counts, and every skill the label gate
  withheld.
- **Label gate:** a skill whose Bloch content label —
  top-level `content_label` or nested under `metadata:` — is
  anything but `sfw` or absent is withheld from the snapshot
  and named in the build report. NSFW-labelled bodies are
  never in gunsmith's served set under any profile.
- The server refuses to start when the snapshot fails
  verification or the journal chain is broken. Fail-closed
  is the only start state.

## The pinning contract (V5)

The manifest's per-file SHA-256 digests travel from the same
server as the bodies, so they prove integrity against the
manifest — not authenticity of the manifest. The contract
that closes the gap is two-sided:

1. At enrolment, the operator records the `snapshot_id` from
   the snapshot build report and gives it to the consumer
   **out of band** (it is the pin).
2. The consumer fetches `skills/list`, recomputes the
   snapshot digest from the served entries (SHA-256 over
   canonical `<uri> <digest> <size>` lines, skills and files
   in URI order), and refuses the catalogue unless it equals
   the pin.
3. Each body the consumer fetches is verified against its
   manifest digest before use.

A consumer that checks only step 3 has an incomplete
verification: a substituted server can serve a fully
self-consistent forged manifest. `tests/remote_consumer.py`
is the reference consumer; its refusal against a
tampered-manifest fixture is part of the build's gate.

## Enrolment

Enrolment is an operator CLI act against the config file —
there is no dynamic registration, and the build that ships
this mode performs no live enrolment.

```
gunsmith remote enrol   --remote-config F --id jetson-1 [--skills a,b,c]
gunsmith remote revoke  --remote-config F --id jetson-1
gunsmith remote clients --remote-config F
```

`enrol` mints a 32-byte token, prints it **once** (in the
command's JSON), and stores only its SHA-256 in the config.
Re-enrolling an id replaces its credential. `--skills`
scopes the client to exactly those skill names; without it
the client sees the whole snapshot. `clients` lists ids and
digest prefixes — enough to identify a credential, never to
use one.

## Config (`gunsmith-remote/1`)

```json
{
  "format": "gunsmith-remote/1",
  "bind": "127.0.0.1:8917",
  "tls_cert": "/path/server.crt",
  "tls_key": "/path/server.key",
  "snapshot_dir": "/path/snapshots/<snapshot-id>",
  "journal": "/path/journal.jsonl",
  "limits": {
    "max_requests_per_minute": 600,
    "max_concurrent_per_client": 4,
    "max_concurrent": 8,
    "request_timeout_secs": 30
  },
  "clients": [
    {"id": "jetson-1", "token_sha256": "<64 hex>", "skills": null}
  ]
}
```

`snapshot_dir` names one snapshot directory (the
content-addressed dir the build produced), not the snapshots
root. TLS is mandatory: the server will not start without a
readable cert and key. All consumers reach primo over the
estate's private fabric; internet-facing serving is a
separate ruling and is not this mode.

## Bounds and the journal

Authentication precedes every method: an unauthenticated
request is refused at the transport (401) and never reaches
`skills/list`. Per-client request windows, per-client and
global concurrency caps, a request timeout, and the
transport's 4 MiB body bound wrap every call.

Every refusal and every serving call is appended to the
journal: hash-chained JSONL with server-assigned identity
(the authenticated client id, or `unauthenticated`), method,
URI, snapshot id, byte count, and outcome class. No
credential material and no bodies are ever journalled. A
journal whose chain fails verification refuses the server's
start; verify one any time by opening it — the chain check
runs on open.

## What stays local-only

The stdio face (unchanged by this build; it still serves
from the live tree — the determination's one-serving-path
direction is recorded as a divergence in the build record),
the full registry tool surface, and the live skill tree as a
serving source.
