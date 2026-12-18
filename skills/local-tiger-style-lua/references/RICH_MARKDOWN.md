# Tiger Style Lua — Rich Markdown and Rendering

Templates and rendering-test material: CSS, images, HTML, SVG, video,
JavaScript, LaTeX, renderer compatibility, repository layout, and
media-conversion commands. Open this only when producing a richly rendered
document; the documentation principles (semantic Markdown first, styling and
scripts as progressive enhancement, never load-bearing) are in the main guide.

Asset warning: the `assets/…` files referenced below
(`tiger-style-lua.{avif,webp,png}`, `state-flow.svg`,
`tiger-style-demo-poster.webp`, `tiger-style-demo.{webm,mp4}`) do not exist
in this skill directory. Treat every embed below as a template to copy once
real assets exist, not as a live reference.

## Style block and rendering layers

<!--
Rendering layers:
    - CommonMark/GFM Markdown
    - Markdown images
    - Raw HTML
    - HTML5 video
    - Inline SVG
    - Optional CSS
    - Optional JavaScript
    - LaTeX/MathJax-compatible mathematics

Renderer note:
    Markdown renderers differ. GitHub intentionally sanitizes active content,
    including JavaScript and much custom CSS. The Markdown, images, links,
    <details>, many HTML elements, and supported math remain useful there.
    For the complete HTML/CSS/JS/video experience, use a trusted local Markdown
    renderer that permits raw HTML and scripts.

===============================================================================
-->

<style>
:root {
  --tiger-bg: #07111f;
  --tiger-panel: #0b1728;
  --tiger-panel-2: #10233b;
  --tiger-line: #244764;
  --tiger-text: #e7f2ff;
  --tiger-muted: #9eb6ca;
  --tiger-blue: #33ccff;
  --tiger-blue-2: #7ee7ff;
  --tiger-warning: #ffd580;
  --tiger-danger: #ff7f93;
}

.tiger-card {
  border: 1px solid var(--tiger-line);
  border-radius: 12px;
  padding: 1rem 1.2rem;
  margin: 1rem 0;
  background: var(--tiger-panel);
  color: var(--tiger-text);
}

.tiger-priority {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: .75rem;
}

.tiger-priority > div {
  border: 1px solid var(--tiger-line);
  border-radius: 10px;
  padding: 1rem;
  text-align: center;
  background: var(--tiger-panel-2);
}

.tiger-accent {
  color: var(--tiger-blue);
}

.tiger-muted {
  color: var(--tiger-muted);
}

.tiger-warning {
  border-left: 4px solid var(--tiger-warning);
  padding-left: 1rem;
}

.tiger-danger {
  border-left: 4px solid var(--tiger-danger);
  padding-left: 1rem;
}

.tiger-media {
  max-width: 100%;
  border: 1px solid var(--tiger-line);
  border-radius: 12px;
}

.tiger-code-note {
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
}

@media (max-width: 780px) {
  .tiger-priority {
    grid-template-columns: 1fr;
  }
}

@media print {
  .tiger-no-print {
    display: none;
  }
}
</style>

## Images

### Standard Markdown image

```markdown
![Tiger Style Lua architecture](assets/tiger-style-lua.webp)
```

### HTML image with explicit dimensions

```html
<img
  src="assets/tiger-style-lua.webp"
  alt="Tiger Style Lua architecture"
  width="960"
  loading="lazy"
  decoding="async">
```

### Responsive `<picture>`

```html
<picture>
  <source srcset="assets/tiger-style-lua.avif" type="image/avif">
  <source srcset="assets/tiger-style-lua.webp" type="image/webp">
  <img
    src="assets/tiger-style-lua.png"
    alt="Tiger Style Lua architecture"
    loading="lazy">
</picture>
```

---

## HTML

Markdown can contain raw HTML when the renderer permits it.

```html
<details>
  <summary>Tiger Style invariant</summary>

  A successful operation must leave state internally consistent.
</details>
```

