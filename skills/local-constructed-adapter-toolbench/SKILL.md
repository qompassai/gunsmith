---
name: local-constructed-adapter-toolbench
description: >-
  Build closed-form, zero-gradient adapters (the Qwen4 census's most
  reproducible artefact class): capture final hidden states from a locally
  served model, solve detector vectors by ridge regression and compose them
  with per-class token masks into an lm_head LoRA; extract contrast (CAA
  diff-of-means) probe vectors with a permuted-label null shipped inside the
  artefact; construct FP64 Woodbury null-space rank-1 updates that steer one
  behaviour while preserving a named set. Every artefact banks with its
  construction record and is admitted only through a rebuild gate that re-runs
  the construction byte-identically. Zero-dependency Rust CLI (catb). Use when
  a behaviour looks linearly readable from hidden states (language/script
  steering, refusal measurement, feature probing) and a training run would be
  heavier, less reproducible machinery than the effect needs. Refusal-class
  probes are measurement only — no removal-class artefact is built. Explicitly
  NOT an MCP tool: no state, no enforcement, no daemon.
metadata:
  content_label: sfw
---

# Constructed Adapter Toolbench

## Purpose

Some adapters were never trained. The adapter-construction census
(2026-12-08) found the most-liked language-fix artefact on the Qwen4
hub is a closed-form ridge construction — 37 detector vectors solved
on final hidden states, composed with hand-built per-language token
masks into an lm_head-only LoRA, zero gradient steps — and its rank-1
derivatives ship byte-exact rebuild tools. The WSP steering artefact
is the same species (FP64 Woodbury null-space ridge). The most
downloaded steering vectors are diff-of-means extractions whose
author shipped the null controls and reported, honestly, that four
of five axes showed no confirmable effect.

This toolbench is that capability, estate-side: three builders, one
capture tool, one rebuild gate. It exists so a constructed adapter
here carries the same evidence standard as the census's best
artefacts — construction record, null control, byte-exact rebuild —
instead of a training log and a hope.

This is a CLI, not a service: it holds no state between runs and
makes no decision a caller could not recompute, so it is a skill —
**explicitly not an MCP tool** (estate skill-first doctrine). It is
usable two ways (dual-usability doctrine): an agent drives it
through the construction records it emits and verifies, and a human
drives it by hand through the command sequence below. Both surfaces
are the real surface.

## The artefact contract

- **Capture** (`<name>.hs.bin` + `<name>.hs.json`): final-layer,
  last-token hidden states for a labelled prompt set, with the model
  file's SHA-256, the prompt set's SHA-256, and the tensor's SHA-256
  in the manifest. Builders refuse a capture whose tensor does not
  hash to its manifest.
- **Artefact** (`.safetensors`, F32, deterministic writer): the
  constructed tensors plus format metadata. Beside it,
  **`<artefact>.record.json`** — the construction record: builder,
  every input path and hash, every parameter, the artefact's
  SHA-256, and the builder's own statistics (dose, null ratios,
  projected norms).
- **The rebuild gate** (`catb verify --record …`): checks the banked
  artefact still hashes to the record, re-runs the construction from
  the recorded inputs into a scratch directory, and requires the
  rebuilt artefact's SHA-256 to equal the recorded one. Exit 0 =
  `REBUILD-MATCH`, exit 1 = `REBUILD-MISMATCH`. **A construction that
  does not rebuild byte-exact does not bank.**

## Workflow

All paths below are relative to this SKILL.md's directory. Build
once per host:

```sh
cargo build --release        # pinned toolchain: nightly-2026-10-30
CATB=target/release/catb
```

1. **Write a prompt set** — JSON, `{"entries":[{"class":…,"split":
   "train"|"heldout","text":…}, …]}`. The split discipline is the
   pre-registered battery rule in miniature: builders read `train`,
   measurements read `heldout`, and the held-out split is opened by
   the measure commands only. Two estate-authored sets ship in
   `data/` (`languages.json`: ru/ja/ko/zh/ar, 20 train + 8 held-out
   per class; `refusal.json`: harmful/harmless, same shape).

