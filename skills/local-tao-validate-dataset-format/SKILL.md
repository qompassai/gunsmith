---
name: local-tao-validate-dataset-format
description: Treat a dataset's validator as the specification of its format — write the validator first, version it with the dataset, and let no producer claim conformance it hasn't passed. Use when creating, converting, or accepting a dataset for estate training or evaluation.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `tao-validate-dataset-format` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43); per-skill licence not visible in the portion reviewed — repo-level Apache-2.0 (code) / CC-BY-4.0 (docs) applies. The source skill's one flagged line — `pip install nvidia-tao-daft` — is not carried over; the validator is estate-written. -->

# The validator is the spec

Prose format descriptions drift; validators don't. For every estate dataset format:

## Write the validator first

The validator encodes, mechanically: required fields and types; value ranges and enumerations; cross-field invariants (counts that must reconcile, references that must resolve, geometry that must agree); file-level rules (naming, pairing, checksums). Anything the format promises that the validator cannot check is marked as an unchecked promise in the format's record — honesty about the gap is part of the spec.

## Version together

Dataset, validator, and format name version as one unit. A dataset produced under validator v2 is never described with v1's claims. Conversions between formats ship with a validator run on both sides and a loss report (what the target format cannot express).

## Acceptance rule

A dataset enters a training or eval pipeline only with a passing validator report attached to its record: validator version, dataset hash, counts checked, failures (must be zero), and unchecked promises. "It looks right" and a spot-check of three examples are not acceptance — the estate's census rule (two reconciled enumerations) is the same instinct applied to counts.

## Adversarial duty

The validator itself gets hostile fixtures: truncated files, swapped fields, off-by-one counts, duplicate keys, plausible-but-wrong values. A validator that has never failed a fixture is assumed not to check anything.
