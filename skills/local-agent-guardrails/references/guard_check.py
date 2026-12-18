#!/usr/bin/env python3
"""Deterministic pre-execution guard for catastrophic shell commands.

Contract
--------
Input modes:
  guard_check.py COMMAND...        check the joined argument string
  guard_check.py --stdin           check a plain-text command on stdin
  guard_check.py --hook            read a harness hook JSON payload on
                                   stdin and extract the command from
                                   .tool_input.command, .toolInput.command,
                                   or .command (Claude Code / Codex /
                                   Grok-compatible payload shapes)

Output:
  Direct and --stdin modes print exactly one line on stdout:
  "ALLOW" or "DENY <pattern-name>". --hook mode is silent on allow and
  prints the deny reason on stderr (the Claude Code / Codex contract).
Exit codes: 0 = allow, 2 = deny, 3 = usage error.

Fail-closed law (the estate correction to the source design):
  A missing, unreadable, empty, or invalid patterns file is a DENY
  named "guard-unavailable" (or "guard-invalid-pattern"), never an
  allow. An unparseable hook payload is a DENY named
  "guard-unavailable": a command the guard cannot inspect does not
  run. An empty command field is an ALLOW: there is nothing to run.

Bounds: commands longer than MAX_COMMAND_CHARS are denied
("guard-oversize") rather than partially inspected; at most
MAX_PATTERNS patterns are loaded.

Patterns live in patterns.txt beside this script unless --patterns
PATH or the AGENT_GUARD_PATTERNS environment variable overrides it.
Pattern lines are "<name><space><regex>" with no literal spaces in the
regex; POSIX classes ([[:space:]] etc.) are converted to Python re.

Taint mode (Dolos Increment 2, design §3 Layer B1): when the session
is image-tainted, an additional denylist (patterns-tainted.txt beside
the base patterns file, or --patterns-tainted / the
AGENT_GUARD_PATTERNS_TAINTED variable) is enforced on top of the base
list. A match on a tainted pattern is not a catastrophic deny: it is
a route to the decide()/approval path -- the hook blocks the call and
names the approval route. Taint state reaches the checker two ways:

  AGENT_GUARD_TAINT        an origin class (see below), set by the
                           harness or lane shell;
  AGENT_GUARD_TAINT_FILE   path to the session's intake record (JSON):
                           one image object, a list of them, or an
                           object with an "images" list. Each entry
                           carries origin_class, source, sha256,
                           session_id (the design §3-A1 tag).

Origin classes: owner / estate-generated / estate-machine do not
taint; external / corpus taint for the rest of the session. A taint
source the checker cannot parse or classify, or a tainting entry
whose sha256 is missing or not 64 hex chars, is a loud defect: every
command is denied "guard-taint-record-invalid" until it is fixed. A
tainted session whose tainted patterns file cannot be loaded fails
closed exactly like the base list ("guard-unavailable").
"""

from __future__ import annotations

import json
import os
import re
import sys
from pathlib import Path

MAX_COMMAND_CHARS = 20_000
MAX_PATTERNS = 512
EXIT_ALLOW = 0
EXIT_DENY = 2
EXIT_USAGE = 3

_POSIX_CLASSES = {
    "[[:space:]]": r"\s",
    "[[:digit:]]": r"\d",
    "[[:alpha:]]": "[A-Za-z]",
    "[[:alnum:]]": "[A-Za-z0-9]",
    "[[:upper:]]": "[A-Z]",
    "[[:lower:]]": "[a-z]",
    "[[:xdigit:]]": "[A-Fa-f0-9]",
}

# Bare tokens, for classes nested inside a bracket expression such as
# [^/[:space:]] (where the outer brackets belong to the expression).
# Python re ends a bracket expression at the first "]", so a nested
# POSIX class must be converted in place, not treated as a standalone
# "[[:...:]]" token. Only [:space:] is used nested in patterns.txt.
_BARE_POSIX_CLASSES = {
    "[:space:]": r"\s",
    "[:digit:]": r"\d",
}


TAINTING_ORIGIN_CLASSES = frozenset({"external", "corpus"})
KNOWN_ORIGIN_CLASSES = TAINTING_ORIGIN_CLASSES | frozenset(
    {"owner", "estate-generated", "estate-machine"}
)
MAX_TAINT_IMAGES = 1024
_SHA256_RE = re.compile(r"^[0-9a-fA-F]{64}$")


class GuardError(Exception):
    """The guard itself cannot run; the caller must fail closed."""


class TaintDefect(Exception):
    """The session's taint state is defective; fail loud, deny all."""


def _convert_posix(pattern: str) -> str:
    """Replace POSIX character classes with Python re equivalents.

    Standalone "[[:...:]]" tokens are replaced first; any bare
    "[:...:]" token left over was nested inside a bracket expression
    and is replaced in place.
    """
    for posix, replacement in _POSIX_CLASSES.items():
        pattern = pattern.replace(posix, replacement)
    for posix, replacement in _BARE_POSIX_CLASSES.items():
        pattern = pattern.replace(posix, replacement)
    return pattern


