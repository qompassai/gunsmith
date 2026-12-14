//! The MCP Apps pilot surface (SEP-1865, `io.modelcontextprotocol/ui`).
//!
//! One read-only App: the fleet census dashboard. The server
//! advertises the Apps extension in its capabilities, declares
//! the dashboard as an ordinary `ui://` resource carrying the
//! Apps MIME type, and links it from `fleet_census` via the
//! tool's `_meta.ui.resourceUri`. The HTML is a single
//! self-contained file (no external origins — the resource's
//! `_meta.ui.csp` allows none) rendered from a live census
//! snapshot taken at read time; when a host's bridge answers,
//! the page can refresh itself by calling `fleet_census`
//! through the host.
//!
//! Graceful degradation is structural, not a fallback path:
//! `fleet_census` keeps returning the complete census as its
//! ordinary text result whether or not the client declared the
//! extension. The App is an enhancement for hosts that render
//! it, never the only path to the data.

use rmcp::model::{MetaObject, Resource};
use serde_json::{Map, Value, json};

use crate::Config;
use crate::ops::{self, Failure};

/// The Apps extension identifier (SEP-1865).
pub const UI_EXTENSION_ID: &str = "io.modelcontextprotocol/ui";

/// The one Apps resource this pilot serves.
pub const DASHBOARD_URI: &str = "ui://gunsmith/census-dashboard";

/// The Apps profile MIME type the dashboard is served as.
pub const APP_MIME_TYPE: &str = "text/html;profile=mcp-app";

/// The settings object advertised for the extension: the MIME
/// types this server can serve as Apps.
pub fn extension_settings() -> Map<String, Value> {
    let mut settings = Map::new();
    settings.insert(
        "mimeTypes".to_string(),
        json!(["text/html;profile=mcp-app"]),
    );
    settings
}

/// The resource-level `_meta` for the dashboard: the Apps `ui`
/// object. The page is fully self-contained, so the CSP allows
/// no external origins of any kind and no host permissions are
/// requested.
pub fn resource_ui_meta() -> MetaObject {
    let mut meta = MetaObject::new();
    meta.insert(
        "ui".to_string(),
        json!({
            "csp": {
                "connectDomains": [],
                "resourceDomains": [],
                "frameDomains": [],
                "baseUriDomains": [],
            },
            "permissions": {},
        }),
    );
    meta
}

/// The tool-level `_meta` linking a tool to its App resource.
pub fn tool_ui_meta() -> MetaObject {
    let mut meta = MetaObject::new();
    meta.insert("ui".to_string(), json!({"resourceUri": DASHBOARD_URI}));
    meta
}

/// The dashboard as a listable resource.
pub fn dashboard_resource() -> Resource {
    let mut resource = Resource::new(DASHBOARD_URI, "census-dashboard");
    resource.title = Some("Fleet census dashboard".to_string());
    resource.description = Some(
        "Gunsmith's fleet census rendered as an MCP App: every member with its \
         install state and card-verify state, card-state counts, and the drift \
         roll (disagreements displayed, never suppressed). The same census is \
         available as ordinary text from the fleet_census tool."
            .to_string(),
    );
    resource.mime_type = Some(APP_MIME_TYPE.to_string());
    resource.meta = Some(resource_ui_meta());
    resource
}

/// Render the dashboard HTML from a live census + drift
/// snapshot (file-level drift; `live: false` — the App never
/// spawns member sessions on a resource read).
pub fn render_dashboard(cfg: &Config) -> Result<String, Failure> {
    let census = ops::fleet_census(cfg)?;
    let drift = ops::drift_report(cfg, &json!({"live": false}))?;
    let payload = json!({
        "census": census,
        "drift": drift,
        "generated_by": "gunsmith census-dashboard (MCP Apps pilot)",
    });
    Ok(embed_payload(&payload))
}

/// Embed a JSON payload in the page. The payload rides in a
/// `application/json` script block; `<` is escaped so a member
/// name or reason string can never close the block early.
fn embed_payload(payload: &Value) -> String {
    let raw = serde_json::to_string(payload).unwrap_or_else(|_| "{}".to_string());
    let safe = raw.replace('<', "\\u003c");
    PAGE.replace("__CENSUS_PAYLOAD__", &safe)
}

