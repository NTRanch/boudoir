//! boudoir — the NTRanch NSFW template registry +
//! resolution MCP server.
//!
//! Born on the fleet's standardized pattern (D-113):
//! rmcp, the modern protocol era only (2026-07-28).
//! Sessions open with `server/discover`; there is no
//! `initialize` handshake. Legacy contact is refused at
//! the stdio front door (see `guard`) with the typed
//! `-32022` unsupported-version error, naming 2026-07-28
//! as the one supported version.
//!
//! The catalogue lives in one directory (a
//! `boudoir-catalogue/1` manifest plus `templates/`).
//! Resolution order for the catalogue root:
//! `--catalogue <dir>`, else `$BOUDOIR_CATALOGUE`, else the
//! `catalogue` key of the XDG config file
//! (`$XDG_CONFIG_HOME/boudoir/boudoir.toml`, else
//! `~/.config/boudoir/boudoir.toml`; `--config <path>` names a
//! different file), else a `./catalogue` beside the working
//! directory when one is present, else `<home>/catalogue`.
//! The home resolves as `--home`, else `$BOUDOIR_HOME`, else
//! the config file's `home` key, else
//! `$HOME/.local/share/boudoir`.
//!
//! Usage: `boudoir [--home <dir>] [--catalogue <dir>] [--config <path>]`.

#![forbid(unsafe_code)]

use std::process::ExitCode;
use std::sync::Arc;

use rmcp::ServiceExt;
use rmcp::transport::async_rw::AsyncRwTransport;
use tokio::sync::Mutex;

use boudoir::catalogue::Store;
use boudoir::guard;
use boudoir::server;

/// Duplex buffer between the era guard and the SDK service.
/// Request lines can reach the 4 MiB line bound; the SDK
/// consumes incrementally, so this only needs to cover
/// response bursts.
const DUPLEX_BUFFER_BYTES: usize = 1024 * 1024;

struct Args {
    home: Option<String>,
    catalogue: Option<String>,
    config: Option<String>,
}

/// The XDG config file's recognised keys. Unknown keys are
/// refused (a typo must not silently drop a setting).
#[derive(Debug, Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct FileConfig {
    home: Option<String>,
    catalogue: Option<String>,
}

/// Where the config file lives: an explicit `--config` path
/// wins, else `$XDG_CONFIG_HOME/boudoir/boudoir.toml`, else
/// `~/.config/boudoir/boudoir.toml`.
fn config_path(explicit: Option<&str>) -> Option<std::path::PathBuf> {
    if let Some(path) = explicit {
        return Some(std::path::PathBuf::from(path));
    }
    let base = match std::env::var("XDG_CONFIG_HOME") {
        Ok(dir) if !dir.is_empty() => std::path::PathBuf::from(dir),
        _ => std::path::PathBuf::from(std::env::var("HOME").ok()?).join(".config"),
    };
    Some(base.join("boudoir").join("boudoir.toml"))
}

/// Load the config file when one exists. A missing file is not
/// an error; a malformed file is.
fn load_file_config(explicit: Option<&str>) -> Result<FileConfig, String> {
    let Some(path) = config_path(explicit) else {
        return Ok(FileConfig::default());
    };
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(FileConfig::default());
        }
        Err(e) => return Err(format!("cannot read {}: {e}", path.display())),
    };
    toml::from_str(&text).map_err(|e| format!("cannot parse {}: {e}", path.display()))
}

fn parse_args(args: &[String]) -> Option<Args> {
    let mut parsed = Args {
        home: None,
        catalogue: None,
        config: None,
    };
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--home" => {
                i += 1;
                parsed.home = Some(args.get(i)?.clone());
            }
            "--config" => {
                i += 1;
                parsed.config = Some(args.get(i)?.clone());
            }
            "--catalogue" => {
                i += 1;
                parsed.catalogue = Some(args.get(i)?.clone());
            }
            other => {
                eprintln!("boudoir: unknown argument: {other}");
                return None;
            }
        }
        i += 1;
    }
    Some(parsed)
}

