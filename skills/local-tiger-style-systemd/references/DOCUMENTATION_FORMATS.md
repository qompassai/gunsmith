# Documentation Formats

Detail for `TIGER_STYLE_SYSTEMD.md` §§32–37 and 39. Open only when this guide or a unit's
documentation is being published with images, HTML/CSS, SVG, video, or JavaScript. None of it is
required to write or review a unit.

## 32. Images

Use images only when they explain a relationship better than text. A
dependency graph of a unit family (targets, services, the timer that
activates the job) is the legitimate systemd example. Give each image
descriptive alternative text and ship the asset in the same repository.
Prefer a static SVG; strip private metadata and hostnames that are
not the reader's business from screenshots before publication.

A linked image must exist. This guide contains no placeholder image
links; the syntax below is a template for a future real asset:

```markdown
![Unit dependency graph: target, services, timer](assets/unit-graph.svg)
```

Keep the contract available as prose so an image failure cannot hide
a rule.

---

## 33. HTML

Use semantic Markdown first. Native disclosure widgets provide a
useful progressive enhancement without scripts:

<details>
<summary><strong>Failure contract</strong></summary>

A failed start leaves the unit in `failed` with its start-limit
budget, last exit status, and journal trail intact for inspection;
no partial activation is presented as success.

</details>

Do not embed unsanitized user HTML. A trusted documentation renderer
is a separate execution environment from the system being documented.

---

## 34. CSS

Styling must not carry meaning that disappears when CSS is removed.
Use a local stylesheet in a controlled documentation site; GitHub-style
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

This is an illustrative stylesheet, not active content required by
this guide. Avoid remote fonts, trackers, and styles merely to present
a configuration standard.

---

## 35. SVG Diagrams

For architecture drawings — a boot transaction, a slice hierarchy —
use static SVG with a title, description, explicit view box, and no
scripts or external resource loads. Treat an untrusted SVG as active
document content until sanitized. Store actual assets alongside the
guide.

The dependency diagram should show what pulls a unit in, what it is
ordered against, and which units share its failure fate; a straight
sequence of labels is better expressed in prose.

---

## 36. Video

Videos can demonstrate a debugging workflow (`journalctl -f` during a
restart storm, reading `systemd-analyze critical-chain`); they must
not be the only source of a rule. Provide a transcript or accompanying
steps, playback controls, captions where practical, and a link
fallback. Do not autoplay.

The following is a template, not a claim that media files are bundled:

```html
<video controls preload="none">
  <source src="assets/debugging.webm" type="video/webm">
  <a href="assets/debugging.webm">Open the debugging demonstration</a>
</video>
```

Verify the files exist before enabling this markup in a published
page.

---

## 37. JavaScript in Documentation

Documentation does not require JavaScript. Prefer `<details>` for
disclosure and plain links for navigation. If a trusted site adds
interactivity, keep scripts local, apply an appropriate Content
Security Policy, and validate DOM lookups. Insert untrusted text using
`textContent`, not `innerHTML`; avoid inline event handlers and
dynamic evaluation. The full standard must remain readable with
scripts disabled. No executable scripts are embedded in this guide.

---

## 39. Renderer Compatibility

| Feature | Plain Markdown reader | GitHub-style host | Controlled docs site |
| --- | --- | --- | --- |
| Text, tables, fenced code | Text remains useful | Supported with GFM tables | Supported |
| Relative links/images | Host-dependent | Supported when assets exist | Supported |
| `<details>` | May display markup | Usually supported | Supported |
| SVG, video | Link/text fallback | Sanitized or restricted | Policy-dependent |
| CSS and JavaScript | Not needed | Often removed | Optional, trusted only |
| Mathematics | Source remains readable | Host extension | Math renderer needed |

The shared contract and unit examples remain understandable without
rich rendering. No renderer is instructed to enable untrusted
scripts. Heading anchors follow ordinary GitHub rules.
