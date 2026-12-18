# Tiger Style CMake — Documentation Media and Resource Models

Detail file for `TIGER_STYLE_CMAKE.md`. Open only when adding images, HTML/CSS/SVG/video/JavaScript, mathematics, or renderer-dependent content to documentation. None of it is required to apply the CMake rules; no executable scripts are embedded in the guide.

## Images

Use images only when they explain a relationship better than text. Give each
image descriptive alternative text and ship the asset in the same repository.
Prefer a static SVG for precise diagrams and WebP/PNG for screenshots. Strip
private metadata and credentials from screenshots before publication.

A linked image must exist. This guide does not contain placeholder image links;
the optional image syntax below is a template for a future real asset:

```markdown
![The target graph: producers, consumers, visibility edges](assets/target-graph.svg)
```

Keep the contract available as prose so an image failure cannot hide a rule.

---

## HTML

Use semantic Markdown first. Native disclosure widgets provide a useful
progressive enhancement without scripts:

<details>
<summary><strong>Failure contract</strong></summary>

A failed configure leaves the build directory in a stated condition:
reusable, stale, or to be deleted. Generated files have one owning target,
and cleanup is deleting the build directory, never editing its cache.

</details>

Do not embed unsanitized user HTML. A trusted documentation renderer is a separate
execution environment from the application being documented.

---

## CSS

Styling must not carry meaning that disappears when CSS is removed. Use a local
stylesheet in a controlled documentation site; GitHub-style renderers may strip
it. Maintain readable contrast, keyboard focus visibility, and a printable view.

```css
.tiger-note {
    border-inline-start: 0.25rem solid #087ea4;
    padding-inline-start: 1rem;
}
@media print {
    .tiger-interactive { display: none; }
}
```

This is an illustrative stylesheet, not active content required by this guide.
Avoid remote fonts, trackers, and styles merely to present a coding standard.

---

## SVG Diagrams

For architecture drawings, use static SVG with a title, description, explicit
view box, and no scripts or external resource loads. Treat an untrusted SVG as
active document content until sanitized. Store actual assets alongside the guide.

The target-graph diagram should show each target, the targets it links, and
the visibility of each edge (solid for `PUBLIC`, dashed for `PRIVATE`,
dotted for `INTERFACE`) — the contract drawn once, worth more than a
decorative pipeline picture. A straight sequence of labels is better expressed
in prose than a large decorative diagram.

---

## Video

Videos can demonstrate debugging or a formatter workflow; they must not be the
only source of a rule. Provide a transcript or accompanying steps, playback
controls, captions where practical, and a link fallback. Do not autoplay.

The following is a template, not a claim that media files are bundled:

```html
<video controls preload="none">
  <source src="assets/debugging.webm" type="video/webm">
  <a href="assets/debugging.webm">Open the debugging demonstration</a>
</video>
```

Verify the files exist before enabling this markup in a published page.

---

## JavaScript in Documentation

Documentation does not require JavaScript. Prefer `<details>` for disclosure
and plain links for navigation. If a trusted site adds interactivity, keep scripts
local, apply an appropriate Content Security Policy, and validate DOM lookups.
Insert untrusted text using `textContent`, not `innerHTML`; avoid inline event
handlers and dynamic evaluation. The full standard must remain readable with
scripts disabled. No executable scripts are embedded in this guide.

---

## Mathematics and Resource Models

Use mathematics to state a checkable contract, with a prose fallback.
For a zero-based list of `length` elements, an index `i` is valid for
`list(GET)` when:

$$
0 \leq i < length.
$$

Check the bound against `list(LENGTH)` **before** the `GET`. CMake fails the
configure on an out-of-range index, which is the desired loud failure — but
only if the input was external; an index the project computed itself being
out of range is a bug the check exists to catch at the boundary, not inside
a loop three calls deep.

For a parallel build with at most $J_c$ compile jobs and $J_l$ link jobs
(the main guide's job pools), peak memory is bounded by:

$$
M_{build} \leq M_{base} + J_c \cdot M_{compile,max} + J_l \cdot M_{link,max}.
$$

This is why the link pool is usually set to 1 or 2 on large graphs: link
steps dominate $M_{max}$, and an unbounded link pool converts a fast build
into an OOM kill. The model covers only the categories named; generator and
toolchain overhead are measured separately.

For a test suite of $n$ tests with timeouts $T_i$, the worst-case
suite duration at parallelism $J$ is bounded below by
$\max_i T_i$ and above by $\sum_i T_i$; the honest planning number for a
serial run is the sum, which is computable from the test properties without
running anything. A suite whose summed timeouts exceed its CI budget has a
budget defect that no amount of usually-fast tests fixes.

No equation here is a hard-real-time guarantee.

---

## Renderer Compatibility

| Feature | Plain Markdown reader | GitHub-style host | Controlled docs site |
| --- | --- | --- | --- |
| Text, tables, fenced code | Text remains useful | Supported with GFM tables | Supported |
| Relative links/images | Host-dependent | Supported when assets exist | Supported |
| `<details>` | May display markup | Usually supported | Supported |
| SVG, video | Link/text fallback | Sanitized or restricted | Policy-dependent |
| CSS and JavaScript | Not needed | Often removed | Optional, trusted only |
| Mathematics | Source remains readable | Host extension | Math renderer needed |

The shared contract and language examples remain understandable without rich
rendering. No renderer is instructed to enable untrusted scripts.

---
