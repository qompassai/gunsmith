#!/usr/bin/env python3
"""style_recipes — lookup tool for the estate style-recipe library.

Stdlib only. Subcommands:
  find <description>     token-overlap match over name/tags/mood/mechanism, max 3
  show <id>              print the full recipe JSON
  code <id>              print entry.start / entry.main + shared sites
  extract <id> <dest>    write a byte-equal editable copy to <dest>
  sample <id>            print stills/preview pointers, or state none exist
  --validate [path]      schema-conformance check over all recipes (or the
                         file/dir at path) incl. build_sha256 verification;
                         exit non-zero on any failure
"""
from __future__ import annotations

import hashlib
import json
import re
import sys
from pathlib import Path

SKILL_ROOT = Path(__file__).resolve().parent.parent
RECIPES_DIR = SKILL_ROOT / "recipes"

REQUIRED_FIELDS = [
    "id", "name", "mechanism", "signature", "form", "surface", "optics",
    "timing", "camera", "movement", "light", "mood", "tags", "check",
    "bypass", "entry", "build_sha256",
]
STRING_FIELDS = [
    "id", "name", "mechanism", "signature", "form", "surface", "optics",
    "timing", "camera", "movement", "light", "mood", "check", "bypass",
]
ENTRY_STRING_FIELDS = ["start", "main"]
ENTRY_LIST_FIELDS = ["keep", "change", "shared"]
SHA_RE = re.compile(r"^[0-9a-f]{64}$")
TOKEN_RE = re.compile(r"[a-z0-9]+")


def compute_build_sha256(recipe: dict) -> str:
    obj = {k: v for k, v in recipe.items() if k != "build_sha256"}
    canonical = json.dumps(obj, sort_keys=True, separators=(",", ":"), ensure_ascii=False)
    return hashlib.sha256(canonical.encode("utf-8")).hexdigest()


def tokens(text: str) -> list[str]:
    return TOKEN_RE.findall(text.lower())


def load_recipe_file(path: Path) -> dict:
    return json.loads(path.read_text(encoding="utf-8"))


def recipe_files(target: Path) -> list[Path]:
    if target.is_file():
        return [target]
    return sorted(target.glob("*.json"))


def load_library() -> dict[str, tuple[Path, dict]]:
    library = {}
    for path in recipe_files(RECIPES_DIR):
        recipe = load_recipe_file(path)
        library[recipe.get("id", path.stem)] = (path, recipe)
    return library


def validate_one(path: Path, recipe) -> list[str]:
    errors: list[str] = []
    label = str(path)
    if not isinstance(recipe, dict):
        return [f"{label}: recipe is not a JSON object"]
    for field in REQUIRED_FIELDS:
        if field not in recipe:
            errors.append(f"{label}: missing required field '{field}'")
    if errors:
        return errors
    for field in STRING_FIELDS:
        if not isinstance(recipe[field], str) or not recipe[field]:
            errors.append(f"{label}: field '{field}' must be a non-empty string")
    if not isinstance(recipe["tags"], list) or not recipe["tags"] or not all(
        isinstance(t, str) and t for t in recipe["tags"]
    ):
        errors.append(f"{label}: field 'tags' must be a non-empty list of strings")
    entry = recipe["entry"]
    if not isinstance(entry, dict):
        errors.append(f"{label}: field 'entry' must be an object")
    else:
        for field in ENTRY_LIST_FIELDS + ENTRY_STRING_FIELDS:
            if field not in entry:
                errors.append(f"{label}: missing required entry field '{field}'")
        for field in ENTRY_LIST_FIELDS:
            if field in entry and (
                not isinstance(entry[field], list)
                or not entry[field]
                or not all(isinstance(x, str) and x for x in entry[field])
            ):
                errors.append(f"{label}: entry '{field}' must be a non-empty list of strings")
        for field in ENTRY_STRING_FIELDS:
            if field in entry and (not isinstance(entry[field], str) or not entry[field]):
                errors.append(f"{label}: entry '{field}' must be a non-empty string")
    sha = recipe["build_sha256"]
    if not isinstance(sha, str) or not SHA_RE.match(sha):
        errors.append(f"{label}: build_sha256 must be 64 lowercase hex characters")
    elif compute_build_sha256(recipe) != sha:
        errors.append(f"{label}: build_sha256 does not verify against the recipe content")
    if "samples" in recipe and not isinstance(recipe["samples"], list):
        errors.append(f"{label}: optional field 'samples' must be a list when present")
    return errors