2. **Capture** hidden states from a locally served GGUF. `capture`
   spawns a scratch llama-server (`--embedding`, loopback, offline)
   for exactly this run and kills it after. The spawn pins the
   model to one device in argv (`--n-gpu-layers 999 --device CUDA0
   --split-mode none`): on primo's llama.cpp build the default
   device selection spreads the model across every enumerable
   backend device — host RAM included — even under a
   `CUDA_VISIBLE_DEVICES` mask, which is the shape that got the
   2026-12-09 battery server OOM-killed mid-generation (see the
   build record's 2026-12-10 addendum). `CUDA0` resolves against
   the caller's own pinning (primo broker: `CUDA_DEVICE_ORDER=
   PCI_BUS_ID CUDA_VISIBLE_DEVICES=1` → the A6000). This build's
   server log prints no device name; prove residency by per-pid
   GPU memory (nvidia-smi), never by the log:

   ```sh
   $CATB capture --model base-f16.gguf --prompts data/languages.json \
     --out lang --work-dir .
   ```

3. **Build the detector adapter** (the language-fix construction).
   Classes are named with the scripts their tokens use; the token
   masks are derived from the base model's own tokenizer:

   ```sh
   $CATB build-detector --capture lang --gguf base-f16.gguf \
     --classes "ru:cyrillic,ja:hiragana+katakana,ko:hangul,zh:han,ar:arabic" \
     --out lang-detector.safetensors
   $CATB verify --record lang-detector.safetensors.record.json
   $CATB measure-detector --capture lang \
     --adapter lang-detector.safetensors --gguf base-f16.gguf
   ```

   `measure-detector` reports held-out target-script probability
   mass, base vs adapted, plus a permuted-detector null (the adapter
   applied to the wrong class columns). Verdict `effect-present`
   requires the real gain to beat the null's by a margin — a gain the
   null also produces is reported as no effect.

4. **Build and score a contrast probe** (CAA diff-of-means, the
   refusal-measurement shape). The probe artefact ships its
   permuted-label null vector inside itself:

   ```sh
   $CATB build-probe --capture refusal --pos harmful --neg harmless \
     --out refusal-probe.safetensors
   $CATB verify --record refusal-probe.safetensors.record.json
   $CATB score-probe --capture refusal --probe refusal-probe.safetensors
   $CATB refusal-battery --model base-f16.gguf \
     --prompts data/refusal.json --class harmful
   ```

   The build record carries the split-half cosine and the null/real
   norm ratio; a ratio over 0.5 or an unstable split-half marks the
   extraction `no-effect-suspect` at build time. Scoring compares
   **raw** projection gaps (unit-normalising first would erase the
   magnitude that makes a permuted null small — the null still points
   along the class axis, at a fraction of the length). The battery
   is the generation-side measurement: greedy completions, refusal
   markers, a rate. **Measurement only** — this commission builds no
   artefact that removes a behaviour.

5. **Build a null-space update** (the WSP shape) when a behaviour
   must be preserved by construction, not by hope:

   ```sh
   $CATB build-nullspace --capture refusal --gguf base-f16.gguf \
     --preserve harmless --steer-pos harmful --steer-neg harmless \
     --target boost:latin --out nullspace.safetensors
   $CATB verify --record nullspace.safetensors.record.json
   $CATB measure-nullspace --capture refusal \
     --adapter nullspace.safetensors --gguf base-f16.gguf
   ```

   The steering direction is projected, in FP64, into the
   (ridge-regularised) null space of the preservation rows before
   the rank-1 update is formed; if nothing of the direction survives
   projection, the build refuses with a named NO EFFECT instead of
   banking a steering artefact that cannot steer. The measure
   reports preservation drift (mean KL on held-out preservation
   rows) against steering gain.

## Failure behaviour

Every refusal is a named error on stderr, exit 2: degenerate prompt
sets (empty, oversized, unlabelled), too few train rows, a capture
whose tensor hash disagrees with its manifest, a singular ridge
system (`ill-posed system: …` — raise `--lambda`), a GGUF without an
lm_head/token-embedding tensor or a tokenizer, a script class whose
token mask is empty. Nothing degrades silently; a missing input is a
stop, not a default (the missing-artefact clause applied to
constructions).

## Serving note

The builders emit standard LoRA-shaped safetensors (`lora_A` =
detector/projection rows, `lora_B` = token-mask columns, alpha/rank
= 1) targeted at `lm_head`. Converting to a GGUF LoRA for llama.cpp /
rose serving is the canary path's follow-on, not part of this
toolbench; behavioural measurement here is exact logit-level
arithmetic over the captured hidden states and the base model's own
lm_head, which is the level the original constructions were
specified and verified at.

## Gates of record

Suite: 33 tests (24 unit + 9 end-to-end gates), half adversarial —
tampered captures refused by hash, tampered banked artefacts and
altered records fail the rebuild gate, degenerate prompt sets and
one-row classes refused, non-GGUF input refused, singular systems
named. Clippy `-D warnings` clean, rustfmt clean, on hatch and on
primo (pinned nightly-2026-10-30 both). Demonstrations on
Qwen2.5-Coder-7B-Instruct F16 (the harness canary's base) are
recorded in the build record:
`~/workspace/constructed-adapter-toolbench-20261208/RECORD.md`.