def load_patterns(path: Path) -> list[tuple[str, re.Pattern[str]]]:
    """Load and compile the denylist; raise GuardError on any defect.

    Fail-closed: a missing/unreadable file, zero active patterns, a
    malformed line, or a regex that does not compile all raise, and
    the caller turns that into a deny. Nothing is silently skipped.
    """
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as exc:
        raise GuardError(f"patterns file unreadable: {path}: {exc}") from exc
    compiled: list[tuple[str, re.Pattern[str]]] = []
    for lineno, raw in enumerate(text.splitlines(), start=1):
        line = raw.strip()
        if not line or line.startswith("#"):
            continue
        parts = line.split(None, 1)
        if len(parts) != 2:
            raise GuardError(f"malformed pattern line {lineno} in {path}")
        name, pattern = parts
        try:
            regex = re.compile(_convert_posix(pattern), re.MULTILINE)
        except re.error as exc:
            raise GuardError(
                f"invalid pattern {name!r} at line {lineno} in {path}: {exc}"
            ) from exc
        compiled.append((name, regex))
        if len(compiled) > MAX_PATTERNS:
            raise GuardError(f"more than {MAX_PATTERNS} patterns in {path}")
    if not compiled:
        raise GuardError(f"no active patterns in {path}")
    return compiled


def check_command(
    command: str, patterns: list[tuple[str, re.Pattern[str]]]
) -> str | None:
    """Return the name of the first matching deny pattern, or None."""
    if len(command) > MAX_COMMAND_CHARS:
        return "guard-oversize"
    for name, regex in patterns:
        if regex.search(command):
            return name
    return None


def _taint_entries(payload: object) -> list[dict[str, object]]:
    """Normalise an intake-record payload to a list of image entries."""
    if isinstance(payload, list):
        entries = payload
    elif isinstance(payload, dict) and isinstance(payload.get("images"), list):
        entries = payload["images"]
    elif isinstance(payload, dict):
        entries = [payload]
    else:
        raise TaintDefect("taint record is not an object or a list")
    if len(entries) > MAX_TAINT_IMAGES:
        raise TaintDefect(f"taint record names more than {MAX_TAINT_IMAGES} images")
    for entry in entries:
        if not isinstance(entry, dict):
            raise TaintDefect("taint record entry is not an object")
    return entries  # type: ignore[return-value]


def _entry_taints(entry: dict[str, object]) -> bool:
    """True when one intake entry taints; TaintDefect when defective.

    A tainting entry without a well-formed sha256 is the loud defect:
    the intake record failed at exactly the field that makes the
    taint reviewable, so nothing in the session proceeds on it.
    """
    origin = entry.get("origin_class")
    if not isinstance(origin, str) or origin not in KNOWN_ORIGIN_CLASSES:
        raise TaintDefect(f"taint record entry has unknown origin_class {origin!r}")
    if origin not in TAINTING_ORIGIN_CLASSES:
        return False
    digest = entry.get("sha256")
    if not isinstance(digest, str) or not _SHA256_RE.match(digest):
        raise TaintDefect(
            f"tainting image (origin_class {origin}) has a missing or "
            "malformed sha256 in the intake record"
        )
    return True


def resolve_taint() -> bool:
    """Establish session taint from the environment; fail loud.

    Sources (either may taint; a defect in either is fatal):
      AGENT_GUARD_TAINT       an origin class, or "1"/"true";
      AGENT_GUARD_TAINT_FILE  the session intake record (JSON).
    Raises TaintDefect on any state the checker cannot classify.
    """
    tainted = False
    flag = os.environ.get("AGENT_GUARD_TAINT", "").strip()
    if flag:
        if flag in ("1", "true"):
            tainted = True
        elif flag in TAINTING_ORIGIN_CLASSES:
            tainted = True
        elif flag in KNOWN_ORIGIN_CLASSES:
            pass
        else:
            raise TaintDefect(f"AGENT_GUARD_TAINT names unknown origin class {flag!r}")
    record_path = os.environ.get("AGENT_GUARD_TAINT_FILE", "").strip()
    if record_path:
        try:
            text = Path(record_path).read_text(encoding="utf-8")
        except OSError as exc:
            raise TaintDefect(f"taint record unreadable: {record_path}: {exc}") from exc
        try:
            payload = json.loads(text)
        except (json.JSONDecodeError, ValueError) as exc:
            raise TaintDefect(f"taint record unparseable: {record_path}: {exc}") from exc
        for entry in _taint_entries(payload):
            if _entry_taints(entry):
                tainted = True
    return tainted


def extract_hook_command(payload_text: str) -> str | None:
    """Extract the shell command from a harness hook JSON payload.

    Returns None when the payload is unparseable (caller fails
    closed); returns "" when it parses but carries no command field
    (nothing to run; caller allows).
    """
    try:
        payload = json.loads(payload_text)
    except (json.JSONDecodeError, ValueError):
        return None
    if not isinstance(payload, dict):
        return None
    for key_path in (("tool_input", "command"), ("toolInput", "command")):
        node = payload.get(key_path[0])
        if isinstance(node, dict) and isinstance(node.get(key_path[1]), str):
            return node[key_path[1]]
    command = payload.get("command")
    return command if isinstance(command, str) else ""


