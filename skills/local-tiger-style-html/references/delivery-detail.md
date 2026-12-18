# Tiger Style HTML — Resources, Security, and Delivery Detail

Detail file for `TIGER_STYLE_HTML.md`. Open when working on subresource
loading, DOM weight, performance, determinism, encoding/security, URL
paths, generation pipelines, or async loading. The main guide carries
the condensed rules; this file holds the full reasoning and edge cases.

## 6. Resources, memory, performance, determinism

Every subresource has a lifetime markup controls. `loading="lazy"` defers
below-the-fold images, media, and iframes until near the viewport and MUST
NOT be applied to the primary content image. `preload` promises a resource
is needed for this page now; an unused preload is pure cost plus a console
warning — budget preloads as the scarce resource they are. Many `video`
elements hold decoders and buffers playing or not; use `preload="none"`
with a poster for click-to-play. Content removed from the DOM must release
what it held: dynamic regions are bounded (§3) and emptied deliberately,
not appended forever. `beforeunload` and unsaved-form warnings are lifetime
policy, sparingly, only where losing the user's work is the alternative.

The DOM is the memory model: every element costs layout, style, paint, and
accessibility-tree work on the reader's machine. Node count is the headline
number, depth second; wrapper `div`s from framework output and defensive
styling multiply style-recalc and layout cost and noise the accessibility
tree. Flatten wrappers carrying no semantics, styling hook, or script hook —
doing none of the three, it is packaging, not an element. Inline `style`
scatters unreviewable presentation one instance at a time, immune to
cascade deduplication; presentation belongs in stylesheets (the inline-
handler failure in a quieter voice). Hidden-but-present content is still
parsed, styled, and held: prefer not rendering, `template`, or server-side
selection over shipping three versions of a region and hiding two.
Generating a navigation block once per page at build time is fine; shipping
it three times in one page for responsive variants is not.

Performance is not asking the browser to wait. Head stylesheets block first
paint by design — keep them few and small; a head script without `defer` or
`async` blocks parsing, the most expensive stall; synchronous third-party
scripts are forbidden in new work, putting first paint on someone else's
uptime. The largest contentful element loads first-class:
`fetchpriority="high"`, never `loading="lazy"`, everything below the fold
the inverse, and one `fetchpriority="high"` per page — everything cannot be
the priority. Images declare geometry (§5), carry `decoding="async"` when
offscreen, and use `srcset`/`sizes` so the browser downloads the size it
needs. Fonts carry a display policy (`font-display`) in the stylesheet;
markup's part is restraint — preload at most the one critical font file,
never a whole family. Measure real pages on real networks (developer tools,
Lighthouse, WebPageTest) against the budgets; a speed claim no tool
produced is marketing.

Same source, same bytes, so diffs mean something. Attribute order is stable
— generators emit one declared order (e.g. `class`, `id`, `data-*`, then the
rest), hand edits preserve the file's order; order churn makes every diff
lie. No clocks, randomness, or environment in output: no timestamps, random
ids, "generated at" build times, or unordered-map iteration feeding the
document; derive needed unique ids from content (slug, hash prefix).
Formatting is idempotent and gated (`superhtml fmt --check` in the
pipeline, §8). Templates are pinned like dependencies (§8); a generator
upgrade is reviewed against its output diff across the whole site.

## 7. Security, paths, pipelines, async

**Encode by context, at the boundary, by the layer that owns it.** Untrusted
data enters at least four contexts — text content, quoted attribute values,
URL attributes (`href`, `src`, `action`), script content — each with a
different escaping regime. Text-safe is not attribute-safe; neither is safe
in a URL, where `javascript:`/`data:` schemes are the payload, or in a
script, where `</script>` ends the element from inside. The templating
layer MUST know each interpolation's context and encode accordingly;
hand-rolled call-site escaping confuses contexts. Under-encoding is the
vulnerability; over-encoding (double-encoded, corrupted text) is the same
bug class reversed and signs a pipeline encoding twice.

