//! The MCP Apps surface (SEP-1865, `io.modelcontextprotocol/ui`).
//!
//! One read-only App: the template catalogue browser. The server
//! advertises the Apps extension in its capabilities, declares
//! the browser as an ordinary `ui://` resource carrying the
//! Apps MIME type, and links it from `catalogue_list` via the
//! tool's `_meta.ui.resourceUri`. The HTML is a single
//! self-contained file (no external origins — the resource's
//! `_meta.ui.csp` allows none) rendered at read time from the
//! live catalogue: `catalogue_list` + `cookbook_list` in full,
//! plus a bounded detail sample (the first
//! [`DETAIL_SAMPLE`] enrolled entries) carried through
//! `catalogue_get` and `template_validate`. The bound is the
//! read-cost discipline: a resource read never walks the whole
//! catalogue document-by-document.
//!
//! Graceful degradation is structural, not a fallback path:
//! `catalogue_list` keeps returning the complete catalogue as
//! its ordinary text result whether or not the client declared
//! the extension. The App is an enhancement for hosts that
//! render it, never the only path to the data.
//!
//! Bloch law: this surface exists only inside boudoir's own
//! tree and renders only boudoir's own catalogue. Nothing here
//! is served to, or shared with, any SFW surface.

use rmcp::model::{MetaObject, Resource};
use serde_json::{Map, Value, json};

use crate::catalogue::Store;
use crate::tools::{self, Failure};

/// The Apps extension identifier (SEP-1865).
pub const UI_EXTENSION_ID: &str = "io.modelcontextprotocol/ui";

/// The one Apps resource this server serves.
pub const BROWSER_URI: &str = "ui://boudoir/catalogue-browser";

/// The Apps profile MIME type the browser is served as.
pub const APP_MIME_TYPE: &str = "text/html;profile=mcp-app";

/// The read-cost bound: how many enrolled entries a resource
/// read fetches (`catalogue_get`) and validates
/// (`template_validate`) in full. The lists themselves are
/// complete; only the per-entry detail sample is bounded.
pub const DETAIL_SAMPLE: usize = 12;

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

/// The resource-level `_meta` for the browser: the Apps `ui`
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
    meta.insert("ui".to_string(), json!({"resourceUri": BROWSER_URI}));
    meta
}

/// The browser as a listable resource.
pub fn browser_resource() -> Resource {
    let mut resource = Resource::new(BROWSER_URI, "catalogue-browser");
    resource.title = Some("Template catalogue browser".to_string());
    resource.description = Some(
        "Boudoir's template catalogue rendered as an MCP App: every catalogue \
         entry with its family, format, freeze hash, provenance, and Bloch \
         content label, the cookbook list, and a bounded detail sample of \
         enrolled entries with their validation verdicts. The same catalogue \
         is available as ordinary text from the catalogue_list tool."
            .to_string(),
    );
    resource.mime_type = Some(APP_MIME_TYPE.to_string());
    resource.meta = Some(resource_ui_meta());
    resource
}

/// Render the browser HTML from a live catalogue snapshot:
/// the full `catalogue_list` and `cookbook_list` results, plus
/// `catalogue_get` + `template_validate` for the first
/// [`DETAIL_SAMPLE`] enrolled entries.
pub fn render_browser(store: &mut Store) -> Result<String, Failure> {
    // The render reads through the same dispatch the tools
    // use. All four backing tools are read-only — dispatch
    // takes `&mut Store` only because `template_enrol` shares
    // the entry point; nothing here mutates the store.
    let catalogue = tools::dispatch(store, "catalogue_list", &json!({"mode": "full"}))?;
    let cookbooks = tools::dispatch(store, "cookbook_list", &json!({}))?;
    let mut details: Vec<Value> = Vec::new();
    if let Some(entries) = catalogue["entries"].as_array() {
        for entry in entries
            .iter()
            .filter(|e| e["status"] == "enrolled")
            .take(DETAIL_SAMPLE)
        {
            let Some(id) = entry["id"].as_str() else {
                continue;
            };
            let document = tools::dispatch(store, "catalogue_get", &json!({"id": id}))?;
            let verdict = tools::dispatch(store, "template_validate", &json!({"id": id}))?;
            details.push(json!({"get": document, "validate": verdict}));
        }
    }
    let payload = json!({
        "catalogue": catalogue,
        "cookbooks": cookbooks,
        "details": details,
        "generated_by": "boudoir catalogue-browser (MCP Apps)",
    });
    Ok(embed_payload(&payload))
}

/// Embed a JSON payload in the page. The payload rides in a
/// `application/json` script block; `<` is escaped so a
/// catalogue string can never close the block early.
fn embed_payload(payload: &Value) -> String {
    let raw = serde_json::to_string(payload).unwrap_or_else(|_| "{}".to_string());
    let safe = raw.replace('<', "\\u003c");
    PAGE.replace("__CATALOGUE_PAYLOAD__", &safe)
}

