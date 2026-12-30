//! The twenty-one operations, shared verbatim by the MCP server, the
//! CLI, and the TUI. Domain failures carry stable `GUN-*` codes
//! as error content; malformed arguments are params failures
//! (surfaced as `-32602` by the server face).

use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

use serde_json::{Value, json};

use crate::Config;
use crate::card;
use crate::client;
use crate::fleet::{self, Fleet, InstallState, Member};
use crate::skills;

pub const OWN_TOOLS: [&str; 35] = [
    "fleet_census",
    "fleet_member",
    "card_verify",
    "card_regenerate",
    "skill_census",
    "skill_verify",
    "adapt_verify",
    "artifact_register",
    "artifact_card_verify",
    "artifact_gate_status",
    "artifact_reconcile",
    "task_contract_check",
    "task_run_check",
    "extension_conformance_check",
    "drift_report",
    "surface_index",
    "surface_fetch",
    "catalogue_status",
    "catalogue_queue",
    "catalogue_enrol",
    "census_export",
    "card_workflow",
    "xdg_conformance_check",
    "skill_ingest",
    "skill_reconcile",
    "skill_eval",
    "skill_validate",
    "skill_benchmark_record",
    "skill_sign",
    "skill_verify_signature",
    "skill_export",
    "skill_transition",
    "registry_verify",
    "skill_access_bundles",
    "plugin_scaffold",
];

const CLIENT_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug)]
pub struct Failure {
    pub code: &'static str,
    pub message: String,
    pub is_params: bool,
}

impl Failure {
    pub(crate) fn params(message: String) -> Failure {
        Failure {
            code: "GUN-PARAMS",
            message,
            is_params: true,
        }
    }
    pub(crate) fn domain(code: &'static str, message: String) -> Failure {
        Failure {
            code,
            message,
            is_params: false,
        }
    }
}

pub type OpResult = Result<Value, Failure>;

pub(crate) fn find_member(facts: &Fleet, name: &str) -> Result<Member, Failure> {
    facts
        .members
        .iter()
        .find(|m| m.name == name)
        .cloned()
        .ok_or_else(|| {
            Failure::domain(
                "GUN-NO-SUCH-MEMBER",
                format!("no fleet member named {name}"),
            )
        })
}

/// The invocation a member's card declares: (command, args).
pub(crate) fn card_invocation(member: &Member) -> Option<(String, Vec<String>)> {
    let params = card::extension_params(member.card.value.as_ref()?)?;
    let inv = params.invocation.as_ref()?;
    if inv.command.is_empty() {
        return None;
    }
    Some((inv.command.clone(), inv.args.clone().unwrap_or_default()))
}

/// The environment a member's card declares for its
/// top-level launch (empty for an args-only card).
pub(crate) fn card_invocation_env(member: &Member) -> BTreeMap<String, String> {
    let Some(card) = member.card.value.as_ref() else {
        return BTreeMap::new();
    };
    card::extension_params(card)
        .and_then(|p| p.invocation.as_ref())
        .and_then(|i| i.env.clone())
        .unwrap_or_default()
}

/// Resolve a card's invocation command to the binary that will
/// actually be spawned. Cards are the wiring record, but two
/// pre-/opt-era conventions survive in the fleet's cards and
/// neither is spawnable as written: home-relative paths
/// (`~/.cargo/bin/bloch` — exec has no shell to expand the tilde)
/// and bare or stale paths naming a binary the member's /opt
/// install also carries. For an installed member the /opt binary
/// is the install of record (the manifest's own accounting), so
/// it wins over a card path naming the same binary elsewhere;
/// the stale card path still surfaces afterwards as the
/// invocation.command diff in card_verify, and card_regenerate
/// rewrites the card from the surface this resolution reached.
/// Multi-word commands (interpreter + script) are the card's
/// own business and pass through untouched.
pub(crate) fn resolve_invocation_command(member: &Member, command: &str) -> String {
    if command.contains(char::is_whitespace) {
        return command.to_string();
    }
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let expanded = expand_home(command, home.as_deref());
    if member.install_state == InstallState::Installed
        && let Some(base) = Path::new(&expanded).file_name()
    {
        let opt_bin = member.opt_dir.join("bin").join(base);
        if opt_bin.is_file() {
            return opt_bin.to_string_lossy().into_owned();
        }
    }
    expanded
}

/// Expand a leading `~/` (or a bare `~`) against the home dir;
/// anything else passes through unchanged.
fn expand_home(command: &str, home: Option<&Path>) -> String {
    let Some(home) = home else {
        return command.to_string();
    };
    if let Some(rest) = command.strip_prefix("~/") {
        return format!("{}/{rest}", home.display());
    }
    if command == "~" {
        return home.display().to_string();
    }
    command.to_string()
}

pub(crate) fn card_socket(member: &Member) -> Option<String> {
    let params = card::extension_params(member.card.value.as_ref()?)?;
    params.invocation.as_ref().and_then(|i| i.socket.clone())
}

/// Fetch a member's live surface by its card's own invocation
/// facts — the card alone must be enough to wire the client
/// (that is the profile's whole point).
pub(crate) fn fetch_live(member: &Member) -> Result<client::LiveSurface, Failure> {
    if let Some(socket) = card_socket(member) {
        let mut live = client::fetch_socket(&socket, CLIENT_TIMEOUT).map_err(|e| {
            Failure::domain(
                "GUN-LIVE-FAILED",
                format!("{}: {} ({})", member.name, e.message(), e.kind()),
            )
        })?;
        // The card's command is the service's binary of record.
        if let Some((command, args)) = card_invocation(member) {
            live.invoked_command = command;
            live.invoked_args = args;
        }
        return Ok(live);
    }
    let (command, args) = card_invocation(member).ok_or_else(|| {
        Failure::domain(
            "GUN-NO-INVOCATION",
            format!("{}'s card carries no invocation facts", member.name),
        )
    })?;
    let command = resolve_invocation_command(member, &command);
    let env = card_invocation_env(member);
    client::fetch_stdio_with_env(&command, &args, &env, CLIENT_TIMEOUT).map_err(|e| {
        Failure::domain(
            "GUN-LIVE-FAILED",
            format!("{}: {} ({})", member.name, e.message(), e.kind()),
        )
    })
}

/// Fetch one declared launch profile's live surface: the
/// card's command (resolved as for the primary launch) under
/// the profile's own invocation — its args and its env.
fn fetch_with_launch(
    member: &Member,
    args: &[String],
    env: &BTreeMap<String, String>,
) -> Result<client::LiveSurface, Failure> {
    let (command, _) = card_invocation(member).ok_or_else(|| {
        Failure::domain(
            "GUN-NO-INVOCATION",
            format!("{}'s card carries no invocation facts", member.name),
        )
    })?;
    let command = resolve_invocation_command(member, &command);
    client::fetch_stdio_with_env(&command, args, env, CLIENT_TIMEOUT).map_err(|e| {
        Failure::domain(
            "GUN-LIVE-FAILED",
            format!("{}: {} ({})", member.name, e.message(), e.kind()),
        )
    })
}

/// The verify diffs for a member whose primary surface has
/// been fetched: the single-launch field law, or — when the
/// card declares launch profiles and is not socket-activated —
/// every declared launch fetched under its own invocation
/// (args and env) and diffed against its own declaration
/// ([`card::verify_profiles`]). The launch the card names
/// as its default (`params.defaultProfile`) is the primary
/// launch itself — the bare launch serves it — so it is
/// judged against the primary surface, not re-fetched.
pub(crate) fn verify_diffs_for(
    member: &Member,
    primary: &client::LiveSurface,
) -> Result<Vec<card::FieldDiff>, Failure> {
    let decls = member
        .card
        .value
        .as_ref()
        .map(card::declared_profiles)
        .unwrap_or_default();
    if decls.is_empty() || card_socket(member).is_some() {
        return Ok(card::verify(member, primary));
    }
    let default_profile = member
        .card
        .value
        .as_ref()
        .and_then(|c| card::extension_params(c))
        .and_then(|p| p.default_profile.clone());
    let mut surfaces = Vec::new();
    for d in &decls {
        let live = if (d.args == primary.invoked_args && d.env == primary.invoked_env)
            || default_profile.as_deref() == Some(d.name.as_str())
        {
            primary.clone()
        } else {
            fetch_with_launch(member, &d.args, &d.env)?
        };
        surfaces.push((d.clone(), live));
    }
    Ok(card::verify_profiles(member, primary, &surfaces))
}

/// Fetch a member's primary surface and diff its card against
/// the live truth (profile-aware; see [`verify_diffs_for`]).
pub(crate) fn verify_diffs(
    member: &Member,
) -> Result<(Vec<card::FieldDiff>, client::LiveSurface), Failure> {
    let primary = fetch_live(member)?;
    let diffs = verify_diffs_for(member, &primary)?;
    Ok((diffs, primary))
}

pub(crate) fn member_json(m: &Member) -> Value {
    json!({
        "name": m.name,
        "roster_source": m.roster_source,
        "manifest_commit": m.manifest_commit,
        "manifest_note": m.manifest_note,
        "root": m.root,
        "colocated": m.colocated,
        "install_state": m.install_state.as_str(),
        "bins": m.bins,
        "card": {
            "state": m.card.state,
            "reasons": m.card.reasons,
            "interface": m.card.interface,
            "declared_interface": m.card.declared_interface,
            "version": m.card.value.as_ref().and_then(|c| c.version_opt()),
            "declared_tools": m.card.value.as_ref().map(|c| card::declared_tools(c).len()),
        },
        "server_json": {
            "present": m.server_json.is_some(),
            "name": m.server_json.as_ref().and_then(|sj| sj.get("name")).and_then(Value::as_str),
            "version": m.server_json.as_ref().and_then(|sj| sj.get("version")).and_then(Value::as_str),
        },
    })
}

/// The index-first summary line for one member (S4): the
/// routing fields only. `card.state` and `install_state` keep
/// the paths the full object carries — a summary consumer and
/// a detail consumer read the same two fields the same way.
fn member_summary(m: &Member) -> Value {
    json!({
        "name": m.name,
        "root": m.root,
        "install_state": m.install_state.as_str(),
        "card": {
            "state": m.card.state,
            "version": m.card.value.as_ref().and_then(|c| c.version_opt()),
            "declared_tools": m.card.value.as_ref().map(|c| card::declared_tools(c).len()),
        },
        "server_json": {
            "present": m.server_json.is_some(),
            "version": m.server_json.as_ref().and_then(|sj| sj.get("version")).and_then(Value::as_str),
        },
        "bin_count": m.bins.len(),
    })
}

