#!/usr/bin/env python3
"""Estate project-fingerprint router — local-router-fingerprint skill.

Given a project-fingerprint.toml and a query, compute the scoped
candidate skill set (taxonomy-facet categories selected by the
fingerprint's engine / languages / stages, Bloch lane applied) and
rank both the scoped and unscoped sets by lexical relevance.

Stdlib only. Categories come from the estate taxonomy facet
(skill-categories.json); this script invents no taxonomy.

Follow-on amendments (2026-12-06, measured in the follow-on probe run
recorded in ~/workspace/router-fingerprint-20261206/RECORD.md):
  A. Relative-floor fallback: routing falls back to the unscoped
     ranking when the best in-scope candidate covers less than half
     the query's distinct tokens (coverage < FALLBACK_FLOOR). The
     original absolute zero-threshold let incidental score-1/2
     matches suppress the rescue.
  B. Language refinement: a tiger-style-languages primary skill is
     in scope only when its name slug matches a declared language
     (or it enters via one of its own secondary categories). The
     unrefined shape selected all 73 tiger-style guides for any
     declared language.

Usage:
  route.py --fingerprint F.toml --query "..." [--top 5] [--json]
  route.py --detect DIR            # draft a fingerprint from a tree
"""

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

DEFAULT_CATEGORIES = (
    Path.home()
    / "workspace/custom-skills/local-skill-trust/references/skill-categories.json"
)

ALWAYS_ON = {"process-craft", "agent-ops"}

ENGINE_MAP = {
    "bevy": {"game-engines-makers"},
    "torogao": {"game-engines-makers"},
    "lumen": {"game-engines-makers"},
    "ardor": {"game-engines-makers"},
    "meister": {"game-engines-makers"},
    "godot": {"game-engines-makers"},
    "unity": {"game-engines-makers", "fathom-re"},
    "unreal": {"game-engines-makers", "fathom-re"},
    "diver": {"diver-nvim"},
    "custom": set(),
    "none": set(),
    "unknown": set(),
}

# Any declared language selects the per-language guide shelf.
LANGUAGE_MAP = {"tiger-style-languages"}

# Amendment B: declared language -> tiger-style name slug
# (local-tiger-style-<slug>). Languages absent from this map do not
# refine: the full shelf stays in scope for them (fail-open, stated).
LANG_SLUG = {
    "rust": "rust", "lua": "lua", "python": "python", "go": "go",
    "typescript": "typescript", "javascript": "typescript",
    "c": "c", "cpp": "cpp", "c++": "cpp", "csharp": "csharp",
    "c#": "csharp", "gdscript": "gdscript", "zig": "zig",
    "kotlin": "kotlin", "swift": "swift", "java": "java",
    "ruby": "ruby", "php": "php", "scala": "scala", "mojo": "mojo",
    "odin": "odin", "nix": "nix", "bash": "bash", "fish": "fish",
    "sql": "sql", "glsl": "glsl", "wgsl": "wgsl", "hlsl": "hlsl",
    "html": "html", "css": "css", "toml": "toml", "yaml": "yaml",
    "json": "json", "julia": "julia", "r": "r", "d": "d",
    "elixir": "elixir", "groovy": "groovy", "astro": "astro",
}

TIGER_PREFIX = "local-tiger-style-"

# Amendment A: fallback fires when the best in-scope candidate's
# token coverage of the query is below this fraction.
FALLBACK_FLOOR = 0.5

STAGE_MAP = {
    "concept": {"studio-pipeline", "corpus-research"},
    "production": {"studio-pipeline", "game-titles"},
    "animation": {
        "animation-grammar",
        "animation-production",
        "character-art-rigging",
        "mesh-3d-pipeline",
    },
    "re": {"fathom-re", "corpus-research"},
    "media": {"media-generation", "measurement-gates"},
    "release": {"publishing-release"},
    "ops": {"mcp-fleet"},
    "ui": {"ui-motion"},
    "platform": {"firebase-platform", "salesforce", "mcp-fleet"},
    "security": {"security-crypto"},
}

ENGINES = set(ENGINE_MAP)
STAGES = set(STAGE_MAP)
LANES = {"sfw", "nsfw"}
TOKEN_RE = re.compile(r"[a-z0-9]+")


def tokens(text):
    return set(TOKEN_RE.findall(text.lower()))


def load_categories(path):
    data = json.loads(Path(path).read_text())
    return data["categories"], data["skills"]


def load_fingerprint(path):
    with open(path, "rb") as fh:
        fp = tomllib.load(fh)
    if fp.get("schema") != "estate-project-fingerprint/1":
        raise ValueError(f"{path}: schema must be estate-project-fingerprint/1")
    if fp.get("engine") not in ENGINES:
        raise ValueError(f"{path}: engine {fp.get('engine')!r} not in vocabulary")
    stages = {fp.get("stage")} | set(fp.get("stages", []))
    bad = stages - STAGES - {None}
    if bad:
        raise ValueError(f"{path}: stage(s) not in vocabulary: {sorted(bad)}")
    if fp.get("lane") not in LANES:
        raise ValueError(f"{path}: lane must be one of {sorted(LANES)}")
    return fp


def selected_categories(fp):
    cats = set(ALWAYS_ON)
    cats |= ENGINE_MAP[fp["engine"]]
    if fp.get("languages"):
        cats |= LANGUAGE_MAP
    for stage in {fp.get("stage")} | set(fp.get("stages", [])):
        if stage:
            cats |= STAGE_MAP[stage]
    return cats


def language_slugs(fp):
    """Declared languages mapped to tiger-style name slugs (Amendment B).
    Returns None when no declared language is mappable — refinement
    then does not apply and the full shelf stays in scope."""
    slugs = {
        LANG_SLUG[lang.lower()]
        for lang in fp.get("languages", [])
        if lang.lower() in LANG_SLUG
    }
    return slugs or None