const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Gunsmith — fleet census</title>
<style>
  body { font-family: system-ui, sans-serif; margin: 1rem; color: #1a1a1a; }
  h1 { font-size: 1.15rem; margin: 0 0 .25rem; }
  .sub { color: #555; font-size: .85rem; margin-bottom: .75rem; }
  .chips { display: flex; flex-wrap: wrap; gap: .4rem; margin-bottom: .9rem; }
  .chip { border: 1px solid #bbb; border-radius: 999px; padding: .15rem .6rem; font-size: .8rem; }
  table { border-collapse: collapse; width: 100%; font-size: .85rem; }
  th, td { border-bottom: 1px solid #ddd; text-align: left; padding: .3rem .45rem; vertical-align: top; }
  .state-present, .state-agreeing { color: #146c2e; }
  .state-disagreeing, .state-malformed, .state-missing { color: #b3261e; }
  .state-stale-suspect { color: #9a6a00; }
  .reasons { color: #666; font-size: .78rem; }
  h2 { font-size: 1rem; margin: 1.1rem 0 .4rem; }
  .drift li { margin-bottom: .25rem; font-size: .85rem; }
  .empty { color: #146c2e; font-size: .85rem; }
</style>
</head>
<body>
<h1>Fleet census</h1>
<div class="sub" id="sub">Loading census…</div>
<div class="chips" id="chips"></div>
<table>
  <thead><tr><th>Member</th><th>Install</th><th>Card</th><th>Version</th><th>Tools</th></tr></thead>
  <tbody id="members"></tbody>
</table>
<h2>Drift — disagreements, displayed</h2>
<div id="drift"></div>
<script type="application/json" id="census-data">__CENSUS_PAYLOAD__</script>
<script>
"use strict";
function esc(s) {
  return String(s == null ? "" : s).replace(/[&<>"']/g, function (c) {
    return {"&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"}[c];
  });
}
function render(payload) {
  var census = payload.census || {};
  var detail = {};
  (census.detail || []).forEach(function (d) { detail[d.name] = d; });
  document.getElementById("sub").textContent =
    census.member_count + " members · manifest " +
    (census.manifest_found ? "found" : "NOT FOUND") + " · " + (census.opt_root || "");
  var chips = document.getElementById("chips");
  chips.innerHTML = "";
  var states = census.card_states || {};
  Object.keys(states).sort().forEach(function (k) {
    var span = document.createElement("span");
    span.className = "chip";
    span.textContent = k + ": " + states[k];
    chips.appendChild(span);
  });
  var tbody = document.getElementById("members");
  tbody.innerHTML = "";
  (census.members || []).forEach(function (m) {
    var d = detail[m.name] || {};
    var card = m.card || {};
    var reasons = (d.card && d.card.reasons) || [];
    var tr = document.createElement("tr");
    tr.innerHTML =
      "<td>" + esc(m.name) +
        (reasons.length ? '<div class="reasons">' + esc(reasons.join("; ")) + "</div>" : "") +
      "</td><td>" + esc(m.install_state) + "</td>" +
      '<td class="state-' + esc(card.state) + '">' + esc(card.state) + "</td>" +
      "<td>" + esc(card.version || "") + "</td>" +
      "<td>" + (card.declared_tools == null ? "" : esc(card.declared_tools)) + "</td>";
    tbody.appendChild(tr);
  });
  var drift = payload.drift || {};
  var box = document.getElementById("drift");
  var entries = drift.entries || [];
  if (!entries.length) {
    box.innerHTML = '<div class="empty">No disagreements on file.</div>';
  } else {
    var ul = document.createElement("ul");
    ul.className = "drift";
    entries.forEach(function (e) {
      var li = document.createElement("li");
      li.textContent = "[" + (e.kind || "?") + "] " + (e.member || "") + " — " + (e.detail || "");
      ul.appendChild(li);
    });
    box.innerHTML = "";
    box.appendChild(ul);
  }
}
var initial = JSON.parse(document.getElementById("census-data").textContent);
render(initial);
// MCP Apps bridge (SEP-1865): when a host renders this page, it
// answers ui/initialize over postMessage; the app may then ask
// the host to call fleet_census and push the fresh result back
// as ui/notifications/tool-result. If no host answers, the
// embedded snapshot above stands — degradation is the default.
(function () {
  if (window.parent === window) return;
  var nextId = 1;
  var pending = {};
  window.addEventListener("message", function (ev) {
    var msg = ev.data;
    if (!msg || msg.jsonrpc !== "2.0") return;
    if (msg.id != null && pending[msg.id]) {
      var done = pending[msg.id];
      delete pending[msg.id];
      done(msg.result);
    } else if (msg.method === "ui/notifications/tool-result") {
      var content = (msg.params && msg.params.content) || [];
      for (var i = 0; i < content.length; i++) {
        if (content[i].type === "text") {
          try {
            render({census: JSON.parse(content[i].text), drift: initial.drift});
          } catch (e) { /* keep the embedded snapshot */ }
        }
      }
    }
  });
  function send(method, params) {
    return new Promise(function (resolve) {
      var id = nextId++;
      pending[id] = resolve;
      window.parent.postMessage({jsonrpc: "2.0", id: id, method: method, params: params}, "*");
    });
  }
  send("ui/initialize", {
    protocolVersion: "2026-01-26",
    appInfo: {name: "gunsmith-census-dashboard", version: "1"},
    appCapabilities: {}
  }).then(function () {
    return send("tools/call", {name: "fleet_census", arguments: {}});
  }).then(function (result) {
    var content = (result && result.content) || [];
    for (var i = 0; i < content.length; i++) {
      if (content[i].type === "text") {
        try {
          render({census: JSON.parse(content[i].text), drift: initial.drift});
        } catch (e) { /* keep the embedded snapshot */ }
      }
    }
  }).catch(function () { /* embedded snapshot stands */ });
})();
</script>
</body>
</html>
"##;

/// The card-studio Apps resource URI.
pub const CARD_STUDIO_URI: &str = "ui://gunsmith/card-studio";

/// The tool-level `_meta` linking `card_workflow` to the
/// card-studio App resource.
pub fn studio_tool_ui_meta() -> MetaObject {
    let mut meta = MetaObject::new();
    meta.insert(
        "ui".to_string(),
        json!({"resourceUri": CARD_STUDIO_URI}),
    );
    meta
}

/// The card-studio as a listable resource.
pub fn studio_resource() -> Resource {
    let mut resource = Resource::new(CARD_STUDIO_URI, "card-studio");
    resource.title = Some("Agent-card studio".to_string());
    resource.description = Some(
        "The interactive agent-card generation workflow: three entry paths \
         (completed template, category skeleton, completely new card), a \
         field-by-field walk for the new-card path with a toggleable \
         guidance panel (estate best practices, the A2A standard, examples \
         from named real cards), and a validated finish through the \
         card_workflow tool."
            .to_string(),
    );
    resource.mime_type = Some(APP_MIME_TYPE.to_string());
    resource.meta = Some(resource_ui_meta());
    resource
}

/// Render the card-studio HTML from the live cardgen
/// catalogue, guidance artefact, and template cards.
pub fn render_card_studio(_cfg: &Config) -> Result<String, Failure> {
    let payload = json!({
        "catalog": crate::cardgen::catalog(),
        "guidance": crate::cardgen::guidance(),
        "templates": crate::cardgen::templates(),
        "generated_by": "cardgen card-studio (MCP Apps)",
    });
    let raw = serde_json::to_string(&payload).unwrap_or_else(|_| "{}".to_string());
    let safe = raw.replace('<', "\\u003c");
    Ok(STUDIO_PAGE.replace("__STUDIO_PAYLOAD__", &safe))
}

const STUDIO_PAGE: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Agent-card studio</title>
<style>
  body { font-family: system-ui, sans-serif; margin: 1rem; color: #1a1a1a; }
  h1 { font-size: 1.15rem; margin: 0 0 .25rem; }
  .sub { color: #555; font-size: .85rem; margin-bottom: .75rem; }
  .paths { display: flex; gap: .5rem; flex-wrap: wrap; margin-bottom: .8rem; }
  button { border: 1px solid #999; background: #f4f4f4; border-radius: 6px; padding: .35rem .7rem; cursor: pointer; }
  button.on { background: #dbeafe; border-color: #2563eb; }
  .row { display: flex; gap: 1rem; align-items: flex-start; }
  .entry { flex: 1 1 55%; }
  .guide { flex: 1 1 45%; border: 1px solid #bbb; border-radius: 6px; padding: .6rem .8rem; font-size: .85rem; background: #fafafa; }
  .guide h3 { margin: .1rem 0 .4rem; font-size: .95rem; }
  .guide .ex { color: #333; margin-top: .3rem; }
  label { display: block; font-weight: 600; margin: .6rem 0 .2rem; }
  input[type=text], textarea, select { width: 100%; padding: .35rem; border: 1px solid #aaa; border-radius: 4px; }
  textarea { min-height: 3rem; }
  .nav { margin-top: .8rem; display: flex; gap: .5rem; }
  pre { background: #111; color: #d6ffd6; padding: .7rem; border-radius: 6px; overflow: auto; font-size: .78rem; }
  .hidden { display: none; }
</style>
</head>
<body>
<h1>Agent-card studio</h1>
<div class="sub">Three paths, one validated finish. Drafts are shared files: a card started here can be finished with the CLI wizard (<code>cardgen wizard</code>) and vice versa.</div>
<div class="paths" id="paths">
  <button data-path="template">Completed template</button>
  <button data-path="category">New card by category</button>
  <button data-path="blank" class="on">Completely new card</button>
</div>
<div id="picker"></div>
<div class="row">
  <div class="entry">
    <div id="fieldbox"></div>
    <div class="nav">
      <button id="prev">Back</button>
      <button id="next">Next</button>
      <button id="guideToggle">Guidance: on</button>
      <button id="finish">Finish — validate &amp; render</button>
    </div>
    <div id="skills"></div>
  </div>
  <div class="guide" id="guide"></div>
</div>
<h2>Result</h2>
<pre id="result">No card yet. Without a host bridge this page is the catalogue + guidance view; finishing runs through the card_workflow tool (host) or the CLI wizard.</pre>
<script type="application/json" id="studio-data">__STUDIO_PAYLOAD__</script>
<script>
"use strict";
function esc(s) {
  return String(s == null ? "" : s).replace(/[&<>"']/g, function (c) {
    return {"&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"}[c];
  });
}
var DATA = JSON.parse(document.getElementById("studio-data").textContent);
var GUIDE = {};
(DATA.guidance.fields || []).forEach(function (g) { GUIDE[g.field] = g; });
var WALK = DATA.catalog.walk_fields.filter(function (f) { return f !== "capabilities"; });
var state = { path: "blank", fields: {}, skills: [], idx: 0, guidance: true, template: null, category: null };

function seedFromCard(card) {
  var p = (card.capabilities && card.capabilities.extensions && card.capabilities.extensions[0] && card.capabilities.extensions[0].params) || {};
  var iface = (card.supportedInterfaces || [{}])[0];
  state.fields = {
    "name": card.name || "", "description": card.description || "", "version": card.version || "",
    "provider.organization": (card.provider || {}).organization || "",
    "provider.url": (card.provider || {}).url || "",
    "documentationUrl": card.documentationUrl || "", "url": card.url || "",
    "interface.command": iface.url || "",
    "interface.protocolBinding": iface.protocolBinding || "",
    "interface.protocolVersion": iface.protocolVersion || "1.0",
    "registryName": p.registryName || "",
    "defaultInputModes": (card.defaultInputModes || ["application/json"]).join(", "),
    "defaultOutputModes": (card.defaultOutputModes || ["application/json"]).join(", ")
  };
  state.skills = (card.skills || []).map(function (sk) {
    return { id: sk.id || "", name: sk.name || "", description: sk.description || "",
             tags: (sk.tags || ["mcp"]).join(", "), examples: (sk.examples || []).join("\n") };
  });
}
function seedFromSkeleton(sk) {
  var orgs = sk.provider_organizations || [];
  state.fields = {
    "provider.organization": orgs.length ? orgs[0] : "",
    "provider.url": orgs[0] === "Nice Thoughts Ranch" ? "https://github.com/NTRanch" : "https://qompass.ai",
    "interface.protocolBinding": "https://qompass.ai/extensions/mcp-interface/v1",
    "interface.protocolVersion": "1.0",
    "defaultInputModes": "application/json", "defaultOutputModes": "application/json"
  };
  state.skills = (sk.skill_groups || []).map(function (g) {
    return { id: g.id || "", name: g.name || "", description: g.description_template || "",
             tags: (g.tags || ["mcp"]).join(", "), examples: (g.examples || []).join("\n") };
  });
}
function renderPicker() {
  var box = document.getElementById("picker");
  box.innerHTML = "";
  if (state.path === "template") {
    var sel = document.createElement("select");
    (DATA.templates || []).forEach(function (t) {
      var o = document.createElement("option");
      o.value = t.id; o.textContent = t.name + " — from " + t.source.member;
      sel.appendChild(o);
    });
    sel.addEventListener("change", function () {
      var t = (DATA.templates || []).filter(function (x) { return x.id === sel.value; })[0];
      if (t) { state.template = t.id; seedFromCard(t.card); state.idx = 0; renderField(); renderSkills(); }
    });
    box.appendChild(sel);
    if (sel.value) sel.dispatchEvent(new Event("change"));
  } else if (state.path === "category") {
    var sel2 = document.createElement("select");
    (DATA.catalog.skeletons || []).forEach(function (sk) {
      var o = document.createElement("option");
      o.value = sk.category; o.textContent = sk.label + " (" + sk.category + ")";
      sel2.appendChild(o);
    });
    sel2.addEventListener("change", function () {
      var sk = (DATA.catalog.skeletons || []).filter(function (x) { return x.category === sel2.value; })[0];
      if (sk) { state.category = sk.category; seedFromSkeleton(sk); state.idx = 0; renderField(); renderSkills(); }
    });
    box.appendChild(sel2);
    if (sel2.value) sel2.dispatchEvent(new Event("change"));
  }
}
function renderGuide(field) {
  var g = GUIDE[field];
  var box = document.getElementById("guide");
  box.classList.toggle("hidden", !state.guidance);
  if (!g) { box.innerHTML = "<h3>" + esc(field) + "</h3>No guidance recorded."; return; }
  var html = "<h3>" + esc(field) + "</h3>" +
    "<div><strong>Best practice:</strong> " + esc(g.practice) + "</div>" +
    "<div><strong>Standard (A2A):</strong> " + esc(g.standard) + "</div>";
  (g.examples || []).forEach(function (e) {
    html += '<div class="ex"><strong>Example</strong> (' + esc(e.source) + "): " + esc(JSON.stringify(e.value)) + "</div>";
  });
  if (g.examples_note) html += '<div class="ex">' + esc(g.examples_note) + "</div>";
  box.innerHTML = html;
}
function renderField() {
  var field = WALK[state.idx];
  var box = document.getElementById("fieldbox");
  box.innerHTML = "";
  var label = document.createElement("label");
  label.textContent = "Field " + (state.idx + 1) + " of " + WALK.length + " — " + field;
  var input = document.createElement(field === "description" ? "textarea" : "input");
  if (input.tagName === "INPUT") input.type = "text";
  input.id = "field-input";
  input.value = state.fields[field] || "";
  input.addEventListener("input", function () { state.fields[field] = input.value; });
  box.appendChild(label);
  box.appendChild(input);
  renderGuide(field);
}
function renderSkills() {
  var box = document.getElementById("skills");
  box.innerHTML = "<h2>Skill groups</h2>";
  state.skills.forEach(function (sk, i) {
    ["id", "name", "description", "tags", "examples"].forEach(function (sub) {
      var label = document.createElement("label");
      label.textContent = "skills." + i + "." + sub;
      var input = document.createElement(sub === "description" || sub === "examples" ? "textarea" : "input");
      if (input.tagName === "INPUT") input.type = "text";
      input.value = sk[sub] || "";
      input.addEventListener("input", function () { state.skills[i][sub] = input.value; });
      input.addEventListener("focus", function () { renderGuide("skills." + sub); });
      box.appendChild(label);
      box.appendChild(input);
    });
  });
  var add = document.createElement("button");
  add.textContent = "Add a skill group";
  add.addEventListener("click", function () {
    state.skills.push({ id: "", name: "", description: "", tags: "mcp", examples: "" });
    renderSkills();
  });
  box.appendChild(add);
}
document.querySelectorAll("#paths button").forEach(function (b) {
  b.addEventListener("click", function () {
    document.querySelectorAll("#paths button").forEach(function (x) { x.classList.remove("on"); });
    b.classList.add("on");
    state.path = b.getAttribute("data-path");
    state.fields = {}; state.skills = [{ id: "", name: "", description: "", tags: "mcp", examples: "" }];
    state.idx = 0;
    renderPicker(); renderField(); renderSkills();
  });
});
document.getElementById("prev").addEventListener("click", function () {
  if (state.idx > 0) { state.idx--; renderField(); }
});
document.getElementById("next").addEventListener("click", function () {
  if (state.idx < WALK.length - 1) { state.idx++; renderField(); }
});
document.getElementById("guideToggle").addEventListener("click", function () {
  state.guidance = !state.guidance;
  this.textContent = "Guidance: " + (state.guidance ? "on" : "off");
  renderGuide(WALK[state.idx]);
});
// MCP Apps bridge (SEP-1865): with a host, Finish drives the
// card_workflow tool (start with the entered fields, then
// finish) and shows the validated card. Without a host the
// embedded catalogue + guidance stand and the CLI wizard is
// the finishing path — named on the page, not hidden.
var bridge = null;
(function () {
  if (window.parent === window) return;
  var nextId = 1, pending = {};
  window.addEventListener("message", function (ev) {
    var msg = ev.data;
    if (!msg || msg.jsonrpc !== "2.0") return;
    if (msg.id != null && pending[msg.id]) { var d = pending[msg.id]; delete pending[msg.id]; d(msg.result); }
  });
  function send(method, params) {
    return new Promise(function (resolve) {
      var id = nextId++; pending[id] = resolve;
      window.parent.postMessage({ jsonrpc: "2.0", id: id, method: method, params: params }, "*");
    });
  }
  bridge = { call: function (name, args) { return send("tools/call", { name: name, arguments: args }); } };
  send("ui/initialize", { protocolVersion: "2026-01-26", appInfo: { name: "card-studio", version: "1" }, appCapabilities: {} });
})();
document.getElementById("finish").addEventListener("click", function () {
  var out = document.getElementById("result");
  if (!bridge) { out.textContent = "No host bridge: finish this draft with the CLI wizard or the card_workflow tool. Draft fields entered so far are shown in this page only."; return; }
  var fields = {};
  Object.keys(state.fields).forEach(function (k) { fields[k] = state.fields[k]; });
  state.skills.forEach(function (sk, i) {
    ["id", "name", "description", "tags", "examples"].forEach(function (sub) {
      fields["skills." + i + "." + sub] = sk[sub] || "";
    });
  });
  var draftId = "studio-" + Date.now();
  bridge.call("card_workflow", { action: "start", path: state.path, template: state.template || "", category: state.category || "", draft: draftId, fields: fields })
    .then(function () { return bridge.call("card_workflow", { action: "finish", draft: draftId }); })
    .then(function (result) {
      var content = (result && result.content) || [];
      for (var i = 0; i < content.length; i++) {
        if (content[i].type === "text") out.textContent = content[i].text;
      }
    })
    .catch(function () { out.textContent = "The host did not answer the card_workflow calls; the CLI wizard remains the finishing path."; });
});
renderPicker(); renderField(); renderSkills();
</script>
</body>
</html>
"##;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_cannot_close_the_script_block() {
        let payload = json!({"x": "</script><script>alert(1)</script>"});
        let page = embed_payload(&payload);
        // The only literal closing script tags are the template's own two.
        assert_eq!(page.matches("</script>").count(), 2);
        assert!(page.contains("\\u003c/script>"));
    }

    #[test]
    fn dashboard_resource_carries_the_apps_shape() {
        let resource = dashboard_resource();
        assert_eq!(resource.uri, DASHBOARD_URI);
        assert_eq!(resource.mime_type.as_deref(), Some(APP_MIME_TYPE));
        let meta = resource.meta.expect("resource _meta");
        let ui = meta.get("ui").expect("ui object");
        assert_eq!(ui["csp"]["connectDomains"], json!([]));
        assert_eq!(ui["csp"]["resourceDomains"], json!([]));
    }

    #[test]
    fn extension_settings_name_the_apps_mime_type() {
        let settings = extension_settings();
        assert_eq!(settings["mimeTypes"], json!([APP_MIME_TYPE]));
    }
}

// ----------------------------------------------------------------
// The card-studio App (SEP-1865, second surface): the
// interactive agent-card generation workflow rendered as a
// ui:// App. The Owner ordered this GUI explicitly
// (2026-12-12), which is its fit argument beside the census
// dashboard: generation is a workflow a human drives, not a
// view. The page renders from the cardgen catalogue +
// guidance artefact at read time; when a host bridge answers
// it drives the `card_workflow` tool (start/set/finish)
// through the host. The tool's text results are complete
// without the App — the same draft files are readable and
// finishable from the CLI wizard — so the App is an
// enhancement, never the only path to the workflow.

