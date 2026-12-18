#!/usr/bin/env python3
"""Reduce a full clippy dump to a compact per-lint tracker.

Usage: clippy_tracker.py CLIPPY_FULL_DUMP.txt CLIPPY_TRACKER.md

Clippy diagnostics are blocks: a `warning: <message>` (or `error:`) line,
then a span line `  --> path:line:col`, then `= note:` lines that carry the
lint name (`#[warn(clippy::...)]`). This parser buffers one block at a time
and groups by the lint found anywhere inside it. Output stays small enough
to keep in an agent's context: counts per lint, one checkbox per site, one
representative message per group as an HTML comment.
"""
import re
import sys
from collections import OrderedDict

SPAN = re.compile(r"^\s*-->\s+(\S+?):(\d+):(\d+)\s*$")
LINT = re.compile(r"clippy::([a-z0-9_]+)")
HEAD = re.compile(r"^(?:warning|error)(?:\[.*?\])?:\s+(.*)$")


def main() -> int:
    if len(sys.argv) != 3:
        print(__doc__)
        return 2
    src, dst = sys.argv[1], sys.argv[2]
    groups: "OrderedDict[str, dict]" = OrderedDict()

    block = None  # {"msg": str, "lint": str|None, "site": str|None}

    def flush() -> None:
        nonlocal block
        if block and block["site"]:
            lint = block["lint"] or "uncategorized"
            g = groups.setdefault(lint, {"count": 0, "sites": [], "msg": block["msg"]})
            g["count"] += 1
            if block["site"] not in g["sites"]:
                g["sites"].append(block["site"])
        block = None

    with open(src, encoding="utf-8", errors="replace") as fh:
        for raw in fh:
            line = raw.rstrip("\n")
            head = HEAD.match(line)
            if head:
                flush()
                block = {"msg": head.group(1).strip(), "lint": None, "site": None}
                lm = LINT.search(line)
                if lm:
                    block["lint"] = lm.group(1)
                continue
            if block is None:
                continue
            if block["lint"] is None:
                lm = LINT.search(line)
                if lm:
                    block["lint"] = lm.group(1)
            if block["site"] is None:
                s = SPAN.match(line)
                if s:
                    block["site"] = f"{s.group(1)}:{s.group(2)}:{s.group(3)}"
    flush()

    total = sum(g["count"] for g in groups.values())
    out = [
        "# Clippy tracker",
        "",
        f"STATUS: generated from {src} — {total} sites in {len(groups)} lints.",
        "Update this file in the same batch as the code edits it describes.",
        "",
        "### Fixed in code",
        "",
        "### Bucketed to Cargo.toml",
        "",
    ]
    for lint in sorted(groups, key=lambda k: -groups[k]["count"]):
        g = groups[lint]
        out.append(f"## {lint} ({g['count']})")
        out.append(f"<!-- representative: {g['msg']} -->")
        for site in g["sites"]:
            out.append(f"- [ ] {site}")
        out.append("")
    with open(dst, "w", encoding="utf-8") as fh:
        fh.write("\n".join(out))
    print(f"{dst}: {total} sites in {len(groups)} lints")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
