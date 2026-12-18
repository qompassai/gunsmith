#!/usr/bin/env python3
"""Build or check the WSTG ID index for local-wstg-checklist.

The index is generated mechanically from two pinned upstream files of
OWASP/wstg (CC BY-SA 4.0 upstream; the index itself carries only test
IDs, titles, category names, and reference URLs -- facts about the
catalogue, not WSTG prose; the upstream `objectives` text is never
copied):

  * master `checklists/checklist.json` at the pinned commit -- the
    v5.0-draft catalogue, which is the index of record because it is
    the only mechanically enumerable catalogue that contains the API
    Testing expansion (APIT-02 BOLA, APIT-04 BFLA, APIT-10 gRPC).
  * tag v4.2 `checklist/checklist.json` -- the last stable release,
    used to cross-reference each draft test to its v4.2 counterpart so
    findings can be labelled with versioned WSTG-v42 citations
    wherever a v4.2 identity exists.

Counterpart matching is by normalised title (see `norm_keys`): exact,
unambiguous, one-to-one. Anything that does not match exactly and
uniquely gets `v42_id: null` -- the matcher never guesses.

Usage:
  build_index.py build [--master-json P] [--v42-json P] [--out-dir D]
  build_index.py check [--master-json P] [--v42-json P] [--out-dir D]

`check` rebuilds the index in memory from the pinned upstream files
and deep-compares it against the committed references/index.json and
references/index.md. Any drift exits 1. This is gate (a) of the skill.
"""

import argparse
import hashlib
import json
import re
import sys
from pathlib import Path

PIN = {
    "repo": "https://github.com/OWASP/wstg",
    "master_commit": "cf79315acb1887a868da07d1db8d56d62e0b4d41",
    "master_ref": "master (v5.0 draft) at the pinned commit",
    "master_path": "checklists/checklist.json",
    "v42_tag": "v4.2",
    "v42_commit": "dd33419e10edb22b78d89325a6c2aad9f184e3a2",
    "v42_path": "checklist/checklist.json",
    "upstream_licence": "CC BY-SA 4.0",
    "index_content": "IDs, titles, category names, reference URLs only; "
                     "no upstream prose (objectives text is not copied)",
}

STOPWORDS = {"the", "and", "for", "of", "a", "an", "via", "or", "to"}


def norm_keys(title):
    """Two match keys for a test title: ordered-squash and sorted-squash.

    Normalisation: lowercase, strip a leading Testing/Test prefix,
    tokenise, drop stopwords, singularise naive plurals. Two titles
    are the same test only if a key collides exactly and uniquely.
    """
    s = title.lower()
    s = re.sub(r"^(testing for|test for|testing|test)\s+", "", s)
    toks = [t for t in re.findall(r"[a-z0-9]+", s) if t not in STOPWORDS]
    toks = [t[:-1] if len(t) > 3 and t.endswith("s") and not t.endswith("ss") else t
            for t in toks]
    return "".join(toks), "".join(sorted(toks))


def load_catalogue(path):
    data = json.loads(Path(path).read_text())
    cats = []
    for cname, c in data["categories"].items():
        tests = [{"id": t["id"], "name": t["name"], "reference": t["reference"]}
                 for t in c["tests"]]
        cats.append({"id": c["id"], "name": cname, "tests": tests})
    return cats


def match_counterparts(draft_cats, v42_cats):
    """Return {draft_id: v42_id} for exact, unique, 1:1 title matches."""
    v42_by_key = {}
    for c in v42_cats:
        for t in c["tests"]:
            for k in norm_keys(t["name"]):
                v42_by_key.setdefault(k, set()).add(t["id"])
    candidates = {}
    for c in draft_cats:
        for t in c["tests"]:
            hits = set()
            for k in norm_keys(t["name"]):
                hits |= v42_by_key.get(k, set())
            if len(hits) == 1:
                candidates[t["id"]] = next(iter(hits))
    # enforce one-to-one: a v42 test claimed by two draft tests is ambiguous
    claimed = {}
    for d_id, v_id in candidates.items():
        claimed.setdefault(v_id, []).append(d_id)
    return {d: v for d, v in candidates.items()
            if len(claimed[v]) == 1}


