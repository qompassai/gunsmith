#!/usr/bin/env python3
"""Shared embedding runtime for local-semantic-search.

Pure-stdlib BERT WordPiece tokenizer (uncased, per the model's own
tokenizer_config.json: do_lower_case=true, tokenize_chinese_chars=true)
plus an ONNX Runtime session over the pinned, gate-PASS embedding model
(sentence-transformers/all-MiniLM-L6-v2, onnx/model.onnx).

Semantics replicate sentence-transformers for this model, from the
model repo's own config files:
  - sentence_bert_config.json: max_seq_length = 256 (incl. specials)
  - 1_Pooling/config.json: mean-token pooling, no CLS/max pooling
  - modules.json: Transformer -> Pooling -> Normalize (L2)

Determinism: single-threaded ORT session, fixed batch handling by the
callers, sorted inputs. Same text in -> same float32 vector out.

Runtime: requires onnxruntime (pinned, see requirements.txt). Everything
else is Python stdlib. Model files are NOT loaded from the network:
--model-dir must point at local, gate-verified artefacts.
"""

from __future__ import annotations

import argparse
import math
import os
import unicodedata

import numpy as np

MAX_SEQ_LENGTH = 256  # sentence_bert_config.json of the model repo
EMBED_DIM = 384  # 1_Pooling/config.json word_embedding_dimension
MAX_WORD_CHARS = 100  # BERT WordPiece limit (HF BertTokenizer)

SPECIALS = ("[PAD]", "[UNK]", "[CLS]", "[SEP]", "[MASK]")


def _is_whitespace(char: str) -> bool:
    if char in " \t\n\r":
        return True
    return unicodedata.category(char) == "Zs"


def _is_control(char: str) -> bool:
    if char in "\t\n\r":
        return False
    return unicodedata.category(char).startswith("C")


def _is_punctuation(char: str) -> bool:
    cp = ord(char)
    if (33 <= cp <= 47) or (58 <= cp <= 64) or (91 <= cp <= 96) or (123 <= cp <= 126):
        return True
    return unicodedata.category(char).startswith("P")


def _is_chinese_char(cp: int) -> bool:
    return (
        (0x4E00 <= cp <= 0x9FFF)
        or (0x3400 <= cp <= 0x4DBF)
        or (0x20000 <= cp <= 0x2A6DF)
        or (0x2A700 <= cp <= 0x2B73F)
        or (0x2B740 <= cp <= 0x2B81F)
        or (0x2B820 <= cp <= 0x2CEAF)
        or (0xF900 <= cp <= 0xFAFF)
        or (0x2F800 <= cp <= 0x2FA1F)
    )


def _strip_accents(text: str) -> str:
    return "".join(
        ch for ch in unicodedata.normalize("NFD", text)
        if unicodedata.category(ch) != "Mn"
    )


class WordPieceTokenizer:
    """BERT uncased basic + WordPiece tokenization, stdlib only."""

    def __init__(self, vocab_path: str):
        self.vocab: dict[str, int] = {}
        with open(vocab_path, encoding="utf-8") as fh:
            for idx, line in enumerate(fh):
                self.vocab[line.rstrip("\n")] = idx
        for tok in SPECIALS:
            if tok not in self.vocab:
                raise ValueError(f"vocab missing special token {tok}")
        self.pad_id = self.vocab["[PAD]"]
        self.unk_id = self.vocab["[UNK]"]
        self.cls_id = self.vocab["[CLS]"]
        self.sep_id = self.vocab["[SEP]"]
        self.never_split = set(SPECIALS)

    def _basic_tokenize(self, text: str) -> list[str]:
        # clean control chars, pad CJK chars with spaces
        cleaned = []
        for ch in text:
            if _is_control(ch):
                continue
            cleaned.append(ch if not _is_whitespace(ch) else " ")
        text = "".join(cleaned)
        spaced = []
        for ch in text:
            if _is_chinese_char(ord(ch)):
                spaced.append(" ")
                spaced.append(ch)
                spaced.append(" ")
            else:
                spaced.append(ch)
        tokens: list[str] = []
        for token in "".join(spaced).split():
            if token in self.never_split:
                tokens.append(token)
                continue
            token = _strip_accents(token.lower())
            run: list[str] = []
            for ch in token:
                if _is_punctuation(ch):
                    if run:
                        tokens.append("".join(run))
                        run = []
                    tokens.append(ch)
                else:
                    run.append(ch)
            if run:
                tokens.append("".join(run))
        return tokens

    def _wordpiece(self, token: str) -> list[str]:
        if len(token) > MAX_WORD_CHARS:
            return ["[UNK]"]
        output: list[str] = []
        start = 0
        while start < len(token):
            end = len(token)
            current = None
            while start < end:
                substr = token[start:end]
                if start > 0:
                    substr = "##" + substr
                if substr in self.vocab:
                    current = substr
                    break
                end -= 1
            if current is None:
                return ["[UNK]"]
            output.append(current)
            start = end
        return output

    def tokenize(self, text: str) -> list[str]:
        pieces: list[str] = []
        for token in self._basic_tokenize(text):
            if token in self.never_split:
                pieces.append(token)
            else:
                pieces.extend(self._wordpiece(token))
        return pieces

    def encode(self, text: str) -> list[int]:
        pieces = self.tokenize(text)
        ids = [self.vocab[p] for p in pieces]
        ids = ids[: MAX_SEQ_LENGTH - 2]
        return [self.cls_id] + ids + [self.sep_id]


