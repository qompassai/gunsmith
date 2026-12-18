---
name: local-model-gate
description: >-
  Run the estate model gate (model_gate.py) from its /opt install:
  static analysis of non-GGUF model artefacts (safetensors, PyTorch
  pickle/zip checkpoints, raw pickles, ONNX, CTranslate2, Parquet —
  single files or shard-set directories) BEFORE first load,
  the PASS/FAIL/SUSPICIOUS verdict law, quarantine by move, and
  the GGUF deferral to gguf-radar. Use when a model artefact
  enters the estate, when a gate verdict needs citing, or when
  checking the gate's version and control batteries. Trigger
  keywords: model-gate, model_gate.py, intake gate, SUSPICIOUS,
  quarantine, control battery.
metadata:
  origin_lane: qompassai
  content_label: sfw
---

# model-gate — model artefact intake gate (install of record)

## Install of record (/opt) — 2026-12-08

- Gate: `/opt/model-gate/bin/model_gate.py`, **v1.4**
  (sha256 `1d28dae5…`; v1.3 `005439fc…` superseded
  2026-12-08, preserved in the source seat as
  `model_gate_v13.py`), stdlib-only Python; invoke as
  `python3 /opt/model-gate/bin/model_gate.py PATH`.
  PATH may be a directory: set mode scans every `.parquet`
  in it (recursively) and adds schema-identity and split
  accounting findings. Artefacts are never unpickled or
  loaded by the gate.
- Specs of record: `/opt/model-gate/specs/` carries the
  control batteries (families A + B, the CT2 case, the
  benign/poisoned control trees, the planted Parquet
  controls in `controls-parquet/`,
  `control_battery_v14.py`) and the GGUF-deferral
  fixtures. Card: `/opt/model-gate/specs/agent-card.json`
  (version 1.4). No config artefacts by design; no
  server.json (CLI binding on the card).
- Parquet adjudication (v1.4): footer-level checks (PAR1
  magics, footer length, exact metadata consumption,
  schema/chunk consistency, row counts, statistics
  sanity; `created_by` + format version in the verdict)
  plus a byte-array payload scan at codec-free positions
  (dictionary pages, UNCOMPRESSED/GZIP data pages of
  required columns) — pickle/Java/executable payloads
  FAIL. ZSTD/SNAPPY/LZ4 chunks and optional/nested-column
  data pages are metadata-adjudicated only, and every
  affected file prints `parquet-payload-scan-limited` —
  the limit is named, never silent. Split row totals are
  measured and printed UNVERIFIED against dataset cards
  (the gate does not parse cards). Live trial of record:
  CAS-600K, 82/82 shards PASS, set PASS
  (`~/workspace/model-gate-parquet-20261208/RECORD.md`).

## Verdict law

Verdicts: **PASS loads; FAIL/SUSPICIOUS blocks loading,
serving, and agent use.** Blocked artefacts are
quarantined by MOVE, never deleted on scan authority
alone; sanitize-then-rescan is the cure path. GGUF
artefacts are deferred to gguf-radar (see
local-gguf-radar); a no-radar environment fails closed.
Gate trial of record (T-GATES, 2026-12-08, from the /opt
install): 35 direct controls, 0 mismatches (families
A + B, GGUF deferral legs, the fail-closed no-radar
leg). Battery of record since v1.4:
`control_battery_v14.py` (standing v1.3 battery +
no-unblock invariant vs v1.3 + the planted Parquet
controls), all three parts PASS on the candidate and on
the installed file. A gate change that does not re-run
both control families plus the deferral controls is
UNVERIFIED. The
same gate is folded into fathom as
`scan_model_artifact` (see local-fathom).
