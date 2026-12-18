# RDAP notes — verdict semantics, coverage, etiquette

Companion to `scripts/check_domains.py`. The script is the contract;
this file records why the verdicts mean what they mean.

## What RDAP is

RDAP (RFC 7480–7484) is the registries' structured successor to
WHOIS port 43. The IANA bootstrap file
(`https://data.iana.org/rdap/dns.json`) maps each TLD to the RDAP base
URLs of the registry that operates it. A `GET <base>/domain/<name>`
returns 200 with the registration record, or 404 when the registry
has no record for the name. No key, account, or login is involved.

## The verdict semantics (the honesty core)

- A 404 is a statement about the registry's database, not about a
  shopping cart. Names can be absent from the registry yet
  unregistrable: registry-reserved names, names restricted by
  registration policy, premium names held for priced sale, and names
  blocked by a registrar's own rules. Hence the verdict name
  `AVAILABLE_PER_REGISTRY`, never "available".
- Some registries put the reason in the 404 body (an RDAP error
  object whose `description` names a reservation or restriction);
  the checker reads it and reports `UNAVAILABLE`. Detection covers
  common reservation wording, not every phrasing a registry might
  use — an `AVAILABLE_PER_REGISTRY` verdict can still hide a
  reservation the registry didn't state in matching words.
- Verisign (.com/.net) answers an empty 404 body for unregistered
  names; empty 404 → `AVAILABLE_PER_REGISTRY`.
- DNS is never consulted: a name with no DNS records may still be
  registered, and a resolving name is registered by definition of
  the question being asked of the registry instead.
- A registration check says nothing about trademark, existing
  companies using the name, or social-handle availability.

## Coverage honesty

RDAP is deployed for many TLDs but not all: some registries still
run WHOIS only, and IANA lists no RDAP service for their TLDs. For
those the verdict is `UNKNOWN` with the reason named — a coverage
fact about RDAP, not evidence about the domain. Country-code TLDs
are the most common gap. Measured examples (IANA bootstrap as of
2026-11-10, 1,203 TLDs listed): `.io`, `.gg`, and `.de` have **no**
IANA-listed RDAP service, while `.com`, `.dev`, `.ai`, and `.cloud`
do. Multi-label public suffixes (`.co.uk`, `.com.au`) are out of
the checker's scope by design: the input must be exactly two labels.

## Transport realities (measured 2026-11-10)

Two behaviours of real registry/proxy paths shaped the checker:

- Connections to registry endpoints can drop without a response, or
  mid-body. The GET is idempotent, so the checker retries a bounded
  number of attempts (3, paced) before believing a failure; the last
  attempt's outcome stands and is reported as-is.
- An empty 404 can arrive over a chunked stream that the network
  path closes before the terminating chunk, which strict HTTP
  parsers report as an incomplete body. The distinguishing fact is
  *zero bytes received*: a reservation document that was cut off
  leaves partial bytes (→ `UNKNOWN`, incomplete body), while zero
  bytes on a 404 means the registry sent no document at all — the
  empty-404 pattern — and the verdict is `AVAILABLE_PER_REGISTRY`
  with the early close noted in the detail.

## Rate limits and pacing

Registry RDAP endpoints are public infrastructure with real rate
limits (HTTP 429, sometimes 503 with `Retry-After`). The estate
checker therefore queries sequentially, paces itself (1.0 s default
between queries), caps a run at 50 domains, and **stops** on a 429,
marking the rest `RATE_LIMITED` — it never retries in a tight loop
and never raises concurrency. A stopped run is re-run after minutes,
not seconds.

## Point-in-time discipline

Registrations change hands and expire daily. Every result set the
checker emits carries a `checked_at` timestamp; relay it with the
verdicts. Never restate a past `AVAILABLE_PER_REGISTRY` as a current
fact without re-checking.

## Sources

- IANA RDAP bootstrap: https://data.iana.org/rdap/dns.json
- RFC 7480 (RDAP HTTP usage), RFC 7482/7483 (query/response formats)
- rdap.org notes on status and rate-limit distinctions:
  https://about.rdap.org/
- Adapted from davidondrej/skills `domain-checker` (evaluation:
  `~/workspace/davidondrej-eval-20261110/REPORT.md`); the source's
  404/reservation reading and NOT_FOUND ≠ available stance are kept,
  its parallel querying and unpaced retries are not.
