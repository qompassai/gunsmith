//! Bearer remote mode (remote-consumers determination §5,
//! step 1): gunsmith's skill catalogue served over Streamable
//! HTTP + TLS to enrolled off-box consumers — the aarch64
//! machine and off-box harnesses. OpenShell's porta-fold
//! consumer is step 3 of that sequence and is not this module.
//!
//! The shape, per the determination:
//!
//! - **Snapshot-only serving (V5).** The remote face serves
//!   from a digest-checked snapshot ([`crate::snapshot`]),
//!   never the live tree. Consumers pin the snapshot digest
//!   out-of-band at enrolment and verify the served manifest
//!   against the pin; per-file digests then verify bodies
//!   against the manifest. Manifest-only verification is not
//!   the contract — see `docs/remote-serving.md`.
//! - **Authentication precedes everything (V1).** The bearer
//!   gate runs as middleware before any method is dispatched:
//!   an unauthenticated request is refused at the transport
//!   and journalled, and never reaches `skills/list`. The
//!   server stores only each token's SHA-256; the token itself
//!   exists once, in the enrolment output.
//! - **Scoped catalogues (V1).** A client enrolled with a
//!   skill list sees exactly that list; out-of-scope skills
//!   are indistinguishable from unknown ones.
//! - **Label gate (V1).** NSFW-labelled bodies are never in
//!   the snapshot (enforced at snapshot build), so no client
//!   scope can reach one through this face.
//! - **Bounded work (V7).** Per-client request windows,
//!   per-client and global concurrency caps, and a request
//!   timeout wrap every call; bodies are capped by the
//!   transport config.
//! - **Journal (V4).** Every refusal and every serving call
//!   is appended to the hash-chained journal with the
//!   server-assigned client identity.
//!
//! What this face deliberately does not have: the registry
//! tool surface (local-only forever), dynamic client
//! registration (enrolment is an operator CLI act), and any
//! server-side fetching (V6 — the server fetches nothing).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::Router;
use axum::extract::Request;
use axum::http::{StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use rmcp::handler::server::ServerHandler;
use rmcp::model::{
    CustomRequest, CustomResult, ErrorCode, ExtensionCapabilities, Implementation,
    InitializeResult, ListResourcesResult, ListToolsResult, PaginatedRequestParams,
    ProtocolVersion, ReadResourceRequestParams, ReadResourceResponse, ReadResourceResult,
    ServerCapabilities,
};
use rmcp::service::RequestContext;
use rmcp::transport::streamable_http_server::{
    StreamableHttpServerConfig, StreamableHttpService, session::local::LocalSessionManager,
};
use rmcp::{ErrorData, RoleServer};
use serde_json::{Value, json};
use tokio::sync::{Mutex, Semaphore};

use crate::hash::sha256_hex;
use crate::journal::{Entry, Journal};
use crate::ops;
use crate::skillserve;
use crate::snapshot::{Scope, Snapshot};

pub const CONFIG_FORMAT: &str = "gunsmith-remote/1";
const DEFAULT_MAX_REQUESTS_PER_MINUTE: u64 = 600;
const DEFAULT_MAX_CONCURRENT_PER_CLIENT: usize = 4;
const DEFAULT_MAX_CONCURRENT: usize = 8;
const DEFAULT_REQUEST_TIMEOUT_SECS: u64 = 30;
/// The MCP path the service is nested under.
pub const MCP_PATH: &str = "/mcp";

// ---------- configuration ----------

#[derive(Debug, Clone)]
pub struct Limits {
    pub max_requests_per_minute: u64,
    pub max_concurrent_per_client: usize,
    pub max_concurrent: usize,
    pub request_timeout_secs: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_requests_per_minute: DEFAULT_MAX_REQUESTS_PER_MINUTE,
            max_concurrent_per_client: DEFAULT_MAX_CONCURRENT_PER_CLIENT,
            max_concurrent: DEFAULT_MAX_CONCURRENT,
            request_timeout_secs: DEFAULT_REQUEST_TIMEOUT_SECS,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Client {
    pub id: String,
    /// SHA-256 hex of the bearer token. The token itself is
    /// never stored.
    pub token_sha256: String,
    /// `None` = the whole snapshot; `Some` = exactly these
    /// skill names.
    pub skills: Option<Vec<String>>,
}

/// The remote-serving configuration, loaded from the JSON
/// file `GUNSMITH_REMOTE_CONFIG` / `--remote-config` names.
#[derive(Debug, Clone)]
pub struct RemoteConfig {
    pub bind: String,
    pub tls_cert: PathBuf,
    pub tls_key: PathBuf,
    pub snapshot_dir: PathBuf,
    pub journal_path: PathBuf,
    pub limits: Limits,
    pub clients: Vec<Client>,
}

fn config_error(message: impl Into<String>) -> ops::Failure {
    ops::Failure::domain("GUN-REMOTE-CONFIG", message.into())
}

fn read_config(path: &Path) -> Result<Value, ops::Failure> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| config_error(format!("read {}: {e}", path.display())))?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|e| config_error(format!("parse {}: {e}", path.display())))?;
    if value["format"] != CONFIG_FORMAT {
        return Err(config_error(format!(
            "{}: format is not {CONFIG_FORMAT}",
            path.display()
        )));
    }
    Ok(value)
}