/// fleet_census — every member, install state, card state.
/// Index-first (S4, CCR package): `members` carries one
/// summary line per member; the full per-member detail is one
/// `fleet_member` call away and is also carried whole under
/// `detail` for consumers that asked for the census itself.
pub fn fleet_census(cfg: &Config) -> OpResult {
    let facts = fleet::discover(cfg);
    let members: Vec<Value> = facts.members.iter().map(member_summary).collect();
    let detail: Vec<Value> = facts.members.iter().map(member_json).collect();
    let mut by_state: BTreeMap<String, usize> = BTreeMap::new();
    for m in &facts.members {
        *by_state.entry(m.card.state.clone()).or_default() += 1;
    }
    Ok(json!({
        "manifest": cfg.manifest_path.display().to_string(),
        "manifest_found": facts.manifest_found,
        "opt_root": cfg.opt_root.display().to_string(),
        "member_count": facts.members.len(),
        "root_count": facts.members.iter().filter(|m| m.root.is_none()).count(),
        "colocated_count": facts.members.iter().filter(|m| m.root.is_some()).count(),
        "card_states": by_state,
        "members": members,
        "detail": detail,
    }))
}

/// card_verify — one member, live surface vs committed card.
pub fn card_verify(cfg: &Config, args: &Value) -> OpResult {
    let name = args
        .get("member")
        .and_then(Value::as_str)
        .ok_or_else(|| Failure::params("argument `member` must be a string".to_string()))?;
    let facts = fleet::discover(cfg);
    let member = find_member(&facts, name)?;
    if member.card.value.is_none() {
        return Ok(json!({
            "member": name,
            "verdict": "unverifiable",
            "reason": format!("card state is {}", member.card.state),
            "card_reasons": member.card.reasons,
        }));
    }
    let interface = member.card.interface.as_deref().unwrap_or("");
    if interface == "cli" {
        return Ok(cli_surface_report(&member));
    }
    if member.card.declared_interface.as_deref() == Some("lsp") {
        return Ok(lsp_surface_report(&member));
    }
    let (diffs, live) = verify_diffs(&member)?;
    let agree = card::agrees(&diffs);
    let mut out = json!({
        "member": name,
        "verdict": if agree { "agree" } else { "disagree" },
        "session": live.session,
        "transport": live.transport,
        "live": {
            "server_name": live.server_name,
            "server_version": live.server_version,
            "protocol_version": live.protocol_version,
            "tools": live.tools.iter().map(|t| &t.name).collect::<Vec<_>>(),
        },
        "diffs": diffs.iter().map(|d| d.to_json()).collect::<Vec<_>>(),
    });
    let decls = member
        .card
        .value
        .as_ref()
        .map(card::declared_profiles)
        .unwrap_or_default();
    if !decls.is_empty() {
        out["profiles"] = Value::Array(
            decls
                .iter()
                .map(|d| json!({"name": d.name, "declared_tools": d.tools.len()}))
                .collect(),
        );
    }
    Ok(out)
}

/// CLI members are never spoken to as servers: their surface
/// is the binary's own self-report (`--help` / `--version`,
/// bounded), checked against the card's CLI binding.
pub(crate) fn cli_surface_report(member: &Member) -> Value {
    let Some((command, _args)) = card_invocation(member) else {
        return json!({
            "member": member.name,
            "verdict": "unverifiable",
            "reason": "CLI card carries no invocation command",
        });
    };
    // The command may be an interpreter + script ("python3 /x.py").
    let parts: Vec<&str> = command.split_whitespace().collect();
    let (program, fixed) = if parts.len() > 1 {
        (parts[0], parts[1..].to_vec())
    } else {
        (parts[0], Vec::new())
    };
    let mut probes = Vec::new();
    for flag in ["--help", "--version"] {
        let output = run_bounded(program, &fixed, flag, Duration::from_secs(5));
        probes.push(json!({"flag": flag, "result": output}));
    }
    json!({
        "member": member.name,
        "verdict": "cli-surface",
        "interface": "cli",
        "command": command,
        "card_version": member.card.value.as_ref().and_then(|c| c.version_opt()),
        "declared_tools": member.card.value.as_ref().map(|c| card::declared_tools(c).into_iter().collect::<Vec<_>>()),
        "probes": probes,
    })
}

/// The largest LSP frame the probe will read — the same cap
/// beckett's own reader applies; a peer declaring more is
/// refused by name rather than allocated for.
const LSP_MAX_FRAME: usize = 16 * 1024 * 1024;

/// Write one LSP frame: a `Content-Length` header block, a
/// blank line, then the JSON body (LSP base protocol).
fn lsp_write_frame(w: &mut impl Write, msg: &Value) -> std::io::Result<()> {
    let body = serde_json::to_vec(msg)?;
    write!(w, "Content-Length: {}\r\n\r\n", body.len())?;
    w.write_all(&body)?;
    w.flush()
}

/// Read one LSP frame. Ok(None) at a clean EOF before the
/// first header line; a header block without Content-Length,
/// an oversized declared length, and a non-JSON body are
/// named InvalidData errors.
fn lsp_read_frame(r: &mut impl BufRead) -> std::io::Result<Option<Value>> {
    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        let n = r.read_line(&mut line)?;
        if n == 0 {
            return Ok(None);
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("Content-Length")
        {
            content_length = value.trim().parse().ok();
        }
    }
    let Some(len) = content_length else {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "LSP frame header carries no Content-Length",
        ));
    };
    if len > LSP_MAX_FRAME {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("LSP frame length {len} exceeds the {LSP_MAX_FRAME}-byte cap"),
        ));
    }
    let mut buf = vec![0u8; len];
    r.read_exact(&mut buf)?;
    serde_json::from_slice(&buf)
        .map(Some)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

/// Pump frames from a reader into a channel until EOF (the
/// channel simply closes) or a framing error (sent as one
/// final Err item). Runs on its own thread so the session
/// side can wait with deadlines.
fn lsp_spawn_reader<R: Read + Send + 'static>(read: R) -> mpsc::Receiver<Result<Value, String>> {
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        let mut reader = BufReader::new(read);
        loop {
            match lsp_read_frame(&mut reader) {
                Ok(Some(frame)) => {
                    if tx.send(Ok(frame)).is_err() {
                        return;
                    }
                }
                Ok(None) => return,
                Err(e) => {
                    let _ = tx.send(Err(e.to_string()));
                    return;
                }
            }
        }
    });
    rx
}

/// What a completed LSP handshake established about the peer.
#[derive(Debug)]
struct LspSessionOutcome {
    server_name: Option<String>,
    server_version: Option<String>,
    capabilities: Vec<String>,
    shutdown_answered: bool,
}

/// Wait for the response carrying `id`, skipping notifications
/// and other responses, until `timeout` lapses.
fn lsp_wait_response(
    rx: &mpsc::Receiver<Result<Value, String>>,
    id: i64,
    timeout: Duration,
) -> Result<Value, String> {
    let deadline = std::time::Instant::now() + timeout;
    loop {
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        if remaining.is_zero() {
            return Err(format!("no response to id {id} within {timeout:?}"));
        }
        match rx.recv_timeout(remaining) {
            Ok(Ok(frame)) => {
                if frame.get("id").and_then(Value::as_i64) == Some(id) {
                    if let Some(err) = frame.get("error") {
                        return Err(format!("peer answered id {id} with an error: {err}"));
                    }
                    return Ok(frame);
                }
            }
            Ok(Err(e)) => return Err(format!("framing error: {e}")),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                return Err(format!("no response to id {id} within {timeout:?}"));
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err("peer closed its output before answering".to_string());
            }
        }
    }
}

