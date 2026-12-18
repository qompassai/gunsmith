# Tiger Style for Zig — Documentation Media and Layout (§32–§40 detail)

Detail for §32–§40 of [TIGER_STYLE_ZIG.md](TIGER_STYLE_ZIG.md): how the
guide itself, and documentation like it, may use rich media. None of this
is required to apply the Zig rules; the guide remains usable as plain
Markdown, with no required remote assets or executable scripts. Open this
only when publishing or rendering documentation.

## §32 Images

Use images only when they explain a relationship better than text. Give
each image descriptive alternative text and ship the asset in the same
repository. Prefer a static SVG for precise diagrams and WebP/PNG for
screenshots. Strip private metadata and credentials from screenshots
before publication. A linked image must exist; this guide contains no
placeholder image links. Template for a future real asset:

```markdown
![Owned resources and their cleanup paths](assets/resource-lifetime.svg)
```

Keep the contract available as prose so an image failure cannot hide a rule.

## §33 HTML

Use semantic Markdown first. Native disclosure widgets provide progressive
enhancement without scripts:

<details>
<summary><strong>Failure contract</strong></summary>

A failure result identifies whether the operation committed state. Resource
cleanup has one owner, and cleanup errors follow a documented reporting
policy.

</details>

Do not embed unsanitized user HTML. A trusted documentation renderer is a
separate execution environment from the application being documented.

## §34 CSS

Styling must not carry meaning that disappears when CSS is removed. Use a
local stylesheet in a controlled documentation site; GitHub-style
renderers may strip it. Maintain readable contrast, keyboard focus
visibility, and a printable view.

```css
.tiger-note {
    border-inline-start: 0.25rem solid #087ea4;
    padding-inline-start: 1rem;
}
@media print {
    .tiger-interactive { display: none; }
}
```

This is an illustrative stylesheet, not active content required by the
guide. Avoid remote fonts, trackers, and styles merely to present a coding
standard.

## §35 SVG Diagrams

For architecture drawings, use static SVG with a title, description,
explicit view box, and no scripts or external resource loads. Treat an
untrusted SVG as active document content until sanitized. Store actual
assets alongside the guide. The ownership diagram should show the
resource's creator, current owner, transfer point, and
success/error/cancellation cleanup paths. A straight sequence of labels is
better expressed in prose than a large decorative diagram.

## §36 Video

Videos can demonstrate debugging or a formatter workflow; they must not be
the only source of a rule. Provide a transcript or accompanying steps,
playback controls, captions where practical, and a link fallback. Do not
autoplay. Template, not a claim that media files are bundled:

```html
<video controls preload="none">
  <source src="assets/debugging.webm" type="video/webm">
  <a href="assets/debugging.webm">Open the debugging demonstration</a>
</video>
```

Verify the files exist before enabling this markup in a published page.

## §37 JavaScript in Documentation

Documentation does not require JavaScript. Prefer `<details>` for
disclosure and plain links for navigation. If a trusted site adds
interactivity, keep scripts local, apply an appropriate Content Security
Policy, and validate DOM lookups. Insert untrusted text using
`textContent`, not `innerHTML`; avoid inline event handlers and dynamic
evaluation. The full standard must remain readable with scripts disabled.
No executable scripts are embedded in this guide.

## §38 Mathematics and Resource Models

Use mathematics to state a checkable contract, with a prose fallback. For
a zero-based slice of `length` elements, a range starting at `offset` and
containing `count` elements is valid when:

$$
0 \leq offset \leq length,\qquad 0 \leq count \leq length-offset.
$$

Check `offset <= length` before subtracting. This avoids an overflowing
`offset + count` test and allows an empty range at the end.

For admission control with at most $J$ active jobs and $Q$ queued jobs:

$$
M_{retained} \leq M_{base} + J M_{job,max} + Q M_{queued,max} + M_{cache,max}.
$$

Count parser expansion, allocator overhead, stacks, and runtime overhead
in real budgets; this model only covers the categories explicitly
included. For a measured latency budget, distinguish queue wait, I/O,
compute, and commit. No equation here is a hard-real-time guarantee.

## §39 Renderer Compatibility

| Feature | Plain Markdown reader | GitHub-style host | Controlled docs site |
| --- | --- | --- | --- |
| Text, tables, fenced code | Text remains useful | Supported with GFM tables | Supported |
| Relative links/images | Host-dependent | Supported when assets exist | Supported |
| `<details>` | May display markup | Usually supported | Supported |
| SVG, video | Link/text fallback | Sanitized or restricted | Policy-dependent |
| CSS and JavaScript | Not needed | Often removed | Optional, trusted only |
| Mathematics | Source remains readable | Host extension | Math renderer needed |

The shared contract and language examples remain understandable without
rich rendering. No renderer is instructed to enable untrusted scripts.
Heading anchors follow the host's usual slug rules.

## §40 Suggested Repository Layout

A minimal repository can place this guide at `docs/TIGER_STYLE_ZIG.md`,
production code in its language-appropriate source directory, and boundary
tests alongside that code. Keep development-tool configuration, dependency
pins, and CI checks under version control. Optional real media belongs in
`docs/assets/`. Treat the §31 example as a teaching module and adapt its
file/package layout before adding it to a production repo. Keep generated
binaries, caches, virtual environments, credentials, and test scratch
directories out of version control. Record tool versions in CI logs, with
environment values redacted.
