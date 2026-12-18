# Kotlin platforms, architecture, and deployment — detail

Detail for `TIGER_STYLE_KOTLIN.md`. Open when choosing a target, laying out
modules, crossing an OS boundary, deploying to Jetson/aarch64, or claiming
release support for a lane. Target support is a dated snapshot (reviewed
2026-10-15), not a perpetual guarantee; recheck the linked official tables
for the exact release in use. Official tables:
[KMP platform status](https://kotlinlang.org/docs/multiplatform/supported-platforms.html),
[Compose compatibility](https://kotlinlang.org/docs/multiplatform/compose-compatibility-and-versioning.html),
[Native targets and hosts](https://kotlinlang.org/docs/native-target-support.html),
[desktop distributions](https://kotlinlang.org/docs/multiplatform/compose-native-distribution.html).

## Deployment targets

| Deployment | Starting implementation | Required evidence |
| --- | --- | --- |
| Windows x86-64 | Kotlin/JVM service or Compose desktop client | Matching JRE, native dependencies, installer, Windows behavior |
| Windows ARM64 | JVM/Compose route supported by the selected release | ARM64 JRE and every native component; x86 emulation is a separate lane |
| Linux x86-64 | Kotlin/JVM service; Compose desktop where needed | libc baseline, native libraries, X11/Wayland behavior if graphical |
| Linux aarch64 / Jetson | Headless Kotlin/JVM service first; `linuxArm64` native only for a demonstrated need | ARM64 runtime, board integration, memory/thermal tests |
| macOS Apple Silicon | JVM desktop or Kotlin/Native component | Apple SDK, signing, packaging, native dependencies |
| macOS Intel | Explicit compatibility lane | Verify the exact Kotlin/Compose release; do not assume new releases retain this target |
| Android phones/tablets | Kotlin Android with Android UI tooling or Compose Multiplatform | Android API level, lifecycle, ABI-specific native libraries, real-device tests |
| iPhone/iPad | Kotlin Multiplatform shared logic and a supported iOS UI integration | macOS/Xcode build, simulator plus signed physical-device testing |
| Browser / phone browser | Kotlin/JS, or Kotlin/Wasm with compatible UI and browser baseline | Browser support, accessibility, asset delivery, fallback strategy |

## Full-stack layers

| Layer | Recommended responsibility | Boundary rule |
| --- | --- | --- |
| Kotlin clients | UI, local state, offline queue, accessibility | Treat server responses and restored state as untrusted input |
| Shared Kotlin domain | Validation, domain types, state transitions | No desktop-only APIs in common source sets |
| Kotlin/JVM service | HTTP/API transport, authorization, persistence orchestration | Validate authorization for each resource and operation |
| Rust or Odin worker | Native compute, device I/O, bounded transformations | Versioned IPC first; narrow C ABI when in-process cost is justified |
| Jetson accelerator worker | GPU/model ownership and bounded inference admission | Keep CUDA/TensorRT dependencies out of ordinary clients |
| Lua tooling | Editor/build automation or reviewed extension contracts | Explicit capabilities; language embedding alone is not a sandbox |

```mermaid
flowchart TD
    C["Desktop and phone clients"] --> A["Kotlin API service"]
    A --> D["Transactional data store"]
    A --> Q["Bounded job queue"]
    Q --> W["Rust or Odin worker"]
    W --> G["Jetson GPU adapter"]
    W --> D
```

Clients access the API. The API authorizes and admits jobs. Workers own execution and publish
results; the GPU adapter is specific to the selected Jetson software stack. A small deployment
may keep the API and queue in one process while retaining these ownership boundaries.

## Example repository split

Directory names are architecture examples, not automatically generated
Gradle source sets.

| Directory/module | Contents |
| --- | --- |
| `shared/domain` | Common Kotlin types and pure operations |
| `shared/protocol` | Versioned DTOs and codecs with limits |
| `clients/android`, `clients/ios`, `clients/desktop`, `clients/web` | Platform composition and lifecycle |
| `services/api` | JVM service, authorization, transactions |
| `workers/rust`, `workers/odin` | Native processes or libraries |
| `platform/jetson` | Reviewed deployment and accelerator adapters |
| `tools/lua` | Trusted automation and editor adapters |

## Operating-system boundaries

| Boundary | Policy |
| --- | --- |
| Application paths | Linux XDG directories; Windows known folders; Apple sandbox/Application Support; Android app-specific storage |
| User documents | Platform file picker and retained access permissions where required |
| Filesystem writes | Reviewed symlink policy, restrictive creation, bounded reads, explicit crash-durability contract |
| Process launch | JVM `ProcessBuilder` or reviewed platform adapter; separate executable and arguments |
| Credentials | OS credential facilities or approved secret delivery; no secrets in argv |
| Background service | Platform service manager, least privilege, graceful shutdown and bounded restart policy |

## Jetson and aarch64 deployment

Treat each Orin Nano or AGX Orin as a Linux device with a specific board/BSP, not an arbitrary
ARM64 server image. Preserve the tested Jetson Linux/JetPack/CUDA/TensorRT compatibility set.
Record the actual installed versions before choosing runtime artifacts; do not replace the
board OS with Arch merely because Arch is your development workstation. Consult
[NVIDIA's JetPack documentation](https://developer.nvidia.com/embedded/jetpack).

Start with a headless API or worker on an ARM64 JRE if that fits measured memory and latency.
A native worker may reduce runtime overhead for some workloads, but measure the whole path.
An ARM64 container image does not provide the host GPU driver, and ordinary Docker CPU
emulation does not validate Jetson GPU behavior.

Kotlin code does not become a CUDA kernel by selecting `linuxArm64`. Use an explicitly built
accelerator adapter or an inference service. CUDA kernels and C++-only SDK surfaces can live
behind a reviewed C wrapper or a separate worker. Keep an actual CPU fallback if the product
promises one; otherwise return an explicit unavailable result.

Do not assume a TensorRT engine built on a workstation is portable to another OS, GPU, or
runtime version. Track model hash, engine provenance, GPU/runtime compatibility, and build
settings; enable version/hardware compatibility only when supported and tested.
See [TensorRT's support matrix](https://docs.nvidia.com/deeplearning/tensorrt/latest/getting-started/support-matrix.html).

Budget the board's shared resources together:

$$
M_{peak} \le M_{OS} + M_{JVM} + M_{models} + M_{GPU\ allocations}
+ N_{active}M_{job,max} + M_{queues} + M_{cache}.
$$

Avoid double-counting physically shared allocations; the equation is an ownership inventory,
not a direct memory-tool reading. Leave measured headroom for runtime/driver overhead.
Test steady-state thermals, reduced memory, network loss, restart recovery, and power loss.
Report the power mode and cooling configuration when publishing benchmarks.


## Release evidence by lane

| Lane | Minimum evidence before claiming support |
| --- | --- |
| Shared domain | Common tests plus each supported backend's compilation/tests |
| JVM service | Selected JDK, real database/migrations, concurrency and shutdown tests |
| Windows/Linux/macOS desktop | Native runtime dependencies, installer, launch, upgrade, UI access |
| Android | Emulator plus real ARM64 device, lifecycle, permissions, offline recovery |
| iOS | macOS build, simulator, physical device, signing, lifecycle |
| Browser | Named browsers/versions, security headers, accessibility, network failure |
| Jetson | Actual supported board/JetPack, CPU/GPU results, load, resource and recovery tests |
