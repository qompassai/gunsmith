# Tiger Style HTML — Testing and Arch Toolchain

Detail file for `TIGER_STYLE_HTML.md`. Open when setting up the validation
gates, writing the test suite, or running the tools on Arch Linux. The
rules the gates enforce live in the main guide.

## Arch Linux development

Use a supported Arch installation and a coherent full-system update;
avoid partial upgrades. Prefer distribution packages where they meet the
declared toolchain contract; much of the HTML toolchain is
language-ecosystem software, installed per-user and pinned, exactly as
the Owner's diver config records it. Review AUR `PKGBUILD`s, sources, and
checksums before building anything from the AUR. Build as an ordinary
user; never use `sudo` for project package managers.

The recipes below are the validation gates as commands. They are checks
to run, not installation scripts; install tools only after reviewing
their sources, and record the versions — the pinning rule applies to
every line.

```sh
# Language servers / lint, per the diver config's own install note:
pnpm add -g vscode-langservers-extracted   # provides vscode-html-language-server

# Conformance gate (Nu Html Checker; 'latest' artifact, version recorded):
java -jar ~/vnu.jar --errors-only path/to/page.html

# Strict check + formatting gate (SuperHTML):
superhtml check path/to/page.html
superhtml fmt --check path/to/page.html

# Semantic / accessibility lint:
htmlhint path/to/page.html
html-validate path/to/page.html

# Browser debugging: Firefox Debug Adapter (diver's lua/dap/firefox),
# pointed at the page as served — never at a file:// approximation.
```

Tooling honesty: the hosted W3C validator service (validator.w3.org/nu)
is the same checker as a web UI and is fine for a one-off look, but a
gate that depends on a network service is not a gate — run vnu locally,
offline, in the pipeline.

## Testing

Split the suite the way this family always splits it: half validation
(the contract holds), half adversarial (the contract survives attack and
accident). For documents the suite runs against the **built, assembled
site**, plus unit checks on fragments and templates.

**Validation half.**

- Every page passes the gates: vnu zero errors, SuperHTML check clean,
  semantic lint clean — run in the pipeline, not by hand.
- Internal links and fragment targets resolve (crawler pass, zero
  internal 404s); external links are sampled on a schedule.
- Every control labeled, every image alted, heading order sane —
  asserted by lint rules and the axe-core pass.
- Keyboard walk of the primary flows: completable, in order, focus
  visible throughout. Heading and landmark lists skimmed in a screen
  reader (or its viewer) match the declared outline.
- Budget checks pass; the reference pages render legibly with CSS
  disabled and function with scripts disabled.

**Adversarial half** — the fixtures that must be *rejected* or *survived*:

- Malformed nesting (`<li>item<li>`, crossed `</div>` boundaries, content
  in `head`) — the gates flag it; the browser's recovery is never the
  passing mechanism.
- Unescaped injection in each context: `<script>` in a text field,
  `" onmouseover="` in an attribute value, `javascript:` in a URL field,
  `</script>` inside a script string — each rendered inert, verified in
  output bytes.
- Missing labels, placeholder-as-label, duplicate ids, a second `main`
  smuggled in by a component: lint must catch every one.
- Keyboard traps: a dialog that cannot be escaped, a popover that
  swallows focus, a skip link to a missing target.
- Contract violations: `target="_blank"` without `rel`, an unsandboxed
  cross-origin iframe, a GET form that mutates, an image with no
  dimensions in a layout-critical slot.
- Oversize inputs: the largest legitimate collection rendered through
  each template stays within budgets; one item more than the producer's
  bound is refused at the producer, not rendered.
- A fragment that validates alone but breaks the assembled page
  (duplicate id, wrong heading level) fails the assembled gate — the
  integration check exists because this failure is real.

Fixed fixtures with expected outcomes, re-run on every toolchain
upgrade: a validator that stops catching a fixture has regressed, and
that is a build failure like any other.
