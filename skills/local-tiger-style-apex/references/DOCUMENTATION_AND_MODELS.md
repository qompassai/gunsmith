# Tiger Style Apex — Resource Models and Documentation Media

Detail file for `TIGER_STYLE_APEX.md`. Open for the full budget
equations, or when adding images, HTML, CSS, SVG, video, or JavaScript
to Apex documentation.

## Mathematics and Resource Models

Use mathematics to state a checkable contract, with a prose fallback.
The headroom rule of §5 is an admission test. Let $U$ be the budget a
feature uses in its worst realistic transaction (a 200-record trigger
chunk, measured with the `Limits` class), and $L$ the platform limit for
the same resource. The feature is admissible only when, for **every**
metered resource — SOQL, DML statements, DML rows, CPU, heap, callouts —

$$
U_{\text{feature}} + U_{\text{org automation}} \;\leq\; \tfrac{1}{2}\, L
$$

where $U_{\text{org automation}}$ is the measured consumption of the
flows, other triggers, and package automation sharing the transaction.
The $\tfrac{1}{2}$ is this guide's policy, not a platform fact: it prices
in the automation you did not write and the import you have not met yet.

For async fan-out, the daily check is the same shape. If a design enqueues
$J$ jobs per triggering event and expects $E$ events per day, it needs

$$
J \times E \;\leq\; \text{DailyAsyncApexExecutions}
\;=\; \max(250{,}000,\; 200 \times \text{applicable licenses})
$$

counted against *all* async work in the org, not just this feature's.
For a chained Queueable with per-chunk work $W$ and a depth cap $D$, the
worst-case total work is $D \times W$ by construction — which is why the
cap is a named constant (§21) and not a data condition: data conditions
fail open; constants fail arithmetic, on paper, in review.

No equation here is a hard-real-time guarantee; governor enforcement is.
These models exist so a budget argument can be checked in review instead
of in a limit exception.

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

The shared contract and language examples remain understandable without
rich rendering. No renderer is instructed to enable untrusted scripts.
Heading anchors follow ordinary GitHub rules.

## Documentation media

- **Images:** only when a relationship (an object's automation map, an async chain) beats text.
  Descriptive alt text; asset ships in the same repo; strip org names, record IDs, and user data
  from screenshots — a Setup screenshot is a partial org export. No placeholder links; keep the
  contract in prose so an image failure hides no rule.
- **HTML:** semantic Markdown first; native `<details>` disclosure needs no scripts. Never embed
  unsanitized user HTML — "HTML from the org" (field values, email content) gets
  `TIGER_STYLE_APEX.md` §18 output discipline wherever rendered.
- **CSS:** meaning must not disappear without it. Local stylesheet in a controlled docs site
  (GitHub-style renderers may strip it); readable contrast, visible keyboard focus, printable view.
  No remote fonts or trackers for a coding standard.
- **SVG:** static, with title, description, explicit view box, no scripts or external loads; treat
  untrusted SVG as active content until sanitized. The diagram worth drawing shows the transaction
  boundary; a sequence of class names is prose.
- **Video:** may show replay debugging or a gate run; never the only source of a rule. Transcript or
  steps, controls, captions where practical, link fallback, no autoplay, never recorded against
  production — scratch org with factory data. Verify files exist before enabling markup.
- **JavaScript:** documentation does not require it; prefer `<details>` and links. If a trusted site
  adds it: local scripts, CSP, validated DOM lookups, `textContent` not `innerHTML`, no inline
  handlers or dynamic evaluation, fully readable with scripts disabled. Product JavaScript (LWC)
  follows its own guide.