def in_scope(skill_entry, cats, lane, name=None, slugs=None):
    if lane == "sfw" and skill_entry["primary"] == "nsfw-lane":
        return False  # Bloch: hard exclusion, not a demotion
    if skill_entry["primary"] == "tiger-style-languages" and slugs is not None:
        # Amendment B: the language shelf refines by name slug. A
        # tiger-style skill still enters when one of its own secondary
        # categories is selected (cross-reference path preserved).
        slug = name[len(TIGER_PREFIX):] if name and name.startswith(TIGER_PREFIX) else None
        if slug in slugs:
            return True
        return bool(set(skill_entry.get("secondary", [])) & cats)
    return skill_entry["primary"] in cats or bool(
        set(skill_entry.get("secondary", [])) & cats
    )


def rank(query, names, skills, categories):
    """Lexical relevance: query tokens vs skill id + its categories'
    names and descriptions. Deterministic tie-break by name."""
    q = tokens(query)
    scored = []
    for name in names:
        entry = skills[name]
        hay = tokens(name)
        for cat in [entry["primary"], *entry.get("secondary", [])]:
            hay |= tokens(cat) | tokens(categories.get(cat, ""))
        scored.append((len(q & hay), name))
    scored.sort(key=lambda item: (-item[0], item[1]))
    return scored


def route(fp, query, skills, categories, top=5):
    cats = selected_categories(fp)
    slugs = language_slugs(fp)
    scoped_names = [
        n for n in skills if in_scope(skills[n], cats, fp["lane"], n, slugs)
    ]
    unscoped_names = [
        n for n in skills if not (fp["lane"] == "sfw" and skills[n]["primary"] == "nsfw-lane")
    ]
    scoped = rank(query, scoped_names, skills, categories)
    unscoped = rank(query, unscoped_names, skills, categories)
    # Amendment A (relative floor): fall back when the best in-scope
    # candidate covers less than FALLBACK_FLOOR of the query's
    # distinct tokens. Subsumes the original zero rule (coverage 0).
    q_tokens = tokens(query)
    scoped_best = scoped[0][0] if scoped else 0
    coverage = scoped_best / len(q_tokens) if q_tokens else 0.0
    fallback = bool(scoped) and coverage < FALLBACK_FLOOR
    return {
        "selected_categories": sorted(cats),
        "scoped_count": len(scoped_names),
        "unscoped_count": len(unscoped_names),
        "scoped_top": scoped[:top],
        "unscoped_top": unscoped[:top],
        "scoped_best": scoped_best,
        "unscoped_best": unscoped[0][0] if unscoped else 0,
        "fallback_coverage": round(coverage, 3),
        "fallback": fallback,
        "effective_top": (unscoped if fallback else scoped)[:top],
    }


def detect(root):
    """Draft fingerprint fields from marker files in a project tree."""
    root = Path(root)
    found = {"engine": "unknown", "engine_version": None, "languages": []}
    cargo = root / "Cargo.toml"
    game_cargo = root / "game" / "Cargo.toml"
    for cand in (cargo, game_cargo):
        if cand.exists():
            text = cand.read_text(errors="replace")
            m = re.search(r'bevy[_\w]*\s*=\s*(?:\{[^}]*version\s*=\s*)?"(\d+\.\d+)', text)
            if "bevy" in text:
                found["engine"] = "bevy"
                found["engine_version"] = m.group(1) if m else None
                found["languages"] = ["rust"]
                return found
            found["languages"] = ["rust"]
    if (root / "project.godot").exists():
        found.update(engine="godot", languages=["gdscript"])
        return found
    if list(root.glob("*.uproject")):
        found.update(engine="unreal")
        return found
    if (root / "Assets").is_dir() and (root / "ProjectSettings/ProjectVersion.txt").exists():
        found.update(engine="unity")
        return found
    if (root / "lua").is_dir() and (
        (root / "selene.toml").exists()
        or (root / "nvim-pack-lock.json").exists()
        or (root / "lazy-lock.json").exists()
    ):
        found.update(engine="diver", languages=["lua"])
        return found
    return found


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--fingerprint")
    ap.add_argument("--query")
    ap.add_argument("--detect")
    ap.add_argument("--categories", default=str(DEFAULT_CATEGORIES))
    ap.add_argument("--top", type=int, default=5)
    ap.add_argument("--json", action="store_true")
    args = ap.parse_args(argv)

    if args.detect:
        print(json.dumps(detect(args.detect), indent=2))
        return 0
    if not (args.fingerprint and args.query):
        ap.error("--fingerprint and --query are required (or use --detect)")

    categories, skills = load_categories(args.categories)
    fp = load_fingerprint(args.fingerprint)
    result = route(fp, args.query, skills, categories, top=args.top)
    if args.json:
        print(json.dumps(result, indent=2))
    else:
        print(f"project: {fp.get('project')}  engine: {fp['engine']}  lane: {fp['lane']}")
        print(f"categories ({len(result['selected_categories'])}): "
              + ", ".join(result["selected_categories"]))
        print(f"candidates: {result['scoped_count']} scoped / "
              f"{result['unscoped_count']} unscoped")
        print(f"fallback to unscoped: {result['fallback']} "
              f"(scoped best {result['scoped_best']}, coverage "
              f"{result['fallback_coverage']} vs floor {FALLBACK_FLOOR})")
        print("scoped top:")
        for score, name in result["scoped_top"]:
            print(f"  {score:>2}  {name}")
        print("unscoped top:")
        for score, name in result["unscoped_top"]:
            print(f"  {score:>2}  {name}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
