# Tiger Style SQL — Sources and Toolchain Notes

Detail file for `TIGER_STYLE_SQL.md`. Open when verifying a version
claim, re-checking a tool choice, or setting up the Arch Linux
throwaway cluster. Versions were reviewed 2026-10-14 (sqruff crates
re-verified 2026-10-15); pin the exact release you reviewed.

## Arch Linux setup and throwaway cluster

Arch ships the current PostgreSQL major; the toolchain installs beside
it. Development and tests run against a **throwaway cluster**, never
the system service's data.

```bash
# Server (current major) and the versioned upgrade helper for major bumps.
sudo pacman -S postgresql postgresql-old-upgrade

# sqruff: the diver configuration documents the cargo install path.
cargo install sqruff

# postgres-language-server: precompiled release binary, or the npm package
# @postgrestools/postgrestools (both published by the project).
```

```bash
# A disposable cluster for development and test runs (socket in /tmp,
# nonstandard port, nothing touches the system cluster or TCP defaults).
initdb -D /tmp/pgtest/data
pg_ctl -D /tmp/pgtest/data -o "-k /tmp/pgtest -p 54399" -l /tmp/pgtest/log start
psql -h /tmp/pgtest -p 54399 -d postgres -v ON_ERROR_STOP=1 -1 -f schema.sql
```

Pins to record per project: PostgreSQL major and the running minor,
sqruff version, postgres-language-server version, and the `.sqruff`
dialect line. A major-version upgrade is rehearsed against a copy
(`pg_upgrade` with the old binaries from `postgresql-old-upgrade`, or
dump/restore) before it is scheduled anywhere real.

## Evaluated and not chosen

**sqls** is a capable multi-dialect LSP whose completion model centers
on a live database connection, and remains pre-1.0 with explicitly
unstable configuration. Reasonable for a genuinely multi-engine shop;
not this house's pairing [S5].

## Sources

The family structure and engineering priorities derive from
TigerBeetle's Tiger Style and the supplied family guides; language
rules here are adapted, not mechanically renamed. Primary conceptual
source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language and tool references (reviewed 2026-10-14; use documentation
matching your pinned versions). NULL comparison rules, constraint
evaluation, and isolation levels are the PostgreSQL documentation's
[S2]:

- **[S1]** [PostgreSQL update release announcement, 2026-08-13 (18.6 / 17.11 / 16.15 / 15.19 / 14.24; 19 Beta 3); PostgreSQL 19 Beta 4 released 2026-09-24](https://www.postgresql.org/about/news/postgresql-186-1711-1615-1519-1424-and-19-beta-3-released-3365/) and the [PostgreSQL versioning policy](https://www.postgresql.org/support/versioning/)
- **[S2]** [PostgreSQL documentation — Data Types](http://www.postgresql.org/docs/devel/datatype.html) and [EXPLAIN](https://www.postgresql.org/docs/current/sql-explain.html)
- **[S3]** [postgres-language-server 0.27.0 release](https://github.com/supabase-community/postgres-language-server/releases/tag/0.27.0)
- **[S4]** [sqruff repository](https://github.com/quarylabs/sqruff), its [editor/LSP documentation](https://github.com/quarylabs/sqruff/blob/HEAD/docs/usage/editors.md), and the crates.io version lists as mirrored on docs.rs for [sqruff](https://docs.rs/crate/sqruff/0.10.1), [sqruff-lib](https://docs.rs/crate/sqruff-lib/latest), and [sqruff-lsp](https://docs.rs/crate/sqruff-lsp/latest) — all three crates at 0.41.0, released 2026-10-06 (re-verified 2026-10-15)
- **[S5]** [sqls repository](https://github.com/lighttiger2505/sqls) (evaluated; pre-1.0 per its own README)
- **[S6]** [EnterpriseDB pldebugger](https://github.com/EnterpriseDB/pldebugger)

The numeric limits, naming conventions, dialect policy, and statement
threshold in this guide are project policy choices, not claims that
the SQL standard or PostgreSQL mandates them. The sqruff version
named in the main guide (0.41.0, released 2026-10-06) was the latest
release on the crates.io listings for the sqruff, sqruff-lib, and
sqruff-lsp crates, re-verified 2026-10-15; pin the exact release you
reviewed.
