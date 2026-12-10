//! The MCP Apps protocol proof for boudoir (SEP-1865).
//!
//! A scripted client drives the real binary over stdio through
//! two sessions against a fixture catalogue (a scratch copy of
//! the shipped catalogue):
//! - Session A declares `io.modelcontextprotocol/ui` in its
//!   client capabilities: discover must advertise the extension
//!   back, the catalogue browser must be listable and readable
//!   as a `ui://` resource with the Apps MIME type, and
//!   `catalogue_list`'s definition must carry the
//!   `_meta.ui.resourceUri` link.
//! - Session B withholds the extension: `catalogue_list` must
//!   still return the complete catalogue as ordinary text,
//!   byte-identical to session A's — the App is an enhancement,
//!   never the only path.
//!
//! Plus adversarial reads: an unknown `ui://` URI is a typed
//! refusal, and a URI-less `resources/read` is refused at the
//! era guard. (The markup-payload case is the unit test in
//! `src/app.rs`.)

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use rmcp::ServerHandler;
use serde_json::{Value, json};

use boudoir::app;
use boudoir::catalogue::Store;
use boudoir::server::BoudoirServer;

const TIMEOUT: Duration = Duration::from_secs(60);

// ---------- fixture catalogue ----------

fn fixture_root(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("boudoir-apps-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    root
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).expect("read dir") {
        let entry = entry.expect("dir entry");
        let src = entry.path();
        let dst = to.join(entry.file_name());
        if src.is_dir() {
            copy_tree(&src, &dst);
        } else {
            std::fs::copy(&src, &dst).expect("copy file");
        }
    }
}

/// A scratch copy of the shipped catalogue, plus the id of its
/// first enrolled entry (the live-data witness).
fn build_catalogue(tag: &str) -> (PathBuf, PathBuf, String) {
    let root = fixture_root(tag);
    let catalogue = root.join("catalogue");
    copy_tree(Path::new("catalogue"), &catalogue);
    let store = Store::open(&catalogue).expect("fixture catalogue opens");
    let witness = store
        .entries()
        .iter()
        .find(|e| e.status == "enrolled")
        .map(|e| e.id.clone())
        .expect("shipped catalogue has an enrolled entry");
    (root, catalogue, witness)
}

// ---------- scripted client ----------

struct Session {
    stdin: std::process::ChildStdin,
    lines: mpsc::Receiver<String>,
    next_id: i64,
    _child: Child,
}

fn spawn_server(root: &Path, catalogue: &Path) -> Session {
    let mut child = Command::new(env!("CARGO_BIN_EXE_boudoir"))
        .env_clear()
        .env("PATH", std::env::var("PATH").unwrap_or_default())
        .env("HOME", root)
        .arg("--catalogue")
        .arg(catalogue)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn boudoir");
    let stdin = child.stdin.take().expect("stdin");
    let stdout = child.stdout.take().expect("stdout");
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(stdout);
        let mut line = String::new();
        loop {
            line.clear();
            match reader.read_line(&mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    if tx.send(line.clone()).is_err() {
                        break;
                    }
                }
            }
        }
    });
    Session {
        stdin,
        lines: rx,
        next_id: 0,
        _child: child,
    }
}

fn meta(client_capabilities: Value) -> Value {
    json!({
        "io.modelcontextprotocol/protocolVersion": "2026-07-28",
        "io.modelcontextprotocol/clientCapabilities": client_capabilities,
    })
}

impl Session {
    fn rpc(&mut self, method: &str, params: Value) -> Value {
        self.next_id += 1;
        let id = self.next_id;
        let frame = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        let mut line = serde_json::to_string(&frame).unwrap();
        line.push('\n');
        self.stdin.write_all(line.as_bytes()).unwrap();
        self.stdin.flush().unwrap();
        loop {
            let line = self
                .lines
                .recv_timeout(TIMEOUT)
                .unwrap_or_else(|_| panic!("no response to {method} within {TIMEOUT:?}"));
            let frame: Value = serde_json::from_str(&line).expect("response is JSON");
            if frame.get("id").and_then(Value::as_i64) == Some(id) {
                return frame;
            }
        }
    }

    fn discover(&mut self, client_capabilities: Value) -> Value {
        let frame = self.rpc(
            "server/discover",
            json!({"_meta": meta(client_capabilities)}),
        );
        assert!(frame.get("result").is_some(), "discover failed: {frame}");
        frame["result"].clone()
    }

    /// The raw text result of `catalogue_list` — compared
    /// byte-for-byte across sessions.
    fn call_catalogue_list(&mut self, client_capabilities: &Value) -> String {
        let frame = self.rpc(
            "tools/call",
            json!({
                "name": "catalogue_list",
                "arguments": {},
                "_meta": meta(client_capabilities.clone()),
            }),
        );
        let result = frame
            .get("result")
            .unwrap_or_else(|| panic!("no result: {frame}"));
        assert_ne!(
            result.get("isError").and_then(Value::as_bool),
            Some(true),
            "catalogue_list errored: {frame}"
        );
        result["content"][0]["text"]
            .as_str()
            .expect("text content")
            .to_string()
    }
}

// ---------- validation half ----------

#[test]
fn capabilities_advertise_the_apps_extension() {
    let (_root, catalogue, _witness) = build_catalogue("caps");
    let store = Store::open(&catalogue).expect("fixture catalogue opens");
    let server = BoudoirServer::new(store);
    let info = server.get_info();
    let caps = &info.capabilities;
    assert!(caps.tools.is_some(), "tools capability kept");
    assert!(caps.resources.is_some(), "resources capability added");
    let extensions = caps.extensions.as_ref().expect("extensions advertised");
    let ui = extensions
        .get(app::UI_EXTENSION_ID)
        .expect("Apps extension advertised");
    assert_eq!(ui["mimeTypes"], json!([app::APP_MIME_TYPE]));
}