def build_index(master_path, v42_path):
    draft = load_catalogue(master_path)
    v42 = load_catalogue(v42_path)
    counterparts = match_counterparts(draft, v42)
    pin = dict(PIN)
    pin["master_checklist_sha256"] = hashlib.sha256(
        Path(master_path).read_bytes()).hexdigest()
    pin["v42_checklist_sha256"] = hashlib.sha256(
        Path(v42_path).read_bytes()).hexdigest()
    cats = []
    for c in draft:
        tests = []
        for t in c["tests"]:
            suffix = t["id"][len("WSTG-"):]
            v42_id = counterparts.get(t["id"])
            citation = "WSTG-v50d-" + suffix
            v42_citation = ("WSTG-v42-" + v42_id[len("WSTG-"):]
                            if v42_id else None)
            tests.append({
                "id": t["id"],
                "title": t["name"],
                "reference": t["reference"],
                "citation": citation,
                "v42_id": v42_id,
                "v42_citation": v42_citation,
                "finding_label": v42_citation or citation,
            })
        cats.append({"id": c["id"], "name": c["name"], "tests": tests})
    return {"pin": pin, "categories": cats}


def render_md(index):
    lines = [
        "# WSTG ID index (generated -- do not hand-edit)",
        "",
        "Generated by `scripts/build_index.py` from the pinned upstream",
        "`checklist.json` files named in the pin block of `index.json`.",
        "Regenerate or verify with `build_index.py build|check`.",
        "",
        "Columns: **Finding label** is the versioned citation to record",
        "a finding under (the v4.2 citation where a v4.2 identity",
        "exists, else the pinned-draft citation). **Draft ID** is the",
        "bare ID in the pinned v5.0-draft catalogue. Titles are the",
        "upstream catalogue titles (facts, not prose). Procedure text",
        "is never reproduced here -- follow the reference link.",
        "",
    ]
    for c in index["categories"]:
        lines.append("## %s -- %s" % (c["id"], c["name"]))
        lines.append("")
        lines.append("| Finding label | Draft ID | Title | v4.2 ID |")
        lines.append("|---|---|---|---|")
        for t in c["tests"]:
            lines.append("| %s | %s | %s | %s |" % (
                t["finding_label"], t["id"], t["title"],
                t["v42_id"] or "--"))
        lines.append("")
    return "\n".join(lines)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("mode", choices=["build", "check"])
    lane = Path.home() / "workspace/wstg-skill-20261206/upstream"
    ap.add_argument("--master-json", default=str(lane / "checklists/checklist.json"))
    ap.add_argument("--v42-json", default=str(lane / "v42/checklist/checklist.json"))
    skill_refs = Path(__file__).resolve().parent.parent / "references"
    ap.add_argument("--out-dir", default=str(skill_refs))
    args = ap.parse_args()

    index = build_index(args.master_json, args.v42_json)
    text = json.dumps(index, indent=1, ensure_ascii=False) + "\n"
    md = render_md(index)
    out = Path(args.out_dir)
    n_tests = sum(len(c["tests"]) for c in index["categories"])
    n_v42 = sum(1 for c in index["categories"] for t in c["tests"] if t["v42_id"])

    if args.mode == "build":
        (out / "index.json").write_text(text)
        (out / "index.md").write_text(md)
        print("built: %d categories, %d tests, %d with v4.2 counterparts"
              % (len(index["categories"]), n_tests, n_v42))
        return 0

    ok = True
    for name, expected in (("index.json", text), ("index.md", md)):
        p = out / name
        if not p.exists():
            print("DRIFT: %s missing" % name)
            ok = False
        elif p.read_text() != expected:
            print("DRIFT: %s differs from a fresh build against the pin" % name)
            ok = False
    if ok:
        print("check clean: index matches the pinned upstream catalogues "
              "(%d categories, %d tests, %d v4.2 counterparts)"
              % (len(index["categories"]), n_tests, n_v42))
        return 0
    return 1


if __name__ == "__main__":
    sys.exit(main())
