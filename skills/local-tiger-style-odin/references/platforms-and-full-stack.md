# Tiger Style for Odin — Platforms and Full-Stack Design

Open when choosing a deployment target, splitting responsibilities across languages, or
designing a desktop, phone, or browser client. Target support is a dated snapshot (reviewed
2026-10-14); re-verify against the pinned compiler before claiming a lane.

## Platforms, hosts, and deployment

The official installation guide lists compiler hosts including Linux and macOS on amd64 and
arm64, and Windows on amd64 with the MSVC toolchain. The FAQ lists amd64, arm64, and Wasm
architectures, while emphasizing that LLVM code generation alone does not establish a
supported ABI. See [Odin installation](https://odin-lang.org/docs/install/) and
[Odin platform FAQ](https://odin-lang.org/docs/faq/).

A CPU architecture is not a complete deployment target. Record OS, ABI, object format, libc,
minimum SDK/runtime, native libraries, graphics/compute APIs, and package format separately.
Do not infer Android support from Linux ARM64, iOS support from macOS ARM64, or Windows ARM64
support from Linux/macOS ARM64.

| Deployment | Project policy | Evidence required |
| --- | --- | --- |
| Linux x86-64 | Baseline native service/worker/desktop lane | Compiler, linker, libc, native dependencies, runtime tests |
| Linux aarch64 | Native worker/service lane; includes tested Jetson boards | Actual ARM64 libraries, board OS, runtime and hardware tests |
| Windows x86-64 | Native build/package lane using reviewed Windows toolchain | MSVC/SDK compatibility, DLL loading, installer and service behavior |
| Windows ARM64 | Conditional target; not claimed by this guide | Exact compiler target/ABI, ARM64 dependencies and native execution proof |
| macOS ARM64 / x86-64 (x86-64 source-build only) | Released lane is ARM64; x86-64 was removed from CI tests and releases as of dev-2026-10 (still buildable from source on Intel Macs) | Apple SDK, linked frameworks, signing/notarization and runtime evidence |
| Android | Kotlin/native platform shell, remote service first | On-device Odin only after target, NDK/ABI, runtime, JNI and packaging proof |
| iOS/iPadOS | Kotlin/Swift platform shell, remote service first | On-device Odin only after compiler target, Apple SDK, C ABI and signing proof |
| Browser / mobile browser | Reviewed Wasm module or remote API | Host imports, memory interface, JS bridge, browser testing and delivery |

“Conditional” is a project support status, not a claim that implementation is impossible.
The reviewed documents do not establish a turnkey Odin mobile application pipeline. Prototype
and validate the entire pipeline before committing a product to it. A phone can reliably
consume an Odin service through the same versioned API as a desktop client.

For cross-compilation, inspect the exact pinned compiler's target list and help output.
Pin a target sysroot and matching foreign libraries; choose a deployment CPU baseline rather
than copying the build host's instruction set. Build success is not a runtime test. Emulation
can exercise some CPU paths, but does not validate GPU, driver, real-time, or device behavior.

## Full-stack responsibilities

Use this table as a starting architecture, not a requirement to deploy microservices:

| Component | Default responsibility | Contract |
| --- | --- | --- |
| Kotlin desktop/mobile/web UI | User interaction and offline state | Versioned network API, platform lifecycle and permissions |
| Kotlin/JVM or other established API service | Transport, identity, authorization, transactions | Bounded request handling and authenticated worker admission |
| Odin worker | Native transformation, simulations, device I/O, data-oriented compute | Bounded protocol, explicit memory and cancellation ownership |
| Rust component | Memory-sensitive infrastructure or reviewed native adapters | Safe public interface with audited unsafe internals where necessary |
| Jetson GPU adapter | Driver/model handles and accelerator scheduling | Target-specific SDK and completion protocol |
| Lua tools/extensions | Editor integration and controlled automation | Declared capabilities and execution trust |

Keep stateful device ownership in one component. Do not let multiple language runtimes assume
they independently own the same camera, GPU stream, file descriptor, or model instance.
Use IPC when it reduces shared-memory or crash coupling. Start with a local socket or HTTP
protocol according to the trust boundary; do not introduce a new transport without a need.

A useful ownership diagram is:

```mermaid
flowchart TD
    API["Authenticated API"] --> ADMIT["Bounded admission"]
    ADMIT --> WORK["Odin worker"]
    WORK --> CPU["CPU implementation"]
    WORK --> GPU["Jetson adapter"]
    CPU --> RESULT["Validated result"]
    GPU --> RESULT
    RESULT --> API
```

The API authenticates and authorizes. Admission bounds queued/active work. The worker selects
an available implementation. Both implementations must satisfy the same result contract
before a response is published.

## Desktop, phone, and browser integration

Keep rendering/input adapters separate from domain state. A graphics/window binding may
supply pixels and events without supplying accessible widgets, text input, file dialogs,
clipboard security, IME support, or platform permissions. Test each required capability.

| Client form | Required design |
| --- | --- |
| Desktop Odin UI | Reviewed window/graphics libraries, focus/input model, accessibility plan |
| Kotlin desktop/mobile UI + Odin worker | Versioned API or validated native adapter; independent lifecycle ownership |
| Browser UI + Odin service | Authenticated API, offline behavior, bounded message sizes |
| Browser Wasm component | Explicit host imports, memory growth cap, copy/ownership protocol, fallback |
| Native phone component | Verified compiler target, runtime, SDK, ABI, signing and app-store packaging |

Do not promise a phone port merely because the core algorithm has no OS imports. Mobile
processes can be suspended or killed. The platform shell owns background scheduling,
permissions, saved state, and lifecycle-aware cancellation. UI render loops must not block
on network or long-running native/GPU calls.

Test touch and pointer interaction, keyboard navigation, resize/orientation, display density,
font scaling, localization, and screen-reader behavior. Expose a meaningful unavailable or
remote mode when a native/accelerator capability is missing.

A Wasm artifact cannot directly use arbitrary POSIX calls, desktop DLL loading, or CUDA.
Define the browser/runtime imports and threat model explicitly. Wasm isolation does not
prevent a badly designed host API from granting excessive access.
