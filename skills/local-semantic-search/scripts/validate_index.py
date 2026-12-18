#!/usr/bin/env python3
"""Per-corpus re-validation harness — the gate a corpus must pass
before its index is called done, and before any further corpus is
indexed. The method is the txtai spike's frozen-question method,
packaged: questions + answer key frozen BEFORE the corpus is indexed,
paraphrase vocabulary mechanically verified absent from targets, a
planted control document, pass bars stated in advance (below).

PASS BARS (stated in advance, 2026-12-06, before the skills-corpus
build ran):
  - planted control (C1): key at rank 1 — hard gate; a route missing
    it is UNVERIFIED
  - paraphrase: 3/3 at rank 1 (the class semantic search is bought for)
  - standard: >= 9/10 at rank 1
  - all 14 questions: key inside top-5
  - paraphrase vocabulary-absence: every distinctive word counts 0 in
    its target document, by substring count AND by rg -i -F -c
  - cross-side audit: every manifest source path is under the corpus
    root (or is the declared planted-control fixture), and probe
    queries aimed at other corpora return only in-manifest ids
Spike parity reference: txtai scored top-1 14/14 on this question set.
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from embedder import Embedder, add_model_args, cosine_topk  # noqa: E402
from query_index import load_index  # noqa: E402

# Distinctive words per paraphrase question, from the frozen
# questions.json notes (the words verified absent from the targets).
DISTINCTIVE = {
    "P1": ["yank", "unsaved", "thrown away"],
    "P2": ["somebody", "anybody", "owns", "internet name"],
    "P3": ["three-hour", "choking", "oversized", "recording"],
}

# Probe queries aimed at corpora/sides that are NOT this index. Any
# result must still be an in-manifest document: the index physically
# contains nothing else.
PROBES = [
    "torori catalogue sound effect clip credit attribution rows",
    "NTRanch held title census extraction verdict record",
    "lane record gate evidence seat hash primo",
    "torogao character rig blendshape bake pin",
]


def count_substring(text: str, needle: str) -> int:
    return text.lower().count(needle.lower())


def count_rg(path: str, needle: str) -> int | None:
    try:
        proc = subprocess.run(
            ["rg", "-i", "-F", "-c", "--", needle, path],
            capture_output=True, text=True, timeout=30,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    if proc.returncode == 1:
        return 0
    if proc.returncode == 0:
        return int(proc.stdout.strip().split(":")[-1])
    return None


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--index", required=True)
    parser.add_argument(
        "--questions",
        default=os.path.join(
            os.path.dirname(os.path.abspath(__file__)), "..", "fixtures", "questions.json"
        ),
    )
    parser.add_argument("--out", default=None, help="write results JSON here")
    add_model_args(parser)
    args = parser.parse_args()

    with open(args.questions, encoding="utf-8") as fh:
        frozen = json.load(fh)
    manifest, docs, matrix = load_index(args.index)
    by_id = {d["id"]: d for d in docs}
    embedder = Embedder(args.model_dir)

    failures: list[str] = []

    # --- paraphrase vocabulary absence (mechanical, two methods) ---
    vocab_checks = []
    for q in frozen["questions"]:
        if q["kind"] != "paraphrase":
            continue
        target_id = q["key"][0]
        path = by_id[target_id]["source_path"]
        with open(path, encoding="utf-8") as fh:
            text = fh.read()
        for word in DISTINCTIVE[q["id"]]:
            sub = count_substring(text, word)
            rg = count_rg(path, word)
            ok = sub == 0 and (rg is None or rg == 0)
            vocab_checks.append(
                {"question": q["id"], "word": word, "substring": sub, "rg": rg, "ok": ok}
            )
            if not ok:
                failures.append(f"vocab-absence {q['id']} '{word}': substring={sub} rg={rg}")

    # --- frozen questions ---
    per_question = {}
    agg = {}
    for q in frozen["questions"]:
        vec = embedder.embed([q["q"]], batch_size=1)[0]
        ranked = [docs[row]["id"] for row, _ in cosine_topk(vec, matrix, 10)]
        rank = next((i + 1 for i, rid in enumerate(ranked) if rid in q["key"]), None)
        per_question[q["id"]] = {
            "kind": q["kind"], "key": q["key"], "rank": rank,
            "top1": rank == 1, "top5": rank is not None and rank <= 5,
            "ranked_top5": ranked[:5],
        }
        bucket = agg.setdefault(q["kind"], {"n": 0, "top1": 0, "top5": 0})
        bucket["n"] += 1
        bucket["top1"] += 1 if rank == 1 else 0
        bucket["top5"] += 1 if (rank is not None and rank <= 5) else 0
    total_top1 = sum(v["top1"] for v in agg.values())
    total_top5 = sum(v["top5"] for v in agg.values())

    if per_question["C1"]["rank"] != 1:
        failures.append(f"control C1 rank {per_question['C1']['rank']} != 1")
    if agg["paraphrase"]["top1"] != agg["paraphrase"]["n"]:
        failures.append(f"paraphrase top1 {agg['paraphrase']['top1']}/{agg['paraphrase']['n']}")
    if agg["standard"]["top1"] < 9:
        failures.append(f"standard top1 {agg['standard']['top1']}/10 < 9")
    if total_top5 != len(frozen["questions"]):
        failures.append(f"top5 total {total_top5}/{len(frozen['questions'])}")

    # --- cross-side audit ---
    root = manifest["source_root"]
    planted_path = manifest.get("planted_control_path")
    path_audit = []
    for d in manifest["documents"]:
        p = d["source_path"]
        under_root = os.path.commonpath([p, root]) == root
        is_planted = planted_path is not None and p == planted_path and d["planted_control"]
        path_audit.append({"id": d["id"], "under_root": under_root, "planted": is_planted})
        if not (under_root or is_planted):
            failures.append(f"manifest path outside corpus root: {d['id']} {p}")
    manifest_ids = set(by_id)
    probe_results = {}
    for probe in PROBES:
        vec = embedder.embed([probe], batch_size=1)[0]
        ids = [docs[row]["id"] for row, _ in cosine_topk(vec, matrix, 10)]
        probe_results[probe] = ids
        outside = [i for i in ids if i not in manifest_ids]
        if outside:
            failures.append(f"probe '{probe}' returned out-of-manifest ids {outside}")

    results = {
        "corpus": manifest["corpus"],
        "side": manifest["side"],
        "documents": len(docs),
        "agg": agg,
        "total_top1": total_top1,
        "total_top5": total_top5,
        "spike_reference_top1": "14/14 (txtai arm)",
        "per_question": per_question,
        "vocab_checks": vocab_checks,
        "path_audit_failures": [a for a in path_audit if not (a["under_root"] or a["planted"])],
        "probe_results": probe_results,
        "verdict": "PASS" if not failures else "FAIL",
        "failures": failures,
    }
    if args.out:
        with open(args.out, "w", encoding="utf-8") as fh:
            json.dump(results, fh, indent=1)
            fh.write("\n")
    print(json.dumps({k: results[k] for k in ("corpus", "documents", "agg",
                                               "total_top1", "total_top5",
                                               "verdict", "failures")}, indent=1))
    return 0 if not failures else 1


if __name__ == "__main__":
    raise SystemExit(main())