fn write_config(path: &Path, value: &Value) -> Result<(), ops::Failure> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| config_error(format!("mkdir {}: {e}", parent.display())))?;
    }
    let text = serde_json::to_string_pretty(value).map_err(|e| config_error(e.to_string()))?;
    std::fs::write(path, format!("{text}\n"))
        .map_err(|e| config_error(format!("write {}: {e}", path.display())))
}

impl RemoteConfig {
    pub fn load(path: &Path) -> Result<RemoteConfig, ops::Failure> {
        let value = read_config(path)?;
        let limits_value = &value["limits"];
        let limits = Limits {
            max_requests_per_minute: limits_value["max_requests_per_minute"]
                .as_u64()
                .unwrap_or(DEFAULT_MAX_REQUESTS_PER_MINUTE),
            max_concurrent_per_client: limits_value["max_concurrent_per_client"]
                .as_u64()
                .unwrap_or(DEFAULT_MAX_CONCURRENT_PER_CLIENT as u64) as usize,
            max_concurrent: limits_value["max_concurrent"]
                .as_u64()
                .unwrap_or(DEFAULT_MAX_CONCURRENT as u64) as usize,
            request_timeout_secs: limits_value["request_timeout_secs"]
                .as_u64()
                .unwrap_or(DEFAULT_REQUEST_TIMEOUT_SECS),
        };
        let mut clients = Vec::new();
        for entry in value["clients"].as_array().map_or(&[][..], |v| v.as_slice()) {
            let id = entry["id"].as_str().unwrap_or_default().to_string();
            let token_sha256 = entry["token_sha256"]
                .as_str()
                .unwrap_or_default()
                .to_string();
            if id.is_empty() || token_sha256.len() != 64 {
                return Err(config_error(format!(
                    "client entry with a bad id or token_sha256: {entry}"
                )));
            }
            let skills = if entry["skills"].is_null() {
                None
            } else {
                Some(
                    entry["skills"]
                        .as_array()
                        .map(|a| {
                            a.iter()
                                .filter_map(|v| v.as_str().map(str::to_string))
                                .collect()
                        })
                        .unwrap_or_default(),
                )
            };
            clients.push(Client {
                id,
                token_sha256,
                skills,
            });
        }
        let need = |key: &str| -> Result<PathBuf, ops::Failure> {
            value[key]
                .as_str()
                .map(PathBuf::from)
                .ok_or_else(|| config_error(format!("config is missing {key}")))
        };
        Ok(RemoteConfig {
            bind: value["bind"]
                .as_str()
                .unwrap_or("127.0.0.1:8917")
                .to_string(),
            tls_cert: need("tls_cert")?,
            tls_key: need("tls_key")?,
            snapshot_dir: need("snapshot_dir")?,
            journal_path: need("journal")?,
            limits,
            clients,
        })
    }