class Embedder:
    """ONNX Runtime session wrapper: texts -> L2-normalized mean-pooled vectors."""

    def __init__(self, model_dir: str):
        import onnxruntime as ort

        model_path = os.path.join(model_dir, "model.onnx")
        vocab_path = os.path.join(model_dir, "vocab.txt")
        self.tokenizer = WordPieceTokenizer(vocab_path)
        opts = ort.SessionOptions()
        opts.intra_op_num_threads = 1
        opts.inter_op_num_threads = 1
        opts.execution_mode = ort.ExecutionMode.ORT_SEQUENTIAL
        self.session = ort.InferenceSession(
            model_path, sess_options=opts, providers=["CPUExecutionProvider"]
        )
        self.input_names = [i.name for i in self.session.get_inputs()]
        self.output_name = self.session.get_outputs()[0].name

    def embed_batch(self, texts: list[str]) -> np.ndarray:
        encoded = [self.tokenizer.encode(t) for t in texts]
        maxlen = max(len(e) for e in encoded)
        batch = len(encoded)
        input_ids = np.full((batch, maxlen), self.tokenizer.pad_id, dtype=np.int64)
        attention = np.zeros((batch, maxlen), dtype=np.int64)
        for row, ids in enumerate(encoded):
            input_ids[row, : len(ids)] = ids
            attention[row, : len(ids)] = 1
        feeds = {}
        for name in self.input_names:
            if name == "input_ids":
                feeds[name] = input_ids
            elif name == "attention_mask":
                feeds[name] = attention
            elif name == "token_type_ids":
                feeds[name] = np.zeros((batch, maxlen), dtype=np.int64)
            else:
                raise ValueError(f"unexpected model input {name}")
        token_embeddings = self.session.run([self.output_name], feeds)[0]
        mask = attention.astype(np.float64)
        summed = (token_embeddings * mask[:, :, None]).sum(axis=1)
        counts = np.maximum(mask.sum(axis=1), 1.0)
        pooled = (summed / counts[:, None]).astype(np.float32)
        norms = np.linalg.norm(pooled, axis=1, keepdims=True)
        norms = np.where(norms == 0.0, 1.0, norms)
        return (pooled / norms).astype(np.float32)

    def embed(self, texts: list[str], batch_size: int = 16) -> np.ndarray:
        out = []
        for i in range(0, len(texts), batch_size):
            out.append(self.embed_batch(texts[i : i + batch_size]))
        return np.vstack(out) if out else np.zeros((0, EMBED_DIM), dtype=np.float32)


def check_norms(vectors: np.ndarray) -> float:
    """Max |norm - 1| over rows; a sanity signal for the pooling code."""
    norms = np.linalg.norm(vectors.astype(np.float64), axis=1)
    return float(np.max(np.abs(norms - 1.0))) if len(norms) else 0.0


def cosine_topk(query_vec: np.ndarray, matrix: np.ndarray, k: int) -> list[tuple[int, float]]:
    scores = matrix @ query_vec.astype(np.float32)
    order = sorted(range(len(scores)), key=lambda i: (-float(scores[i]), i))
    return [(i, float(scores[i])) for i in order[:k]]


def add_model_args(parser: argparse.ArgumentParser) -> None:
    parser.add_argument(
        "--model-dir",
        default=os.environ.get(
            "SEMSEARCH_MODEL_DIR",
            os.path.expanduser("~/workspace/txtai-build-20261206/model"),
        ),
        help="directory holding gate-PASS model.onnx + vocab.txt "
        "(default: $SEMSEARCH_MODEL_DIR or the build lane's model dir)",
    )