def cmd_validate(target: Path) -> int:
    files = recipe_files(target)
    if not files:
        print(f"validate: no recipe JSON files found at {target}", file=sys.stderr)
        return 1
    all_errors: list[str] = []
    seen_ids: dict[str, Path] = {}
    for path in files:
        try:
            recipe = load_recipe_file(path)
        except (OSError, json.JSONDecodeError) as exc:
            all_errors.append(f"{path}: cannot parse JSON: {exc}")
            continue
        all_errors.extend(validate_one(path, recipe))
        rid = recipe.get("id") if isinstance(recipe, dict) else None
        if rid in seen_ids:
            all_errors.append(f"{path}: duplicate recipe id '{rid}' (also in {seen_ids[rid]})")
        elif rid:
            seen_ids[rid] = path
    if all_errors:
        for err in all_errors:
            print(f"FAIL {err}")
        print(f"validate: {len(all_errors)} error(s) across {len(files)} recipe(s)")
        return 1
    print(f"validate: OK — {len(files)} recipe(s) conform, all build_sha256 verified")
    return 0


def cmd_find(description: str) -> int:
    query = set(tokens(description))
    scored = []
    for rid, (_path, recipe) in load_library().items():
        haystack: list[str] = []
        haystack += tokens(recipe.get("name", ""))
        for tag in recipe.get("tags", []):
            haystack += tokens(tag)
        haystack += tokens(recipe.get("mood", ""))
        haystack += tokens(recipe.get("mechanism", ""))
        score = sum(1 for tok in haystack if tok in query)
        if score > 0:
            scored.append((score, rid, recipe))
    scored.sort(key=lambda item: (-item[0], item[1]))
    if not scored:
        print("find: no matching recipes")
        return 0
    for score, rid, recipe in scored[:3]:
        print(f"{rid}  (score {score})  {recipe.get('name', '')} — {recipe.get('signature', '')}")
    return 0


def get_recipe(rid: str) -> tuple[Path, dict]:
    library = load_library()
    if rid not in library:
        print(f"error: no recipe with id '{rid}'", file=sys.stderr)
        raise SystemExit(2)
    return library[rid]


def cmd_show(rid: str) -> int:
    _path, recipe = get_recipe(rid)
    print(json.dumps(recipe, indent=2, sort_keys=True, ensure_ascii=False))
    return 0


def cmd_code(rid: str) -> int:
    _path, recipe = get_recipe(rid)
    entry = recipe["entry"]
    print(f"start: {entry['start']}")
    print(f"main: {entry['main']}")
    print("shared:")
    for site in entry["shared"]:
        print(f"  - {site}")
    return 0


def cmd_extract(rid: str, dest: str) -> int:
    path, _recipe = get_recipe(rid)
    target = Path(dest)
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(path.read_bytes())
    print(f"extract: wrote editable copy of '{rid}' to {target}")
    return 0


def cmd_sample(rid: str) -> int:
    _path, recipe = get_recipe(rid)
    samples = recipe.get("samples") or recipe.get("stills") or recipe.get("preview")
    if not samples:
        print(f"sample: recipe '{rid}' has no stills yet — no stills or preview pointers recorded.")
        return 0
    if isinstance(samples, str):
        samples = [samples]
    for item in samples:
        print(item if isinstance(item, str) else json.dumps(item, sort_keys=True))
    return 0


def main(argv: list[str]) -> int:
    if not argv:
        print(__doc__, file=sys.stderr)
        return 2
    cmd = argv[0]
    if cmd == "--validate":
        target = Path(argv[1]) if len(argv) > 1 else RECIPES_DIR
        return cmd_validate(target)
    if cmd == "find" and len(argv) >= 2:
        return cmd_find(" ".join(argv[1:]))
    if cmd == "show" and len(argv) == 2:
        return cmd_show(argv[1])
    if cmd == "code" and len(argv) == 2:
        return cmd_code(argv[1])
    if cmd == "extract" and len(argv) == 3:
        return cmd_extract(argv[1], argv[2])
    if cmd == "sample" and len(argv) == 2:
        return cmd_sample(argv[1])
    print(__doc__, file=sys.stderr)
    return 2


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
