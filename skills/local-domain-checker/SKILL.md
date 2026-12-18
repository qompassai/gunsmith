---
name: local-domain-checker
description: "Check whether domain names are registered, in batches, using keyless public RDAP registry lookups (stdlib-only Python, no accounts, no API keys). Use when the user asks if a domain is taken or available, wants candidate names checked for a project (for example an NTRanch domain for the Ghost mail lane), or needs a registration snapshot before going to a registrar. Verdicts keep no-record separate from available — a registry with no record is reported as available-per-registry, never as confirmed purchasable."
metadata:
  content_label: sfw
---

# Domain Checker

## Purpose

One job: answer "is this domain registered?" from the registries' own
RDAP records — keyless, stdlib-only, no registrar shopping carts — and
report the answer honestly. The honesty rule is the skill: **no record
≠ available.** A registry 404 means the registry has no record; it does
not prove the name can be bought (reservations, registry policy, and
premium pricing can still block it). Unknown stays unknown.

Adapted 2026-11-10 (D-1158) from davidondrej's `domain-checker`, with
estate hardening: sequential polite pacing instead of parallel queries,
a named rate-limited verdict that stops the run, bounded batch and
response sizes, a run deadline, and a date-stamp on every result set.
Source script read in full before adaptation; see
[references/RDAP-NOTES.md](references/RDAP-NOTES.md) for the verdict
semantics and coverage limits.

## Workflow

1. **Expand candidates first.** The checker takes complete domains
   only — one name directly under one TLD (`ntranch.com`), never bare
   brand names, URLs, or multi-label suffixes (`example.co.uk` is out
   of scope and returns INVALID). Expand each name × TLD combination
   yourself before invoking.
2. **Run the bundled checker**, resolved relative to this SKILL.md:

   ```sh
   python3 <skill-dir>/scripts/check_domains.py example.com ntranch.com --json
   ```

   Defaults: at most 50 domains per run, 15 s per request, 1.0 s
   pacing between registry queries, 600 s run deadline. Batches over
   the cap fail fast with a named error — split them, do not raise the
   cap mid-task.
3. **Report as a point-in-time snapshot.** Quote the `checked_at`
   stamp and the exact domains with their exact verdicts. Availability
   changes; a verdict is an observation at that time, never a standing
   fact (estate tense discipline, D-1024).
4. **Hand off to a registrar for anything conclusive.** Purchase
   availability, premium pricing, and trademark clearance are not
   established here. This skill never buys, registers, or creates
   registrar accounts.

## Output Contract

Every run yields one verdict per input, in input order, each exactly
one of:

- `REGISTERED` — the registry returned a matching registration record.
- `AVAILABLE_PER_REGISTRY` — the registry reports no record. **Not
  confirmed available:** reservations, registration rules, or premium
  pricing may still prevent purchase.
- `UNAVAILABLE` — the registry explicitly reports a reservation or a
  registration restriction in its 404 body.
- `RATE_LIMITED` — the registry answered HTTP 429; the run stopped
  rather than hammering, and any unqueried domains carry this verdict
  with a "not queried" detail.
- `UNKNOWN` — no RDAP endpoint for the TLD, a malformed response, a
  transport failure, an unexpected HTTP status, or the run deadline.
  The detail names which. **Never** report UNKNOWN as available.
- `INVALID` — the input is not a bare two-label domain in scope (URL,
  bad characters, broken IDN/punycode, wrong label count). The detail
  names the defect.

Exit codes: 0 = run completed; 1 = IANA bootstrap failed, no checks
completed; 2 = invalid invocation (including a batch over the cap);
3 = run stopped early on a rate limit (results still printed).

## Operating Rules

1. **Never collapse a verdict.** If a report needs a binary answer,
   only REGISTERED vs AVAILABLE_PER_REGISTRY may be contrasted, and
   AVAILABLE_PER_REGISTRY keeps its caveat attached, verbatim in
   substance: no record at the registry, purchase unconfirmed.
2. **Respect RDAP rate limits.** Sequential queries with pacing are
   the design, not a performance bug. On 429 the checker stops; a
   human re-run waits minutes, not seconds, and never raises
   concurrency to compensate.
3. **TLD coverage is partial and is stated, not smoothed over.** RDAP
   exists for many TLDs, not all. A TLD with no IANA-listed RDAP
   service yields UNKNOWN with the reason named — that is a coverage
   fact about RDAP, not a signal about the domain.
4. **IDN input is normalized, not improvised.** Unicode names are
   IDNA-encoded by the checker (stdlib `idna` codec); names that fail
   encoding are INVALID with the reason named. Never hand-write
   punycode.
5. **No side effects.** The checker only reads public registry data.
   It creates no accounts, sends no email, and stores nothing; the
   only outputs are the printed verdicts.
6. **Date-stamp every reported snapshot** (the checker emits
   `checked_at`; include it when relaying results).

## Available connectors

Use `muse.connector_search` to find the current connector docs before following
recovered instructions.