#[test]
fn browser_renders_the_fixture_catalogue() {
    let (_root, catalogue, witness) = build_catalogue("render");
    let mut store = Store::open(&catalogue).expect("fixture catalogue opens");
    let html = app::render_browser(&mut store).expect("render");
    assert!(html.contains("Template catalogue"), "page title present");
    assert!(
        html.contains(&format!("\"id\":\"{witness}\"")),
        "witness entry in payload"
    );
    assert!(
        html.contains("\"valid\":true"),
        "detail sample carries validation verdicts"
    );
    assert!(
        !html.contains("src=\"http"),
        "no external resources: the CSP promise is kept by construction"
    );
}

#[test]
fn apps_session_negotiates_fetches_and_falls_back() {
    let (root, catalogue, witness) = build_catalogue("proto");
    let ui_caps = json!({
        "io.modelcontextprotocol/ui": {"mimeTypes": ["text/html;profile=mcp-app"]}
    });

    // Session A — the client declares the Apps extension.
    let mut a = spawn_server(&root, &catalogue);
    let discovered = a.discover(ui_caps.clone());
    let extensions = &discovered["capabilities"]["extensions"];
    assert_eq!(
        extensions["io.modelcontextprotocol/ui"]["mimeTypes"],
        json!(["text/html;profile=mcp-app"]),
        "discover advertises the Apps extension: {discovered}"
    );
    assert!(
        discovered["capabilities"]["resources"].is_object(),
        "resources capability advertised"
    );

    let frame = a.rpc("resources/list", json!({"_meta": meta(ui_caps.clone())}));
    let resources = frame["result"]["resources"]
        .as_array()
        .expect("resources array");
    assert_eq!(resources.len(), 1, "exactly the browser resource");
    let resource = &resources[0];
    assert_eq!(resource["uri"], app::BROWSER_URI);
    assert_eq!(resource["mimeType"], app::APP_MIME_TYPE);
    assert_eq!(
        resource["_meta"]["ui"]["csp"]["connectDomains"],
        json!([]),
        "resource _meta.ui carries the no-external-origins CSP"
    );
    assert_eq!(resource["_meta"]["ui"]["permissions"], json!({}));

    let frame = a.rpc(
        "resources/read",
        json!({"uri": app::BROWSER_URI, "_meta": meta(ui_caps.clone())}),
    );
    let contents = frame["result"]["contents"]
        .as_array()
        .expect("contents array");
    assert_eq!(contents.len(), 1);
    assert_eq!(contents[0]["mimeType"], app::APP_MIME_TYPE);
    assert_eq!(
        contents[0]["_meta"]["ui"]["csp"]["resourceDomains"],
        json!([]),
        "content item carries the same CSP _meta"
    );
    let html = contents[0]["text"].as_str().expect("html text");
    assert!(
        html.contains(&format!("\"id\":\"{witness}\"")),
        "browser renders live catalogue data"
    );
    assert!(
        html.contains("id=\"catalogue-data\""),
        "payload block present"
    );

    let frame = a.rpc("tools/list", json!({"_meta": meta(ui_caps.clone())}));
    let tools = frame["result"]["tools"].as_array().expect("tools array");
    let list_tool = tools
        .iter()
        .find(|t| t["name"] == "catalogue_list")
        .expect("catalogue_list served");
    assert_eq!(
        list_tool["_meta"]["ui"]["resourceUri"],
        app::BROWSER_URI,
        "the backing tool links its App resource"
    );

    let text_a = a.call_catalogue_list(&ui_caps);
    let parsed: Value = serde_json::from_str(&text_a).expect("catalogue text is JSON");
    assert!(
        parsed["count"].as_u64().unwrap_or(0) > 0,
        "catalogue is non-empty"
    );
    drop(a);

    // Session B — the client withholds the extension entirely.
    let mut b = spawn_server(&root, &catalogue);
    b.discover(json!({}));
    let text_b = b.call_catalogue_list(&json!({}));
    assert_eq!(
        text_a, text_b,
        "the catalogue_list text is byte-identical with and without the extension"
    );
    drop(b);
    let _ = std::fs::remove_dir_all(&root);
}

// ---------- adversarial half ----------

#[test]
fn unknown_resource_read_is_a_typed_refusal() {
    let (root, catalogue, _witness) = build_catalogue("refusal");
    let mut s = spawn_server(&root, &catalogue);
    s.discover(json!({}));
    let frame = s.rpc(
        "resources/read",
        json!({"uri": "ui://boudoir/nope", "_meta": meta(json!({}))}),
    );
    let error = frame.get("error").expect("error frame");
    assert_eq!(error["code"], -32602, "invalid params: {frame}");
    assert!(
        error["message"]
            .as_str()
            .unwrap_or("")
            .contains("unknown resource"),
        "message names the refusal: {frame}"
    );
    drop(s);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn read_without_uri_is_refused_at_the_guard() {
    let (root, catalogue, _witness) = build_catalogue("guard");
    let mut s = spawn_server(&root, &catalogue);
    s.discover(json!({}));
    let frame = s.rpc("resources/read", json!({"_meta": meta(json!({}))}));
    let error = frame.get("error").expect("error frame");
    assert_eq!(error["code"], -32602, "guard params error: {frame}");
    assert_eq!(error["message"], "resources/read requires a uri");
    drop(s);
    let _ = std::fs::remove_dir_all(&root);
}