/// Drive one LSP session over a framed channel pair:
/// initialize (id 1) → shutdown (id 2) → exit. A shutdown the
/// peer never answers is recorded in the outcome, not fatal —
/// the initialize result is the surface proof; reaping the
/// process is the caller's business.
fn lsp_session(
    rx: &mpsc::Receiver<Result<Value, String>>,
    tx: &mut impl Write,
    initialize_timeout: Duration,
    shutdown_timeout: Duration,
) -> Result<LspSessionOutcome, String> {
    lsp_write_frame(
        tx,
        &json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "processId": null,
                "rootUri": null,
                "capabilities": {},
                "clientInfo": {"name": "gunsmith", "version": env!("CARGO_PKG_VERSION")},
            },
        }),
    )
    .map_err(|e| format!("writing initialize: {e}"))?;
    let response = lsp_wait_response(rx, 1, initialize_timeout)?;
    let result = response.get("result").cloned().unwrap_or(Value::Null);
    let server_info = result.get("serverInfo");
    let server_name = server_info
        .and_then(|si| si.get("name"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let server_version = server_info
        .and_then(|si| si.get("version"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let mut capabilities: Vec<String> = result
        .get("capabilities")
        .and_then(Value::as_object)
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default();
    capabilities.sort();
    lsp_write_frame(
        tx,
        &json!({"jsonrpc": "2.0", "id": 2, "method": "shutdown", "params": null}),
    )
    .map_err(|e| format!("writing shutdown: {e}"))?;
    let shutdown_answered = lsp_wait_response(rx, 2, shutdown_timeout).is_ok();
    let _ = lsp_write_frame(tx, &json!({"jsonrpc": "2.0", "method": "exit"}));
    Ok(LspSessionOutcome {
        server_name,
        server_version,
        capabilities,
        shutdown_answered,
    })
}

/// LSP members are spoken to as language servers, never as
/// MCP servers: their surface is the framed initialize result
/// (serverInfo + capabilities), checked against the card's
/// identity. Every wait is bounded and the child is reaped —
/// an unresponsive LSP member reads `unverifiable` with the
/// reason, never a hang. (The failure this cures: beckett,
/// whose card declares interface `lsp` over a stdio transport;
/// the MCP probe's newline-delimited initialize left it
/// waiting for a header block and card_verify could only time
/// out — 2026-12-21 stale-card sweep.)
pub(crate) fn lsp_surface_report(member: &Member) -> Value {
    let Some((command, args)) = card_invocation(member) else {
        return json!({
            "member": member.name,
            "verdict": "unverifiable",
            "reason": "LSP card carries no invocation command",
        });
    };
    let command = resolve_invocation_command(member, &command);
    // The command may be an interpreter + script ("python3 /x.py").
    let parts: Vec<&str> = command.split_whitespace().collect();
    let (program, mut argv): (&str, Vec<String>) = if parts.len() > 1 {
        (
            parts[0],
            parts[1..].iter().map(|s| (*s).to_string()).collect(),
        )
    } else {
        (parts[0], Vec::new())
    };
    argv.extend(args.iter().cloned());
    let env = card_invocation_env(member);
    let spawned = Command::new(program)
        .args(&argv)
        .envs(&env)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let mut child = match spawned {
        Ok(c) => c,
        Err(e) => {
            return json!({
                "member": member.name,
                "verdict": "unverifiable",
                "reason": format!("spawn: {e}"),
            });
        }
    };
    let mut stdin = child.stdin.take().expect("stdin was piped");
    let stdout = child.stdout.take().expect("stdout was piped");
    let rx = lsp_spawn_reader(stdout);
    let session = lsp_session(&rx, &mut stdin, CLIENT_TIMEOUT, Duration::from_secs(5));
    // Close our end so a peer waiting on input can exit, then
    // reap with a bound: kill is the last resort, only ever
    // the child this probe itself spawned.
    drop(stdin);
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    let exit_status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) => {
                if std::time::Instant::now() >= deadline {
                    let _ = child.kill();
                    let _ = child.wait();
                    break None;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(_) => break None,
        }
    };
    let card_version = member.card.value.as_ref().and_then(|c| c.version_opt());
    match session {
        Ok(outcome) => json!({
            "member": member.name,
            "verdict": "lsp-surface",
            "interface": "lsp",
            "command": command,
            "card_version": card_version,
            "live": {
                "server_name": outcome.server_name,
                "server_version": outcome.server_version,
                "capabilities": outcome.capabilities,
            },
            "identity": {
                "server_name_matches_member":
                    outcome.server_name.as_deref() == Some(member.name.as_str()),
                "server_version_matches_card":
                    outcome.server_version.as_deref() == card_version,
            },
            "probes": [
                {"step": "initialize", "result": "answered"},
                {"step": "shutdown", "result": if outcome.shutdown_answered { "answered" } else { "unanswered" }},
                {"step": "exit", "result": exit_status.map(|s| s.to_string())},
            ],
        }),
        Err(reason) => json!({
            "member": member.name,
            "verdict": "unverifiable",
            "interface": "lsp",
            "command": command,
            "card_version": card_version,
            "reason": reason,
            "probes": [
                {"step": "initialize", "result": "failed"},
            ],
        }),
    }
}

fn run_bounded(program: &str, fixed: &[&str], flag: &str, timeout: Duration) -> Value {
    let spawned = std::process::Command::new(program)
        .args(fixed)
        .arg(flag)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn();
    let mut child = match spawned {
        Ok(c) => c,
        Err(e) => return json!({"error": format!("spawn: {e}")}),
    };
    let deadline = std::time::Instant::now() + timeout;
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let stdout = child
                    .wait_with_output()
                    .map(|o| o.stdout)
                    .unwrap_or_default();
                let text = String::from_utf8_lossy(&stdout);
                let first = text.lines().next().unwrap_or("").trim().to_string();
                return json!({"exit": status.code(), "first_line": first});
            }
            Ok(None) => {
                if std::time::Instant::now() > deadline {
                    let _ = child.kill();
                    return json!({"error": "timeout"});
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(e) => return json!({"error": format!("wait: {e}")}),
        }
    }
}

/// card_regenerate — rebuild a member's card (and server.json
/// stamp) from its live surface. Writes the /opt specs copy
/// (previous card kept as a dated .bak) and stages the repo
/// copy in the member's mirror without committing. The stamp's
/// source commit is deploy-carried provenance: the optional
/// `source_commit` argument (the commit the deployed binary
/// was built from) wins and is verified against the mirror;
/// the manifest's recorded commit and the mirror's checkout
/// HEAD are fallbacks, and the result names the basis. With
/// an explicit commit, the server.json stamp base is the repo
/// copy at that commit, not the /opt copy.
pub fn card_regenerate(cfg: &Config, args: &Value) -> OpResult {
    let name = args
        .get("member")
        .and_then(Value::as_str)
        .ok_or_else(|| Failure::params("argument `member` must be a string".to_string()))?;
    let facts = fleet::discover(cfg);
    let member = find_member(&facts, name)?;
    if member.install_state != InstallState::Installed {
        return Err(Failure::domain(
            "GUN-NOT-INSTALLED",
            format!(
                "{name} is not installed (state: {})",
                member.install_state.as_str()
            ),
        ));
    }
    if member.card.interface.as_deref() == Some("cli") {
        return Err(Failure::domain(
            "GUN-CLI",
            format!(
                "{name} is a CLI member; its card is authored against its CLI binding, not regenerated from a live MCP surface"
            ),
        ));
    }
    if member.card.declared_interface.as_deref() == Some("lsp") {
        return Err(Failure::domain(
            "GUN-LSP",
            format!(
                "{name} is an LSP member; its card is authored against its language-server surface, not regenerated from a live MCP surface"
            ),
        ));
    }
    let live = fetch_live(&member)?;
    // A co-located member's repo of record is its root's repo:
    // mirror resolution falls back to the root's name.
    let mirror = fleet::find_mirror(cfg, name).or_else(|| {
        member
            .root
            .as_deref()
            .and_then(|r| fleet::find_mirror(cfg, r))
    });
    let (source_commit, source_commit_basis) = resolve_source_commit(
        args.get("source_commit").and_then(Value::as_str),
        mirror.as_deref(),
        member.manifest_commit.as_deref(),
    )?;
    let date = crate::today();
    let generator = format!("gunsmith {}", env!("CARGO_PKG_VERSION"));
    // Launch profiles: named by the caller (a member's first
    // profiled regeneration), else re-derived from the card's
    // existing declarations — the card carries its launches
    // forward, and each is re-fetched live here.
    let mut specs: Vec<(String, Vec<String>, BTreeMap<String, String>)> = Vec::new();
    if let Some(list) = args.get("profiles").and_then(Value::as_array) {
        for entry in list {
            let (Some(pname), Some(pargs)) = (
                entry.get("name").and_then(Value::as_str),
                entry.get("args").and_then(Value::as_array),
            ) else {
                continue;
            };
            let penv: BTreeMap<String, String> = entry
                .get("env")
                .and_then(Value::as_object)
                .map(|obj| {
                    obj.iter()
                        .filter_map(|(k, v)| v.as_str().map(|s| (k.clone(), s.to_string())))
                        .collect()
                })
                .unwrap_or_default();
            specs.push((
                pname.to_string(),
                pargs
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect(),
                penv,
            ));
        }
    }
    if specs.is_empty()
        && let Some(card) = &member.card.value
    {
        specs = card::declared_profiles(card)
            .into_iter()
            .map(|d| (d.name, d.args, d.env))
            .collect();
    }
    let profile_surfaces: Option<Vec<card::ProfileSurface>> = if specs.is_empty() {
        None
    } else {
        // The card's own invocation is always one of the
        // declared launches: either a spec matches the live
        // launch's (args, env) exactly, or the card's
        // declared defaultProfile names the spec the bare
        // launch serves (an env-selected default declares
        // its env on the profile, not on the top-level
        // invocation).
        let default_covers = member
            .card
            .value
            .as_ref()
            .and_then(|c| card::extension_params(c))
            .and_then(|p| p.default_profile.as_deref())
            .is_some_and(|d| specs.iter().any(|(n, _, _)| n == d));
        if !default_covers
            && !specs
                .iter()
                .any(|(_, a, e)| *a == live.invoked_args && *e == live.invoked_env)
        {
            specs.insert(
                0,
                (
                    "default".to_string(),
                    live.invoked_args.clone(),
                    live.invoked_env.clone(),
                ),
            );
        }
        let mut surfaces = Vec::new();
        for (pname, pargs, penv) in &specs {
            let surface = if *pargs == live.invoked_args && *penv == live.invoked_env {
                live.clone()
            } else {
                fetch_with_launch(&member, pargs, penv)?
            };
            surfaces.push(card::ProfileSurface {
                name: pname.clone(),
                args: pargs.clone(),
                surface,
            });
        }
        Some(surfaces)
    };
    let new_card = card::build_card(
        &member,
        &live,
        profile_surfaces.as_deref(),
        &source_commit,
        &date,
        &generator,
    );

    // Field-level account of what the regeneration changes.
    let old_declared = member
        .card
        .value
        .as_ref()
        .map(card::declared_tools)
        .unwrap_or_default();
    let new_declared = card::declared_tools(&new_card);
    let diff = json!({
        "version": {
            "from": member.card.value.as_ref().and_then(|c| c.version_opt()),
            "to": new_card.version_opt(),
        },
        "tools_added": new_declared.difference(&old_declared).collect::<Vec<_>>(),
        "tools_removed": old_declared.difference(&new_declared).collect::<Vec<_>>(),
        "tools_total": new_declared.len(),
    });

    // Write the /opt specs copy (backup first). The specs
    // dir is the member's own: <root>/specs for a root
    // member, <root>/specs/<name> for a co-located server.
    let specs_dir = member.specs_dir.clone();
    std::fs::create_dir_all(&specs_dir)
        .map_err(|e| Failure::domain("GUN-IO", format!("mkdir specs: {e}")))?;
    let card_path = specs_dir.join("agent-card.json");
    if card_path.exists() {
        let bak = specs_dir.join(format!(
            "agent-card.json.bak-{}-gunsmith",
            date.replace('-', "")
        ));
        std::fs::copy(&card_path, &bak)
            .map_err(|e| Failure::domain("GUN-IO", format!("backup card: {e}")))?;
    }
    let new_card_value = new_card.to_value();
    write_json_pretty(&card_path, &new_card_value)?;

    // server.json: re-stamp where the member ships one.
    let mut server_json_written = false;
    let mut server_json_base: Option<&str> = None;
    if let (Some(sj), Some(rn)) = (
        &member.server_json,
        card::extension_params(&new_card).and_then(|p| p.registry_name.as_deref()),
    ) {
        // The stamp base is the /opt copy — except under
        // explicit deploy provenance, where the base is the
        // repo-of-record server.json at the deployed commit:
        // the /opt copy is a stamped derivative, and text a
        // version bump authored in the repo must not be
        // overridden by the /opt copy's older text (the
        // 2026-12-24 ardor stale-note defect).
        let (base, base_label) = if source_commit_basis == "argument" {
            mirror
                .as_deref()
                .and_then(|m| mirror_server_json(m, member.root.as_deref(), name, &source_commit))
                .map(|v| (v, "mirror"))
                .unwrap_or_else(|| (sj.clone(), "opt"))
        } else {
            (sj.clone(), "opt")
        };
        server_json_base = Some(base_label);
        let stamped = card::stamp_server_json(&base, &live, rn, &source_commit, &date, &generator);
        if let Some(path) = &member.server_json_path {
            write_json_pretty(path, &stamped)?;
            server_json_written = true;
        }
        // Stage the repo copy beside the staged card: the
        // root's own at the repo root, a co-located server's
        // under its .well-known/<name>/ home.
        if let Some(m) = &mirror {
            let target = match &member.root {
                None => m.join("server.json"),
                Some(_) => m.join(".well-known").join(name).join("server.json"),
            };
            if let Some(parent) = target.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = write_json_pretty(&target, &stamped);
        }
    }

    // Stage the repo-side card (no git operations at all).
    let mut staged: Option<String> = None;
    if let Some(m) = &mirror {
        let target = match &member.root {
            None => m.join(".well-known").join("agent-card.json"),
            Some(_) => m.join(".well-known").join(name).join("agent-card.json"),
        };
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| Failure::domain("GUN-IO", format!("mkdir .well-known: {e}")))?;
        }
        write_json_pretty(&target, &new_card_value)?;
        staged = Some(target.display().to_string());
    }

    Ok(json!({
        "member": name,
        "regenerated": true,
        "source_commit": source_commit,
        "source_commit_basis": source_commit_basis,
        "server_json_base": server_json_base,
        "date": date,
        "wrote": card_path.display().to_string(),
        "server_json_restamped": server_json_written,
        "staged_repo_card": staged,
        "diff": diff,
        "card": new_card_value,
    }))
}

