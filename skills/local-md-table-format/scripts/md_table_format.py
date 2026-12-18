#!/usr/bin/env python3
"""Align GitHub-flavoured markdown tables by display width.

Clean-room mechanism (2026-12-07 intake): re-derived from the
behaviour of the installed `opencode-md-table-formatter` 0.0.6 —
find table blocks, validate them, recompute column widths by
*display* width (markdown markup stripped, code-span contents kept,
East-Asian wide characters counted double), and re-pad every cell
to its column width honouring the separator row's alignment.

A block is a table when every row has the same number of cells and
one row is a separator (`---`, `:--`, `--:`, `:-:`). Invalid blocks
pass through unchanged. This is a text utility, not a service: it
holds no state and makes no decisions a caller could not recompute.

Usage: md_table_format.py [FILE ...]  (stdin when no files)
Exit codes: 0 ok, 2 usage/IO error.
"""

import re
import sys
import unicodedata

_CODE_SPAN = re.compile(r"`([^`]*)`")
_LINK = re.compile(r"\[([^\]]*)\]\([^)]*\)")
_EMPHASIS = re.compile(r"(\*\*\*|\*\*|\*|__|_|~~)")


def display_width(text: str) -> int:
    """Width a monospace renderer gives `text`: markup removed, code
    contents preserved verbatim, wide/fullwidth chars count 2."""
    protected = []

    def stash(match: re.Match) -> str:
        protected.append(match.group(1))
        return f"\x00{len(protected) - 1}\x00"

    stripped = _CODE_SPAN.sub(stash, text)
    stripped = _LINK.sub(r"\1", stripped)
    stripped = _EMPHASIS.sub("", stripped)
    for i, code in enumerate(protected):
        stripped = stripped.replace(f"\x00{i}\x00", code)
    return sum(
        2 if unicodedata.east_asian_width(ch) in ("W", "F") else 1
        for ch in stripped
    )


def _split_row(line: str) -> list[str] | None:
    trimmed = line.strip()
    if not (trimmed.startswith("|") and trimmed.endswith("|")):
        return None
    return [cell.strip() for cell in trimmed[1:-1].split("|")]


def _is_separator(cells: list[str]) -> bool:
    return bool(cells) and all(re.fullmatch(r":?-+:?", c) for c in cells)


def _alignment(sep_cell: str) -> str:
    left, right = sep_cell.startswith(":"), sep_cell.endswith(":")
    if left and right:
        return "center"
    if right:
        return "right"
    return "left"


def _pad(cell: str, width: int, align: str) -> str:
    gap = max(0, width - display_width(cell))
    if align == "right":
        return " " * gap + cell
    if align == "center":
        left = gap // 2
        return " " * left + cell + " " * (gap - left)
    return cell + " " * gap


def format_table(lines: list[str]) -> list[str] | None:
    """Return the aligned table, or None when the block is not a
    valid table (caller passes the original lines through)."""
    rows = [_split_row(line) for line in lines]
    if any(r is None for r in rows) or len(rows) < 2:
        return None
    cols = len(rows[0])
    if cols == 0 or any(len(r) != cols for r in rows):
        return None
    sep_idx = [i for i, r in enumerate(rows) if _is_separator(r)]
    if not sep_idx:
        return None
    aligns = [_alignment(c) for c in rows[sep_idx[0]]]
    widths = [3] * cols
    for i, row in enumerate(rows):
        if i in sep_idx:
            continue
        for c, cell in enumerate(row):
            widths[c] = max(widths[c], display_width(cell))
    out = []
    for i, row in enumerate(rows):
        if i in sep_idx:
            cells = []
            for c in range(cols):
                w = widths[c]
                if aligns[c] == "center":
                    cells.append(":" + "-" * (w - 2) + ":")
                elif aligns[c] == "right":
                    cells.append("-" * (w - 1) + ":")
                else:
                    cells.append("-" * w)
            out.append("| " + " | ".join(cells) + " |")
        else:
            out.append(
                "| "
                + " | ".join(_pad(row[c], widths[c], aligns[c]) for c in range(cols))
                + " |"
            )
    return out


def format_markdown_tables(text: str) -> str:
    lines = text.split("\n")
    out: list[str] = []
    i = 0
    while i < len(lines):
        if _split_row(lines[i]) is not None:
            block = []
            while i < len(lines) and _split_row(lines[i]) is not None:
                block.append(lines[i])
                i += 1
            formatted = format_table(block)
            out.extend(formatted if formatted is not None else block)
        else:
            out.append(lines[i])
            i += 1
    return "\n".join(out)


def main(argv: list[str]) -> int:
    if argv:
        for path in argv:
            try:
                with open(path, encoding="utf-8") as fh:
                    sys.stdout.write(format_markdown_tables(fh.read()))
            except OSError as exc:
                print(f"md_table_format: {exc}", file=sys.stderr)
                return 2
    else:
        sys.stdout.write(format_markdown_tables(sys.stdin.read()))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