<details>
  <summary><strong>Tiger Style invariant</strong></summary>

  A successful operation must leave state internally consistent.

</details>

### HTML table

<table>
  <thead>
    <tr>
      <th>Priority</th>
      <th>Question</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td>Safety</td>
      <td>Can this state become invalid or unbounded?</td>
    </tr>
    <tr>
      <td>Performance</td>
      <td>What resource dominates the workload?</td>
    </tr>
    <tr>
      <td>Developer Experience</td>
      <td>Can a reviewer understand the contract quickly?</td>
    </tr>
  </tbody>
</table>

---

## CSS

The `<style>` block above defines the classes used below.

A renderer that allows raw CSS can use classes such as:

```html
<div class="tiger-card">
  Styled content.
</div>
```

<div class="tiger-card">
<strong>Tiger Style:</strong> styling is progressive enhancement. The underlying
documentation must remain understandable if custom CSS is stripped.
</div>

### Security rule for documentation CSS

Do not depend on remote CSS from an untrusted origin merely to make technical
documentation readable.

Documentation should remain semantically useful without styling.

---

## SVG Diagrams

Inline SVG is useful for diagrams because it is:

- vector-based;
- text-searchable;
- resolution-independent;
- embeddable directly in Markdown/HTML;
- script-free when used carefully.

### Tiger Style priority diagram

<svg
  class="tiger-media"
  viewBox="0 0 1000 260"
  role="img"
  aria-labelledby="tiger-priority-title tiger-priority-desc"
  xmlns="http://www.w3.org/2000/svg">

  <title id="tiger-priority-title">Tiger Style priority order</title>
  <desc id="tiger-priority-desc">
    Safety precedes performance, which precedes developer experience.
  </desc>

  <defs>
    <marker
      id="tiger-arrow"
      markerWidth="10"
      markerHeight="10"
      refX="8"
      refY="3"
      orient="auto"
      markerUnits="strokeWidth">
      <path d="M0,0 L0,6 L9,3 z" fill="#7ee7ff"/>
    </marker>
  </defs>

  <rect x="40" y="70" width="250" height="100" rx="16"
        fill="#10233b" stroke="#33ccff" stroke-width="3"/>
  <text x="165" y="113" text-anchor="middle"
        fill="#e7f2ff" font-size="26" font-weight="700">1. Safety</text>
  <text x="165" y="145" text-anchor="middle"
        fill="#9eb6ca" font-size="16">Correctness and bounds</text>

  <rect x="375" y="70" width="250" height="100" rx="16"
        fill="#10233b" stroke="#33ccff" stroke-width="3"/>
  <text x="500" y="113" text-anchor="middle"
        fill="#e7f2ff" font-size="26" font-weight="700">2. Performance</text>
  <text x="500" y="145" text-anchor="middle"
        fill="#9eb6ca" font-size="16">Predictable resource use</text>

  <rect x="710" y="70" width="250" height="100" rx="16"
        fill="#10233b" stroke="#33ccff" stroke-width="3"/>
  <text x="835" y="108" text-anchor="middle"
        fill="#e7f2ff" font-size="24" font-weight="700">3. Developer</text>
  <text x="835" y="137" text-anchor="middle"
        fill="#e7f2ff" font-size="24" font-weight="700">Experience</text>

  <line x1="290" y1="120" x2="365" y2="120"
        stroke="#7ee7ff" stroke-width="4"
        marker-end="url(#tiger-arrow)"/>

  <line x1="625" y1="120" x2="700" y2="120"
        stroke="#7ee7ff" stroke-width="4"
        marker-end="url(#tiger-arrow)"/>
</svg>

### State flow diagram

