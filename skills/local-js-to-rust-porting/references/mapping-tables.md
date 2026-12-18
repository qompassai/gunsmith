# Mapping tables — JavaScript/TypeScript → Rust

Companion to `local-js-to-rust-porting`. Every row is a
behaviour mapping: the Rust shape, and the semantic difference
the port must close.

## 1. Values and the coercion minefield

| JS/TS | Rust shape | Difference to close |
|---|---|---|
| `undefined` | `Option<T>` — or a distinct variant where the original distinguishes it from `null` | Absent key, present-`undefined`, and present-`null` are three states in JS/JSON practice; collapsing them silently is drift. Decide per boundary and state it. |
| `null` | `Option<T>` (`None`) | See above; JSON `null` round-trip is a corpus case. |
| `number` | `f64`; `i64` where the value is integral by contract; `u64`/`i128` for ids beyond 2^53 handled as strings in JS | JS integers are exact only to 2^53. Large ids carried as JS numbers may already be lossy in the original — the differential must use the original's actual values, not the values it should have had. |
| `bigint` | `i128` where bounded, else a bignum crate (checked, Stage 2 step 0) | State the bound; JS bigint is arbitrary precision. |
| `string` | `String` / `&str` | JS strings are UTF-16: `.length` counts code units, indexing and `slice` are code-unit based, lone surrogates exist. Rust is UTF-8, `chars()` is scalar values. Every length/index/slice site is a decision. |
| `boolean` | `bool` | Truthiness does not exist in Rust: `if (x)` over strings/numbers/objects becomes the explicit predicate the JS semantics actually were (`x !== ""`, `x !== 0`, non-null, …), per site. |
| `Array<T>` | `Vec<T>` | Sparse arrays, holes, and negative-index idioms (`at(-1)`) have no direct shape — name them where used. Growth becomes a stated bound. |
| `Map` / `Set` | `HashMap` / `BTreeMap`, `HashSet` / `BTreeSet` | JS `Map` preserves insertion order; `HashMap` does not. Object-as-map key order (integer-like keys first, ascending) is a JS semantic some code relies on — corpus case where suspected. |
| Plain object | A named `struct`; `BTreeMap<String, Value>` only at a bounded dynamic boundary | A port whose core is `serde_json::Value` throughout has ported nothing. |
| `Date` | A date/time type owned by the surface; instants/durations in the core | JS `Date` parsing is lenient and implementation-flavoured; invalid dates become `NaN`-time. The port states its parse contract and its timezone (JS local time is ambient — make it a parameter). |
| `RegExp` | A regex crate (checked) in the owning crate | Dialects differ (lookbehind, named groups, flags, unicode mode, lastIndex statefulness). Every pattern is ported with cases, not by copy-paste faith. |
| `Symbol`, getters/setters, proxies | No direct shape: an explicit API in the core | These are metaprogramming; the port re-derives the *behaviour* (computed access, interception) as named methods. A proxy-based API is a Stage 1 design task. |

## 2. Type system (TS → Rust)

| TS | Rust shape | Difference to close |
|---|---|---|
| `interface` / object type | `struct` | Optional fields become `Option` fields; index signatures become a map field, named. |
| Union `A \| B` | `enum` | Discriminated unions map cleanly; un-tagged unions need the runtime discrimination logic stated as the enum's construction path. |
| `any` | Nothing — a blocker to resolve per site | `any` means the contract is unknown; derive it from behaviour (differential cases) or bound it as a parsed `Value` at one boundary with validation into a real type. |
| `unknown` | A parse-then-validate boundary | This is the honest JS shape: keep it — raw input type in the surface, validated core type inside. |
| `string` enums / literal unions | Rust `enum` with explicit (de)serialisation names | The wire strings are contract; state them, don't derive them by accident. |
| Tuples | Tuple or named `struct` | Prefer the named struct where positions carry meaning. |
| Generics | Generics, with bounds stated | TS generics are erased and structural; Rust's are checked and nominal-ish — code that relied on structural excess-property behaviour needs its cases. |
| `readonly` / `as const` | Immutable binding / owned value with no mutator | State mutability per field; JS `readonly` is compile-time only, so runtime mutation in the original is possible and must be looked for. |
| Type assertions (`as`) / non-null `!` | A checked conversion or an explicit invariant with an assertion | Each assertion in the original is a claim the port must prove or convert into a typed error. |

## 3. Control flow and errors

