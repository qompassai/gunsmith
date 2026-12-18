#!/usr/bin/env python3
"""Batch domain-registration checker over public RDAP (Python stdlib only).

Contract:
- Input: 1..MAX_BATCH bare domains, each exactly two labels
  (``name.tld``). Unicode names are IDNA-encoded; anything else that is
  not a bare two-label domain is INVALID with the defect named.
- Output: one verdict per input, in input order. Verdicts are never
  collapsed: REGISTERED, AVAILABLE_PER_REGISTRY (registry has no
  record -- NOT a purchase guarantee), UNAVAILABLE (registry states a
  reservation/restriction), RATE_LIMITED, UNKNOWN (reason named),
  INVALID (defect named).
- Work is bounded: per-request timeout, per-response byte cap, batch
  cap, pacing delay between registry queries, and a whole-run
  deadline. Queries are sequential on purpose: RDAP endpoints are
  rate-limited, and on HTTP 429 the run stops instead of hammering.
- Side effects: none. Reads the IANA RDAP bootstrap once, then queries
  registry RDAP endpoints. Creates no accounts, writes no files.
- Exit codes: 0 completed; 1 IANA bootstrap failed (no checks ran);
  2 invalid invocation; 3 stopped early on a rate limit.
"""

from __future__ import annotations

import argparse
import http.client
import json
import re
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from dataclasses import dataclass
from datetime import datetime
from enum import Enum

IANA_BOOTSTRAP_URL = "https://data.iana.org/rdap/dns.json"
MAX_BATCH = 50
REQUEST_TIMEOUT_S = 15.0
MAX_RESPONSE_BYTES = 1_048_576
DEFAULT_DELAY_S = 1.0
MAX_DELAY_S = 60.0
RETRY_PAUSE_S = 1.0
MAX_ATTEMPTS = 3
RUN_DEADLINE_S = 600.0
USER_AGENT = "local-domain-checker/1.0 (keyless RDAP availability checker)"
LABEL_CHARS = frozenset("abcdefghijklmnopqrstuvwxyz0123456789-")
RESERVATION_RE = re.compile(
    r"not available for registration|reserved for|reserved name"
    r"|registration is restricted|policy prohibits",
    re.IGNORECASE,
)


class Status(str, Enum):
    """The complete verdict set; no other status string may be emitted."""

    REGISTERED = "REGISTERED"
    AVAILABLE_PER_REGISTRY = "AVAILABLE_PER_REGISTRY"
    UNAVAILABLE = "UNAVAILABLE"
    RATE_LIMITED = "RATE_LIMITED"
    UNKNOWN = "UNKNOWN"
    INVALID = "INVALID"


@dataclass(frozen=True)
class CheckResult:
    domain: str
    status: Status
    detail: str


class BootstrapError(Exception):
    """The IANA RDAP bootstrap could not be loaded or parsed."""


class TransportError(Exception):
    """No HTTP response arrived (DNS, TLS, timeout, connection reset)."""


def read_body(stream: http.client.HTTPResponse) -> tuple[bytes, bool]:
    """Read a response body up to the byte bound; return (body, complete).

    A connection that closes mid-body (chunked or content-length)
    raises IncompleteRead or another HTTPException inside ``read``;
    that is reported as complete=False with whatever partial bytes
    arrived, because a truncated 404 body cannot prove an empty one.
    """
    try:
        return stream.read(MAX_RESPONSE_BYTES + 1), True
    except http.client.IncompleteRead as exc:
        return exc.partial, False
    except (http.client.HTTPException, OSError):
        return b"", False


def fetch_once(url: str) -> tuple[int, bytes, bool]:
    """One GET attempt; see fetch() for the contract."""
    request = urllib.request.Request(
        url,
        headers={
            "Accept": "application/rdap+json, application/json",
            "User-Agent": USER_AGENT,
        },
    )
    try:
        with urllib.request.urlopen(request, timeout=REQUEST_TIMEOUT_S) as response:
            body, complete = read_body(response)
            return response.status, body, complete
    except urllib.error.HTTPError as exc:  # subclass of URLError: keep first
        body, complete = read_body(exc)
        return exc.code, body, complete
    except (urllib.error.URLError, TimeoutError, OSError) as exc:
        raise TransportError(str(exc)) from exc


def fetch(url: str) -> tuple[int, bytes, bool]:
    """GET ``url``; return (HTTP status, body, body_complete).

    Raises TransportError when no attempt produced an HTTP response.
    HTTP error statuses are returned, not raised: RDAP semantics live
    in them (a 404 body can carry a reservation notice). The GET is
    idempotent, so attempts are bounded-retried (MAX_ATTEMPTS total,
    RETRY_PAUSE_S apart) when the transport drops the connection or
    the body arrives incomplete: some registry/proxy paths close
    connections abruptly, and a clean read is stronger evidence than
    a truncated one. The final attempt's outcome stands.
    """
    last_error: TransportError | None = None
    for attempt in range(MAX_ATTEMPTS):
        if attempt > 0:
            time.sleep(RETRY_PAUSE_S)
        try:
            code, body, complete = fetch_once(url)
        except TransportError as exc:
            last_error = exc
            continue
        if complete or attempt == MAX_ATTEMPTS - 1:
            return code, body, complete
    assert last_error is not None  # loop only falls through via TransportError
    raise last_error


