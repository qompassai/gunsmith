# Documentation Media and Renderer Compatibility

Detail for [TIGER_STYLE_POWERSHELL.md](TIGER_STYLE_POWERSHELL.md). Open only when
publishing this guide (or estate documentation like it) with images, HTML, CSS,
SVG, video, or JavaScript. The guide itself needs none of them: it stays plain
Markdown, with no required remote assets and no executable scripts, and every
rule remains available as prose so a rendering failure cannot hide it.

## Images and SVG

Use an image only when it explains a relationship better than text. Give it
descriptive alternative text and ship the asset in the same repository; a
linked image must exist — no placeholder links. Prefer static SVG for precise
diagrams and WebP/PNG for screenshots. Strip private metadata and credentials
from screenshots before publication: a terminal screenshot with a token in the
prompt is a credential leak with extra steps.

Static SVG carries a title, description, and explicit view box, with no
scripts and no external resource loads. Treat an untrusted SVG as active
document content until sanitized. An ownership diagram shows the resource's
creator, current owner, transfer point, and success/error/cancellation
cleanup paths; a straight sequence of labels is better as prose than as a
large decorative diagram.

## HTML, CSS, and JavaScript

Semantic Markdown first. Native `<details>` disclosure is a useful progressive
enhancement without scripts. Do not embed unsanitized user HTML; a trusted
documentation renderer is a separate execution environment from the
application being documented — the same suspicion the main guide's §18 applies to any text a
shell might evaluate.

Styling must not carry meaning that disappears when CSS is removed. Use a
local stylesheet in a controlled documentation site (GitHub-style renderers
may strip it), maintain readable contrast, keyboard focus visibility, and a
printable view, and avoid remote fonts, trackers, and styles merely to
present a coding standard.

Documentation does not require JavaScript; prefer `<details>` and plain links.
If a trusted site adds interactivity, keep scripts local, apply an appropriate
Content Security Policy, validate DOM lookups, insert untrusted text with
`textContent` (not `innerHTML`), and avoid inline event handlers and dynamic
evaluation — the documentation-site version of the main guide §18's `Invoke-Expression` rule.
The full standard must remain readable with scripts disabled.

## Video

Video can demonstrate debugging in the PowerShell Editor Services adapter or a
formatter workflow; it must not be the only source of a rule. Provide a
transcript or accompanying steps, playback controls, captions where practical,
and a link fallback. Do not autoplay, and verify the files exist before
enabling any such markup in a published page.

## Renderer Compatibility

| Feature | Plain Markdown reader | GitHub-style host | Controlled docs site |
| --- | --- | --- | --- |
| Text, tables, fenced code | Text remains useful | Supported with GFM tables | Supported |
| Relative links/images | Host-dependent | Supported when assets exist | Supported |
| `<details>` | May display markup | Usually supported | Supported |
| SVG, video | Link/text fallback | Sanitized or restricted | Policy-dependent |
| CSS and JavaScript | Not needed | Often removed | Optional, trusted only |
| Mathematics | Source remains readable | Host extension | Math renderer needed |

No renderer is instructed to enable untrusted scripts. Internal links follow
ordinary GitHub heading anchors.
