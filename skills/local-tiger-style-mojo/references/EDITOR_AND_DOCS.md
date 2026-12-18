# Mojo Tiger Style — Editor and Documentation Detail

Detail for `TIGER_STYLE_MOJO.md`. Open when wiring Mojo into Neovim/Diver
or authoring documentation and media around Mojo code.

## Neovim integration

In Diver, place this guide at `lua/config/lang/TIGER_STYLE_MOJO.md`. It is Markdown reference
material; do not load it with `require()` or add it to the Lua module list in `init.lua`.
Keep runtime configuration in the existing Mojo language, LSP, lint, and formatter modules.

Resolve the compiler, formatter, and language server from one reviewed project environment.
The language server is `mojo-lsp-server`, the Mojo language server
(LSP) shipped upstream with the full `mojo` package - the smaller
`mojo-compiler` package omits the LSP and debugger tools - so do not
substitute a third-party server and still call the pairing upstream.
See the [Mojo FAQ, SDK contents](https://mojolang.org/docs/faq/).
Keep one owner for format-on-save. Run expensive compilation and benchmarks through explicit,
cancellable commands instead of blocking editor callbacks.

Workspace trust must govern execution: builds, tests, Python imports, package installation,
and GPU access. A language server's analysis behavior also needs review if it can execute
project-supplied code or tasks. Do not conflate opening a file with authorizing its tooling.

For helper output consumed by Neovim, use a versioned schema with bounded messages and records.
Specify location encoding, index bases, and whether positions are bytes or characters. Carry
request generation and buffer version through completion so stale results cannot overwrite
current diagnostics.

This guide does not claim that a particular native Neovim API exists in every 0.13 development
snapshot. Runtime Lua integrations must use the APIs actually available in the installed build
and report unavailable capabilities explicitly.

## Documentation and media

Keep safety contracts readable in plain Markdown. Tables suit comparisons; Mermaid suits
state transitions; equations suit quantitative bounds. Add text equivalents for diagrams.
Label executable examples, incomplete fragments, and configuration templates distinctly.

Use repository-owned assets with relative paths and useful alt text. Image template (add the
SVG file before using it outside a code fence):

```markdown
![Host and device buffer lifetimes](./assets/mojo-buffer-lifetimes.svg)
```

Video template for trusted HTML-capable renderers:

```html
<video controls preload="metadata" aria-label="Mojo kernel validation walkthrough">
  <source src="./assets/mojo-kernel-validation.mp4" type="video/mp4">
  <a href="./assets/mojo-kernel-validation.mp4">Open the walkthrough video</a>
</video>
```

No media assets are required to read this guide. SVG, CSS, JavaScript, HTML video, and math
support depend on the renderer. Keep active scripts disabled for untrusted documentation.
Interactive demonstrations should be separate reviewed assets with static explanations and
must not download or run project code automatically.