    fn client_for_token(&self, token_sha256: &str) -> Option<&Client> {
        self.clients
            .iter()
            .find(|c| constant_time_eq(c.token_sha256.as_bytes(), token_sha256.as_bytes()))
    }
}

/// Length-checked constant-time comparison for token digests:
/// the digest is not secret, but the habit is cheap.
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b) {
        diff |= x ^ y;
    }
    diff == 0
}

// ---------- enrolment CLI (mechanism; no live enrolment) ----------

/// A fresh bearer token: 32 bytes from the OS random source,
/// hex-encoded. The token is returned to the operator exactly
/// once (in the enrol verb's output); only its digest is kept.
fn new_token() -> Result<String, ops::Failure> {
    // Exactly 32 bytes via read_exact: /dev/urandom never
    // reaches EOF, so a read-to-end would never return.
    let mut buf = [0u8; 32];
    use std::io::Read;
    std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut buf))
        .map_err(|e| config_error(format!("read /dev/urandom: {e}")))?;
    Ok(crate::hash::hex_encode(&buf))
}

/// `remote enrol`: add (or replace) a client in the config.
/// Creates a skeleton config when the file is absent — the
/// operator fills bind/TLS paths before serving; enrolment
/// itself never starts a server.
pub fn enrol(path: &Path, id: &str, skills: Option<Vec<String>>) -> ops::OpResult {
    if id.is_empty() || id.chars().any(|c| c.is_whitespace()) {
        return Err(config_error("client id must be one non-empty word"));
    }
    let mut value = if path.exists() {
        read_config(path)?
    } else {
        json!({
            "format": CONFIG_FORMAT,
            "bind": "127.0.0.1:8917",
            "tls_cert": "REPLACE-ME/server.crt",
            "tls_key": "REPLACE-ME/server.key",
            "snapshot_dir": "REPLACE-ME/snapshot",
            "journal": "REPLACE-ME/journal.jsonl",
            "limits": {
                "max_requests_per_minute": DEFAULT_MAX_REQUESTS_PER_MINUTE,
                "max_concurrent_per_client": DEFAULT_MAX_CONCURRENT_PER_CLIENT,
                "max_concurrent": DEFAULT_MAX_CONCURRENT,
                "request_timeout_secs": DEFAULT_REQUEST_TIMEOUT_SECS,
            },
            "clients": [],
            "_note": "skeleton created by `remote enrol`: set bind, tls_cert, tls_key, snapshot_dir, journal to real paths before serve-remote",
        })
    };
    let token = new_token()?;
    let digest = sha256_hex(token.as_bytes());
    let clients = value["clients"]
        .as_array_mut()
        .ok_or_else(|| config_error("config clients is not an array"))?;
    let replaced = clients.iter().any(|c| c["id"] == id);
    clients.retain(|c| c["id"] != id);
    clients.push(json!({
        "id": id,
        "token_sha256": digest,
        "skills": skills,
    }));
    write_config(path, &value)?;
    Ok(json!({
        "client": id,
        "token": token,
        "token_sha256": digest,
        "replaced": replaced,
        "note": "the token is shown once, here; the server stores only its SHA-256",
    }))
}

/// `remote revoke`: remove a client from the config.
pub fn revoke(path: &Path, id: &str) -> ops::OpResult {
    let mut value = read_config(path)?;
    let clients = value["clients"]
        .as_array_mut()
        .ok_or_else(|| config_error("config clients is not an array"))?;
    let before = clients.len();
    clients.retain(|c| c["id"] != id);
    if clients.len() == before {
        return Err(config_error(format!("no such client: {id}")));
    }
    write_config(path, &value)?;
    Ok(json!({"revoked": id}))
}

