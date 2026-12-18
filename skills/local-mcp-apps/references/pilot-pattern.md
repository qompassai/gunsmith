# The pilot pattern in depth — gunsmith 0.4.0

Source: branch `pax/gunsmith-apps-pilot-20261209` (commit
`250f4a0`) in the primo mirror `~/.GH/Qompass/gunsmith`. All
shapes below are traced to that tree; re-read the tree before
reusing a shape, since the pilot is a pattern, not a library —
rollout servers re-implement these few dozen lines in their own
idiom rather than depending on gunsmith.

## Where things live in the pilot tree

- `src/app.rs` — the whole surface: constants, the settings and
  `_meta` constructors, the resource constructor, the renderer,
  the page template, and two of the unit tests.
- `src/server.rs` — the wiring: capabilities in `get_info`, the
  `list_resources` / `read_resource` handlers, and the
  `_meta.ui` link set on the `fleet_census` tool DEFINITION
  (`tool.meta = Some(app::tool_ui_meta())` in the tool-spec
  builder, so it rides `tools/list`). Correction recorded
  2026-12-09: an earlier wording of this reference placed the
  link in `call_tool`'s result path — the pilot code and its
  proof both put it on the definition, matching SEP-1865's
  Resource Discovery section, and the code governs.
- `src/guard.rs` — the era guard and its resources fix (§5 of
  the skill body).
- `tests/apps.rs` — the protocol proof (see
  `references/protocol-proof.md`).

## The constants

```rust
pub const UI_EXTENSION_ID: &str = "io.modelcontextprotocol/ui";
pub const DASHBOARD_URI: &str = "ui://gunsmith/census-dashboard";
pub const APP_MIME_TYPE: &str = "text/html;profile=mcp-app";
```

One URI per server under this pattern. The URI is
`ui://<server>/<surface>`; the surface name is a noun for the
view (`census-dashboard`), not the tool name.

## Advertisement and capabilities (`server.rs::get_info`)

```rust
let mut capabilities = ServerCapabilities::builder()
    .enable_tools()
    .enable_resources()
    .build();
let mut extensions = ExtensionCapabilities::new();
extensions.insert(app::UI_EXTENSION_ID.to_string(),
                  app::extension_settings());
capabilities.extensions = Some(extensions);
```

where the settings are exactly:

```rust
{"mimeTypes": ["text/html;profile=mcp-app"]}
```

The pilot is on rmcp 3.8.0, which already carries
`ServerCapabilities.extensions` (SEP-1724) — adoption was a
builder call plus method handlers, not an SDK upgrade (audit
baseline). The protocol version stays `2026-07-28` and
`supported_protocol_versions` is unchanged: Apps add no era.

## The resource (`app.rs::dashboard_resource`)

An ordinary rmcp `Resource` whose distinguishing fields are:

- `uri` — the `ui://` URI above;
- `mime_type` — `Some(APP_MIME_TYPE)`;
- `meta` — the resource `_meta` (below);
- a human `title` and a `description` that states the
  degradation contract in words ("The same census is available
  as ordinary text from the fleet_census tool") — the resource
  describes its own fallback.

## The two `_meta` shapes

Resource level — CSP with no external origins, no permissions:

```json
{"ui": {
  "csp": {
    "connectDomains": [],
    "resourceDomains": [],
    "frameDomains": [],
    "baseUriDomains": []
  },
  "permissions": {}
}}
```

Tool level — the link, on the backing tool's definition
(`app.rs::tool_ui_meta`, set as the tool's `meta` in the spec
builder; hosts read it from `tools/list`):

```json
{"ui": {"resourceUri": "ui://gunsmith/census-dashboard"}}
```

That is the entire tool-side surface. Nothing about the tool's
results changes at all — which is what makes the degradation
rule (§3 of the skill body) structural rather than a promise:
the handler never inspects whether the client declared the
extension. The spec's optional `visibility` field is not set
(default `["model", "app"]` applies), and the deprecated flat
`_meta["ui/resourceUri"]` form is never emitted.

## Render at read time (`server.rs::read_resource`)

- Any URI other than the one surface is refused in the handler
  with `ErrorData::invalid_params` (`-32602`,
  `unknown resource: <uri>`).
- The render runs on `spawn_blocking` (it does file IO over the
  fleet tree) and returns one `TextResourceContents` carrying
  the URI, the Apps MIME type, the HTML, and the resource
  `_meta` again on the content.
- A render failure is an internal error (`-32603` class), never
  a partial page.

The renderer itself (`app.rs::render_dashboard`) takes a fresh
`fleet_census` plus a `drift_report` with `live: false` — the
bound that keeps a resource read from spawning member sessions.
Drift is rendered, never suppressed: disagreements are the
dashboard's content, not its embarrassment. Each rollout
surface names its own equivalent bound in its record.

## The page and the payload escape

The page is one `const PAGE: &str` template — inline CSS,
inline script, no external references of any kind (the empty
CSP is thereby truthful). Live data rides in

```html
<script type="application/json" id="census-data">…</script>
```

filled by `embed_payload`, which serializes the payload to
JSON and replaces every `<` with `\u003c` before substitution.
A payload string containing `</script>` therefore arrives as
`\u003c/script>` and cannot close the block. The unit test
`payload_cannot_close_the_script_block` asserts the rendered
page contains exactly the template's own two literal
`</script>` occurrences under a hostile payload.

Rendering reads values out of the parsed JSON and assigns them
via `textContent` or through an `esc()` HTML-escaper for the
few `innerHTML` compositions — payload text is never inserted
as raw markup.

## The bridge (enhancement only)

After rendering the embedded snapshot, the page's script:

1. returns immediately if `window.parent === window` (no host);
2. listens for JSON-RPC messages from the parent; resolves
   pending requests by id; handles
   `ui/notifications/tool-result` by re-rendering from the
   pushed text content;
3. sends `ui/initialize` with
   `protocolVersion: "2026-01-26"`, an `appInfo`, and empty
   `appCapabilities`;
4. on answer, sends `tools/call` for `fleet_census` and
   re-renders from the fresh result;
5. on any failure, keeps the embedded snapshot — every catch in
   the script is commented `/* embedded snapshot stands */` or
   `/* keep the embedded snapshot */`.

Degradation is the default state of the page, in other words:
the bridge can only ever improve freshness, never gate
correctness.

## The era-guard fix (`src/guard.rs`)

The guard classifies each incoming method:

- forward list — `server/discover`, `ping`, `tools/list`,
  `resources/list` (params normalized before forwarding);
- shape-validated forwards — `tools/call` (params must carry a
  string tool name) and, after the pilot, `resources/read`
  (params must carry a string `uri`);
- everything else known-but-refused or unknown → the guard's
  own typed errors.

`validate_read` mirrors `validate_call`:

```rust
match params.uri {
    Some(Value::String(_)) => Ok(()),
    _ => Err("resources/read requires a uri"),
}
```

answered as `-32602`. The guard's unit tests cover: missing
params, empty params, and a non-string `uri` (all `-32602` with
that message), plus well-shaped `resources/list` /
`resources/read` frames forwarding untouched. Before this fix
the guard answered both resources methods `-32601`, and no
resource could reach the SDK at all — the failure mode a
rollout lane on a guarded server should check for first.