fn git_rev_parse(mirror: &Path, args: &[&str]) -> Option<String> {
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(mirror)
        .arg("rev-parse")
        .args(args)
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if sha.is_empty() { None } else { Some(sha) }
}

fn mirror_source_commit(mirror: Option<&Path>) -> Option<String> {
    let mirror = mirror?;
    git_rev_parse(mirror, &["--short", "HEAD"])
}

/// Resolve the source-commit stamp for a regeneration. The
/// deployed source is a fact only the deploy carries, so an
/// explicit `arg` (the commit the deployed binary was built
/// from, supplied by the build/deploy seat) wins; it is
/// verified against the mirror's object store when a mirror
/// exists and stamped in the mirror's short form, and an arg
/// that resolves to no commit there is refused outright — a
/// stamp must never name an unverifiable commit. Without an
/// arg the basis degrades to the fleet manifest's recorded
/// commit, then the mirror's checkout HEAD (a last resort: a
/// mirror sits on whatever branch a lane last left it, which
/// need not be the deployed source — the 2026-12-24 ardor
/// stamp defect), then "unknown". The result names its basis.
fn resolve_source_commit(
    arg: Option<&str>,
    mirror: Option<&Path>,
    manifest_commit: Option<&str>,
) -> Result<(String, &'static str), Failure> {
    if let Some(raw) = arg.map(str::trim).filter(|s| !s.is_empty()) {
        if let Some(m) = mirror {
            let rev = format!("{raw}^{{commit}}");
            let full = git_rev_parse(m, &[&rev]).ok_or_else(|| {
                Failure::domain(
                    "GUN-PROVENANCE",
                    format!(
                        "source_commit {raw} does not resolve to a commit in the mirror {}",
                        m.display()
                    ),
                )
            })?;
            let short = git_rev_parse(m, &["--short", &full]).unwrap_or(full);
            return Ok((short, "argument"));
        }
        return Ok((raw.to_string(), "argument"));
    }
    if let Some(mc) = manifest_commit.map(str::trim).filter(|s| !s.is_empty()) {
        return Ok((mc.to_string(), "manifest"));
    }
    if let Some(head) = mirror_source_commit(mirror) {
        return Ok((head, "mirror-head"));
    }
    Ok(("unknown".to_string(), "none"))
}

/// A member's server.json as the repo of record carries it at
/// `rev`: root members ship it at the repo root, a co-located
/// server's lives under .well-known/<name>/.
fn mirror_server_json(mirror: &Path, root: Option<&str>, name: &str, rev: &str) -> Option<Value> {
    let rel = match root {
        None => "server.json".to_string(),
        Some(_) => format!(".well-known/{name}/server.json"),
    };
    let out = std::process::Command::new("git")
        .arg("-C")
        .arg(mirror)
        .args(["show", &format!("{rev}:{rel}")])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    serde_json::from_slice(&out.stdout).ok()
}

fn write_json_pretty(path: &Path, value: &Value) -> Result<(), Failure> {
    let text = serde_json::to_string_pretty(value)
        .map_err(|e| Failure::domain("GUN-IO", format!("serialize: {e}")))?;
    std::fs::write(path, format!("{text}\n"))
        .map_err(|e| Failure::domain("GUN-IO", format!("write {}: {e}", path.display())))
}

/// skill_census — every skill in scope with format facts.
/// Index-first (S4, CCR package): `skills` carries one summary
/// line per skill (name, home, format verdict, issue count);
/// the full per-skill detail rides under `detail`, and one
/// skill's whole record is a `skill_verify` call away.
pub fn skill_census(cfg: &Config) -> OpResult {
    let all = skills::census(cfg);
    let mut malformed = 0usize;
    let mut summaries: Vec<Value> = Vec::new();
    let mut detail: Vec<Value> = Vec::new();
    for s in &all {
        if !s.frontmatter_ok {
            malformed += 1;
        }
        summaries.push(json!({
            "name": s.name,
            "home": s.home,
            "format_ok": s.frontmatter_ok,
            "issue_count": s.issues.len(),
        }));
        detail.push(json!({
            "name": s.name,
            "home": s.home,
            "path": s.path.display().to_string(),
            "format_ok": s.frontmatter_ok,
            "issues": s.issues,
        }));
    }
    Ok(json!({
        "skill_count": all.len(),
        "malformed_count": malformed,
        "skills": summaries,
        "detail": detail,
    }))
}

/// skill_verify — one skill, by name or path.
pub fn skill_verify(cfg: &Config, args: &Value) -> OpResult {
    let needle = args
        .get("skill")
        .and_then(Value::as_str)
        .ok_or_else(|| Failure::params("argument `skill` must be a string".to_string()))?;
    let all = skills::census(cfg);
    let facts = all
        .iter()
        .find(|s| s.name == needle || s.path.display().to_string() == needle)
        .ok_or_else(|| {
            Failure::domain(
                "GUN-NO-SUCH-SKILL",
                format!("no skill named {needle} in scope"),
            )
        })?;
    let mut out = skills::verify(cfg, facts);
    let dir = facts.path.parent().map(|p| p.to_path_buf());
    out["evals"] = dir
        .as_ref()
        .map(|d| crate::evals::check_evals(d, &facts.name))
        .unwrap_or(Value::Null);
    let (card, card_truncated) =
        crate::skillcard::build_card(facts, "gunsmith-skill-verify", &crate::today(), None);
    out["card"] = card;
    out["card_files_truncated"] = json!(card_truncated);
    Ok(out)
}

/// adapt_verify — one skill against the ADAPT-CHECK spec
/// (adapt-check/2): the artefact-facing checks (AC-01…
/// AC-10) whose verdicts also ride `census_export`. The
/// record of record for the licence checks is an explicit
/// input — `record` (a file path) and `source_key` (the key
/// naming the record's section for this artefact's source),
/// given together or not at all; it is lane-carried input,
/// never read from the census roots (PLACEMENT.md). Without
/// it, AC-03 SKIPs by name and AC-05 falls back to the
/// licence the artefact states.
pub fn adapt_verify(cfg: &Config, args: &Value) -> OpResult {
    let needle = args
        .get("skill")
        .and_then(Value::as_str)
        .ok_or_else(|| Failure::params("argument `skill` must be a string".to_string()))?;
    let record = match (
        args.get("record").and_then(Value::as_str),
        args.get("source_key").and_then(Value::as_str),
    ) {
        (None, None) => None,
        (Some(path), Some(key)) => Some(crate::adapt::load_record(Path::new(path), key)?),
        _ => {
            return Err(Failure::params(
                "arguments `record` and `source_key` must be given together".to_string(),
            ));
        }
    };
    let providers = match args.get("providers") {
        None => Vec::new(),
        Some(Value::Array(list)) => {
            let mut out = Vec::new();
            for entry in list {
                let provider = entry
                    .get("provider")
                    .and_then(Value::as_str)
                    .ok_or_else(|| {
                        Failure::params(
                            "each `providers` entry must carry a `provider` string".to_string(),
                        )
                    })?;
                let tools = entry
                    .get("tools")
                    .and_then(Value::as_array)
                    .map(|ts| {
                        ts.iter()
                            .filter_map(|t| t.as_str().map(str::to_string))
                            .collect::<Vec<String>>()
                    })
                    .unwrap_or_default();
                out.push(crate::adapt::ProviderList {
                    provider: provider.to_string(),
                    profile: entry
                        .get("profile")
                        .and_then(Value::as_str)
                        .map(str::to_string),
                    tools,
                });
            }
            out
        }
        Some(_) => {
            return Err(Failure::params(
                "argument `providers` must be an array of {provider, profile?, tools}".to_string(),
            ));
        }
    };
    let all = skills::census(cfg);
    let facts = all
        .iter()
        .find(|s| s.name == needle || s.path.display().to_string() == needle)
        .ok_or_else(|| {
            Failure::domain(
                "GUN-NO-SUCH-SKILL",
                format!("no skill named {needle} in scope"),
            )
        })?;
    Ok(crate::adapt::verify_skill_ctx(
        cfg,
        facts,
        record.as_ref(),
        &providers,
    ))
}

