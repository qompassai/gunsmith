---
name: local-tao-finetune-huggingface-model
description: Fine-tune a Hugging Face model with estate discipline — research the model's current recommended route before writing code, pass a 1-step smoke gate before any real run, recover from errors with minimal changes, and emit a rerun script that reproduces the run exactly. Use for estate fine-tuning work (LoRA/SFT) on primo.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `tao-finetune-huggingface-model` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. Two source behaviours are deliberately NOT carried over: its NGC-container execution route, and its default `push_to_hub=True` — estate checkpoints stay local unless a publish act is separately authorised. -->

# HF fine-tune discipline

## 1. Research before code

Model cards and recipes move. Before writing training code, read the model's current documentation and the library's current recommended path (versions pinned in the record). Training code written from memory against a moved API wastes the run; the research step is minutes, the wasted run is hours.

## 2. The 1-step smoke gate

Before any real run: exactly one training step (or the smallest step the framework allows) on real data, end to end — data loading, forward, backward, optimiser step, checkpoint write, checkpoint load. The smoke gate exists to kill environment, shape, dtype, and serialisation bugs at minute cost. A run that has not passed its smoke gate does not get a GPU-hour budget.

## 3. Minimal-change error recovery

When a run fails: change one thing, the smallest thing the error implicates, and record the change. Wholesale rewrites after a failure destroy the evidence of what was wrong and usually import a second bug. If three minimal changes fail, stop and re-derive from the error, not from the last change.

## 4. Rerun emission

Every completed run emits a rerun script: the exact command, environment, data paths/hashes, and seed that produced it. The script is the reproducibility claim; a run that cannot be re-emitted was not recorded well enough to trust.

## Estate gates

Model intake first (estate model gates before any load); checkpoints land in the task's own tree with hashes; publishing anything to the Hub is a separate authorised act, never a training-script default.
