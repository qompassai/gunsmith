---
name: local-rust-outbound-http
description: >-
  Write a Rust client that calls someone else's HTTP server with a limit on
  everything: total time, body size, attempts, redirects and retry waits,
  and errors that never leak the address. Ships a small tested crate to
  copy. Use when Rust code fetches a URL or calls a web API, or when a
  service hangs on a slow upstream. Not for writing the server (local-axum,
  local-actix, local-rocket), for Claude API calls, which use the official
  SDK, or for downloading large files.
license: Apache-2.0
metadata:
  author: Qompass AI
  category: security-crypto
  content_label: sfw
---

# Bounded Outbound HTTP in Rust

A server you call can be slow, huge, broken or hostile. Without limits, its bad
day becomes your outage. Every wait, size and retry needs a number.

## Copy the crate

`templates/bounded-client/` is a working crate with `reqwest` 0.12.28, TLS by
rustls, and no async runtime of your own.

```
cargo test --locked        # 11 tests against a local server that misbehaves
```

```rust
let fetcher = Fetcher::new(Limits {
    deadline: Duration::from_secs(10),
    attempts: 3,
    body_bytes: 1 << 20,
    backoff: Duration::from_millis(200),
})?;
let body = fetcher.get("https://example.invalid/feed.json")?;
```

## The seven decisions

| Limit | What the crate does | Why |
|---|---|---|
| Time | One deadline covers all attempts and waits | A timeout per attempt multiplies by the retries |
| Size | Counts bytes as they arrive | `Content-Length` is only a claim |
| Attempts | At most `attempts`, and only for connection faults, 429, 502, 503, 504 | A 401 or 404 will not improve |
| Waiting | Doubles each time; obeys `Retry-After` only inside the deadline | A server may ask for a day |
| Redirects | Refused, and reported as their status | A redirect can point at your own network |
| Proxy | System proxy variables are ignored | The environment should not reroute a request |
| Errors | Fixed words, never the URL | A query string often holds a token |

## Adapt it

- **Only GET is retried here.** Retry a POST only if the server accepts an
  idempotency key, and send the same key each time.
- **A URL from a user** needs an allow-list of hosts. Refusing redirects is
  not enough, because the first address can already be internal.
- **Many clients at once** should not retry in step. Add a random part to the
  wait.
- **Secrets** go in a header marked sensitive, read from the environment at
  start, never in the URL.
- **Async code** uses the same seven limits with `reqwest::Client`. Do not call
  the blocking client inside an async runtime; it panics.

Never switch off certificate checks to make something work.

## Validation note

The 11 tests start a real local server and cover 3 good paths and 8 bad
ones: one byte over the limit, a redirect, a refusal, endless 503s, a
day-long `Retry-After`, a silent server, a token in the address, and
limits of zero. The crate passes Clippy with warnings denied and the
manifest checker.

## Provenance

Clean-room adaptation, written 2026-12-17 for Pax's instruction set 7. The
HTTP client chapter of one collection was read for topics, and the
estate's Rust guide set the rules. No source text, code or file was
copied, and no source code was run.

- https://github.com/full-stack-skills/rust-skills (Apache-2.0, copyright
  the full-stack-skills authors, read at commit 43fa82d)

Each source skill was audited first with the skill-content audit: CLEAN,
every file used was read. Lane record: `references/CENSUS.md`. Where the
estate's rules differ from the sources, the estate's rules win:

- Redirects are refused and the deadline covers the whole call. The source
  sets a timeout per request and follows redirects.
- The body is counted while it is read. The source trusts the library to
  buffer it.
- The dependency is pinned exactly, with default features off.
