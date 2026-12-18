# Tiger Style MDX — Census, Validation, and Sources

Detail for `TIGER_STYLE_MDX.md` §§2, 27, 36. Open when checking toolchain availability, running the validation recipe, or tracing a format claim to its source.

## 27. Arch Linux Development

The census pattern (§2) applies: probe with package truth first
(`paru -Q` / `pacman -Ql`, then `command -v` on the binaries the
package actually ships, plus a login-shell probe) before declaring a
tool absent.

Primo census, 2026-10-17: Node v22.23.3; prettier 3.8.1;
markdownlint-cli2 0.23.3; rumdl 0.2.78. An `alexjs` binary exists at
`/usr/bin/alexjs`, but Diver's alex linter invokes `alex` (§2), which
on primo is the Haskell tool of that name — recorded as a
catalogue/inventory mismatch, not as an alex gate that ran. The MDX
compiler itself (`@mdx-js/mdx`) is a per-project npm dependency, not
a system package; a site with no `node_modules` has no compiler gate,
and this guide does not pretend otherwise. On this guide's own
reference module (§34), steps 1–3 pass as written (frontmatter
parses, the ESM block passes `node --check`, prettier clean after
adopting its table padding), rumdl is clean — and markdownlint-cli2
under its *default* config reports MD033 on the two components and
MD013 on the prettier-padded table. With the site config carrying those two exceptions
(`MD033` off, `MD013` tables off), the lint gate passes at zero.
The full @mdx-js compile did not run (no project toolchain in the
census environment) and is recorded as this guide's open gate, not
as a pass.

The validation recipe, in order:

1. Frontmatter: parse the block with a strict YAML loader
   (`python3 -c` with PyYAML, or the site's own schema check where it
   exists) and assert the schema's required keys (§4).
2. ESM: extract the ESM block (§3) to a scratch `.mjs` and run
   `node --check` over it — it parses imports and exported data with
   the real grammar, catching the errors prose review misses.
3. Format: `prettier --check` over the document.
4. Lint: the site's markdownlint-cli2 / rumdl invocation over the
   document, with its config.
5. Full compile with the site's toolchain where it exists; where it
   does not, steps 1–4 plus rendered-output review are the recorded
   evidence, with the missing compile stated as the negative it is.

Each step's exit status is recorded separately (§20).

---

## 36. Sources

Consulted 2026-10-17. Format citations are to the MDX project's own
documentation and Diver's catalogs (local worktree copies).

- [S1] MDX project — "MDX v3" release notes (mdxjs.com/blog/v3):
  ES2024 in ESM and expressions (acorn `ecmaVersion: 2024`), `await`
  in expressions, adjacent block JSX and expressions, Node 16
  minimum. Sections 2 and 26 cite it.
- [S2] MDX project — documentation (mdxjs.com/docs): what MDX is
  (markdown + ESM + JSX + expressions), interleaving, the warning
  that MDX is code and must not be compiled from untrusted sources,
  and the plugin architecture (remark/rehype) behind §32's
  boundaries. Sections 2, 6, 18, 31, 32 cite it.
- [S3] Diver catalogs, `lua/formatters/init.lua` (worktree copy):
  `mdx = { 'prettierd', 'prettier' }`. And `lua/linters/init.lua`:
  `['markdown.mdx'] = { 'markdownlint_cli2', 'rumdl' }`, with
  `linters/alex.lua` selecting `--mdx` by filetype (its standalone
  invocation is `cmd = 'alex'`).
- [S4] Diver tracker, `lua/config/lang/LANG_TODO.md` (worktree
  copy): the mdx entry names LSP `mdxana`, formatters
  prettierd/prettier, linters markdownlint-cli2/rumdl for the MDX
  filetype, and DAP not-applicable. The formatter and linter pairs
  above are confirmed against the catalogs themselves in [S3].
- [S5] Primo census, 2026-10-17: §27 above.
- [S6] Tiger Style for Lua, version 1.0 (the Owner's supplied guide; the
  local-tiger-style-lua skill) for the spine structure, hierarchy,
  and review discipline adapted throughout.
