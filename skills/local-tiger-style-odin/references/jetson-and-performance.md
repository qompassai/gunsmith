# Tiger Style for Odin — Jetson, Accelerators, and Performance

Open for Jetson/CUDA/TensorRT work or when making a performance or reproducibility claim.

## Jetson and accelerator ownership

Use a supported Linux ARM64 lane for Orin Nano and AGX Orin, then validate the actual board,
carrier, Jetson Linux/JetPack version, and attached devices. Ordinary aarch64 code generation
is not proof of camera/GPU compatibility. Keep the vendor BSP stack separate from your Arch
workstation's rolling driver packages. See
[NVIDIA JetPack](https://developer.nvidia.com/embedded/jetpack).

Odin selecting an ARM64 CPU target does not compile Odin procedures into CUDA device kernels.
Use a reviewed CUDA/TensorRT adapter: a suitable foreign API, a small C/C++ wrapper, or an
isolated inference worker. Bindings must match the installed headers, libraries, and ABI.
Do not invent a compiler target that combines ARM64 and CUDA.

Assign ownership of device/context handles, models, streams, events, pinned host storage,
device buffers, and output views. An asynchronous launch can return while the GPU still
accesses memory. Require event/completion evidence before reusing/freeing that memory or
resetting its scratch arena. Check asynchronous error reporting at the appropriate completion
boundary as well as the immediate launch result.

A cancelled request may stop publication without stopping an already executing kernel.
Keep its buffers alive until the accelerator contract permits release. Where a driver call
cannot be reliably bounded or recovered, process isolation can be preferable to in-process
fault coupling; termination still needs a tested hardware/runtime recovery policy.

Do not assume serialized TensorRT engines move between workstation GPUs and Jetson boards.
Record model/engine hash, runtime, GPU compatibility settings, and build provenance; apply
only documented compatibility modes. See
[TensorRT support](https://docs.nvidia.com/deeplearning/tensorrt/latest/getting-started/support-matrix.html).

Budget actual board memory, including model weights, activation/workspace storage, shared
CPU/GPU buffers, queues, allocator overhead, and other services:

$$
M_{live} \le M_{shared} + Q M_{queued,max}
+ W(M_{input,max} + M_{output,max} + M_{scratch,max}) + M_{accelerator}.
$$

Identify physically shared storage to avoid double-counting. Set admission limits below the
measured safe ceiling. Test temperature/power throttling, peak concurrency, missing devices,
low memory, network loss, worker restart, and power-loss recovery on each claimed board class.
Do not tune power/clock settings in production without an explicit measured deployment policy.

## Performance and reproducibility

Prefer bounded batching, contiguous data, reduced copying, and allocator lifetime design
before low-level tricks. Data-oriented layout should match measured access patterns; structure
of arrays is not automatically faster than array of structures.

Measure throughput and latency distributions, resident memory, temporary peaks, CPU/GPU
utilization, startup, and power where relevant. Include rejected inputs and sustained load.
Record compiler revision, optimization flags, CPU features, linker, dataset, SDK, board,
cooling, and power mode. A short burst on a cool board is not a steady-state service benchmark.

Use explicit scalar fallbacks or distinct builds for optional instruction sets. Validate
alignment rather than assuming an x86-friendly access is valid or efficient on ARM64. Avoid
assuming identical floating-point reductions, FMA behavior, or denormal treatment across
compilers/devices; define the numerical acceptance contract.

Use deterministic traversal/order where it affects persisted output, diagnostics, or tests.
Seed generated tests explicitly and retain reproducing cases. Reproducibility also includes
protocol schemas, model versions, and native SDK artifacts, not only source revision.
