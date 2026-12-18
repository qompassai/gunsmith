# Mapping tables — Python → Rust

Companion to `local-python-to-rust-porting`. Every row is a
behaviour mapping: the Rust shape, and the semantic difference
the port must close. A row applied without closing its
difference column is transliteration, not porting.

## 1. Values and collections

| Python | Rust shape | Difference to close |
|---|---|---|
| `None` | `Option<T>` | Never a sentinel or default value; every `None` test becomes an explicit `match`/`?`. |
| `bool` | `bool` | Python truthiness does not exist: `if items:` becomes `if !items.is_empty()`, `if x:` on a number becomes `x != 0`, stated per site. |
| `int` (arbitrary precision) | `i64` default; `i128` or a bignum crate (checked, Stage 2 step 0) where the value can outgrow `i64` | Overflow: Python widens, Rust panics (debug) / wraps (release) — use checked arithmetic at every boundary the Python code crossed freely. |
| `float` | `f64` | Formatting differs (`repr`, f-string specs vs Rust `{}`/`{:e}`); NaN equality, `-0.0`, and rounding modes are corpus cases. |
| `Decimal` | A decimal crate (checked) or scaled integers in the core | Never silently `f64`: money/precision semantics are the type's whole point. |
| `str` | `String` (owned) / `&str` (borrowed) | Python indexes code points and slices freely; Rust indexes bytes — slicing is `chars()`/`char_indices` with bounds stated. Python `str` is immutable; mutation is an explicit `String` operation. |
| `bytes` | `Vec<u8>` / `&[u8]` | `bytes`/`str` confusion is a Python bug class; in Rust the type states it — keep the boundary where the Python code decoded/encoded. |
| `list[T]` | `Vec<T>` | Growth was free in Python; state the bound. Heterogeneous lists become an `enum`. |
| `tuple` | Tuple or a named `struct` | Prefer the named struct when the tuple has field meaning (most do). |
| `dict[K, V]` | `HashMap<K, V>`; `BTreeMap` where order matters | Python dicts preserve insertion order; `HashMap` does not. Code relying on order (it often does, silently) needs `BTreeMap` or an insertion-ordered map crate (checked). |
| `set[T]` | `HashSet<T>` / `BTreeSet<T>` | Same ordering caveat as dict. |
| `datetime` (naive) | A date/time type in the surface; an explicit instant/duration in the core | Naive vs aware is a semantic, not a format: the port names which one each value is; the original's implicit local-time assumptions are named, never inherited silently. |
| `Enum` / `IntEnum` | Rust `enum` | `IntEnum`'s int equality is a wire-format fact; state the discriminant mapping explicitly. |
| `dataclass` / `NamedTuple` | `struct` with the same field names | Defaults, `__post_init__` validation, and ordering (`order=True`) are behaviour — reproduce each or name its absence. |
| Any / dynamic object | A typed `enum`; `serde_json::Value` only at a bounded parse boundary | A port whose core type is `Value` everywhere has ported nothing. |

## 2. Control flow and errors

| Python | Rust shape | Difference to close |
|---|---|---|
| `raise` / exception hierarchy | Typed error `enum` in the core, `Result<T, E>`, `?` | One Python exception class may split by variant; broad `except Exception` handlers become an explicit decision per call site, never a blanket `catch`. |
| `try/except/else/finally` | `Result` flow + RAII/`Drop` for the `finally` part | `finally` that mutates state is a named contract, not a `Drop` side effect smuggled in. |
| Generators / `yield` | `Iterator` impl or an explicit state struct | Laziness is behaviour (memory, early exit, side-effect timing); an eager `Vec` collect changes all three. |
| `for` / comprehensions | Iterators (`map`/`filter`/`collect`) with bounds | Comprehension side effects and exception timing do not survive a careless `collect`. |
| `with` (context manager) | RAII guard / `Drop` | `__exit__` exception suppression (`return True`) has no Rust analogue — name it and handle it explicitly. |
| `match` (3.10+) | `match` | Python match is structural and fallible with guards evaluated in order; Rust match is exhaustive — the exhaustiveness is a gain, state the former fall-through cases. |
| Recursion | Iteration or explicitly bounded recursion | Python's recursion limit was an implicit bound; the Rust port names its own (depth constant) instead of inheriting stack growth. |

## 3. Object model and organisation