<svg
  class="tiger-media"
  viewBox="0 0 1000 440"
  role="img"
  aria-labelledby="state-flow-title"
  xmlns="http://www.w3.org/2000/svg">

  <title id="state-flow-title">Tiger Style Lua state flow</title>

  <defs>
    <marker
      id="state-arrow"
      markerWidth="10"
      markerHeight="10"
      refX="8"
      refY="3"
      orient="auto"
      markerUnits="strokeWidth">
      <path d="M0,0 L0,6 L9,3 z" fill="#33ccff"/>
    </marker>
  </defs>

  <g fill="#10233b" stroke="#33ccff" stroke-width="3">
    <rect x="60" y="70" width="210" height="75" rx="12"/>
    <rect x="395" y="70" width="210" height="75" rx="12"/>
    <rect x="730" y="70" width="210" height="75" rx="12"/>
    <rect x="395" y="250" width="210" height="75" rx="12"/>
  </g>

  <g fill="#e7f2ff" font-size="22" text-anchor="middle">
    <text x="165" y="116">Validated input</text>
    <text x="500" y="116">Control function</text>
    <text x="835" y="116">Pure leaf work</text>
    <text x="500" y="296">Commit mutation</text>
  </g>

  <g stroke="#33ccff" stroke-width="4" marker-end="url(#state-arrow)">
    <line x1="270" y1="108" x2="385" y2="108"/>
    <line x1="605" y1="108" x2="720" y2="108"/>
    <line x1="835" y1="145" x2="585" y2="245"/>
    <line x1="500" y1="145" x2="500" y2="240"/>
  </g>
</svg>

### External SVG image

```markdown
![State flow](assets/state-flow.svg)
```

---

## Video

Markdown has no universal native video syntax, so use HTML5.

```html
<video
  controls
  preload="metadata"
  width="960"
  poster="assets/tiger-style-demo-poster.webp">
  <source src="assets/tiger-style-demo.webm" type="video/webm">
  <source src="assets/tiger-style-demo.mp4" type="video/mp4">
  Your renderer cannot play this video.
</video>
```

### Recommended video policy

- default to `controls`;
- default to `preload="metadata"`;
- do not autoplay documentation videos;
- provide WebM and MP4 when broad browser compatibility matters;
- include a poster image;
- include explanatory text next to the video;
- never make video the only place where important documentation exists.

### Optional direct link fallback

```markdown
[Open the Tiger Style demo video](assets/tiger-style-demo.webm)
```

---

## JavaScript

<div class="tiger-warning">

**Important:** GitHub and many secure Markdown renderers remove or disable
`<script>` elements. JavaScript in documentation should therefore be optional
progressive enhancement, never a requirement for understanding the guide.

</div>

A trusted local renderer that permits scripts can use:

```html
<button id="tiger-toggle">Toggle Tiger Style note</button>

<div id="tiger-js-note">
  JavaScript is optional. The documentation remains readable without it.
</div>

<script>
(() => {
  "use strict";

  const button = document.getElementById("tiger-toggle");
  const note = document.getElementById("tiger-js-note");

  if (!(button instanceof HTMLButtonElement)) {
    return;
  }

  if (!(note instanceof HTMLElement)) {
    return;
  }

  button.addEventListener("click", () => {
    note.hidden = !note.hidden;
  });
})();
</script>
```

<div class="tiger-no-print">
  <button id="tiger-toggle" type="button">Toggle Tiger Style note</button>
  <div id="tiger-js-note" class="tiger-card">
    JavaScript is optional. The documentation remains readable without it.
  </div>
</div>

<script>
(() => {
  "use strict";

  const button = document.getElementById("tiger-toggle");
  const note = document.getElementById("tiger-js-note");

  if (!(button instanceof HTMLButtonElement)) {
    return;
  }

  if (!(note instanceof HTMLElement)) {
    return;
  }

  button.addEventListener("click", () => {
    note.hidden = !note.hidden;
  });
})();
</script>

### JavaScript documentation rules

1. Do not load arbitrary third-party scripts.
2. Prefer no JavaScript when native HTML solves the problem.
3. Use `<details>` and `<summary>` for disclosure widgets.
4. Keep JavaScript isolated from the content model.
5. Validate queried DOM elements before use.
6. Avoid inline event attributes such as `onclick="..."`.
7. Use event listeners.
8. Do not insert untrusted strings with `innerHTML`.
9. Prefer `textContent` for text.
10. Keep documentation useful when scripting is disabled.