/// `remote clients`: the enrolled set, digests truncated —
/// enough to identify a credential, never to use one.
pub fn clients(path: &Path) -> ops::OpResult {
    let cfg = RemoteConfig::load(path)?;
    Ok(json!({
        "bind": cfg.bind,
        "snapshot_dir": cfg.snapshot_dir.to_string_lossy(),
        "clients": cfg.clients.iter().map(|c| json!({
            "id": c.id,
            "token_sha256_prefix": c.token_sha256.chars().take(12).collect::<String>(),
            "skills": c.skills,
        })).collect::<Vec<_>>(),
    }))
}

// ---------- the gate ----------

/// The authenticated grant, inserted into the request's
/// extensions by the gate middleware and read back by the
/// handler: the server's own record of who is asking.
#[derive(Debug, Clone)]
pub struct ClientGrant {
    pub id: String,
    pub scope: Scope,
}

struct GateState {
    cfg: Arc<RemoteConfig>,
    journal: Arc<Journal>,
    windows: Mutex<HashMap<String, (Instant, u64)>>,
    per_client: Mutex<HashMap<String, Arc<Semaphore>>>,
    global: Arc<Semaphore>,
}

impl GateState {
    async fn client_semaphore(&self, id: &str) -> Arc<Semaphore> {
        let mut map = self.per_client.lock().await;
        map.entry(id.to_string())
            .or_insert_with(|| Arc::new(Semaphore::new(self.cfg.limits.max_concurrent_per_client)))
            .clone()
    }

    async fn admit(&self, id: &str) -> Result<(), &'static str> {
        let mut windows = self.windows.lock().await;
        let now = Instant::now();
        let (start, count) = windows
            .entry(id.to_string())
            .or_insert((now, 0));
        if now.duration_since(*start) >= Duration::from_secs(60) {
            *start = now;
            *count = 0;
        }
        *count += 1;
        if *count > self.cfg.limits.max_requests_per_minute {
            return Err("rate");
        }
        Ok(())
    }

    fn refuse(&self, method: &str, outcome: &str) {
        let _ = self.journal.append(Entry {
            client: "unauthenticated".to_string(),
            method: method.to_string(),
            uri: None,
            snapshot: None,
            bytes: None,
            outcome: outcome.to_string(),
        });
    }
}

