# script_census.py — tween / animation-call census over the decompiled
# GDScript population (Modification App, modapp-animation-rung-20261217).
# Stdlib only. Tween sites are pattern-classified: a tween_property call
# whose top-level arguments are all literals (or ctor-of-literals) is a
# "literal-candidate"; anything else is "code-driven". The label in the
# output states the classification is pattern-based.
from __future__ import annotations

import json
import os
import re
import sys

PATTERNS = {
    "create_tween": re.compile(r"create_tween\s*\("),
    "tween_property": re.compile(r"tween_property\s*\("),
    "tween_callback": re.compile(r"tween_callback\s*\("),
    "tween_interval": re.compile(r"tween_interval\s*\("),
    "tween_method": re.compile(r"tween_method\s*\("),
    "play": re.compile(r"\.play\s*\("),
    "play_backwards": re.compile(r"\.play_backwards\s*\("),
    "play_section": re.compile(r"\.play_section\s*\("),
    "stop": re.compile(r"\.stop\s*\("),
    "seek": re.compile(r"\.seek\s*\("),
    "advance": re.compile(r"\.advance\s*\("),
    "set_parameter": re.compile(r"(set|get)\s*\(\s*\"parameters/"),
    "animation_player_ref": re.compile(r"AnimationPlayer"),
    "animation_tree_ref": re.compile(r"AnimationTree"),
}


def call_args(text: str, start: int) -> str | None:
    """Text inside the parentheses that open at `start` (index of '(')."""
    depth = 0
    in_str = False
    esc = False
    for i in range(start, len(text)):
        c = text[i]
        if in_str:
            if esc:
                esc = False
            elif c == "\\":
                esc = True
            elif c == '"':
                in_str = False
            continue
        if c == '"':
            in_str = True
        elif c == "(":
            depth += 1
        elif c == ")":
            depth -= 1
            if depth == 0:
                return text[start + 1:i]
    return None


def split_top(args: str) -> list[str]:
    parts, depth, in_str, esc, cur = [], 0, False, False, []
    for c in args:
        if in_str:
            cur.append(c)
            if esc:
                esc = False
            elif c == "\\":
                esc = True
            elif c == '"':
                in_str = False
            continue
        if c == '"':
            in_str = True
            cur.append(c)
        elif c in "([{":
            depth += 1
            cur.append(c)
        elif c in ")]}":
            depth -= 1
            cur.append(c)
        elif c == "," and depth == 0:
            parts.append("".join(cur).strip())
            cur = []
        else:
            cur.append(c)
    if cur:
        parts.append("".join(cur).strip())
    return parts


_LITERAL_ARG = re.compile(
    r"^(&?\"[^\"]*\"|[+-]?(\d+\.?\d*|\.\d+)([eE][+-]?\d+)?|true|false|null"
    r"|[A-Za-z_][A-Za-z0-9_]*\s*\(.*\)|NodePath\s*\(.*\)|\$[A-Za-z0-9_/]+|self|[A-Za-z_][A-Za-z0-9_]*)$",
    re.DOTALL,
)
_IDENT_ONLY = re.compile(r"^[A-Za-z_][A-Za-z0-9_.]*$")


def classify_tween(args_text: str) -> str:
    parts = split_top(args_text)
    if len(parts) < 4:
        return "code-driven"
    # tween_property(target, property, final_value, duration)
    value_arg, dur_arg = parts[2], parts[3]
    value_literal = bool(_LITERAL_ARG.match(value_arg)) and not (
        _IDENT_ONLY.match(value_arg) and value_arg not in ("true", "false", "null")
    )
    dur_literal = bool(re.match(r"^[+-]?(\d+\.?\d*|\.\d+)$", dur_arg))
    return "literal-candidate" if (value_literal and dur_literal) else "code-driven"


def main() -> int:
    root = sys.argv[1]
    out_path = sys.argv[2]
    result: dict = {
        "classification": "pattern-based (see script header)",
        "files_scanned": 0,
        "pattern_totals": {},
        "per_file": {},
        "tween_property_sites": [],
    }
    totals: dict[str, int] = {k: 0 for k in PATTERNS}
    for dirpath, _dn, filenames in os.walk(root):
        for fn in sorted(filenames):
            if not fn.endswith(".gd"):
                continue
            fpath = os.path.join(dirpath, fn)
            rel = os.path.relpath(fpath, root)
            text = open(fpath, encoding="utf-8", errors="replace").read()
            result["files_scanned"] += 1
            counts = {}
            for name, pat in PATTERNS.items():
                n = len(pat.findall(text))
                if n:
                    counts[name] = n
                    totals[name] += n
            if counts:
                result["per_file"][rel] = counts
            for m in PATTERNS["tween_property"].finditer(text):
                args = call_args(text, m.end() - 1)
                if args is None:
                    cls = "code-driven"
                else:
                    cls = classify_tween(args)
                result["tween_property_sites"].append(
                    {"file": rel, "class": cls, "args": " ".join(args.split())[:160] if args else ""}
                )
    result["pattern_totals"] = {k: v for k, v in totals.items() if v}
    lit = sum(1 for s in result["tween_property_sites"] if s["class"] == "literal-candidate")
    result["tween_classes"] = {
        "literal-candidate": lit,
        "code-driven": len(result["tween_property_sites"]) - lit,
    }
    with open(out_path, "w", encoding="utf-8") as fh:
        json.dump(result, fh, indent=1, sort_keys=True)
    print(json.dumps(result["pattern_totals"], indent=1, sort_keys=True))
    print("tween_property sites:", len(result["tween_property_sites"]), result["tween_classes"])
    print("files scanned:", result["files_scanned"])
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
