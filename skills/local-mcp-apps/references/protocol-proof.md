# The acceptance proof in depth — `tests/apps.rs`

Source: `tests/apps.rs` on branch
`pax/gunsmith-apps-pilot-20261209` (gunsmith 0.4.0, commit
`250f4a0`) in the primo mirror `~/.GH/Qompass/gunsmith`, plus
the era-guard unit tests in `src/guard.rs` and the surface unit
tests in `src/app.rs`. This is the shape every rollout lane's
protocol proof follows (§6 of the skill body).

## How the proof is built

- **The real binary, over stdio.** The scripted client spawns
  `CARGO_BIN_EXE_gunsmith` as a child process and speaks
  newline-delimited JSON-RPC to it, with a 60 s timeout. Nothing
  is mocked at the protocol layer: the era guard, the SDK, and
  the handlers all run.
- **A fixture fleet, not the live one.** `build_fleet` writes a
  temp tree containing exactly one installed member (`alpha`,
  with a minimal valid agent card and a MANIFEST naming it
  INSTALLED) and empty mirror / skills / catalogue roots, so
  the census under test is exactly this fixture and every
  assertion can name its expected member.
- **Client capabilities are the variable.** Each session's
  requests carry a `_meta` built from a client-capabilities
  value; session A includes the
  `io.modelcontextprotocol/ui` declaration, session B omits it.
  That single difference is what the degradation comparison
  isolates.

## The five tests

1. **`capabilities_advertise_the_apps_extension`** (unit-level,
   against `GunsmithServer::get_info`): tools capability kept,
   resources capability present, and the extensions map's
   `io.modelcontextprotocol/ui` settings equal
   `{"mimeTypes": ["text/html;profile=mcp-app"]}`.
2. **`dashboard_renders_the_fixture_fleet`** (unit-level,
   against `render_dashboard` on the fixture config): the page
   contains its title and the fixture member inside the payload
   (`"name":"alpha"`), proving render-at-read-time pulls live
   state rather than a canned page.
3. **`apps_session_negotiates_fetches_and_falls_back`** (the
   two-session proof proper):
   - Session A discover: the advertisement is present.
   - Session A `resources/list`: exactly one resource; its URI
     is the dashboard URI, its `mimeType` the Apps MIME type,
     and its `_meta.ui.csp` lists are empty.
   - Session A `resources/read`: one content item with the Apps
     MIME type; the HTML contains the fixture member and the
     payload block (`id="census-data"`).
   - Session A `tools/list`: the `fleet_census` DEFINITION
     carries the `_meta.ui.resourceUri` link (asserted on the
     list entry — correction recorded 2026-12-09: an earlier
     wording of this reference placed the assertion on the
     call result; the test asserts it on `tools/list`).
   - Session A `fleet_census`: the text parses to the
     fixture census (`member_count` 1, member `alpha`).
   - Session B `fleet_census` (no extension declared): the text
     result is asserted **equal** to session A's — the
     byte-identical degradation proof.
4. **`unknown_resource_read_is_a_typed_refusal`**: reading
   `ui://gunsmith/nope` returns error code `-32602` with a
   message naming the unknown URI — a typed refusal from the
   handler, not a panic, an empty page, or a generic error.
5. **`read_without_uri_is_refused_at_the_guard`**: a
   `resources/read` frame with no `uri` returns `-32602` with
   the exact message `resources/read requires a uri`, answered
   by the era guard before the frame reaches the SDK.

## Supporting unit tests

- `src/app.rs`: `payload_cannot_close_the_script_block` (the
  markup-injection case — a payload of
  `</script><script>alert(1)</script>` leaves exactly the
  template's two literal closing tags in the page, the payload's
  `<` present only as `\u003c`);
  `dashboard_resource_carries_the_apps_shape` (URI, MIME type,
  empty CSP domain lists on the resource constructor);
  `extension_settings_name_the_apps_mime_type`.
- `src/guard.rs`: the `resources/read` shape cases — missing
  params, empty params, non-string `uri` (all `-32602`,
  `resources/read requires a uri`) — and well-shaped
  `resources/list` / `resources/read` frames forwarded
  untouched.

## The pilot's banked numbers

Run on primo against the merged pilot tree, 2026-12-09:

- Full battery **53/53** — lib 26, apps 5, battery 9,
  catalogue 6, t3 7.
- `cargo clippy` with `-D warnings`: clean.
- `cargo fmt --check`: clean.

A rollout lane reports its own numbers in the same shape
(battery total with its per-suite split, clippy verdict, fmt
verdict) in its rollout-record entry; where a tree carries a
documented pre-existing failure baseline, the entry names the
baseline and the set-compare result instead of a raw green.