/// The bearer gate: runs before every method on the MCP
/// route. Order is the security contract — authenticate,
/// bound, then (and only then) let the request reach the
/// handler, carrying the server-assigned grant.
async fn gate(
    axum::extract::State(state): axum::extract::State<Arc<GateState>>,
    mut request: Request,
    next: Next,
) -> Response {
    let presented = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "));
    let Some(token) = presented else {
        state.refuse("http", "refused:auth-missing");
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let digest = sha256_hex(token.as_bytes());
    let Some(client) = state.cfg.client_for_token(&digest) else {
        state.refuse("http", "refused:auth-bad-token");
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let grant = ClientGrant {
        id: client.id.clone(),
        scope: Scope::from_names(client.skills.as_deref()),
    };
    if state.admit(&client.id).await.is_err() {
        let _ = state.journal.append(Entry {
            client: client.id.clone(),
            method: "http".to_string(),
            uri: None,
            snapshot: None,
            bytes: None,
            outcome: "refused:rate".to_string(),
        });
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }
    let semaphore = state.client_semaphore(&client.id).await;
    let Ok(_client_permit) = semaphore.try_acquire_owned() else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    let Ok(_global_permit) = state.global.clone().try_acquire_owned() else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    request.extensions_mut().insert(grant);
    let timeout = Duration::from_secs(state.cfg.limits.request_timeout_secs);
    match tokio::time::timeout(timeout, next.run(request)).await {
        Ok(response) => response,
        Err(_) => StatusCode::REQUEST_TIMEOUT.into_response(),
    }
}

// ---------- the handler ----------

/// The remote face's handler: SEP-2640 skills over the
/// snapshot, and nothing else. No tools capability is
/// advertised and `tools/list` answers empty — the registry
/// surface stays local.
pub struct RemoteServer {
    snapshot: Arc<Snapshot>,
    journal: Arc<Journal>,
}

const REMOTE_INSTRUCTIONS: &str = "gunsmith remote skill serving (SEP-2640) over a digest-checked snapshot. \
skills/list and skills/get serve the snapshot named in each list result; verify the snapshot digest against the \
value pinned at enrolment before trusting any body, then verify each file against its manifest digest. \
This face serves skills only: no tools, no other namespaces.";

impl RemoteServer {
    fn grant(context: &RequestContext<RoleServer>) -> Option<ClientGrant> {
        context
            .extensions
            .get::<axum::http::request::Parts>()
            .and_then(|parts| parts.extensions.get::<ClientGrant>())
            .cloned()
    }

    fn journal(&self, grant: &ClientGrant, method: &str, uri: Option<String>, bytes: Option<u64>, outcome: &str) {
        let _ = self.journal.append(Entry {
            client: grant.id.clone(),
            method: method.to_string(),
            uri,
            snapshot: Some(self.snapshot.id.clone()),
            bytes,
            outcome: outcome.to_string(),
        });
    }
}

impl ServerHandler for RemoteServer {
    fn get_info(&self) -> InitializeResult {
        let mut server_info = Implementation::default();
        server_info.name = "gunsmith".to_string();
        server_info.version = env!("CARGO_PKG_VERSION").to_string();
        let mut info = InitializeResult::default();
        info.protocol_version = ProtocolVersion::V_2026_07_28;
        let mut capabilities = ServerCapabilities::builder().enable_resources().build();
        let mut extensions = ExtensionCapabilities::new();
        extensions.insert(skillserve::EXTENSION_ID.to_string(), serde_json::Map::new());
        capabilities.extensions = Some(extensions);
        info.capabilities = capabilities;
        info.server_info = server_info;
        info.instructions = Some(REMOTE_INSTRUCTIONS.to_string());
        info
    }

    fn supported_protocol_versions(&self) -> std::borrow::Cow<'static, [ProtocolVersion]> {
        std::borrow::Cow::Borrowed(&[ProtocolVersion::V_2026_07_28])
    }

    async fn on_custom_request(
        &self,
        request: CustomRequest,
        context: RequestContext<RoleServer>,
    ) -> Result<CustomResult, ErrorData> {
        let Some(grant) = Self::grant(&context) else {
            // The gate inserts the grant before dispatch; its
            // absence means the request never passed the gate.
            return Err(ErrorData::internal_error(
                "remote request without a gate grant".to_string(),
                None,
            ));
        };
        let method = request.method.clone();
        if method != "skills/list" && method != "skills/get" {
            return Err(ErrorData::new(
                ErrorCode::METHOD_NOT_FOUND,
                method.to_string(),
                None,
            ));
        }
        let params = request.params.unwrap_or(Value::Null);
        let uri = if method == "skills/get" {
            params["uri"].as_str().map(str::to_string)
        } else {
            None
        };
        let snapshot = self.snapshot.clone();
        let scope = grant.scope.clone();
        let is_list = method == "skills/list";
        let outcome = tokio::task::spawn_blocking(move || {
            if is_list {
                snapshot.list(&params, &scope)
            } else {
                snapshot.get(&params, &scope)
            }
        })
        .await;
        match outcome {
            Ok(Ok(payload)) => {
                let bytes = serde_json::to_vec(&payload).map(|v| v.len() as u64).ok();
                self.journal(&grant, &method, uri, bytes, "ok");
                Ok(CustomResult::new(payload))
            }
            Ok(Err(e)) => {
                self.journal(&grant, &method, uri, None, &format!("error:{}", e.code));
                Err(ErrorData::new(ErrorCode(e.code), e.message, e.data))
            }
            Err(join) => Err(ErrorData::internal_error(
                format!("skills task failed: {join}"),
                None,
            )),
        }
    }

    async fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> Result<ListToolsResult, ErrorData> {
        Ok(ListToolsResult {
            tools: Vec::new(),
            ..Default::default()
        })
    }

    async fn list_resources(
        &self,
        request: Option<PaginatedRequestParams>,
        context: RequestContext<RoleServer>,
    ) -> Result<ListResourcesResult, ErrorData> {
        let Some(grant) = Self::grant(&context) else {
            return Err(ErrorData::internal_error(
                "remote request without a gate grant".to_string(),
                None,
            ));
        };
        let params = match request.and_then(|p| p.cursor) {
            Some(cursor) => json!({"cursor": cursor}),
            None => json!({}),
        };
        let snapshot = self.snapshot.clone();
        let scope = grant.scope.clone();
        let outcome =
            tokio::task::spawn_blocking(move || snapshot.list_resources(&params, &scope)).await;
        match outcome {
            Ok(Ok((resources, next_cursor))) => {
                self.journal(&grant, "resources/list", None, None, "ok");
                Ok(ListResourcesResult {
                    resources,
                    next_cursor,
                    ..Default::default()
                })
            }
            Ok(Err(e)) => Err(ErrorData::new(ErrorCode(e.code), e.message, e.data)),
            Err(join) => Err(ErrorData::internal_error(
                format!("resources task failed: {join}"),
                None,
            )),
        }
    }

    async fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<ReadResourceResponse, ErrorData> {
        let Some(grant) = Self::grant(&context) else {
            return Err(ErrorData::internal_error(
                "remote request without a gate grant".to_string(),
                None,
            ));
        };
        let uri = request.uri.clone();
        let snapshot = self.snapshot.clone();
        let scope = grant.scope.clone();
        let read_uri = uri.clone();
        let outcome =
            tokio::task::spawn_blocking(move || snapshot.read(&read_uri, &scope)).await;
        match outcome {
            Ok(Ok(contents)) => {
                let bytes = match &contents {
                    rmcp::model::ResourceContents::TextResourceContents { text, .. } => {
                        text.len() as u64
                    }
                    rmcp::model::ResourceContents::BlobResourceContents { blob, .. } => {
                        blob.len() as u64
                    }
                    _ => 0,
                };
                self.journal(&grant, "resources/read", Some(uri), Some(bytes), "ok");
                Ok(ReadResourceResult::new(vec![contents]).into())
            }
            Ok(Err(e)) => {
                self.journal(
                    &grant,
                    "resources/read",
                    Some(uri),
                    None,
                    &format!("error:{}", e.code),
                );
                Err(ErrorData::new(ErrorCode(e.code), e.message, e.data))
            }
            Err(join) => Err(ErrorData::internal_error(
                format!("read task failed: {join}"),
                None,
            )),
        }
    }
}

// ---------- serving ----------

fn load_tls(cfg: &RemoteConfig) -> Result<Arc<rustls::ServerConfig>, ops::Failure> {
    // The aws-lc-rs provider: the ring provider is deprecated
    // in this rustls for lacking post-quantum key exchange,
    // and the estate prefers hybrid/PQ at design time where
    // free. The provider is passed explicitly to the builder
    // — no process-global default is installed.
    let cert_text = std::fs::read_to_string(&cfg.tls_cert).map_err(|e| {
        ops::Failure::domain(
            "GUN-REMOTE-TLS",
            format!("read cert {}: {e}", cfg.tls_cert.display()),
        )
    })?;
    let key_text = std::fs::read_to_string(&cfg.tls_key).map_err(|e| {
        ops::Failure::domain(
            "GUN-REMOTE-TLS",
            format!("read key {}: {e}", cfg.tls_key.display()),
        )
    })?;
    let certs: Vec<rustls::pki_types::CertificateDer<'static>> =
        rustls_pemfile::certs(&mut cert_text.as_bytes())
            .collect::<Result<_, _>>()
            .map_err(|e| ops::Failure::domain("GUN-REMOTE-TLS", format!("parse cert: {e}")))?;
    if certs.is_empty() {
        return Err(ops::Failure::domain(
            "GUN-REMOTE-TLS",
            "certificate file carries no certificate".to_string(),
        ));
    }
    let key = rustls_pemfile::private_key(&mut key_text.as_bytes())
        .map_err(|e| ops::Failure::domain("GUN-REMOTE-TLS", format!("parse key: {e}")))?
        .ok_or_else(|| {
            ops::Failure::domain(
                "GUN-REMOTE-TLS",
                "key file carries no private key".to_string(),
            )
        })?;
    let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
    let mut server_config = rustls::ServerConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| ops::Failure::domain("GUN-REMOTE-TLS", format!("tls versions: {e}")))?
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .map_err(|e| ops::Failure::domain("GUN-REMOTE-TLS", format!("tls config: {e}")))?;
    server_config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
    Ok(Arc::new(server_config))
}