| Python | Rust shape | Difference to close |
|---|---|---|
| Class + methods | `struct` + `impl` | Inheritance hierarchies become composition + traits; a deep hierarchy is a design smell to re-derive, not a shape to mirror. |
| `Protocol` / duck typing | `trait` | The trait states the contract the duck typing only implied — write the implied bounds down. |
| ABC | `trait` (with default methods where the ABC had them) | Abstract-instantiation errors were runtime; in Rust they are compile-time — behaviour difference for plugin-style code, named in the port record. |
| Properties / descriptors | Methods; a field only for plain data | Getter side effects and validation must survive as methods, not vanish into a public field. |
| Module-level singletons / globals | A named owned state struct, passed explicitly or held by the surface | Import-time side effects (connections opened, files read at import) become explicit bootstrap steps. |
| Decorators | A wrapper function, a trait impl, or an attribute macro only where one already exists in the estate | Decorator stacking order and metadata (`functools.wraps`) are behaviour; reproduce the order. |
| `__dunder__` protocols | The corresponding trait (`Display`, `Debug`, `Eq`, `Hash`, `Iterator`, …) | `__eq__` without `__hash__` makes a type unhashable in Python; Rust states `Eq`/`Hash` separately — decide both. |

## 4. Concurrency

| Python | Rust shape | Difference to close |
|---|---|---|
| `asyncio` coroutines | Surface-owned async runtime (per the surface skill); core logic synchronous or runtime-free traits | The core never names the runtime. Cancellation: dropping a Python task and dropping a Rust future differ — state the port's cancellation contract. |
| Threads + GIL | `std::thread` / scoped threads, `Send`/`Sync` proved by the compiler | Code that was "thread-safe enough under the GIL" may not be; data races the GIL hid are design findings, recorded, not patched over with a global lock by default. |
| `multiprocessing` | A named subprocess contract or threads, decided per site | Pickling boundaries were implicit IPC schemas; the port states the schema. |
| Queues (`queue.Queue`, Celery) | Bounded channels (`std::sync::mpsc` sync channel / the runtime's bounded channel) | Unbounded in Python becomes bounded in Rust, with the capacity named and the full-queue behaviour (block / drop / error) stated. |

## 5. Framework mapping (source semantics in `framework-semantics.md`)

| Python framework | Estate Rust target | Notes |
|---|---|---|
| Flask | Axum surface (`local-axum`) or Actix surface (`local-actix`) | Routes from the census literals; Flask's implicit request context becomes explicit extractor parameters. |
| FastAPI | Axum surface; Pydantic models → core validation + `serde` DTOs at the surface | Validation order and error body shape (422 detail) are contract — reproduce or name the change. DI becomes explicit construction / `State`. |
| Django | Core domain + Axum/Actix surface; ORM → a checked SQL crate owned by the surface/persistence crate | Middleware order, lazy querysets, and migrations are three separate port tasks; templates are a frontend question (see the combined-app seam). |
| Django REST framework / Django Ninja | As Django, API-first | Serializer semantics (read/write fields, nested) map to distinct request/response DTOs. |
| Celery / RQ / Dramatiq / Huey | Core task definitions + a surface worker runner | Retry, acknowledgement, and result-backend semantics are the contract; the broker is a surface dependency, checked on crates.io. |
| Click / Typer | Clap surface (`local-clap`) | Exit codes, help text shape, and argument error behaviour are CLI contract; Typer's type-driven parsing maps to clap derive with core validation. |
| Pydantic | Core types + validation functions; `serde` at boundaries | Pydantic coerces; Rust validation must state where coercion happened in Python and decide each coercion explicitly. |
| SQLAlchemy | A checked SQL/ORM crate in the persistence crate, never the core | Lazy loading and session/transaction scope are behaviour; the port states its transaction boundaries. |
| Textual / TUI apps | Ratatui surface (`local-ratatui`) | Widget tree becomes an explicit render from core state. |
| pytest suite | Rust tests in-core (unit + adversarial) and the Stage 4 differential corpus | Fixtures become constructors/builders; parametrize becomes a table in the test. The Python suite is also differential input, not waste. |
| FastMCP / MCP servers | The estate MCP shape (`rmcp`, per the fleet skills) | Tool schemas and error shapes are wire contract — diffed like any other API. |
| Requests / httpx clients | A checked HTTP client crate owned by the surface | Timeouts and retries were often library defaults in Python; in the port they are named constants. |
