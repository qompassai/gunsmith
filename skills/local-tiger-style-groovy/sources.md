# Tiger Style Groovy — Sources

Detail for `references/TIGER_STYLE_GROOVY.md`: provenance and primary references. Open when verifying a language/tool claim or updating version facts.

## 36. Sources

The supplied **TIGER_STYLE_LUA(8).md**, version 1.0, supplies the document
structure and engineering priorities. Its language-specific rules are adapted,
not mechanically renamed. Primary conceptual source:
[TigerBeetle Tiger Style](https://github.com/tigerbeetle/tigerbeetle/blob/main/docs/TIGER_STYLE.md).

Language/tool references (reviewed 2026-10-17; use documentation matching your
pinned version):

- **[V1]** [Apache Groovy releases (endoflife.date index of record)](https://endoflife.date/apache-groovy) — Groovy 6.0.0 released 2026-09-19; 5.0 line from 2025-08-21; support policy per major line.
- **[V2]** [Groovy language documentation](https://docs.groovy-lang.org/latest/html/documentation/) — semantics cited in §2/§8/§9: truthiness, operators, GStrings, static compilation.
- **[V3]** [Groovy style guide](https://groovy-lang.org/style-guide.html) — the project's own conventions, adapted where this guide is stricter.
- **[V4]** [npm-groovy-lint](https://github.com/nvuillam/npm-groovy-lint) — the CodeNarc wrapper catalogued in Diver's `linters/npm_groovy_lint.lua`.
- **[V5]** [Groovy language server](https://github.com/GroovyLanguageServer/groovy-language-server) — the server Diver's `lsp/groovy_ls.lua` launches as a Java jar.
- **[V6]** [SecureASTCustomizer (Groovy docs)](https://docs.groovy-lang.org/latest/html/documentation/#_secureastcustomizer) — the sandboxing mechanism §18 requires for any evaluated Groovy.

The numeric limits, naming choices, method-size review threshold, and example
API are this guide's policy choices, not claims that the language specification
mandates them. Toolchain validation scope is recorded in the Lang-25 program
report.