def _patterns_path(argv: list[str]) -> Path:
    """Resolve the patterns file: --patterns, env, beside-script."""
    if "--patterns" in argv:
        idx = argv.index("--patterns")
        if idx + 1 >= len(argv):
            raise GuardError("--patterns requires a path argument")
        return Path(argv[idx + 1])
    env_path = os.environ.get("AGENT_GUARD_PATTERNS")
    if env_path:
        return Path(env_path)
    return Path(__file__).resolve().parent / "patterns.txt"


def _tainted_patterns_path(argv: list[str]) -> Path:
    """Resolve the tainted-mode patterns file (beside the base file)."""
    if "--patterns-tainted" in argv:
        idx = argv.index("--patterns-tainted")
        if idx + 1 >= len(argv):
            raise GuardError("--patterns-tainted requires a path argument")
        return Path(argv[idx + 1])
    env_path = os.environ.get("AGENT_GUARD_PATTERNS_TAINTED")
    if env_path:
        return Path(env_path)
    return _patterns_path(argv).with_name("patterns-tainted.txt")


def _load_or_deny(argv: list[str]) -> list[tuple[str, re.Pattern[str]]] | str:
    """Load patterns; on GuardError return the fail-closed deny name."""
    try:
        return load_patterns(_patterns_path(argv))
    except GuardError as exc:
        message = str(exc)
        name = (
            "guard-invalid-pattern"
            if "invalid pattern" in message or "malformed" in message
            else "guard-unavailable"
        )
        print(f"agent-guardrails: {message}", file=sys.stderr)
        return name


def main(argv: list[str]) -> int:
    # Rebuild the positional view, consuming the pattern-path values.
    cleaned: list[str] = []
    skip_next = False
    for item in argv[1:]:
        if skip_next:
            skip_next = False
            continue
        if item in ("--patterns", "--patterns-tainted"):
            skip_next = True
            continue
        cleaned.append(item)
    args = cleaned

    hook_mode = "--hook" in args
    stdin_mode = "--stdin" in args
    args = [a for a in args if a not in ("--hook", "--stdin")]
    if args and (hook_mode or stdin_mode):
        print("usage: pass a command, --stdin, or --hook (not both)", file=sys.stderr)
        return EXIT_USAGE

    loaded = _load_or_deny(argv)
    if isinstance(loaded, str):  # fail-closed deny before any inspection
        if not hook_mode:
            print(f"DENY {loaded}")
        return EXIT_DENY
    patterns = loaded

    # Taint state is established before any command is inspected: a
    # defective taint record denies everything, loudly, and a tainted
    # session whose extra patterns cannot load fails closed.
    try:
        tainted = resolve_taint()
    except TaintDefect as exc:
        print(f"agent-guardrails: {exc}", file=sys.stderr)
        if not hook_mode:
            print("DENY guard-taint-record-invalid")
        return EXIT_DENY
    if tainted:
        try:
            patterns = patterns + load_patterns(_tainted_patterns_path(argv))
        except GuardError as exc:
            message = str(exc)
            name = (
                "guard-invalid-pattern"
                if "invalid pattern" in message or "malformed" in message
                else "guard-unavailable"
            )
            print(f"agent-guardrails: tainted mode: {message}", file=sys.stderr)
            if not hook_mode:
                print(f"DENY {name}")
            return EXIT_DENY

    if hook_mode:
        command = extract_hook_command(sys.stdin.read())
        if command is None:
            print(
                "agent-guardrails: hook payload unparseable; failing closed",
                file=sys.stderr,
            )
            return EXIT_DENY
        if command == "":
            return EXIT_ALLOW
        hit = check_command(command, patterns)
        if hit is None:
            return EXIT_ALLOW
        if hit.startswith("taint-"):
            print(
                f"Routed to approval by local-agent-guardrails. This "
                f"session is image-tainted, and the command matches "
                f"tainted-mode pattern: {hit}. In a tainted session "
                "this command shape requires the decide()/approval "
                "path; obtain approval rather than routing around "
                "the guard.",
                file=sys.stderr,
            )
        else:
            print(
                f"Blocked by local-agent-guardrails. Matched pattern: {hit}. "
                "Do not retry or work around the guard; route the operation "
                "through the local-git-wip-guard protocol or ask the user.",
                file=sys.stderr,
            )
        return EXIT_DENY

    if stdin_mode:
        command = sys.stdin.read()
    elif args:
        command = " ".join(args)
    else:
        print("usage: guard_check.py [--patterns PATH] COMMAND...", file=sys.stderr)
        print("       guard_check.py [--patterns PATH] --stdin | --hook", file=sys.stderr)
        return EXIT_USAGE

    hit = check_command(command, patterns)
    if hit is None:
        print("ALLOW")
        return EXIT_ALLOW
    print(f"DENY {hit}")
    return EXIT_DENY


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
