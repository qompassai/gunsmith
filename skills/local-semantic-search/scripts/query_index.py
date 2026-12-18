#!/usr/bin/env python3
"""Query one side's semantic index. A query runs against exactly one
index directory — there is no code path that merges indexes.

Every hit carries a citation: the source document path, and a location
inside it. The location is a *lexical locator* (the section whose body
shares the most content words with the query, ties broken by earliest
line) — it exists so a hit is checkable by hand; the ranking itself is
purely the embedding score.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from embedder import Embedder, add_model_args, cosine_topk  # noqa: E402

# Frozen stopword list from the txtai spike protocol (questions.json),
# reused so the locator behaves identically across spike and build.
STOPWORDS = {
    "which", "skill", "should", "i", "use", "used", "do", "does", "the",
    "a", "an", "to", "for", "of", "on", "in", "before", "how", "can",
    "is", "it", "my", "me", "what", "estate", "covers", "handles",
    "helps", "gives", "runs", "keeps", "with", "into", "back", "not",
    "are", "that", "this", "have", "has", "from", "by", "or", "and",
    "when", "if", "so", "im", "about", "somebody", "anybody",
}

WORD_RE = re.compile(r"[a-z0-9][a-z0-9\-']*")


def load_index(index_dir: str):
    with open(os.path.join(index_dir, "manifest.json"), encoding="utf-8") as fh:
        manifest = json.load(fh)
    with open(os.path.join(index_dir, "docs.json"), encoding="utf-8") as fh:
        docs = json.load(fh)
    dim = manifest["model"]["dim"]
    matrix = np.fromfile(
        os.path.join(index_dir, "embeddings.f32"), dtype="<f4"
    ).reshape(-1, dim)
    if len(matrix) != len(docs):
        raise ValueError("index corrupt: embeddings/docs row mismatch")
    return manifest, docs, matrix


def locate_section(doc_meta: dict, query: str) -> dict:
    """Lexical citation locator: best-overlap section of the source doc."""
    path = doc_meta["source_path"]
    try:
        with open(path, encoding="utf-8") as fh:
            lines = fh.read().splitlines()
    except OSError:
        return {"heading": None, "line": 1}
    query_words = {
        w for w in WORD_RE.findall(query.lower()) if w not in STOPWORDS and len(w) > 2
    }
    sections = doc_meta["sections"] or [{"heading": None, "line": 1}]
    best = {"heading": sections[0]["heading"], "line": sections[0]["line"]}
    best_score = -1
    for idx, section in enumerate(sections):
        start = section["line"] - 1
        end = sections[idx + 1]["line"] - 1 if idx + 1 < len(sections) else len(lines)
        body = " ".join(lines[start:end]).lower()
        body_words = set(WORD_RE.findall(body))
        score = len(query_words & body_words)
        if score > best_score:
            best_score = score
            best = {"heading": section["heading"], "line": section["line"]}
    return best


def search(index_dir: str, model_dir: str, query: str, k: int):
    manifest, docs, matrix = load_index(index_dir)
    embedder = Embedder(model_dir)
    query_vec = embedder.embed([query], batch_size=1)[0]
    results = []
    for row, score in cosine_topk(query_vec, matrix, k):
        meta = docs[row]
        location = locate_section(meta, query)
        results.append(
            {
                "rank": len(results) + 1,
                "id": meta["id"],
                "score": round(score, 6),
                "source_path": meta["source_path"],
                "location": location,
                "description": meta["description"],
            }
        )
    return manifest, results


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--index", required=True, help="index directory (one side)")
    parser.add_argument("--query", required=True)
    parser.add_argument("--k", type=int, default=5)
    parser.add_argument("--json", action="store_true")
    add_model_args(parser)
    args = parser.parse_args()

    manifest, results = search(args.index, args.model_dir, args.query, args.k)
    if args.json:
        print(json.dumps({"corpus": manifest["corpus"], "side": manifest["side"],
                          "results": results}, indent=1))
        return 0
    print(f"corpus: {manifest['corpus']} (side: {manifest['side']})")
    for r in results:
        loc = r["location"]
        where = f"{r['source_path']}:{loc['line']}"
        if loc["heading"]:
            where += f" § {loc['heading']}"
        print(f"{r['rank']}. {r['id']}  (score {r['score']:.4f})")
        print(f"   cite: {where}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
