---
name: local-cuda-python
description: Write Python GPU code the cuda.core way (Program, launch, Device, Stream) with cuda-pathfinder for headers/libraries — for estate Python-side CUDA work around PyTorch inference, whisper, and Clef. Use instead of PyCUDA idioms or hard-coded CUDA paths.
metadata:
  content_label: sfw
---

<!-- Provenance: adapted from NVIDIA skill `cuda-python` (github.com/NVIDIA/skills @ 1c25de31e8c7b7beadace9a26f6d733c0cb90b43), licence Apache-2.0. Re-authored in estate form: the source skill's bare pip/conda install lines are replaced by the estate package-intake gate, and its clone-the-repo suggestion is dropped. -->

# CUDA Python, estate form

## Rules

- Prefer `cuda.core` (Program / launch / Device / Stream) over raw `cuda.bindings` calls; drop to bindings only for a named gap.
- Never hard-code `/usr/local/cuda` or a toolkit path. Locate headers and libraries through cuda-pathfinder; on primo the toolkit is CUDA 13 (CUDARC_CUDA_VERSION=13040) — code that assumes 12.x paths is wrong here.
- Check every bindings return: the bindings layer returns (err, result) tuples, and an unchecked err is a silent failure that surfaces three calls later as garbage.
- Interop: share memory with PyTorch/CuPy through the documented interop surface (DLPack / `__cuda_array_interface__`), never by copying pointers out of reprs or private attributes.

## Package intake (estate gate, replaces any install line)

Installing `cuda-core` / `cuda-bindings` / `cuda-pathfinder` is a package act: it goes through the estate's normal package authorisation for the target environment, pinned to the CUDA 13 line (`cuda-core[cu13]` class), and is recorded in the lane record. Never install from inside a debugging session to "just try it".

## Primo facts

- torch enumerates the A6000 as cuda:0 under default order (opposite nvidia-smi). Python code that selects devices by nvidia-smi index is wrong; select by name/UUID or set `CUDA_DEVICE_ORDER=PCI_BUS_ID` before interpreter start when the code assumes PCI order.
- The 4070 Laptop has 8 GB — any test that must fit the small card says so and bounds its allocations.

## Procedure

1. State the interop partners (torch? CuPy? none) and the device-selection rule before writing code.
2. Write the cuda.core path; keep bindings use behind one wrapper with error checks.
3. Verify: run on both cards where the code is device-sensitive; assert the device name at start-up in the test, not in production prints.