/// The base-tier agent-home check (.agents cutover, Phase 3).
///
/// The standard home is `.agents/` carrying its memory tree
/// (`.agents/memory/`). A mirror passes when it carries that
/// standard shape, or when it carries BOTH `.agents/` and `.ai/`
/// (dual presence is transitional: the sweep merges the trees,
/// so it is not a defect). A mirror carrying ONLY `.ai/` is not
/// "missing" — it is legacy-pending-sweep, a distinct finding
/// kind. A mirror whose `.agents/` exists but lacks the memory
/// tree (and carries no `.ai/`) does NOT pass as standard: it
/// reports the missing memory tree. A mirror carrying neither
/// keeps the missing finding, reworded to name `.agents/`.
pub fn agents_tier_entry(member: &str, mirror: &Path) -> Option<Value> {
    let agents = mirror.join(".agents");
    let ai = mirror.join(".ai");
    let standard = agents.join("memory").is_dir() || (agents.is_dir() && ai.is_dir());
    if standard {
        return None;
    }
    if ai.is_dir() {
        return Some(json!({
            "kind": "repo-tier-legacy",
            "member": member,
            "detail": "base tier: .ai/ present without a standard .agents/ home - legacy-pending-sweep",
        }));
    }
    if agents.is_dir() {
        return Some(json!({
            "kind": "repo-tier",
            "member": member,
            "detail": "base tier: .agents/memory missing in mirror",
        }));
    }
    Some(json!({
        "kind": "repo-tier",
        "member": member,
        "detail": "base tier: .agents/ missing in mirror",
    }))
}

/// drift_report — every disagreement as one list. File-level
/// by default; `live: true` folds in a card_verify per
/// installed MCP member.
pub fn drift_report(cfg: &Config, args: &Value) -> OpResult {
    let live = args.get("live").and_then(Value::as_bool).unwrap_or(false);
    let facts = fleet::discover(cfg);
    let mut entries: Vec<Value> = Vec::new();
    for m in &facts.members {
        // Card file-level disagreements.
        if m.card.state == "disagreeing"
            || m.card.state == "malformed"
            || m.card.state == "missing" && m.install_state == InstallState::Installed
        {
            entries.push(json!({
                "kind": "card",
                "member": m.name,
                "detail": format!("card {}: {}", m.card.state, m.card.reasons.join("; ")),
            }));
        }
        if m.card.state == "stale-suspect" {
            entries.push(json!({
                "kind": "card-stale",
                "member": m.name,
                "detail": m.card.reasons.join("; "),
            }));
        }
        // Repo-standard tier gaps in the member's mirror.
        if let Some(mirror) = fleet::find_mirror(cfg, &m.name) {
            if !mirror.join("AGENTS.md").exists() {
                entries.push(json!({
                    "kind": "repo-tier",
                    "member": m.name,
                    "detail": "base tier: AGENTS.md missing in mirror",
                }));
            }
            if let Some(entry) = agents_tier_entry(&m.name, &mirror) {
                entries.push(entry);
            }
            let is_mcp = m.card.interface.as_deref() == Some("mcp") || m.server_json.is_some();
            if is_mcp {
                if !mirror.join("server.json").exists() {
                    entries.push(json!({
                        "kind": "repo-tier",
                        "member": m.name,
                        "detail": "MCP tier: server.json missing at repo root",
                    }));
                }
                if !mirror.join(".well-known").join("agent-card.json").exists() {
                    entries.push(json!({
                        "kind": "repo-tier",
                        "member": m.name,
                        "detail": "MCP tier: .well-known/agent-card.json missing in mirror",
                    }));
                }
            }
        }
        // Live verification fold-in.
        if live
            && m.install_state == InstallState::Installed
            && m.card.interface.as_deref() == Some("mcp")
        {
            match card_verify(cfg, &json!({"member": m.name})) {
                Ok(report) => {
                    if report.get("verdict").and_then(Value::as_str) == Some("disagree") {
                        entries.push(json!({
                            "kind": "card-live",
                            "member": m.name,
                            "detail": "live tools/list disagrees with the committed card",
                            "report": report,
                        }));
                    }
                }
                Err(e) => {
                    entries.push(json!({
                        "kind": "card-live",
                        "member": m.name,
                        "detail": format!("live verify failed: {} ({})", e.message, e.code),
                    }));
                }
            }
        }
    }
    // Skill drift: malformed skills + skills with unresolved
    // tool-like references.
    let all_skills = skills::census(cfg);
    for s in &all_skills {
        if !s.frontmatter_ok {
            entries.push(json!({
                "kind": "skill",
                "member": s.home,
                "detail": format!("{}: {}", s.name, s.issues.join("; ")),
            }));
        }
    }
    let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
    for e in &entries {
        *by_kind
            .entry(
                e.get("kind")
                    .and_then(Value::as_str)
                    .unwrap_or("?")
                    .to_string(),
            )
            .or_default() += 1;
    }
    Ok(json!({
        "live": live,
        "entry_count": entries.len(),
        "by_kind": by_kind,
        "entries": entries,
    }))
}

// ---------- T3 manifest view (DESIGN.md §3) ----------

fn member_arg(args: &Value) -> Result<String, Failure> {
    args.get("member")
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| Failure::params("argument `member` must be a string".to_string()))
}

/// fleet_member — one member's full census detail on demand:
/// exactly the per-member object `fleet_census` carried inline
/// before the S4 index-first shape, fetched for one member.
pub fn fleet_member(cfg: &Config, args: &Value) -> OpResult {
    let name = member_arg(args)?;
    let facts = fleet::discover(cfg);
    let member = find_member(&facts, &name)?;
    Ok(json!({
        "member": member_json(&member),
    }))
}

/// surface_index — the T3 name index + token-budget report
/// over one member's LIVE tool surface (DESIGN.md §3 outputs
/// 1 + 4). The full schema persists on the member and is
/// fetched whole via `surface_fetch`; this view is the
/// resident artefact, measured with the counter of record.
pub fn surface_index(cfg: &Config, args: &Value) -> OpResult {
    let name = member_arg(args)?;
    let facts = fleet::discover(cfg);
    let member = find_member(&facts, &name)?;
    if member.card.interface.as_deref() == Some("cli") {
        return Err(Failure::domain(
            "GUN-CLI",
            format!("{name} is a CLI member; it serves no MCP tool surface to index"),
        ));
    }
    if member.card.declared_interface.as_deref() == Some("lsp") {
        return Err(Failure::domain(
            "GUN-LSP",
            format!("{name} is an LSP member; it serves no MCP tool surface to index"),
        ));
    }
    let live = fetch_live(&member)?;
    let mut view = crate::view::member_view(&live);
    view["member"] = json!(name);
    Ok(view)
}