| JS/TS | Rust shape | Difference to close |
|---|---|---|
| `throw` (any value) | Typed error `enum`, `Result<T, E>` | Enumerate what the original actually throws and catches (including non-`Error` values) per module. |
| `try/catch/finally` | `Result` flow; RAII/`Drop` for cleanup | `finally` with side effects on state is a named contract. Swallowed catches are findings. |
| Optional chaining `?.` / `??` | `Option` combinators / `?` | `?.` short-circuits the whole chain including calls; map the exact short-circuit extent. `??` triggers on null/undefined only — not on `""`/`0` (that is `\|\|`), and confusing them is a classic drift. |
| `for...of` / array methods | Iterators with bounds | `map`/`filter`/`reduce` are eager in JS; laziness changes side-effect timing and memory. `reduce` without an initial value throws on empty — a behaviour, state it. |
| Generators / `yield` | `Iterator` impl or an explicit state struct | As in the Python tables: laziness is behaviour. |
| `switch` | `match` | JS fall-through is behaviour where used; Rust match is exhaustive — enumerate the former default/fall-through cases. |

## 4. Async and the event loop

| JS/TS | Rust shape | Difference to close |
|---|---|---|
| `Promise` | `Future` in the surface; the core stays runtime-free | Error/rejection paths map to the typed error enum; unhandled rejections are findings. |
| `async`/`await` | Surface async, core sync (or runtime-free traits) | Cancellation differs: JS promises are not cancelled by dropping interest; Rust futures are. State the port's cancellation contract per operation. |
| Event loop ordering (microtasks vs macrotasks) | Explicit sequencing in the port | Code relying on `await` tick ordering or `setTimeout(0)` deferral has a timing contract — name it, reproduce it structurally, never by inserting sleeps. |
| `setTimeout` / `setInterval` | A surface-owned timer service taking the clock as a parameter | Intervals have owners and teardown; drift/accumulation behaviour of the original's timers is stated. |
| EventEmitter / DOM events | Bounded channels or a surface-owned event bus feeding core state transitions | Listener registration order and once-semantics are behaviour; backpressure replaces JS's unbounded queueing, with the full-queue policy stated. |
| `fetch` / XHR | A checked HTTP client crate owned by the surface | Abort signals, timeout defaults (often none in JS), and retry behaviour become named constants and a stated cancellation mapping. |
| Web Workers / worker threads | Threads or a named subprocess contract | Message-passing payloads were implicit schemas (structured clone); the port states the schema and its bounds. |

## 5. Framework mapping (semantics in `framework-semantics.md`)

| JS/TS framework | Estate Rust target | Notes |
|---|---|---|
| React (SPA) | Dioxus / Leptos / Yew web surface, or GPUI/egui native surface — decided by the cell decision tree | Components become render-from-core-state; hooks' state/effect semantics are re-derived as core state + surface lifecycle, never copied shape-for-shape. |
| Next.js / React Router (framework mode) | Axum-class server surface + the chosen web surface | Loaders/actions/endpoints are server contract — port them as the API they are; the (a)+(d) duality (tracker) means first decide which tier owns the data. |
| Vue / Nuxt | As React rows | Reactivity (proxies/signals) becomes explicit core state transitions; Nuxt's Nitro tier is a (d) decision as with Next.js. |
| Angular | The chosen web surface; services → core | DI becomes explicit construction; RxJS streams become channels/state transitions with their subscription lifetimes named. AngularJS (EOL) ports from behaviour, not docs. |
| Svelte / SvelteKit | The chosen web surface (+ Axum surface for Kit endpoints) | Compile-time reactivity is a source-level illusion; the port states the actual update semantics the app relied on. |
| htmx / Alpine / Stimulus / Turbo (class (b)) | Server-rendered surface (Axum-class) emitting the HTML contract | The JS is an enhancement layer over server templates — port the *server behaviour* first (often with the Python port); the enhancement semantics (swap targets, triggers) are the contract list. |
| Express-class Node servers / Fresh (class (d)) | Axum / Actix surface (`local-axum`, `local-actix`) | Middleware order is semantic; the port lists the original's stack entry by entry. |
| Electron | Tauri surface (`local-tauri`) or a native dual-surface | Main/renderer split and IPC channels (fathom censuses them) become the port's explicit channel contracts; preload surface is a trust boundary, stated. |
| PyScript / Brython / Transcrypt (class (c)) | Port the Python behaviour via `local-python-to-rust-porting`; the delivery shell is a web surface decision | The app's language of record is Python; the JS is packaging. Do not port the transpiled JS text. |
| jQuery / DOM libraries | Direct surface rendering from core state | Imperative DOM mutation sequences become a render function over state; mutation order that was visible behaviour is a corpus case. |
| Astro / Gatsby (SSG) | A build-time generator in the core + static output; or the chosen surface with SSG semantics stated | Build-time data sourcing (often from a Python backend — class (a)) is part of the contract. |
