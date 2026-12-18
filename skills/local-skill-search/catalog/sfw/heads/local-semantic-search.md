---
name: local-semantic-search
description: "Estate-native semantic search over estate corpora: find the governing skill (or, later, record) when the asker's words are not the document's words. Per-side indexes under Bloch partitioning — an index is built from one side's corpus only, a query runs against exactly one index, indexes are never merged. Every hit carries a citation (source path + section location). Use when keyword search / muse.skill_search phrasing fails because the user describes the need instead of naming the thing — the paraphrase class, where this route scored 3/3 at rank 1 against rg's 0/3 in the founding spike. Keyword search is NOT broken: on standard questions both routes score identically; reach for this when the vocabulary gap is the problem."
content_label: sfw
---


# Semantic Search — estate-native, per-side, cited

## Purpose

One job: retrieve the right estate document when the query's
vocabulary does not match the document's vocabulary. The founding
evidence is the txtai spike (2026-12-06): over the custom-skills
corpus, semantic and keyword search tied on standard questions
(10/10 each at rank 1), and semantic won the paraphrase class
outright (3/3 vs 0/3 at rank 1 — keyword search missed the top-5
entirely). This skill is the estate-native build of that shape:
txtai itself stays in its primo seat as the evaluation bench and is
**never a runtime dependency** here.


## Deeper in this skill (generated index)

- full text: ~/workspace/custom-skills/local-semantic-search/SKILL.md (~1906 est. tokens)
- fixtures/questions.json — 3648 bytes
- fixtures/zqx-probe/SKILL.md — 571 bytes
- scripts/build_index.py — 6889 bytes
- scripts/embedder.py — 8813 bytes
- scripts/query_index.py — 4716 bytes
- scripts/requirements.txt — 33 bytes
- scripts/validate_index.py — 7564 bytes