- **No inline event handlers** (`onclick`, `onerror`, `onload`, …), no
  convenience exception: they require CSP `unsafe-inline`, retiring the
  policy, and hide behavior from review. Behavior attaches from scripts
  with listeners, auditable. Markup a strict CSP would break is wrong
  markup; CSP-compatibility is a reviewable property.
- **No `javascript:` URLs** anywhere a URL is accepted. A link's destination
  is data; code is not data.
- `target="_blank"` is rare (it confiscates navigation choice) and always
  paired with `rel="noopener"`, plus `noreferrer` where the destination
  should not learn the source. Current browsers imply `noopener` — verify
  on MDN rather than trusting either direction [H2] — but the explicit
  attribute is free and keeps older engines and non-browser consumers
  honest.
- Every `iframe` has a `title` and the least `sandbox` token set that lets
  it function, ideally none (inert, opaque-origin). Trap: `allow-scripts`
  with `allow-same-origin` lets a same-origin framed document remove its
  own sandbox — no sandbox at all. Cross-origin embeds get
  `referrerpolicy` and, where supported, `credentialless` consideration;
  each is a named dependency with an owner.
- Scripts/stylesheets not self-hosted carry `integrity` (pinned hash) and
  `crossorigin`, or do not load. A compromised CDN without SRI is a script
  you shipped.
- Forms post to `https` actions on origins you control; never echo
  credentials or tokens into URLs or hidden fields that markup broadcasts
  through referrers and logs; never place secrets in markup — view-source
  is a public API.
- User-supplied markup is not markup: render as text, or pass a reviewed
  sanitizer whose allowlist is a deliberate document. "The framework
  escapes by default" is verified once, in writing, per framework.

Paths: choose one URL policy per site — root-relative (`/assets/x.css`,
breaks under subpath hosting) or document-relative (`../assets/x.css`,
breaks when a page moves depth) — apply uniformly, generators enforce;
mixed policies break at the worst time. Paths are case-sensitive on Linux
servers even when the authoring filesystem is not (`Logo.PNG` as `logo.png`
works on the laptop, 404s in production); the link check runs where case
matters or not at all. No `file://`, author-machine absolute paths,
`localhost` outside development fixtures, or credentials in URLs (logged,
cached, screenshotted). Published filenames are a public contract,
append-only; rename or move breaks external links, cached pages, and
bookmarks — redirect deliberately when one must change. Downloads declare
themselves (`download`; link text naming format and size for large files).

Pipelines (static-site generator, templating runtime, CMS) get process
discipline: generation bounded (input counts/sizes, include depth, template
recursion — a self-including template is an infinite loop with a deploy
step); exit codes checked, validators and link checking on the output, any
nonzero exit fails the build ("succeeded with warnings" published the
warnings); no render-time network fetches without pinning and integrity, or
the build is whatever the remote serves that day; build-time and
request-time generation follow the same rules, runtime engines getting the
same context-encoding review and fixture validation since production output
cannot be gated page by page; intermediates and caches stay out of the
published tree — what ships is the reviewed artifact set listed in the
build log, never "whatever was in the directory."

Parser, network, and renderer race by design; markup sets the terms.
`defer` scripts execute in document order after parsing, `async` whenever
they land — order-dependent code on `async` is a race with good bandwidth;
module scripts are deferred by default, one more reason to prefer them.
Layout and meaning must not depend on independent resources' arrival order;
fixed geometry (§5) leaves arrival affecting only paint timing. Resource
hints are concurrency claims spent sparingly: `preconnect` to the few
origins that matter, `dns-prefetch` for plausible ones, nothing
speculative; a hint list longer than the resource list is noise. Third-
party tags load `async` or not at all and never gate first paint or form
submission; a vendor snippet demanding synchronous loading is the finding.
Script-inserted late content must not shove reading position — layout shift
is a concurrency bug visible to humans; reserve space or place it off the
reading path.