/// The server home: `--home`, else `$BOUDOIR_HOME`, else the
/// config file's `home` key, else `$HOME/.local/share/boudoir`.
fn default_dir(file: &FileConfig) -> std::path::PathBuf {
    if let Ok(dir) = std::env::var("BOUDOIR_HOME")
        && !dir.is_empty()
    {
        return std::path::PathBuf::from(dir);
    }
    if let Some(dir) = &file.home
        && !dir.is_empty()
    {
        return std::path::PathBuf::from(dir);
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    std::path::PathBuf::from(home)
        .join(".local")
        .join("share")
        .join("boudoir")
}

/// The catalogue root, per the resolution order in the
/// module docs.
fn catalogue_root(
    args: &Args,
    home_dir: &std::path::Path,
    file: &FileConfig,
) -> std::path::PathBuf {
    if let Some(dir) = &args.catalogue {
        return std::path::PathBuf::from(dir);
    }
    if let Ok(dir) = std::env::var("BOUDOIR_CATALOGUE")
        && !dir.is_empty()
    {
        return std::path::PathBuf::from(dir);
    }
    if let Some(dir) = &file.catalogue
        && !dir.is_empty()
    {
        return std::path::PathBuf::from(dir);
    }
    let local = std::path::PathBuf::from("catalogue");
    if local.join("catalogue.json").exists() {
        return local;
    }
    home_dir.join("catalogue")
}

/// Wire the pieces together: the guard owns stdio, the SDK
/// service sits behind an in-process duplex, and a pump
/// copies its responses back to stdout through the same
/// lock the guard writes with.
async fn run(store: Store) -> std::io::Result<()> {
    let (client_side, server_side) = tokio::io::duplex(DUPLEX_BUFFER_BYTES);
    let (server_read, server_write) = tokio::io::split(server_side);
    let (client_read, client_write) = tokio::io::split(client_side);
    let stdout: guard::SharedStdout = Arc::new(Mutex::new(tokio::io::stdout()));

    let ordering = guard::Ordering::new();
    let handler = server::BoudoirServer::new(store);
    let serve = tokio::spawn(async move {
        let transport = AsyncRwTransport::new_server(server_read, server_write);
        match handler.serve(transport).await {
            Ok(running) => running
                .waiting()
                .await
                .map(|_| ())
                .map_err(|e| std::io::Error::other(e.to_string())),
            // The client closed the connection before selecting a
            // lifecycle (a probe, a spawn check, a client that only
            // ever wanted the refusal): bare EOF is a clean end of
            // session.
            Err(rmcp::service::ServerInitializeError::ConnectionClosed(_)) => Ok(()),
            Err(e) => Err(std::io::Error::other(e.to_string())),
        }
    });
    let mut pump = tokio::spawn(guard::pump(
        client_read,
        Arc::clone(&stdout),
        Arc::clone(&ordering),
    ));

    // When stdin reaches EOF the guard shuts the duplex write
    // side down, which ends the SDK service; the pump ends when
    // the service's transport drops. The pump wait is bounded as
    // a backstop: a response still in flight when the service
    // ends gets its chance to drain, but a wedged pump cannot
    // hang exit.
    let guard_result = guard::run(tokio::io::stdin(), client_write, stdout, ordering).await;
    let serve_result = match serve.await {
        Ok(result) => result,
        Err(e) => Err(std::io::Error::other(e.to_string())),
    };
    if tokio::time::timeout(std::time::Duration::from_secs(2), &mut pump)
        .await
        .is_err()
    {
        pump.abort();
    }
    guard_result.and(serve_result)
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(args) = parse_args(&args) else {
        return ExitCode::from(2);
    };
    let file = match load_file_config(args.config.as_deref()) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("boudoir: config: {e}");
            return ExitCode::from(2);
        }
    };
    let home_dir = match &args.home {
        Some(dir) => std::path::PathBuf::from(dir),
        None => default_dir(&file),
    };
    let root = catalogue_root(&args, &home_dir, &file);
    let store = match Store::open(&root) {
        Ok(store) => store,
        Err(e) => {
            eprintln!(
                "boudoir: cannot open catalogue at {}: {}",
                root.display(),
                e.message
            );
            return ExitCode::from(2);
        }
    };
    let runtime = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
    {
        Ok(runtime) => runtime,
        Err(e) => {
            eprintln!("boudoir: cannot start runtime: {e}");
            return ExitCode::FAILURE;
        }
    };
    match runtime.block_on(run(store)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("boudoir: serve loop ended: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_args_accepts_forms() {
        assert!(parse_args(&[]).is_some());
        let parsed = parse_args(&[
            "--catalogue".to_string(),
            "/tmp/x".to_string(),
            "--home".to_string(),
            "/tmp/y".to_string(),
        ])
        .expect("valid args");
        assert_eq!(parsed.catalogue.as_deref(), Some("/tmp/x"));
        assert_eq!(parsed.home.as_deref(), Some("/tmp/y"));
        assert!(parse_args(&["--bogus".to_string()]).is_none());
        let with_config = parse_args(&["--config".to_string(), "/tmp/c.toml".to_string()])
            .expect("config arg");
        assert_eq!(with_config.config.as_deref(), Some("/tmp/c.toml"));
        assert!(parse_args(&["--home".to_string()]).is_none());
    }

    #[test]
    fn file_config_parses_and_refuses_unknown_keys() {
        let cfg: FileConfig =
            toml::from_str("home = \"/h\"\ncatalogue = \"/h/catalogue\"\n").expect("parse");
        assert_eq!(cfg.home.as_deref(), Some("/h"));
        assert_eq!(cfg.catalogue.as_deref(), Some("/h/catalogue"));
        assert!(toml::from_str::<FileConfig>("bogus = 1\n").is_err());
    }
}
