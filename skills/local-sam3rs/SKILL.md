---
name: local-sam3rs
description: >-
  sam3rs, the estate's SAM 3 segmentation rung (Rust seat over the
  pinned model weights) — RETIRED from primo /opt on 2026-12-16 and
  published whole to Hugging Face (qompass/sam3rs). This skill is
  the revival path: fetch the seat + weights from HF, verify
  against the repo's MANIFEST.sha256, reinstall, and run under the
  primo CUDA device law (PCI_BUS_ID order, verify the device BY
  NAME), with the self-check of record (planted-disc IoU 0.9882).
  Use when a lane needs segmentation masks from sam3rs, revives
  the seat, runs its self-check, or cites its verified surface.
  Trigger keywords: sam3rs, SAM 3, seat, selfcheck, IoU,
  segment-text, CUDA_DEVICE_ORDER, revival.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# sam3rs — SAM 3 seat (RETIRED locally; HF is the home of record)

## State of record — 2026-12-16

- The primo seat at `/opt/sam3rs` was **retired 2026-12-16**
  (Owner ruling: upload to Hugging Face, then remove the local).
  The seat's contents were removed; the empty `/opt/sam3rs`
  directory shell remains pending an Owner `sudo rmdir` (the
  directory is read-only and `/opt` is root-owned).
- **Home of record: https://huggingface.co/qompass/sam3rs**
  (public, qompass org). The complete tree — 293 files,
  3,751,709,055 B — is published there: `weights/` (safetensors
  + vocab + merges + the SAM License text at
  `weights/LICENSE-SAM.txt`), `seat/` (examples, harness, proof,
  selfcheck, assets, logs, specs incl. the agent card, bin),
  repo card `README.md`, `LICENSE-APACHE-2.0.txt`, and
  `MANIFEST.sha256`. Final batch commit:
  `6bdefe227f81027a6b9b431920e54564f6342811`. Read-back verified
  2026-12-16: all 293 names present, weights size
  3,439,938,512 B and sha256 `6d06f0a5…` matching the manifest,
  all LFS hashes and sampled file hashes verified.

## Revival

1. Download the repo tree from HF (weights are Meta SAM 3 under
   the SAM License — §1(b)(i): the licence text must accompany
   any redistribution; it ships in the repo at
   `weights/LICENSE-SAM.txt`).
2. Verify every file against the repo's `MANIFEST.sha256`
   before first load; run the estate model gates
   (gguf-radar / model_gate) per standing intake discipline.
3. Reinstall as a directory install at `/opt/sam3rs` (Owner act
   — `/opt` is root-owned). Seat binary: `bin/seat` in the repo
   tree (crate sam3rs 0.4.0, upstream SAM 3 source at `0ff21ce`,
   Apache-2.0). Weights of record: `weights/model.safetensors`,
   sha256 `6d06f0a5…`.

## Surface (of the revived seat)

`seat run|selfcheck|segment-text`, flags `--model`,
`--device`, `--precision`. Self-check of record:
planted-disc IoU **0.9881607841889183**, reproduced
bit-identical from the /opt seat on 2026-12-08 (T-SAM3RS
trial); the part-segmentation case matched exactly.

## Device law (primo)

Always run with `CUDA_DEVICE_ORDER=PCI_BUS_ID` and
verify the device BY NAME in the run output: under PCI
order, ordinal 0 is the RTX 4070 Laptop and ordinal 1
is the RTX A6000. The A6000 is the seat's working card.
Hardware bounds from the adoption record: RTX 2080 is
blocked hard (PTX floor compute_80); RTX 4090 works by
spec; Jetson targets need JetPack 7.2 + an ARM64 build
(unverified).
