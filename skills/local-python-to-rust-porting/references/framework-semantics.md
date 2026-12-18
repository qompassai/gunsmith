# Framework semantics — what the Python original guarantees

Companion to `local-python-to-rust-porting`, Stage 1. Sourced
from the Python frameworks tracker
(`~/workspace/python-frameworks-wannier-20261215/TRACKER.md`,
census of pythonframeworks.com plus estate supplements,
2026-12-15). For each framework: the semantics user code
actually relies on. The port reproduces each guarantee in a
named Rust home, or the port record names its deliberate
absence. Guarantees not listed for a framework found by the
census are added to this file's working copy in the port record
first — an unlisted guarantee discovered in Stage 4 is a
Stage 1 miss, recorded as such.

## Flask (micro web; tracker row: Flask, BSD-3)

- Routing by decorator; URL converters (`<int:id>`) validate
  during routing — a failed converter is a 404, not a 400.
- Request context and `g`: per-request implicit state. In the
  port this becomes explicit handler parameters / `State`.
- `url_for`, blueprints, and error handlers are part of the
  app's observable surface (generated URLs appear in bodies).
- Route literals are one of the three shapes fathom's
  `census_python_app` extracts — and the census is lexical, so
  blueprint registration assembled dynamically is a known gap.

## FastAPI (API / async web; MIT; builds on Starlette + Pydantic)

- Declaration order is matching order for routes.
- Dependency injection: dependencies run per request, in
  declaration order, with overrides as a testing mechanism —
  the port's construction must keep an equivalent seam.
- Pydantic validation runs before the handler; the 422 body
  shape (list of `{loc, msg, type}`) is observable contract
  for existing clients.
- OpenAPI generation from type annotations is a shipped
  artefact of the original; whether the port reproduces the
  document is a named decision, not an accident.

## Django (web full-stack; BSD-3) and its API layers

- Middleware order is semantic (request top-down, response
  bottom-up); the port lists the original's middleware stack
  and maps each entry or names its absence.
- ORM: lazy querysets (no query until evaluation), `select_related`
  / `prefetch_related` as the N+1 controls, migrations as the
  schema history — the port inherits the *schema*, and states
  how migrations are handled going forward.
- Transactions: autocommit by default, `ATOMIC_REQUESTS` and
  `transaction.atomic` where used are named per view.
- Django REST framework: serializers define read/write shapes
  separately; viewsets generate the route table — the census's
  lexical route scan undercounts viewset routes, a named gap
  the differential corpus must cover from the running app.
- Django Ninja: Pydantic-backed schemas on Django; semantics
  follow FastAPI's validation notes plus Django's ORM notes.

## Starlette / Litestar / Sanic / Quart / Tornado (async web tier)

- ASGI middleware and lifespan semantics (Starlette, Litestar,
  Quart): startup/shutdown hooks are bootstrap behaviour.
- Sanic / Tornado carry their own server loops; the port's
  server is the surface framework's — worker/process models
  are a deployment difference, named in the port record.

## Task queues: Celery (BSD-3), RQ, Dramatiq, Huey, arq, SAQ

- The contract is: serialisation of task arguments, retry
  policy (count, backoff, jitter), acknowledgement timing
  (before vs after execution — this decides duplicate
  delivery), result backend, and dead-letter behaviour.
  Each is read from the original's configuration and stated
  in the port; none is taken from the Rust runner's defaults.

## CLI: Click (BSD-3, supplement) and Typer (MIT, supplement)

- Exit codes (0 success, 1 error, 2 usage error), help layout,
  and error message prefixes are observable contract for
  scripts that call the CLI.
- Typer derives parsing from type annotations; the mapping to
  clap derive must preserve default values, env-var fallbacks,
  and completion behaviour where the original enabled it.

## Data layer: Pydantic (MIT, supplement), SQLAlchemy (MIT, supplement)

- Pydantic's coercion table (str→int, float→int truncation
  rules, bool parsing from strings) is where silent drift
  breeds: enumerate the coercions the original's models
  actually perform, decide each in the core.
- SQLAlchemy session scope, flush/commit points, and lazy
  relationship loading define when SQL runs; the port states
  its query points explicitly.

## Testing: pytest (MIT, supplement — the estate's Python standard runner)

- Fixtures are the original's construction language; parametrize
  tables are ready-made differential cases. Port the *cases*
  even where the harness shape changes.

## Estate Python context (from the tracker, for reading originals)

The estate reads Python originals under: pyrefly / basedpyright
type checking, Ruff lint+format (line-length 100, single quotes),
bandit + vulture, pytest, uv packaging, scip-python indexing.
An original that type-checks clean under that standard gives
the port its type contracts nearly for free; an untyped original
means Stage 2 derives types from behaviour (the differential
corpus), and the port record says so.