const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>Boudoir — template catalogue</title>
<style>
  body { font-family: system-ui, sans-serif; margin: 1rem; color: #1a1a1a; }
  h1 { font-size: 1.15rem; margin: 0 0 .25rem; }
  .sub { color: #555; font-size: .85rem; margin-bottom: .75rem; }
  .chips { display: flex; flex-wrap: wrap; gap: .4rem; margin-bottom: .9rem; }
  .chip { border: 1px solid #bbb; border-radius: 999px; padding: .15rem .6rem; font-size: .8rem; }
  table { border-collapse: collapse; width: 100%; font-size: .85rem; }
  th, td { border-bottom: 1px solid #ddd; text-align: left; padding: .3rem .45rem; vertical-align: top; }
  .hash { font-family: ui-monospace, monospace; font-size: .75rem; color: #666; }
  h2 { font-size: 1rem; margin: 1.1rem 0 .4rem; }
  .detail li { margin-bottom: .25rem; font-size: .85rem; }
  .empty { color: #666; font-size: .85rem; }
</style>
</head>
<body>
<h1>Template catalogue</h1>
<div class="sub" id="sub">Loading catalogue…</div>
<div class="chips" id="chips"></div>
<table>
  <thead><tr><th>Id</th><th>Family</th><th>Format</th><th>Label</th><th>Status</th><th>Freeze</th></tr></thead>
  <tbody id="entries"></tbody>
</table>
<h2>Cookbooks</h2>
<div id="cookbooks"></div>
<h2>Detail sample — fetched and validated at read time</h2>
<div id="details"></div>
<script type="application/json" id="catalogue-data">__CATALOGUE_PAYLOAD__</script>
<script>
"use strict";
function esc(s) {
  return String(s == null ? "" : s).replace(/[&<>"']/g, function (c) {
    return {"&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;"}[c];
  });
}
function render(payload) {
  var catalogue = payload.catalogue || {};
  var entries = catalogue.entries || [];
  document.getElementById("sub").textContent =
    catalogue.count + " catalogue entries · " +
    ((payload.cookbooks || {}).count || 0) + " cookbooks · detail sample of " +
    (payload.details || []).length;
  var chips = document.getElementById("chips");
  chips.innerHTML = "";
  var families = {};
  entries.forEach(function (e) { families[e.family] = (families[e.family] || 0) + 1; });
  Object.keys(families).sort().forEach(function (k) {
    var span = document.createElement("span");
    span.className = "chip";
    span.textContent = k + ": " + families[k];
    chips.appendChild(span);
  });
  var tbody = document.getElementById("entries");
  tbody.innerHTML = "";
  entries.forEach(function (e) {
    var tr = document.createElement("tr");
    tr.innerHTML =
      "<td>" + esc(e.id) + "</td><td>" + esc(e.family) + "</td><td>" + esc(e.format) +
      "</td><td>" + esc(e.content_label) + "</td><td>" + esc(e.status) +
      '</td><td class="hash">' + esc(e.sha256 || "") + "</td>";
    tbody.appendChild(tr);
  });
  var cbox = document.getElementById("cookbooks");
  var cookbooks = (payload.cookbooks || {}).entries || [];
  if (!cookbooks.length) {
    cbox.innerHTML = '<div class="empty">No cookbooks enrolled.</div>';
  } else {
    var ul = document.createElement("ul");
    cookbooks.forEach(function (e) {
      var li = document.createElement("li");
      li.textContent = e.id + " — " + (e.content_label || "") + " · " + (e.status || "");
      ul.appendChild(li);
    });
    cbox.innerHTML = "";
    cbox.appendChild(ul);
  }
  var dbox = document.getElementById("details");
  var details = payload.details || [];
  if (!details.length) {
    dbox.innerHTML = '<div class="empty">No enrolled entries to sample.</div>';
  } else {
    var dul = document.createElement("ul");
    dul.className = "detail";
    details.forEach(function (d) {
      var li = document.createElement("li");
      var v = d.validate || {};
      li.textContent = (v.id || "?") + " — valid: " + v.valid +
        " · freeze " + (v.freeze_sha256 || "");
      dul.appendChild(li);
    });
    dbox.innerHTML = "";
    dbox.appendChild(dul);
  }
}
var initial = JSON.parse(document.getElementById("catalogue-data").textContent);
render(initial);
// MCP Apps bridge (SEP-1865): when a host renders this page, it
// answers ui/initialize over postMessage; the app may then ask
// the host to call catalogue_list and push the fresh result back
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
            render({catalogue: JSON.parse(content[i].text),
                    cookbooks: initial.cookbooks, details: initial.details});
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
    appInfo: {name: "boudoir-catalogue-browser", version: "1"},
    appCapabilities: {}
  }).then(function () {
    return send("tools/call", {name: "catalogue_list", arguments: {}});
  }).then(function (result) {
    var content = (result && result.content) || [];
    for (var i = 0; i < content.length; i++) {
      if (content[i].type === "text") {
        try {
          render({catalogue: JSON.parse(content[i].text),
                  cookbooks: initial.cookbooks, details: initial.details});
        } catch (e) { /* keep the embedded snapshot */ }
      }
    }
  }).catch(function () { /* embedded snapshot stands */ });
})();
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
    fn browser_resource_carries_the_apps_shape() {
        let resource = browser_resource();
        assert_eq!(resource.uri, BROWSER_URI);
        assert_eq!(resource.mime_type.as_deref(), Some(APP_MIME_TYPE));
        let meta = resource.meta.expect("resource _meta");
        let ui = meta.get("ui").expect("ui object");
        assert_eq!(ui["csp"]["connectDomains"], json!([]));
        assert_eq!(ui["csp"]["resourceDomains"], json!([]));
        assert_eq!(ui["csp"]["frameDomains"], json!([]));
        assert_eq!(ui["csp"]["baseUriDomains"], json!([]));
        assert_eq!(ui["permissions"], json!({}));
    }

    #[test]
    fn extension_settings_name_the_apps_mime_type() {
        let settings = extension_settings();
        assert_eq!(settings["mimeTypes"], json!([APP_MIME_TYPE]));
    }
}