def parse_json_body(body: bytes) -> dict:
    """Decode a bounded UTF-8 JSON object body; raise ValueError if not."""
    if len(body) > MAX_RESPONSE_BYTES:
        raise ValueError(f"response exceeds {MAX_RESPONSE_BYTES} bytes")
    parsed = json.loads(body.decode("utf-8"))
    if not isinstance(parsed, dict):
        raise ValueError("JSON body is not an object")
    return parsed


def load_services() -> dict[str, list[str]]:
    """Fetch the IANA bootstrap; return {tld: [RDAP base URLs]}.

    Raises BootstrapError on any failure: without the endpoint map no
    check can run, and guessing endpoints would fabricate verdicts.
    """
    try:
        code, body, complete = fetch(IANA_BOOTSTRAP_URL)
    except TransportError as exc:
        raise BootstrapError(f"IANA bootstrap unreachable: {exc}") from exc
    if code != 200:
        raise BootstrapError(f"IANA bootstrap returned HTTP {code}")
    if not complete:
        raise BootstrapError("IANA bootstrap body arrived incomplete")
    try:
        bootstrap = parse_json_body(body)
        return {tld: urls for tlds, urls in bootstrap["services"] for tld in tlds}
    except (ValueError, KeyError, TypeError) as exc:
        raise BootstrapError(f"IANA bootstrap malformed: {exc}") from exc


def normalize_domain(raw: str) -> tuple[str, str] | tuple[None, str]:
    """Return (ascii_domain, "") or (None, invalid_reason) for ``raw``.

    Accepts bare domains only: Unicode is IDNA-encoded, a single
    trailing dot is stripped, case is folded. URLs, paths, and names
    that are not exactly two labels are rejected with the defect named.
    """
    name = raw.strip().rstrip(".")
    if not name:
        return None, "empty input"
    if "://" in name or "/" in name or "@" in name or ":" in name:
        return None, "input looks like a URL, not a bare domain"
    try:
        ascii_name = name.encode("idna").decode("ascii").lower()
    except (UnicodeError, ValueError) as exc:
        return None, f"not encodable as IDNA/punycode: {exc}"
    labels = ascii_name.split(".")
    if len(labels) != 2:
        return None, (
            f"only domains directly under a TLD are in scope (got {len(labels)} labels)"
        )
    for label in labels:
        if not 1 <= len(label) <= 63:
            return None, f"label {label!r} is not 1..63 characters"
        if label.startswith("-") or label.endswith("-"):
            return None, f"label {label!r} starts or ends with a hyphen"
        if any(char not in LABEL_CHARS for char in label):
            return None, f"label {label!r} has characters outside a-z, 0-9, hyphen"
    tld = labels[-1]
    if not (tld.isalpha() and len(tld) >= 2 or tld.startswith("xn--")):
        return None, f"TLD label {tld!r} is not an alphabetic or punycode TLD"
    return ascii_name, ""


def interpret_response(domain: str, url: str, code: int, body: bytes) -> CheckResult:
    """Map one registry response to a verdict; never guesses availability."""
    if code == 429:
        return CheckResult(domain, Status.RATE_LIMITED, "registry returned HTTP 429")
    if code == 200:
        try:
            result = parse_json_body(body)
        except ValueError as exc:
            return CheckResult(domain, Status.UNKNOWN, f"malformed RDAP response: {exc}")
        if result.get("errorCode") is not None:
            return interpret_error_body(domain, url, result)
        if result.get("objectClassName") == "domain" and (
            result.get("ldhName", "").lower() == domain
        ):
            return CheckResult(domain, Status.REGISTERED, url)
        return CheckResult(domain, Status.UNKNOWN, "unexpected registry response")
    if code == 404:
        if not body.strip():
            # Verisign-style empty 404: the registry has no record.
            return CheckResult(domain, Status.AVAILABLE_PER_REGISTRY, url)
        try:
            result = parse_json_body(body)
        except ValueError:
            return CheckResult(domain, Status.UNKNOWN, "non-RDAP 404 response")
        return interpret_error_body(domain, url, result)
    return CheckResult(domain, Status.UNKNOWN, f"HTTP {code}")


def interpret_error_body(domain: str, url: str, result: dict) -> CheckResult:
    """Read an RDAP error object: reservation wording means UNAVAILABLE."""
    if result.get("errorCode") == 404:
        description = " ".join(str(part) for part in result.get("description", []))
        if RESERVATION_RE.search(description):
            return CheckResult(domain, Status.UNAVAILABLE, description or url)
        return CheckResult(domain, Status.AVAILABLE_PER_REGISTRY, url)
    return CheckResult(
        domain, Status.UNKNOWN, f"registry errorCode {result.get('errorCode')}"
    )