/// Run the remote face until the process is stopped. Loads
/// and verifies the snapshot and the journal chain before
/// binding anything: a bad snapshot or a broken journal chain
/// refuses the start (fail-closed).
pub async fn serve(cfg: RemoteConfig) -> Result<(), ops::Failure> {
    let fail = |m: String| ops::Failure::domain("GUN-REMOTE", m);
    let snapshot = Arc::new(
        Snapshot::load(&cfg.snapshot_dir)
            .map_err(|e| fail(format!("snapshot: {}", e.message)))?,
    );
    let journal = Arc::new(
        Journal::open(&cfg.journal_path).map_err(|m| fail(format!("journal: {m}")))?,
    );
    let tls = load_tls(&cfg)?;
    let cfg = Arc::new(cfg);
    let state = Arc::new(GateState {
        cfg: cfg.clone(),
        journal: journal.clone(),
        windows: Mutex::new(HashMap::new()),
        per_client: Mutex::new(HashMap::new()),
        global: Arc::new(Semaphore::new(cfg.limits.max_concurrent)),
    });
    let snapshot_for_factory = snapshot.clone();
    let journal_for_factory = journal.clone();
    let service = StreamableHttpService::new(
        move || {
            Ok(RemoteServer {
                snapshot: snapshot_for_factory.clone(),
                journal: journal_for_factory.clone(),
            })
        },
        LocalSessionManager::default().into(),
        StreamableHttpServerConfig::default()
            .with_legacy_session_mode(false)
            .with_stateless_protocol_metadata_required(true)
            .with_json_response(true)
            .with_max_request_body_bytes(4 * 1024 * 1024),
    );
    let app = Router::new().nest_service(MCP_PATH, service).layer(
        axum::middleware::from_fn_with_state(state, gate),
    );
    let listener = tokio::net::TcpListener::bind(&cfg.bind)
        .await
        .map_err(|e| fail(format!("bind {}: {e}", cfg.bind)))?;
    eprintln!(
        "gunsmith remote serving on https://{}{} (snapshot {}, {} clients)",
        cfg.bind,
        MCP_PATH,
        snapshot.id,
        cfg.clients.len()
    );
    let acceptor = tokio_rustls::TlsAcceptor::from(tls);
    loop {
        let (stream, _peer) = listener
            .accept()
            .await
            .map_err(|e| fail(format!("accept: {e}")))?;
        let acceptor = acceptor.clone();
        let app = app.clone();
        tokio::spawn(async move {
            let Ok(tls_stream) = acceptor.accept(stream).await else {
                return;
            };
            let io = hyper_util::rt::TokioIo::new(tls_stream);
            let service = hyper_util::service::TowerToHyperService::new(app);
            let _ = hyper_util::server::conn::auto::Builder::new(
                hyper_util::rt::TokioExecutor::new(),
            )
            .serve_connection(io, service)
            .await;
        });
    }
}