---

## LaTeX and Mathematics

Many Markdown environments support LaTeX-style mathematics.

### Inline math

Tiger Style priorities may be represented as
\(S > P > D\), where \(S\) is safety, \(P\) performance, and \(D\) developer
experience.

### Display math

\[
\text{Priority}(S) > \text{Priority}(P) > \text{Priority}(D)
\]

### Capacity invariant

For a bounded queue:

\[
0 \leq q_{\text{count}} \leq q_{\text{capacity}}
\]

A push operation is permitted only when:

\[
q_{\text{count}} < q_{\text{capacity}}
\]

After a successful push:

\[
q'_{\text{count}} = q_{\text{count}} + 1
\]

### Slice invariant

For Lua's conventional one-based indexing:

\[
1 \leq i_{\text{first}}
\]

\[
0 \leq n_{\text{items}}
\]

For a non-empty slice:

\[
i_{\text{first}} + n_{\text{items}} - 1 \leq n_{\text{array}}
\]

### Performance model

\[
T_{\text{request}}
=
T_{\text{queue}}
+
T_{\text{I/O}}
+
T_{\text{compute}}
+
T_{\text{serialization}}
\]

### Bounded memory model

\[
M_{\text{retained}}
\leq
M_{\text{cache,max}}
+
M_{\text{queue,max}}
+
M_{\text{active,max}}
\]

The point is not mathematical decoration. The equations make invariants and
capacity assumptions explicit.

---

## Renderer Compatibility

No single Markdown engine supports every rich feature identically.

| Feature | Plain Markdown | GitHub/GFM | Trusted HTML-capable renderer |
|---|---:|---:|---:|
| Headings/lists/code | Yes | Yes | Yes |
| Markdown images | Yes | Yes | Yes |
| Raw HTML | Renderer-dependent | Limited/sanitized | Usually |
| `<details>` | No | Yes | Usually |
| Inline SVG | Renderer-dependent | Sanitized/limited | Usually |
| HTML5 `<video>` | No | Limited | Usually |
| `<style>` | No | Sanitized/removed | Usually |
| `<script>` | No | Removed | Optional |
| LaTeX math | Extension | Supported contexts | Math extension/MathJax/KaTeX |
| Mermaid | Extension | Supported by some hosts | Plugin-dependent |

### Best portability strategy

Use this hierarchy:

1. semantic Markdown;
2. standard links and images;
3. accessible HTML;
4. inline SVG;
5. CSS as progressive enhancement;
6. video with a link fallback;
7. JavaScript only for optional behavior.

---

## Suggested Repository Layout

```text
docs/
├── TIGER_STYLE_LUA.md
└── assets/
    ├── tiger-style-lua.avif
    ├── tiger-style-lua.webp
    ├── tiger-style-lua.png
    ├── state-flow.svg
    ├── tiger-style-demo-poster.webp
    ├── tiger-style-demo.webm
    └── tiger-style-demo.mp4
```

### Arch Linux media conversion examples

Image:

```bash
magick input.png -strip -quality 82 docs/assets/tiger-style-lua.webp
```

Video:

```bash
ffmpeg \
  -i input.mkv \
  -map_metadata -1 \
  -c:v libvpx-vp9 \
  -crf 31 \
  -b:v 0 \
  -c:a libopus \
  docs/assets/tiger-style-demo.webm
```

MP4 fallback:

```bash
ffmpeg \
  -i input.mkv \
  -map_metadata -1 \
  -c:v libx264 \
  -crf 22 \
  -preset medium \
  -pix_fmt yuv420p \
  -c:a aac \
  -movflags +faststart \
  docs/assets/tiger-style-demo.mp4
```

Poster:

```bash
ffmpeg \
  -ss 00:00:01 \
  -i docs/assets/tiger-style-demo.mp4 \
  -frames:v 1 \
  docs/assets/tiger-style-demo-poster.webp
```