def check_one(domain: str, services: dict[str, list[str]]) -> CheckResult:
    """Query the registry RDAP endpoint for one normalized domain."""
    tld = domain.rsplit(".", 1)[-1]
    endpoints = services.get(tld)
    if not endpoints:
        return CheckResult(
            domain, Status.UNKNOWN, f"no IANA RDAP service for TLD .{tld}"
        )
    url = endpoints[0].rstrip("/") + "/domain/" + urllib.parse.quote(domain)
    try:
        code, body, complete = fetch(url)
    except TransportError as exc:
        return CheckResult(domain, Status.UNKNOWN, f"transport error: {exc}")
    if not complete:
        if code == 404 and body == b"":
            # Zero bytes ever arrived on a 404: the registry sent no
            # error document, only its network path closed the empty
            # chunked body early. That is the empty-404 pattern; a
            # truncated *document* would leave partial bytes behind.
            return CheckResult(
                domain,
                Status.AVAILABLE_PER_REGISTRY,
                url + " (empty 404; body stream closed early, zero bytes received)",
            )
        return CheckResult(
            domain,
            Status.UNKNOWN,
            f"HTTP {code} body arrived incomplete (connection closed mid-response)",
        )
    return interpret_response(domain, url, code, body)


def run_checks(domains: list[str], *, delay_s: float) -> tuple[list[CheckResult], bool]:
    """Normalize all inputs, then query sequentially with pacing.

    Returns (results in input order, stopped_on_rate_limit). Invalid
    inputs resolve locally; a 429 or the run deadline stops further
    queries and the remaining domains are reported, never dropped.
    """
    services = load_services()
    results: list[CheckResult | None] = [None] * len(domains)
    pending: list[tuple[int, str]] = []
    for index, raw in enumerate(domains):
        domain, reason = normalize_domain(raw)
        if domain is None:
            results[index] = CheckResult(raw.strip(), Status.INVALID, reason)
        else:
            pending.append((index, domain))
    deadline = time.monotonic() + RUN_DEADLINE_S
    stop_detail = ""
    for position, (index, domain) in enumerate(pending):
        if stop_detail:
            status = (
                Status.RATE_LIMITED if stop_detail.startswith("rate") else Status.UNKNOWN
            )
            results[index] = CheckResult(domain, status, f"not queried: {stop_detail}")
            continue
        if position > 0:
            time.sleep(delay_s)
        if time.monotonic() > deadline:
            stop_detail = f"run deadline of {RUN_DEADLINE_S:.0f}s exceeded"
            results[index] = CheckResult(domain, Status.UNKNOWN, stop_detail)
            continue
        result = check_one(domain, services)
        results[index] = result
        if result.status is Status.RATE_LIMITED:
            stop_detail = "rate limited by the registry (HTTP 429)"
    completed = [result for result in results if result is not None]
    assert len(completed) == len(domains)  # every input resolved exactly once
    return completed, bool(stop_detail.startswith("rate"))


def parse_args(argv: list[str]) -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("domains", nargs="+", help="bare domains, e.g. example.com")
    parser.add_argument("--json", action="store_true", help="emit the JSON result set")
    parser.add_argument(
        "--delay",
        type=float,
        default=DEFAULT_DELAY_S,
        help=f"pacing between registry queries in seconds (0..{MAX_DELAY_S:.0f})",
    )
    args = parser.parse_args(argv)
    if len(args.domains) > MAX_BATCH:
        parser.error(f"batch of {len(args.domains)} exceeds the cap of {MAX_BATCH}")
    if not 0.0 <= args.delay <= MAX_DELAY_S:
        parser.error(f"--delay must be within 0..{MAX_DELAY_S:.0f} seconds")
    return args


def main(argv: list[str]) -> int:
    args = parse_args(argv)
    checked_at = datetime.now().astimezone().isoformat(timespec="seconds")
    try:
        results, rate_stopped = run_checks(args.domains, delay_s=args.delay)
    except BootstrapError as exc:
        print(f"error: {exc}; no checks completed", file=sys.stderr)
        return 1
    if args.json:
        payload = {
            "checked_at": checked_at,
            "results": [
                {"domain": r.domain, "status": r.status.value, "detail": r.detail}
                for r in results
            ],
        }
        print(json.dumps(payload, indent=2))
    else:
        print(f"Checked at {checked_at}")
        for r in results:
            line = f"{r.domain:30} {r.status.value}"
            if r.status in {Status.UNKNOWN, Status.INVALID, Status.UNAVAILABLE}:
                line += f" ({r.detail})"
            print(line)
        print(
            "\nAVAILABLE_PER_REGISTRY = the registry has no record; purchase"
            " availability and premium price are unverified."
        )
    return 3 if rate_stopped else 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