/// surface_fetch — one named tool's schema from a member's
/// live surface, returned whole exactly as the live surface
/// carries it (DESIGN.md §3 output 2), plus its display
/// rendering (output 3, display-only — validation always runs
/// against `full`). A tool the member does not serve is a
/// typed refusal naming what IS served.
pub fn surface_fetch(cfg: &Config, args: &Value) -> OpResult {
    let name = member_arg(args)?;
    let tool_name = args
        .get("tool")
        .and_then(Value::as_str)
        .ok_or_else(|| Failure::params("argument `tool` must be a string".to_string()))?;
    let facts = fleet::discover(cfg);
    let member = find_member(&facts, &name)?;
    if member.card.interface.as_deref() == Some("cli") {
        return Err(Failure::domain(
            "GUN-CLI",
            format!("{name} is a CLI member; it serves no MCP tool surface to fetch from"),
        ));
    }
    if member.card.declared_interface.as_deref() == Some("lsp") {
        return Err(Failure::domain(
            "GUN-LSP",
            format!("{name} is an LSP member; it serves no MCP tool surface to fetch from"),
        ));
    }
    let live = fetch_live(&member)?;
    let tool = live
        .tools
        .iter()
        .find(|t| t.name == tool_name)
        .ok_or_else(|| {
            Failure::domain(
                "GUN-NO-SUCH-TOOL",
                format!(
                    "{} serves no tool named {tool_name} (serves: {})",
                    name,
                    live.tools
                        .iter()
                        .map(|t| t.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            )
        })?;
    Ok(json!({
        "member": name,
        "tool": tool.name,
        "full": tool.raw,
        "display": crate::view::display_schema(&tool.raw),
        "full_tokens": crate::view::est_tokens(&tool.raw),
        "display_tokens": crate::view::est_tokens(&crate::view::display_schema(&tool.raw)),
        "counter": crate::view::TOKEN_COUNTER,
    }))
}

/// catalogue_status — the template catalogue's read side:
/// entries with pinned refs, the update queue with its
/// gate-handoff requirements, the enrolment ledger, the
/// writer-lock state (see [`crate::catalogue`]).
pub fn catalogue_status(cfg: &Config) -> OpResult {
    crate::catalogue::status(cfg)
}

/// catalogue_queue — queue a supersession for a wannier
/// catalogue entry (evaluate → queue; lanes land it).
pub fn catalogue_queue(cfg: &Config, args: &Value) -> OpResult {
    crate::catalogue::queue(cfg, args)
}

/// catalogue_enrol — land a queued supersession once every
/// required CELL-SHAPE §7 gate carries lane evidence.
pub fn catalogue_enrol(cfg: &Config, args: &Value) -> OpResult {
    crate::catalogue::enrol(cfg, args)
}

/// The card-generation workflow (the cardgen core): one
/// action dispatch behind the `card_workflow` tool, the CLI's
/// `cardgen` actions, and the card-studio App.
pub fn card_workflow(cfg: &Config, args: &Value) -> OpResult {
    crate::cardgen::workflow(cfg, args).map_err(|message| Failure {
        code: "GUN-CARDGEN",
        message,
        is_params: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fleet::CardFacts;

    fn member_with_bin(tag: &str, installed: bool, bin: Option<&str>) -> (Member, PathBuf) {
        let root =
            std::env::temp_dir().join(format!("gunsmith-resolve-{tag}-{}", std::process::id()));
        let opt_dir = root.join("opt").join("bloch");
        if installed {
            let bin_dir = opt_dir.join("bin");
            std::fs::create_dir_all(&bin_dir).unwrap();
            if let Some(b) = bin {
                std::fs::write(bin_dir.join(b), b"").unwrap();
            }
        }
        let member = Member {
            name: "bloch".to_string(),
            roster_source: "manifest".to_string(),
            manifest_commit: None,
            manifest_note: None,
            opt_dir: opt_dir.clone(),
            install_state: if installed {
                InstallState::Installed
            } else {
                InstallState::NoDir
            },
            bins: Vec::new(),
            card: CardFacts {
                path: None,
                state: "present".to_string(),
                reasons: Vec::new(),
                value: None,
                interface: Some("stdio".to_string()),
                declared_interface: None,
            },
            server_json: None,
            server_json_path: None,
            root: None,
            colocated: Vec::new(),
            specs_dir: opt_dir.join("specs"),
        };
        (member, root)
    }

    #[test]
    fn opt_binary_wins_over_stale_absolute_path() {
        let (m, root) = member_with_bin("stale", true, Some("bloch"));
        let got = resolve_invocation_command(&m, "/home/phaedrus/.cargo/bin/bloch");
        assert_eq!(got, m.opt_dir.join("bin").join("bloch").to_string_lossy());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn opt_binary_wins_over_bare_name() {
        let (m, root) = member_with_bin("bare", true, Some("bloch"));
        let got = resolve_invocation_command(&m, "bloch");
        assert_eq!(got, m.opt_dir.join("bin").join("bloch").to_string_lossy());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn card_path_kept_when_no_matching_opt_bin() {
        let (m, root) = member_with_bin("nomatch", true, Some("other"));
        let got = resolve_invocation_command(&m, "/somewhere/else/bloch");
        assert_eq!(got, "/somewhere/else/bloch");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn card_path_kept_when_not_installed() {
        let (m, root) = member_with_bin("nodir", false, None);
        let got = resolve_invocation_command(&m, "/somewhere/else/bloch");
        assert_eq!(got, "/somewhere/else/bloch");
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn multiword_command_passes_through() {
        let (m, root) = member_with_bin("multi", true, Some("python3"));
        let cmd = "python3 /opt/model-gate/bin/model_gate.py";
        assert_eq!(resolve_invocation_command(&m, cmd), cmd);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn expand_home_cases() {
        let home = Path::new("/home/phaedrus");
        assert_eq!(expand_home("~/bin/x", Some(home)), "/home/phaedrus/bin/x");
        assert_eq!(expand_home("~", Some(home)), "/home/phaedrus");
        assert_eq!(expand_home("/abs/x", Some(home)), "/abs/x");
        assert_eq!(expand_home("bare", Some(home)), "bare");
        assert_eq!(expand_home("~/x", None), "~/x");
    }

    #[test]
    fn source_commit_arg_wins_over_manifest() {
        let (sha, basis) = resolve_source_commit(Some(" d2b765f "), None, Some("5a9ce79")).unwrap();
        assert_eq!(sha, "d2b765f");
        assert_eq!(basis, "argument");
    }

    #[test]
    fn source_commit_manifest_fallback() {
        let (sha, basis) = resolve_source_commit(None, None, Some("5a9ce79")).unwrap();
        assert_eq!(sha, "5a9ce79");
        assert_eq!(basis, "manifest");
    }

    #[test]
    fn source_commit_blank_arg_is_no_arg() {
        let (sha, basis) = resolve_source_commit(Some("  "), None, None).unwrap();
        assert_eq!(sha, "unknown");
        assert_eq!(basis, "none");
    }

    #[test]
    fn source_commit_arg_verified_against_mirror() {
        // A throwaway git repo stands in for a member mirror:
        // a full sha resolves and stamps short; a bogus sha is
        // refused; the repo server.json reads back at the rev.
        let dir = std::env::temp_dir().join(format!("gunsmith-prov-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let run = |args: &[&str]| {
            std::process::Command::new("git")
                .arg("-C")
                .arg(&dir)
                .args([
                    "-c",
                    "commit.gpgsign=false",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "user.name=t",
                ])
                .args(args)
                .output()
                .unwrap()
        };
        assert!(run(&["init", "-q"]).status.success());
        std::fs::write(dir.join("server.json"), "{}\n").unwrap();
        assert!(run(&["add", "."]).status.success());
        assert!(run(&["commit", "-qm", "one"]).status.success());
        let full = git_rev_parse(&dir, &["HEAD"]).unwrap();
        let (sha, basis) = resolve_source_commit(Some(&full), Some(&dir), None).unwrap();
        assert_eq!(basis, "argument");
        assert_eq!(sha.len(), 7);
        assert!(full.starts_with(&sha));
        assert!(resolve_source_commit(Some("0000000"), Some(&dir), None).is_err());
        let sj = mirror_server_json(&dir, None, "ardor", &full).unwrap();
        assert_eq!(sj, json!({}));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// artifact_register — file one typed artefact card in
/// the V1 registry (artifact-registry/1): class, lane
/// label, content manifest over the artefact root, and
/// the class's required gates. Unknown classes and
/// unlabelled cards register as QUARANTINED; the other
/// lane's label is refused (GUN-REG-LANE).
pub fn artifact_register(cfg: &Config, args: &Value) -> OpResult {
    crate::registry::register(&cfg.data_dir, args)
}

/// artifact_card_verify — recompute one registered card
/// against the artefact's current bytes.
pub fn artifact_card_verify(cfg: &Config, args: &Value) -> OpResult {
    crate::registry::card_verify(&cfg.data_dir, args)
}

/// artifact_gate_status — one card's required gates and
/// their live receipt states; with `submit`, record a
/// receipt first (its evidence record must verify under
/// record-seal/1 and bind the artefact at the attested
/// manifest digest). The receipt is the value of the
/// `submit` key, one object with fields: "gate" (string,
/// one of the class's required gates), "result" (string,
/// "pass" to count), "manifest_digest" and
/// "toolchain_digest" (strings, both from the register
/// response — for a record inside the artefact root the
/// record carries the response's
/// "binding_manifest_digest"), "record_path" (string).
/// The full envelope, with a minimal example, is stated
/// by registry::receipt_envelope_help and carried by
/// every submit error.
pub fn artifact_gate_status(cfg: &Config, args: &Value) -> OpResult {
    crate::registry::gate_status(&cfg.data_dir, args)
}

/// artifact_reconcile — discovery against the registry:
/// unregistered child output and missing roots, either of
/// which blocks acceptance.
pub fn artifact_reconcile(cfg: &Config, args: &Value) -> OpResult {
    crate::registry::reconcile(&cfg.data_dir, args)
}

/// task_contract_check — validate one task contract
/// (task-contract/1) against the V1 registry: declared
/// inputs registered at their declared digests, outputs
/// in closed-world classes, gate coverage, producer and
/// resource bounds declared. A passing contract is
/// stored under its task id; a failing one is stored
/// nowhere.
pub fn task_contract_check(cfg: &Config, args: &Value) -> OpResult {
    crate::taskgate::contract_check(&cfg.data_dir, args)
}

/// task_run_check — join the finished state to the
/// stored contract for a task id: every output
/// registered with the contract's class, root and
/// producer, inside its resource bounds, no
/// unregistered emitted child beside it (a sibling
/// that appeared after the contract was stored and is
/// claimed by no card in either registry), and
/// ADMITTED under the V1 receipt machinery. Verdict:
/// accepted | partial | blocked — never a bare "done".
pub fn task_run_check(cfg: &Config, args: &Value) -> OpResult {
    crate::taskgate::run_check(&cfg.data_dir, args)
}

/// extension_conformance_check — V5: probe one target
/// (a fleet member by card invocation, or an explicit
/// command) against the extension-conformance/1 receipt:
/// surface checks plus the advertised extensions'
/// lifecycles. Unknown advertised extensions block
/// conformance. The check owns the processes it spawns;
/// receipts are reported, never registered.
pub fn extension_conformance_check(cfg: &Config, args: &Value) -> OpResult {
    crate::extconf::check(cfg, args)
}

/// The declared `paths` block of a member's card (xdg-standard/1,
/// STANDARD.md §6): looked for on the agent card first, then on the
/// server.json of record. Absent reads as `undeclared` — UNKNOWN,
/// never a failure.
fn declared_paths(member: &Member) -> Option<Value> {
    let card_doc = member.card.value.as_ref().map(|c| c.to_value());
    for doc in [card_doc.as_ref(), member.server_json.as_ref()] {
        if let Some(v) = doc.and_then(|d| d.get("paths")) {
            return Some(v.clone());
        }
    }
    None
}

/// Pure verdict logic for xdg_conformance_check (receipt
/// xdg-conformance/1): CWD writes are QUARANTINED-class (live
/// scatter, STANDARD.md §5); writes outside the declared XDG homes
/// are drift; no block is undeclared; otherwise conformant.
pub(crate) fn xdg_verdict(
    declared: Option<&Value>,
    trap_writes: &[String],
    outside_writes: &[String],
) -> &'static str {
    if !trap_writes.is_empty() {
        return "quarantined";
    }
    if declared.is_none() {
        return "undeclared";
    }
    if !outside_writes.is_empty() {
        return "drifted";
    }
    "conformant"
}

/// Run the §5 sandbox probe against one member's installed binary
/// and compare its writes against its card's `paths` block.
/// Receipt spec: xdg-conformance/1.
pub fn xdg_conformance_check(cfg: &Config, args: &Value) -> OpResult {
    let name = args
        .get("member")
        .and_then(Value::as_str)
        .ok_or_else(|| Failure::params("argument `member` must be a string".to_string()))?;
    let facts = fleet::discover(cfg);
    let member = find_member(&facts, name)?;
    let declared = declared_paths(&member);
    let Some((command, inv_args)) = card_invocation(&member) else {
        return Ok(json!({
            "spec": "xdg-conformance/1",
            "member": name,
            "verdict": "undeclared",
            "reason": "card carries no invocation; nothing to probe",
            "declared": declared,
        }));
    };
    let command = resolve_invocation_command(&member, &command);
    // Sandbox: fresh HOME, all five XDG bases in a scratch tree,
    // CWD = a trap directory that must remain empty (§5 step 1).
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let root = std::env::temp_dir().join(format!("gunsmith-xdg-{name}-{stamp}"));
    let home = root.join("home");
    let trap = root.join("trap");
    let mut bases: Vec<(String, PathBuf)> = Vec::new();
    for (var, sub) in [
        ("XDG_CONFIG_HOME", "config"),
        ("XDG_DATA_HOME", "data"),
        ("XDG_STATE_HOME", "state"),
        ("XDG_CACHE_HOME", "cache"),
        ("XDG_RUNTIME_DIR", "runtime"),
    ] {
        let d = root.join("xdg").join(sub);
        bases.push((var.to_string(), d));
    }
    let mut all_dirs = vec![home.clone(), trap.clone()];
    all_dirs.extend(bases.iter().map(|(_, d)| d.clone()));
    for d in &all_dirs {
        std::fs::create_dir_all(d)
            .map_err(|e| Failure::domain("GUN-XDG-PROBE", format!("sandbox setup: {e}")))?;
    }
    // Launch through the member's real invocation, era-probe it,
    // and enumerate every write (§5 steps 2 + 4; user mode only —
    // system mode needs the member's systemd directory env, which
    // the probe reports as not-run rather than faking).
    let mut cmd = std::process::Command::new(&command);
    cmd.args(&inv_args)
        .current_dir(&trap)
        .env("HOME", &home)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    for (var, d) in &bases {
        cmd.env(var, d);
    }
    let tool_count;
    match cmd.spawn() {
        Ok(mut child) => {
            use std::io::{BufRead, BufReader, Write};
            let meta = json!({
                "io.modelcontextprotocol/protocolVersion": "2026-07-28",
                "io.modelcontextprotocol/clientCapabilities": {}
            });
            let mut n_tools: Option<usize> = None;
            if let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) {
                let _ = writeln!(
                    stdin,
                    "{}",
                    json!({"jsonrpc":"2.0","id":1,"method":"server/discover","params":{"_meta":meta}})
                );
                let _ = writeln!(
                    stdin,
                    "{}",
                    json!({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{"_meta":meta}})
                );
                let _ = stdin.flush();
                let mut reader = BufReader::new(stdout);
                let deadline = std::time::Instant::now() + Duration::from_secs(10);
                let mut line = String::new();
                while std::time::Instant::now() < deadline {
                    line.clear();
                    match reader.read_line(&mut line) {
                        Ok(0) => break,
                        Ok(_) => {
                            if let Ok(msg) = serde_json::from_str::<Value>(&line)
                                && msg.get("id") == Some(&json!(2))
                                && let Some(tools) =
                                    msg.pointer("/result/tools").and_then(Value::as_array)
                            {
                                n_tools = Some(tools.len());
                                break;
                            }
                        }
                        Err(_) => break,
                    }
                }
            }
            let _ = child.kill();
            let _ = child.wait();
            tool_count = n_tools;
        }
        Err(e) => {
            let _ = std::fs::remove_dir_all(&root);
            return Ok(json!({
                "spec": "xdg-conformance/1",
                "member": name,
                "verdict": "undeclared",
                "reason": format!("probe launch failed: {e}"),
                "declared": declared,
            }));
        }
    }
    let mut writes: Vec<String> = Vec::new();
    fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
        if let Ok(rd) = std::fs::read_dir(dir) {
            for e in rd.flatten() {
                let p = e.path();
                if p.is_dir() {
                    walk(base, &p, out);
                } else if let Ok(rel) = p.strip_prefix(base) {
                    out.push(rel.to_string_lossy().into_owned());
                }
            }
        }
    }
    walk(&root, &root, &mut writes);
    writes.sort();
    let trap_writes: Vec<String> = writes
        .iter()
        .filter(|w| w.starts_with("trap/"))
        .cloned()
        .collect();
    let outside_writes: Vec<String> = writes
        .iter()
        .filter(|w| !w.starts_with("xdg/") && !w.starts_with("trap/"))
        .cloned()
        .collect();
    let verdict = xdg_verdict(declared.as_ref(), &trap_writes, &outside_writes);
    let receipt = json!({
        "spec": "xdg-conformance/1",
        "member": name,
        "verdict": verdict,
        "declared": declared,
        "tool_count": tool_count,
        "writes": writes,
        "trap_writes": trap_writes,
        "outside_declared_homes": outside_writes,
        "modes_run": ["user"],
        "modes_not_run": [{"mode": "system", "reason": "requires the member's systemd directory env declarations"}],
    });
    let _ = std::fs::remove_dir_all(&root);
    Ok(receipt)
}

#[cfg(test)]
mod xdg_conformance_tests {
    use super::*;

    #[test]
    fn cwd_write_is_quarantined_even_when_declared() {
        let declared = json!({"spec": "xdg-resolve/1"});
        assert_eq!(
            xdg_verdict(Some(&declared), &["trap/x".to_string()], &[]),
            "quarantined"
        );
    }

    #[test]
    fn missing_block_is_undeclared_not_failure() {
        assert_eq!(xdg_verdict(None, &[], &[]), "undeclared");
    }

    #[test]
    fn write_outside_declared_homes_is_drift() {
        let declared = json!({"spec": "xdg-resolve/1"});
        assert_eq!(
            xdg_verdict(Some(&declared), &[], &["home/scatter".to_string()]),
            "drifted"
        );
    }

    #[test]
    fn clean_probe_with_block_is_conformant() {
        let declared = json!({"spec": "xdg-resolve/1"});
        assert_eq!(xdg_verdict(Some(&declared), &[], &[]), "conformant");
    }

    // ---- LSP surface (beckett cure, 2026-12-21) ----

    #[test]
    fn lsp_frame_round_trip() {
        let mut buf: Vec<u8> = Vec::new();
        let a = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize"});
        let b = json!({"jsonrpc": "2.0", "method": "exit"});
        lsp_write_frame(&mut buf, &a).unwrap();
        lsp_write_frame(&mut buf, &b).unwrap();
        let mut reader = BufReader::new(std::io::Cursor::new(buf));
        assert_eq!(lsp_read_frame(&mut reader).unwrap(), Some(a));
        assert_eq!(lsp_read_frame(&mut reader).unwrap(), Some(b));
        assert_eq!(lsp_read_frame(&mut reader).unwrap(), None);
    }

    #[test]
    fn lsp_frame_tolerates_extra_headers() {
        let body = "{\"jsonrpc\":\"2.0\",\"id\":7,\"result\":null}";
        let raw = format!(
            "Content-Type: application/vscode-jsonrpc; charset=utf-8\r\nContent-Length: {}\r\n\r\n{}",
            body.len(),
            body
        );
        let mut reader = BufReader::new(std::io::Cursor::new(raw.into_bytes()));
        let frame = lsp_read_frame(&mut reader).unwrap().unwrap();
        assert_eq!(frame["id"], json!(7));
    }

    #[test]
    fn lsp_frame_without_content_length_is_named() {
        let raw = b"Content-Type: text/plain\r\n\r\n{}".to_vec();
        let mut reader = BufReader::new(std::io::Cursor::new(raw));
        let err = lsp_read_frame(&mut reader).unwrap_err();
        assert!(err.to_string().contains("no Content-Length"), "{err}");
    }

    #[test]
    fn lsp_frame_oversized_length_refused_before_body() {
        let raw = format!("Content-Length: {}\r\n\r\n", LSP_MAX_FRAME + 1).into_bytes();
        let mut reader = BufReader::new(std::io::Cursor::new(raw));
        let err = lsp_read_frame(&mut reader).unwrap_err();
        assert!(err.to_string().contains("exceeds"), "{err}");
    }

    /// A scripted fake language server on one end of a unix
    /// stream pair: answers initialize with a fixed serverInfo
    /// (plus one notification the session must skip), answers
    /// shutdown, consumes exit, then ends.
    fn fake_lsp_server(stream: std::os::unix::net::UnixStream) {
        let mut reader = BufReader::new(stream.try_clone().unwrap());
        let mut writer = stream;
        let init = lsp_read_frame(&mut reader).unwrap().unwrap();
        assert_eq!(init["method"], json!("initialize"));
        lsp_write_frame(
            &mut writer,
            &json!({
                "jsonrpc": "2.0",
                "id": 1,
                "result": {
                    "capabilities": {"hoverProvider": true, "textDocumentSync": 1},
                    "serverInfo": {"name": "fake-ls", "version": "1.2.3"},
                },
            }),
        )
        .unwrap();
        lsp_write_frame(
            &mut writer,
            &json!({"jsonrpc": "2.0", "method": "window/logMessage",
                    "params": {"type": 3, "message": "ready"}}),
        )
        .unwrap();
        let shutdown = lsp_read_frame(&mut reader).unwrap().unwrap();
        assert_eq!(shutdown["method"], json!("shutdown"));
        lsp_write_frame(
            &mut writer,
            &json!({"jsonrpc": "2.0", "id": 2, "result": null}),
        )
        .unwrap();
        let exit = lsp_read_frame(&mut reader).unwrap().unwrap();
        assert_eq!(exit["method"], json!("exit"));
    }

    #[test]
    fn lsp_session_handshake_reads_server_info() {
        let (client, server) = std::os::unix::net::UnixStream::pair().unwrap();
        let server_thread = std::thread::spawn(move || fake_lsp_server(server));
        let rx = lsp_spawn_reader(client.try_clone().unwrap());
        let mut tx = client;
        let outcome =
            lsp_session(&rx, &mut tx, Duration::from_secs(5), Duration::from_secs(5)).unwrap();
        assert_eq!(outcome.server_name.as_deref(), Some("fake-ls"));
        assert_eq!(outcome.server_version.as_deref(), Some("1.2.3"));
        assert_eq!(
            outcome.capabilities,
            vec!["hoverProvider".to_string(), "textDocumentSync".to_string()]
        );
        assert!(outcome.shutdown_answered);
        server_thread.join().unwrap();
    }

    #[test]
    fn lsp_session_silent_peer_times_out_bounded() {
        let (client, server) = std::os::unix::net::UnixStream::pair().unwrap();
        // The peer reads the initialize frame and never answers.
        let server_thread = std::thread::spawn(move || {
            let mut reader = BufReader::new(server.try_clone().unwrap());
            let _init = lsp_read_frame(&mut reader).unwrap();
            // Hold the stream open until the client goes away.
            let _ = lsp_read_frame(&mut reader);
        });
        let rx = lsp_spawn_reader(client.try_clone().unwrap());
        let mut tx = client.try_clone().unwrap();
        let started = std::time::Instant::now();
        let err = lsp_session(
            &rx,
            &mut tx,
            Duration::from_millis(300),
            Duration::from_millis(50),
        )
        .unwrap_err();
        assert!(err.contains("no response"), "{err}");
        assert!(started.elapsed() < Duration::from_secs(5));
        client.shutdown(std::net::Shutdown::Both).unwrap();
        server_thread.join().unwrap();
    }

    #[test]
    fn lsp_session_garbage_peer_is_named_error() {
        let (client, mut server) = std::os::unix::net::UnixStream::pair().unwrap();
        let server_thread = std::thread::spawn(move || {
            server
                .write_all(b"this is not an LSP frame\r\n\r\n")
                .unwrap();
            // Hold the socket open until the client goes away,
            // so the client's initialize write cannot race the
            // close and mask the framing error with a broken pipe.
            let mut reader = BufReader::new(server.try_clone().unwrap());
            let _ = lsp_read_frame(&mut reader);
        });
        let rx = lsp_spawn_reader(client.try_clone().unwrap());
        let mut tx = client.try_clone().unwrap();
        let err = lsp_session(
            &rx,
            &mut tx,
            Duration::from_secs(5),
            Duration::from_millis(50),
        )
        .unwrap_err();
        assert!(err.contains("Content-Length"), "{err}");
        client.shutdown(std::net::Shutdown::Both).unwrap();
        server_thread.join().unwrap();
    }
}
// ------------------------------------------------------------------
// The twin registry-of-record workflow (DESIGN §§2–8): the
// skill-record store verbs. Every wrapper is a thin face over
// crate::skillstore; the store lives in the twin's data dir
// beside the artefact registry. SkillError codes ride
// through as domain failures, unchanged.
// ------------------------------------------------------------------

use crate::skillstore::{self, SkillError};

fn skill_err(e: SkillError) -> Failure {
    Failure::domain(e.code, e.message)
}

fn arg_str<'a>(args: &'a Value, key: &str) -> Result<&'a str, Failure> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| Failure::params(format!("argument `{key}` must be a string")))
}

fn export_dir_of(cfg: &Config, args: &Value) -> PathBuf {
    args.get("export_dir")
        .and_then(Value::as_str)
        .map(PathBuf::from)
        .unwrap_or_else(|| cfg.data_dir.join("skill-export"))
}

/// skill_ingest — ingest a skill tree root under a source
/// key (`hatch` | `primo-home`), or the registry snapshot
/// when `registry_snapshot` names it (DESIGN §3). The other
/// lane's labels are refused per skill, named, in code.
pub fn skill_ingest(cfg: &Config, args: &Value) -> OpResult {
    let date = crate::today();
    let mut store = skillstore::load_store(&cfg.data_dir).map_err(skill_err)?;
    let out = if let Some(snapshot) = args.get("registry_snapshot").and_then(Value::as_str) {
        skillstore::ingest_registry_snapshot(&mut store, Path::new(snapshot), &date)
    } else {
        let source_key = arg_str(args, "source_key")?;
        let root = arg_str(args, "root")?;
        skillstore::ingest_root(
            &mut store,
            source_key,
            Path::new(root),
            &date,
            &crate::skillscan::Gate::from_env(),
            &crate::skillcompat::Gate::from_env(),
        )
    }
    .map_err(skill_err)?;
    skillstore::save_store(&cfg.data_dir, &mut store).map_err(skill_err)?;
    Ok(out)
}

/// skill_reconcile — the four-way drift report: the three
/// sources of record against the store (DESIGN §3).
pub fn skill_reconcile(cfg: &Config, args: &Value) -> OpResult {
    let store = skillstore::load_store(&cfg.data_dir).map_err(skill_err)?;
    Ok(skillstore::reconcile(
        &store,
        Path::new(arg_str(args, "hatch_root")?),
        Path::new(arg_str(args, "primo_root")?),
        Path::new(arg_str(args, "registry_snapshot")?),
    ))
}

/// skill_eval — run the D4 structural checker over one
/// recorded skill's tree, record the outcome, and drive
/// the eval-recorded transition when the bar is met and
/// the record is validated (DESIGN §5.1).
pub fn skill_eval(cfg: &Config, args: &Value) -> OpResult {
    let name = arg_str(args, "skill")?;
    let date = crate::today();
    let mut store = skillstore::load_store(&cfg.data_dir).map_err(skill_err)?;
    let report = skillstore::eval_record(&mut store, name, &date).map_err(skill_err)?;
    let state = store["records"]
        .as_array()
        .and_then(|rs| rs.iter().find(|r| r["name"] == json!(name)))
        .map(|r| r["lifecycle"]["state"].as_str().unwrap_or("").to_string())
        .unwrap_or_default();
    if report["estate_minimum_met"] == json!(true) && state == "validated" {
        skillstore::transition(
            &mut store,
            name,
            "eval-recorded",
            "skill-eval",
            "estate minimum met (D4)",
            &date,
        )
        .map_err(skill_err)?;
    }
    skillstore::save_store(&cfg.data_dir, &mut store).map_err(skill_err)?;
    Ok(report)
}

/// skill_validate — the validation pipeline for one
/// recorded skill (DESIGN §5.3): format gate, card
/// validation, audit state as-is, and an optional
/// SkillSpector scan report recorded as evidence (its
/// score gates nothing).
pub fn skill_validate(cfg: &Config, args: &Value) -> OpResult {
    let name = arg_str(args, "skill")?;
    let date = crate::today();
    let mut store = skillstore::load_store(&cfg.data_dir).map_err(skill_err)?;
    let out = skillstore::validate_record(&mut store, name, args.get("scan_report"), &date)
        .map_err(skill_err)?;
    skillstore::save_store(&cfg.data_dir, &mut store).map_err(skill_err)?;
    Ok(out)
}

/// skill_benchmark_record — ingest one pilot-runner
/// report: the Wilson half-width is recomputed in code
/// from the per-arm counts, the run is recorded, and the
/// benchmark state follows the sufficiency bar — a
/// `measured` marking below the bar is refused named
/// (DESIGN §§4–5.2).
pub fn skill_benchmark_record(cfg: &Config, args: &Value) -> OpResult {
    let name = arg_str(args, "skill")?;
    let report = args
        .get("report")
        .ok_or_else(|| Failure::params("argument `report` must be an object".to_string()))?;
    let date = crate::today();
    let mut store = skillstore::load_store(&cfg.data_dir).map_err(skill_err)?;
    let out = skillstore::record_benchmark(&mut store, name, report, &date).map_err(skill_err)?;
    let state = store["records"]
        .as_array()
        .and_then(|rs| rs.iter().find(|r| r["name"] == json!(name)))
        .map(|r| r["lifecycle"]["state"].as_str().unwrap_or("").to_string())
        .unwrap_or_default();
    if state == "eval-recorded" {
        skillstore::transition(
            &mut store,
            name,
            "benchmark-recorded",
            "skill-benchmark",
            "benchmark run recorded",
            &date,
        )
        .map_err(skill_err)?;
    }
    skillstore::save_store(&cfg.data_dir, &mut store).map_err(skill_err)?;
    Ok(out)
}

/// skill_sign — sign one record's published directory
/// form with the configured pilot chain (DESIGN §6).
pub fn skill_sign(cfg: &Config, args: &Value) -> OpResult {
    let name = arg_str(args, "skill")?;
    let published = arg_str(args, "published_dir")?;
    let mut store = skillstore::load_store(&cfg.data_dir).map_err(skill_err)?;
    let out = skillstore::sign_record(&mut store, &cfg.data_dir, name, Path::new(published))
        .map_err(skill_err)?;
    skillstore::save_store(&cfg.data_dir, &mut store).map_err(skill_err)?;
    Ok(out)
}

/// skill_verify_signature — verify one record's signature
/// against the configured anchor chain; `verified_date`
/// is restamped only from this run's result (DESIGN §6).
pub fn skill_verify_signature(cfg: &Config, args: &Value) -> OpResult {
    let name = arg_str(args, "skill")?;
    let published = arg_str(args, "published_dir")?;
    let date = crate::today();
    let mut store = skillstore::load_store(&cfg.data_dir).map_err(skill_err)?;
    let out =
        skillstore::verify_signature(&mut store, &cfg.data_dir, name, Path::new(published), &date)
            .map_err(skill_err)?;
    skillstore::save_store(&cfg.data_dir, &mut store).map_err(skill_err)?;
    Ok(out)
}

/// skill_export — the registry build (DESIGN §5.4):
/// regenerate every active record's card from the store
/// and emit index, snapshot, published forms and the
/// llms.txt state data into the export dir.
pub fn skill_export(cfg: &Config, args: &Value) -> OpResult {
    let date = crate::today();
    let export_dir = export_dir_of(cfg, args);
    let mut store = skillstore::load_store(&cfg.data_dir).map_err(skill_err)?;
    let out = skillstore::export_store(&mut store, &export_dir, &date).map_err(skill_err)?;
    skillstore::save_store(&cfg.data_dir, &mut store).map_err(skill_err)?;
    Ok(out)
}

/// skill_transition — a lifecycle transition with its
/// prerequisites enforced in code (DESIGN §4);
/// supersede/revoke require a reason; publication is an
/// export act and is refused here.
pub fn skill_transition(cfg: &Config, args: &Value) -> OpResult {
    let name = arg_str(args, "skill")?;
    let to = arg_str(args, "to")?;
    let reason = args.get("reason").and_then(Value::as_str).unwrap_or("");
    let date = crate::today();
    let mut store = skillstore::load_store(&cfg.data_dir).map_err(skill_err)?;
    let out = skillstore::transition(&mut store, name, to, "skill-transition", reason, &date)
        .map_err(skill_err)?;
    skillstore::save_store(&cfg.data_dir, &mut store).map_err(skill_err)?;
    Ok(out)
}

/// registry_verify — the registry-verify gate set over
/// an export (DESIGN §5.5): snapshot/index/feed/count
/// drift classes named; zero drift passes.
pub fn registry_verify(cfg: &Config, args: &Value) -> OpResult {
    let export_dir = export_dir_of(cfg, args);
    let store = skillstore::load_store(&cfg.data_dir).map_err(skill_err)?;
    Ok(skillstore::registry_verify(&store, &export_dir))
}

/// skill_access_bundles — emit the surface-access bundles
/// for every surface entitled to this twin's registry
/// (DESIGN §7), generated from the store. The Azoth
/// bundle is SFW-only; a foreign-label record refuses the
/// bundle in code.
pub fn skill_access_bundles(cfg: &Config, args: &Value) -> OpResult {
    let export_dir = export_dir_of(cfg, args);
    let store = skillstore::load_store(&cfg.data_dir).map_err(skill_err)?;
    skillstore::export_bundles(&store, &export_dir).map_err(skill_err)
}

/// plugin_scaffold — scaffold a plugin skeleton for one
/// target in the live-read format of record, register it
/// as a plugin record, and run its eval leg (DESIGN §8).
pub fn plugin_scaffold(cfg: &Config, args: &Value) -> OpResult {
    let target = arg_str(args, "target")?;
    let name = arg_str(args, "name")?;
    let out_dir = arg_str(args, "out_dir")?;
    let date = crate::today();
    let scaffold =
        skillstore::scaffold_plugin(target, name, Path::new(out_dir)).map_err(skill_err)?;
    let mut store = skillstore::load_store(&cfg.data_dir).map_err(skill_err)?;
    let registered = skillstore::register_plugin(
        &mut store,
        name,
        Path::new(out_dir),
        &[target.to_string()],
        &date,
    )
    .map_err(skill_err)?;
    skillstore::save_store(&cfg.data_dir, &mut store).map_err(skill_err)?;
    Ok(json!({"scaffold": scaffold, "registered": registered}))
}
