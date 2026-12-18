#!/usr/bin/env python3
"""Build a per-side semantic index over a corpus root.

Corpus definition (of record, from the txtai spike 2026-12-06): one
document per skill = the full SKILL.md text of each skill directory
under the source root, plus the harness-owned planted control document
when --plant-control is given.

Bloch partitioning is by construction: this builder reads ONLY under
the declared --source root (and the declared planted-control fixture).
Every manifest entry records its source path; validate_index.py audits
that no entry comes from anywhere else. Indexes for different sides
are separate directories and are never merged by any tool here.

Output (one directory): manifest.json (corpus/model/doc provenance,
no volatile fields), docs.json (citation metadata), embeddings.f32
(row-major float32, row order = manifest order, docs sorted by id).
The index is byte-deterministic for a fixed corpus + model: build it
twice and compare sha256 of embeddings.f32 to prove it.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from embedder import Embedder, add_model_args, check_norms  # noqa: E402

HEADING_RE = re.compile(r"^(#{1,6})\s+(.*?)\s*$")


def sha256_file(path: str) -> str:
    h = hashlib.sha256()
    with open(path, "rb") as fh:
        for chunk in iter(lambda: fh.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def parse_frontmatter(text: str) -> tuple[str, str]:
    """Best-effort (name, description) from a leading --- block."""
    name, description = "", ""
    if not text.startswith("---"):
        return name, description
    end = text.find("\n---", 3)
    if end == -1:
        return name, description
    block = text[3:end]
    lines = block.splitlines()
    i = 0
    while i < len(lines):
        line = lines[i]
        if line.startswith("name:"):
            name = line.split(":", 1)[1].strip().strip('"')
        elif line.startswith("description:"):
            value = line.split(":", 1)[1].strip()
            if value in (">", "|", ">-", "|-"):
                parts = []
                i += 1
                while i < len(lines) and (lines[i].startswith(" ") or lines[i].startswith("\t")):
                    parts.append(lines[i].strip())
                    i += 1
                description = " ".join(parts)
                continue
            description = value.strip('"')
        i += 1
    return name, description


def sections_of(text: str) -> list[dict]:
    sections = []
    for lineno, line in enumerate(text.splitlines(), start=1):
        m = HEADING_RE.match(line)
        if m:
            sections.append({"heading": m.group(2), "line": lineno})
    return sections


def collect_documents(source_root: str, plant_control: str | None) -> list[dict]:
    docs = []
    for entry in sorted(os.listdir(source_root)):
        skill_md = os.path.join(source_root, entry, "SKILL.md")
        if os.path.isdir(os.path.join(source_root, entry)) and os.path.isfile(skill_md):
            with open(skill_md, encoding="utf-8") as fh:
                text = fh.read()
            docs.append(
                {"id": entry, "source_path": skill_md, "text": text, "planted": False}
            )
    if plant_control:
        with open(plant_control, encoding="utf-8") as fh:
            text = fh.read()
        docs.append(
            {
                "id": "local-zqx-probe",
                "source_path": plant_control,
                "text": text,
                "planted": True,
            }
        )
    docs.sort(key=lambda d: d["id"])
    return docs


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", required=True, help="corpus root (one side only)")
    parser.add_argument("--out", required=True, help="index output directory")
    parser.add_argument("--corpus-name", required=True)
    parser.add_argument("--side", required=True, help="Bloch side label, e.g. sfw-qompass")
    parser.add_argument(
        "--plant-control",
        default=None,
        help="path to the planted control SKILL.md fixture to include",
    )
    add_model_args(parser)
    args = parser.parse_args()

    source_root = os.path.abspath(args.source)
    docs = collect_documents(source_root, args.plant_control)
    if not docs:
        print(f"no documents under {source_root}", file=sys.stderr)
        return 2

    embedder = Embedder(args.model_dir)
    vectors = embedder.embed([d["text"] for d in docs], batch_size=16)
    norm_err = check_norms(vectors)

    os.makedirs(args.out, exist_ok=True)
    manifest_docs = []
    docs_meta = []
    for d in docs:
        name, description = parse_frontmatter(d["text"])
        manifest_docs.append(
            {
                "id": d["id"],
                "source_path": d["source_path"],
                "source_sha256": sha256_file(d["source_path"]),
                "chars": len(d["text"]),
                "planted_control": d["planted"],
            }
        )
        docs_meta.append(
            {
                "id": d["id"],
                "name": name or d["id"],
                "description": description,
                "source_path": d["source_path"],
                "lines": d["text"].count("\n") + 1,
                "sections": sections_of(d["text"]),
            }
        )
    manifest = {
        "format": "local-semantic-search/index-1",
        "corpus": args.corpus_name,
        "side": args.side,
        "source_root": source_root,
        "planted_control_path": os.path.abspath(args.plant_control)
        if args.plant_control
        else None,
        "model": {
            "name": "sentence-transformers/all-MiniLM-L6-v2",
            "artefact": "onnx/model.onnx",
            "sha256": sha256_file(os.path.join(args.model_dir, "model.onnx")),
            "max_seq_length": 256,
            "pooling": "mean-token, L2-normalized",
            "dim": int(vectors.shape[1]),
        },
        "documents": manifest_docs,
    }
    with open(os.path.join(args.out, "manifest.json"), "w", encoding="utf-8") as fh:
        json.dump(manifest, fh, indent=1, sort_keys=True)
        fh.write("\n")
    with open(os.path.join(args.out, "docs.json"), "w", encoding="utf-8") as fh:
        json.dump(docs_meta, fh, indent=1, sort_keys=True)
        fh.write("\n")
    vectors.astype("<f4").tofile(os.path.join(args.out, "embeddings.f32"))

    emb_hash = sha256_file(os.path.join(args.out, "embeddings.f32"))
    print(f"documents: {len(docs)} (planted control: {sum(1 for d in docs if d['planted'])})")
    print(f"embeddings.f32 sha256: {emb_hash}")
    print(f"max |norm-1|: {norm_err:.3e}")
    print(f"index dir: {args.out}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
