#!/usr/bin/env python3
"""Gate (b): prose-contamination scan for local-wstg-checklist.

WSTG is CC BY-SA 4.0. The skill may carry upstream IDs, titles, and
citations (facts), never upstream prose. This scanner proves the
negative mechanically:

  * Corpus: every Markdown file under the pinned upstream clone's
    `document/` tree, plus the `objectives` strings of the pinned
    master `checklists/checklist.json` (objectives are prose too).
  * Method: normalise both sides to lowercase word streams (URLs
    and WSTG citation tokens removed on the skill side), build the
    set of corpus word 8-grams, and report any 8-gram that also
    occurs in the skill's authored prose files.
  * Excuse: an 8-gram that occurs *inside a single upstream test
    title* is a title fragment, not prose -- titles are allowlisted
    facts. Everything else shared is contamination.
  * Threshold: zero unexcused shared 8-grams.

`--self-test` copies the skill's prose files to a scratch dir,
appends one verbatim sentence (>= 12 words) taken from the corpus,
and requires the scan to catch it. A scan whose self-test does not
trip is UNVERIFIED, however clean the real scan looks.

Scanned files: SKILL.md, references/applicability-map.md,
references/rpc-deltas.md. The generated index files are excluded by
construction: scripts/build_index.py builds them from IDs, titles,
category names, and reference URLs only and never reads the
upstream `objectives` field.
"""

import argparse
import json
import re
import shutil
import sys
import tempfile
from pathlib import Path

N = 8
PROSE_FILES = ["SKILL.md", "references/applicability-map.md",
               "references/rpc-deltas.md"]


def words(text):
    text = re.sub(r"https?://\S+", " ", text)
    text = re.sub(r"WSTG-[A-Za-z0-9]+(?:-[A-Za-z0-9]+)*", " ", text)
    text = text.lower()
    text = re.sub(r"[^a-z0-9]+", " ", text)
    return text.split()


def grams(ws, n=N):
    return {" ".join(ws[i:i + n]) for i in range(len(ws) - n + 1)}


def corpus_grams(upstream):
    corpus = set()
    doc = Path(upstream) / "document"
    for md in sorted(doc.rglob("*.md")):
        corpus |= grams(words(md.read_text(errors="replace")))
    cj = json.loads((Path(upstream) / "checklists/checklist.json").read_text())
    for c in cj["categories"].values():
        for t in c["tests"]:
            for obj in t.get("objectives", []):
                corpus |= grams(words(obj))
    return corpus


def title_grams(index_json):
    idx = json.loads(Path(index_json).read_text())
    tg = set()
    for c in idx["categories"]:
        for t in c["tests"]:
            ws = words(t["title"])
            for n in range(2, len(ws) + 1):
                tg |= grams(ws, n)
    return tg


def scan(skill_dir, corpus, titles):
    hits = []
    for rel in PROSE_FILES:
        p = Path(skill_dir) / rel
        if not p.exists():
            continue
        for g in sorted(grams(words(p.read_text()))):
            if g in corpus and g not in titles:
                hits.append((rel, g))
    return hits


PROSE_HINTS = {"the", "server", "application", "user", "test",
               "request", "response", "attacker", "should", "can"}


def pick_plant_sentence(upstream):
    """Longest genuinely prosaic sentence in the testing chapters:
    >= 12 words and >= 4 common prose words (excludes credit lines
    and reference lists, which are word streams too but prove less).
    """
    doc = Path(upstream) / "document"
    best = ""
    for md in sorted(doc.rglob("*.md")):
        rel = md.relative_to(doc)
        if rel.parts[0] in ("00-Foreword", "01-About", "18-Reporting",
                            "19-Appendix", "README.md"):
            continue
        prose_lines = [ln.strip() for ln in
                       md.read_text(errors="replace").splitlines()
                       if ln.strip() and not ln.lstrip().startswith(
                           ("#", "-", "*", "|", "`", ">", "!", "["))]
        for sent in re.split(r"(?<=[.!?])\s+", " ".join(prose_lines)):
            ws = words(sent)
            if 12 <= len(ws) <= 60 and len(set(ws) & PROSE_HINTS) >= 4 \
                    and len(sent) > len(best):
                best = sent.strip()
    return best


def main():
    ap = argparse.ArgumentParser()
    lane = Path.home() / "workspace/wstg-skill-20261206/upstream"
    skill = Path(__file__).resolve().parent.parent
    ap.add_argument("--upstream", default=str(lane))
    ap.add_argument("--skill-dir", default=str(skill))
    ap.add_argument("--index-json", default=str(skill / "references/index.json"))
    ap.add_argument("--self-test", action="store_true")
    args = ap.parse_args()

    corpus = corpus_grams(args.upstream)
    titles = title_grams(args.index_json)
    print("corpus: %d distinct %d-grams; title allowlist: %d grams"
          % (len(corpus), N, len(titles)))

    hits = scan(args.skill_dir, corpus, titles)
    if hits:
        for rel, g in hits:
            print("CONTAMINATION %s: %s" % (rel, g))
    else:
        print("scan clean: 0 unexcused shared %d-grams in %d prose files"
              % (N, len(PROSE_FILES)))

    if args.self_test:
        plant = pick_plant_sentence(args.upstream)
        with tempfile.TemporaryDirectory() as td:
            for rel in PROSE_FILES:
                src = Path(args.skill_dir) / rel
                dst = Path(td) / rel
                dst.parent.mkdir(parents=True, exist_ok=True)
                shutil.copy(src, dst)
            with open(Path(td) / PROSE_FILES[0], "a") as f:
                f.write("\n\nPlanted control sentence: " + plant + "\n")
            st_hits = scan(td, corpus, titles)
            caught = [h for h in st_hits if h[0] == PROSE_FILES[0]]
            if caught:
                print("SELF-TEST TRIPPED: planted upstream sentence caught "
                      "(%d grams, e.g. '%s')" % (len(caught), caught[0][1]))
            else:
                print("SELF-TEST FAILED: planted sentence NOT caught")
                return 2
    return 1 if hits else 0


if __name__ == "__main__":
    sys.exit(main())
