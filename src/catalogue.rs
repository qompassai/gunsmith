//! The template-manager write path: gunsmith ↔ wannier.
//!
//! EVALUATION.md §4's remaining third, built under its own
//! constraints:
//! - **Supersession only.** A catalogue entry changes by moving
//!   its `ref` to a newer commit — a catalogue ref-move commit
//!   plus an enrolment-ledger entry. No operation edits an
//!   entry in place; a "supersession" that does not move the
//!   ref is refused (`GUN-CAT-INPLACE`).
//! - **Evaluate → queue → gated landing.** Gunsmith censuses
//!   and queues an update together with the CELL-SHAPE §7
//!   gates it requires; gate *execution* stays with lanes.
//!   Enrolment demands evidence for every required gate
//!   (`GUN-CAT-GATE-EVIDENCE`) but never runs a gate itself.
//! - **Adapt gate.** `payload-change` and `source-update`
//!   landings additionally require the `adapt-check` gate:
//!   its evidence is a sealed adapt-check run over the cell
//!   (the ADAPT-CHECK spec, `crate::adapt`), and a NOT-YET
//!   verdict — or evidence carrying no verdict line at all —
//!   refuses the landing (`GUN-CAT-ADAPT-FAILED`). Absent
//!   evidence refuses as any missing gate
//!   (`GUN-CAT-GATE-EVIDENCE`).
//! - **Single writer.** Every mutating operation takes the
//!   writer lock first; a second live writer is refused
//!   (`GUN-CAT-WRITER-LOCK`). A lock whose holder is gone (or
//!   is this process, i.e. leaked by an earlier op) is stale
//!   and is taken over, with the takeover reported.
//! - **Stale base.** Queueing pins the entry's current ref as
//!   the base; enrolment re-checks it. A catalogue that moved
//!   under a queued update refuses the landing
//!   (`GUN-CAT-STALE-BASE`) — the update is re-queued against
//!   the new base, never forced.
//!
//! State lives outside the catalogue tree, in gunsmith's data
//! dir: `catalogue-queue.json` (the queue) and
//! `catalogue-enrolments.jsonl` (the append-only enrolment
//! ledger). The only write inside the wannier tree is the
//! enrolment's ref-move commit itself.

use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use crate::Config;
use crate::ops::{Failure, OpResult};

/// CELL-SHAPE §7's template-done gates, as stable ids. §7.1 is
/// `render`, §7.2 `build-tests`, §7.3 `lint`, §7.4
/// `wannier-verify`, §7.5 `snippet-compile`, §7.6
/// `docs-complete`. Enrolment evidence is keyed by these.
pub const GATES: [&str; 6] = [
    "render",
    "build-tests",
    "lint",
    "wannier-verify",
    "snippet-compile",
    "docs-complete",
];

/// The ADAPT-CHECK gate id (adapt-check/2, `crate::adapt`):
/// not a §7 gate — the §7 set is the template-done battery;
/// this is the landing gate the adapt-validation placement
/// adds beside it. Same id in both twins.
pub const ADAPT_GATE: &str = "adapt-check";

/// The payload-change landing set: all six §7 gates plus
/// the adapt gate.
const GATES_PAYLOAD: [&str; 7] = [
    "render",
    "build-tests",
    "lint",
    "wannier-verify",
    "snippet-compile",
    "docs-complete",
    ADAPT_GATE,
];

/// The source-update landing set: its four §7 gates plus
/// the adapt gate.
const GATES_SOURCE_UPDATE: [&str; 5] = [
    "render",
    "build-tests",
    "lint",
    "wannier-verify",
    ADAPT_GATE,
];

/// Every gate id enrolment evidence may be keyed by: the
/// §7 six plus the adapt gate.
fn gate_known(gate: &str) -> bool {
    GATES.contains(&gate) || gate == ADAPT_GATE
}

/// The change kinds the manager may queue. Each maps to the
/// §7 gates a landing must evidence (see [`required_gates`]).
pub const CHANGE_KINDS: [&str; 5] = [
    "pin-bump",
    "payload-change",
    "source-update",
    "docs-pack",
    "header-licence",
];

const CATALOGUE_FILE_BYTES_MAX: u64 = 1 << 20;
const CATALOGUE_ENTRIES_MAX: usize = 4096;
const TEXT_FIELD_CHARS_MAX: usize = 4096;
const QUEUE_ENTRIES_MAX: usize = 1024;
const LEDGER_BYTES_MAX: u64 = 16 << 20;

/// The gates a change of `kind` must evidence at enrolment.
/// `None` for an unknown kind. The mapping is the manager's
/// whole judgement surface: mechanical drift fixes
/// (header-licence) carry the lightest set; a payload change
/// carries all six §7 gates plus the adapt gate; a source
/// update carries its four plus the adapt gate.
pub fn required_gates(kind: &str) -> Option<&'static [&'static str]> {
    match kind {
        "pin-bump" => Some(&[
            "render",
            "build-tests",
            "lint",
            "wannier-verify",
            "snippet-compile",
        ]),
        "payload-change" => Some(&GATES_PAYLOAD),
        "source-update" => Some(&GATES_SOURCE_UPDATE),
        "docs-pack" => Some(&["snippet-compile", "docs-complete"]),
        "header-licence" => Some(&["wannier-verify", "docs-complete"]),
        _ => None,
    }
}

/// One catalogue entry: a cell path and the commit its `ref`
/// pins (CELL-SHAPE §6), plus fold provenance where carried.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CellEntry {
    pub path: String,
    pub git_ref: String,
    pub source: Option<String>,
}

fn invalid(message: String) -> Failure {
    Failure::domain("GUN-CAT-INVALID", message)
}

fn io_failure(context: &str, error: std::io::Error) -> Failure {
    Failure::domain("GUN-CAT-IO", format!("{context}: {error}"))
}

/// Parse `catalogue.yml` in the CELL-SHAPE §6 shape: a `cells:`
/// list of `path` / `ref` / optional `source` maps. The parser
/// is deliberately strict — anything outside that shape is a
/// typed refusal, never a guess — so the manager never writes
/// to a catalogue it only half-understood.
pub fn parse_catalogue(text: &str) -> Result<Vec<CellEntry>, Failure> {
    let mut entries: Vec<CellEntry> = Vec::new();
    let mut in_cells = false;
    for (index, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let at = index + 1;
        if !in_cells {
            if trimmed == "cells:" {
                in_cells = true;
                continue;
            }
            return Err(invalid(format!(
                "catalogue.yml line {at}: expected `cells:` before any entry"
            )));
        }
        if let Some(rest) = trimmed.strip_prefix("- path:") {
            let path = rest.trim();
            if path.is_empty() {
                return Err(invalid(format!("catalogue.yml line {at}: empty cell path")));
            }
            entries.push(CellEntry {
                path: path.to_string(),
                git_ref: String::new(),
                source: None,
            });
            if entries.len() > CATALOGUE_ENTRIES_MAX {
                return Err(invalid(format!(
                    "catalogue.yml carries more than {CATALOGUE_ENTRIES_MAX} entries"
                )));
            }
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("ref:") {
            let Some(entry) = entries.last_mut() else {
                return Err(invalid(format!(
                    "catalogue.yml line {at}: `ref:` outside any entry"
                )));
            };
            entry.git_ref = rest.trim().to_string();
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("source:") {
            let Some(entry) = entries.last_mut() else {
                return Err(invalid(format!(
                    "catalogue.yml line {at}: `source:` outside any entry"
                )));
            };
            entry.source = Some(rest.trim().to_string());
            continue;
        }
        return Err(invalid(format!(
            "catalogue.yml line {at}: unrecognised content: {trimmed}"
        )));
    }
    if !in_cells {
        return Err(invalid(
            "catalogue.yml carries no `cells:` list".to_string(),
        ));
    }
    for entry in &entries {
        if entry.git_ref.is_empty() {
            return Err(invalid(format!(
                "catalogue.yml entry {} carries no ref",
                entry.path
            )));
        }
    }
    Ok(entries)
}

/// Rewrite the `ref:` line of one entry, preserving every
/// other byte (comments, ordering, the folded cells'
/// `source:` lines). `None` if the entry or its ref line is
/// absent.
pub fn replace_ref(text: &str, cell_path: &str, new_ref: &str) -> Option<String> {
    let mut out: Vec<String> = Vec::new();
    let mut in_target = false;
    let mut replaced = false;
    for line in text.lines() {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix("- path:") {
            in_target = rest.trim() == cell_path;
            out.push(line.to_string());
            continue;
        }
        if in_target && !replaced && trimmed.starts_with("ref:") {
            let indent = &line[..line.len() - trimmed.len()];
            out.push(format!("{indent}ref: {new_ref}"));
            replaced = true;
            continue;
        }
        out.push(line.to_string());
    }
    if !replaced {
        return None;
    }
    let mut joined = out.join("\n");
    if text.ends_with('\n') {
        joined.push('\n');
    }
    Some(joined)
}

/// Run git in the catalogue tree. Returns trimmed stdout on
/// success, the trimmed stderr text on failure; the caller
/// maps failures to its own refusal code.
fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| format!("spawn git: {e}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_string());
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn commit_exists(root: &Path, git_ref: &str) -> bool {
    git(root, &["cat-file", "-e", &format!("{git_ref}^{{commit}}")]).is_ok()
}

fn file_at_ref(root: &Path, git_ref: &str, path: &str) -> bool {
    git(root, &["cat-file", "-e", &format!("{git_ref}:{path}")]).is_ok()
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn pid_alive(pid: u32) -> bool {
    // Linux /proc: the estate's servers run on Linux (primo,
    // hatch). A pid with no /proc entry is gone.
    Path::new(&format!("/proc/{pid}")).exists()
}

/// The single-writer lock. Held only for the duration of one
/// mutating op; released on drop, and only if the file still
/// carries this holder's token (a takeover victim must not
/// delete its successor's lock).
struct WriterLock {
    path: PathBuf,
    token: String,
}

impl Drop for WriterLock {
    fn drop(&mut self) {
        if let Ok(text) = fs::read_to_string(&self.path)
            && let Ok(holder) = serde_json::from_str::<Value>(&text)
            && holder.get("token").and_then(Value::as_str) == Some(self.token.as_str())
        {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn lock_holder(path: &Path) -> Option<Value> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

/// Acquire the writer lock for `op`. Returns the lock and an
/// optional takeover note (present when a stale lock was
/// displaced). A live foreign holder is `GUN-CAT-WRITER-LOCK`.
fn acquire_writer_lock(cfg: &Config, op: &str) -> Result<(WriterLock, Option<String>), Failure> {
    fs::create_dir_all(&cfg.data_dir).map_err(|e| io_failure("create data dir", e))?;
    let path = cfg.data_dir.join("catalogue-writer.lock");
    let token = format!(
        "{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    );
    let body = json!({
        "pid": std::process::id(),
        "token": token,
        "op": op,
        "started_unix": now_unix(),
    })
    .to_string();
    let mut note: Option<String> = None;
    for _attempt in 0..2 {
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                file.write_all(body.as_bytes())
                    .map_err(|e| io_failure("write writer lock", e))?;
                return Ok((WriterLock { path, token }, note));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                let holder = lock_holder(&path);
                let holder_pid = holder
                    .as_ref()
                    .and_then(|h| h.get("pid"))
                    .and_then(Value::as_u64)
                    .and_then(|p| u32::try_from(p).ok());
                let foreign_live = holder_pid
                    .map(|pid| pid != std::process::id() && pid_alive(pid))
                    .unwrap_or(false);
                if foreign_live {
                    return Err(Failure::domain(
                        "GUN-CAT-WRITER-LOCK",
                        format!(
                            "catalogue writer lock held by pid {} (op {})",
                            holder_pid.unwrap_or(0),
                            holder
                                .as_ref()
                                .and_then(|h| h.get("op"))
                                .and_then(Value::as_str)
                                .unwrap_or("unknown"),
                        ),
                    ));
                }
                note = Some(format!(
                    "took over stale writer lock (previous holder pid {})",
                    holder_pid.unwrap_or(0)
                ));
                let _ = fs::remove_file(&path);
            }
            Err(e) => return Err(io_failure("create writer lock", e)),
        }
    }
    Err(Failure::domain(
        "GUN-CAT-WRITER-LOCK",
        "could not acquire the catalogue writer lock after a stale takeover".to_string(),
    ))
}

/// The queue file: a JSON array of queue entries. Rewritten
/// atomically (temp file + rename in the same dir) on change.
fn load_queue(cfg: &Config) -> Result<Vec<Value>, Failure> {
    let path = cfg.data_dir.join("catalogue-queue.json");
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io_failure("read catalogue queue", e)),
    };
    let parsed: Value = serde_json::from_str(&text)
        .map_err(|e| invalid(format!("catalogue-queue.json is malformed: {e}")))?;
    let Some(array) = parsed.as_array() else {
        return Err(invalid(
            "catalogue-queue.json is not a JSON array".to_string(),
        ));
    };
    if array.len() > QUEUE_ENTRIES_MAX {
        return Err(invalid(format!(
            "catalogue queue carries more than {QUEUE_ENTRIES_MAX} entries"
        )));
    }
    Ok(array.clone())
}

fn save_queue(cfg: &Config, queue: &[Value]) -> Result<(), Failure> {
    fs::create_dir_all(&cfg.data_dir).map_err(|e| io_failure("create data dir", e))?;
    let path = cfg.data_dir.join("catalogue-queue.json");
    let temp = cfg.data_dir.join("catalogue-queue.json.tmp");
    let text = serde_json::to_string_pretty(&Value::Array(queue.to_vec()))
        .map_err(|e| invalid(format!("serialise catalogue queue: {e}")))?;
    fs::write(&temp, text).map_err(|e| io_failure("write catalogue queue", e))?;
    fs::rename(&temp, &path).map_err(|e| io_failure("rename catalogue queue", e))?;
    Ok(())
}

/// The enrolment ledger: append-only JSONL, one enrolment per
/// line. Read whole (bounded) for status and sequence numbers.
fn load_enrolments(cfg: &Config) -> Result<Vec<Value>, Failure> {
    let path = cfg.data_dir.join("catalogue-enrolments.jsonl");
    let meta = match fs::metadata(&path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io_failure("stat enrolment ledger", e)),
    };
    if meta.len() > LEDGER_BYTES_MAX {
        return Err(invalid(
            "enrolment ledger exceeds its read bound".to_string(),
        ));
    }
    let text = fs::read_to_string(&path).map_err(|e| io_failure("read enrolment ledger", e))?;
    let mut entries = Vec::new();
    for (index, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let parsed: Value = serde_json::from_str(line).map_err(|e| {
            invalid(format!(
                "enrolment ledger line {} is malformed: {e}",
                index + 1
            ))
        })?;
        entries.push(parsed);
    }
    Ok(entries)
}

fn append_enrolment(cfg: &Config, entry: &Value) -> Result<(), Failure> {
    fs::create_dir_all(&cfg.data_dir).map_err(|e| io_failure("create data dir", e))?;
    let path = cfg.data_dir.join("catalogue-enrolments.jsonl");
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| io_failure("open enrolment ledger", e))?;
    let line =
        serde_json::to_string(entry).map_err(|e| invalid(format!("serialise enrolment: {e}")))?;
    writeln!(file, "{line}").map_err(|e| io_failure("append enrolment", e))?;
    Ok(())
}

/// The catalogue, read and parsed. A missing `catalogue.yml`
/// means the write path is not configured for this tree.
struct Catalogue {
    entries: Vec<CellEntry>,
    text: String,
}

fn read_catalogue(cfg: &Config) -> Result<Catalogue, Failure> {
    let path = cfg.catalogue_root.join("catalogue.yml");
    let meta = fs::metadata(&path).map_err(|_| {
        Failure::domain(
            "GUN-CAT-UNCONFIGURED",
            format!(
                "no catalogue.yml under {} — the catalogue write path is not configured",
                cfg.catalogue_root.display()
            ),
        )
    })?;
    if meta.len() > CATALOGUE_FILE_BYTES_MAX {
        return Err(invalid("catalogue.yml exceeds its read bound".to_string()));
    }
    let text = fs::read_to_string(&path).map_err(|e| io_failure("read catalogue.yml", e))?;
    let entries = parse_catalogue(&text)?;
    Ok(Catalogue { entries, text })
}

fn find_cell<'a>(catalogue: &'a Catalogue, cell: &str) -> Result<&'a CellEntry, Failure> {
    catalogue
        .entries
        .iter()
        .find(|e| e.path == cell)
        .ok_or_else(|| {
            Failure::domain(
                "GUN-CAT-NO-SUCH-CELL",
                format!("no catalogue entry for cell {cell}"),
            )
        })
}

fn arg_string(args: &Value, name: &str) -> Result<String, Failure> {
    args.get(name)
        .and_then(Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| Failure::params(format!("argument `{name}` must be a string")))
}

fn check_text(name: &str, value: &str) -> Result<(), Failure> {
    if value.chars().count() > TEXT_FIELD_CHARS_MAX {
        return Err(Failure::params(format!(
            "argument `{name}` exceeds {TEXT_FIELD_CHARS_MAX} characters"
        )));
    }
    Ok(())
}

/// catalogue_status — the read side of the write path: every
/// entry with its pinned ref, the queue (each entry carrying
/// the §7 gates a landing must evidence — the gate-handoff
/// shape lanes consume), the enrolment ledger's tail, and
/// the writer-lock state. Takes no lock; a read never blocks
/// a writer.
pub fn status(cfg: &Config) -> OpResult {
    let catalogue = read_catalogue(cfg)?;
    let queue = load_queue(cfg)?;
    let enrolments = load_enrolments(cfg)?;
    let head = git(&cfg.catalogue_root, &["rev-parse", "HEAD"]).ok();
    let lock_path = cfg.data_dir.join("catalogue-writer.lock");
    let holder = lock_holder(&lock_path);
    let holder_pid = holder
        .as_ref()
        .and_then(|h| h.get("pid"))
        .and_then(Value::as_u64)
        .and_then(|p| u32::try_from(p).ok());
    let mut kinds = BTreeMap::new();
    for kind in CHANGE_KINDS {
        if let Some(gates) = required_gates(kind) {
            kinds.insert(kind, gates);
        }
    }
    let entries: Vec<Value> = catalogue
        .entries
        .iter()
        .map(|e| json!({"path": e.path, "ref": e.git_ref, "source": e.source}))
        .collect();
    let last: Vec<Value> = enrolments.iter().rev().take(5).cloned().collect();
    Ok(json!({
        "catalogue_root": cfg.catalogue_root.display().to_string(),
        "catalogue_head": head,
        "entries": entries,
        "change_kinds": kinds,
        "queue": queue,
        "enrolments": {"count": enrolments.len(), "last": last},
        "writer_lock": {
            "held": holder.is_some(),
            "holder_pid": holder_pid,
            "holder_alive": holder_pid.map(pid_alive),
            "op": holder.as_ref().and_then(|h| h.get("op")).and_then(Value::as_str),
        },
    }))
}

/// catalogue_queue — evaluate → queue. Records a proposed
/// supersession against the entry's current ref (its base),
/// with the §7 gates the landing will have to evidence.
/// Queueing is not landing: nothing in the catalogue tree
/// changes here.
pub fn queue(cfg: &Config, args: &Value) -> OpResult {
    let cell = arg_string(args, "cell")?;
    let kind = arg_string(args, "kind")?;
    let evidence = arg_string(args, "evidence")?;
    check_text("evidence", &evidence)?;
    if evidence.trim().is_empty() {
        return Err(Failure::params(
            "argument `evidence` must name the census finding behind the update".to_string(),
        ));
    }
    let summary = match args.get("summary") {
        Some(value) => {
            let text = value.as_str().ok_or_else(|| {
                Failure::params("argument `summary` must be a string".to_string())
            })?;
            check_text("summary", text)?;
            text.to_string()
        }
        None => String::new(),
    };
    let Some(gates) = required_gates(&kind) else {
        return Err(Failure::params(format!(
            "unknown change kind `{kind}`; kinds: {}",
            CHANGE_KINDS.join(", ")
        )));
    };
    if args
        .get("in_place")
        .and_then(Value::as_bool)
        .unwrap_or(false)
    {
        return Err(Failure::domain(
            "GUN-CAT-INPLACE",
            "in-place catalogue edits do not exist; queue a supersession instead".to_string(),
        ));
    }
    let (_lock, lock_note) = acquire_writer_lock(cfg, "queue")?;
    let catalogue = read_catalogue(cfg)?;
    let entry = find_cell(&catalogue, &cell)?;
    if let Some(proposed) = args.get("proposed_ref") {
        let proposed = proposed.as_str().ok_or_else(|| {
            Failure::params("argument `proposed_ref` must be a string".to_string())
        })?;
        if proposed == entry.git_ref {
            return Err(Failure::domain(
                "GUN-CAT-INPLACE",
                format!(
                    "proposed ref for {cell} equals its current ref — a supersession must move the ref"
                ),
            ));
        }
        if !commit_exists(&cfg.catalogue_root, proposed) {
            return Err(Failure::domain(
                "GUN-CAT-REF-INVALID",
                format!("proposed ref {proposed} is not a commit in the catalogue tree"),
            ));
        }
    }
    let mut queue = load_queue(cfg)?;
    if queue.len() >= QUEUE_ENTRIES_MAX {
        return Err(Failure::domain(
            "GUN-CAT-INVALID",
            format!("catalogue queue is at its {QUEUE_ENTRIES_MAX}-entry bound"),
        ));
    }
    let queued = json!({
        "id": format!("q-{}-{:03}", crate::today(), queue.len() + 1),
        "cell": cell,
        "kind": kind,
        "summary": summary,
        "evidence": evidence,
        "base_ref": entry.git_ref,
        "proposed_ref": args.get("proposed_ref").and_then(Value::as_str),
        "required_gates": gates,
        "status": "queued",
        "queued_at": crate::today(),
        "queued_by": "gunsmith",
    });
    queue.push(queued.clone());
    save_queue(cfg, &queue)?;
    Ok(json!({"queued": queued, "writer_lock_note": lock_note}))
}

/// The adapt gate's evidence check. The evidence for
/// `adapt-check` is a sealed adapt-check run over the cell —
/// the checker's own output shape, whose verdict line
/// decides: `VERDICT: ADAPTED` passes; `VERDICT: NOT-YET`
/// refuses naming the failing checks the run named; no
/// verdict line at all means the evidence is not a run and
/// refuses the same way (`GUN-CAT-ADAPT-FAILED`).
fn check_adapt_evidence(queue_id: &str, evidence: &str) -> Result<(), Failure> {
    for line in evidence.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("VERDICT:") else {
            continue;
        };
        let rest = rest.trim();
        if rest == "ADAPTED" {
            return Ok(());
        }
        if let Some(failing) = rest.strip_prefix("NOT-YET") {
            let failing = failing
                .trim()
                .trim_start_matches(['—', '-', ':'])
                .trim()
                .strip_prefix("failing:")
                .map(str::trim)
                .unwrap_or("");
            return Err(Failure::domain(
                "GUN-CAT-ADAPT-FAILED",
                if failing.is_empty() {
                    format!("queue entry {queue_id}: the adapt-check run over the cell is NOT-YET")
                } else {
                    format!(
                        "queue entry {queue_id}: the adapt-check run over the cell is NOT-YET — failing: {failing}"
                    )
                },
            ));
        }
        return Err(Failure::domain(
            "GUN-CAT-ADAPT-FAILED",
            format!(
                "queue entry {queue_id}: unrecognised adapt-check verdict `{rest}`; the evidence must be a sealed adapt-check run"
            ),
        ));
    }
    Err(Failure::domain(
        "GUN-CAT-ADAPT-FAILED",
        format!(
            "queue entry {queue_id}: the adapt-check evidence carries no verdict line; the evidence must be a sealed adapt-check run over the cell"
        ),
    ))
}

/// catalogue_enrol — the gated landing. Validates, in order:
/// the queue entry is still queued; the catalogue still sits
/// at the entry's base ref (`GUN-CAT-STALE-BASE`); the new
/// ref actually moves the entry (`GUN-CAT-INPLACE`); every
/// required §7 gate carries evidence
/// (`GUN-CAT-GATE-EVIDENCE`); where the adapt gate is
/// required, its evidence is a sealed adapt-check run whose
/// verdict is ADAPTED (`GUN-CAT-ADAPT-FAILED`); the new ref
/// is a commit in the tree carrying the cell's `wannier.yml` — the
/// `check_catalogue` condition (`GUN-CAT-REF-INVALID`). Only
/// then: the ref-move commit in the catalogue tree, the
/// enrolment-ledger append, the queue entry marked landed.
/// Gunsmith never runs a gate; it checks that the lane's
/// evidence is present and named.
pub fn enrol(cfg: &Config, args: &Value) -> OpResult {
    let queue_id = arg_string(args, "queue_id")?;
    let new_ref = arg_string(args, "new_ref")?;
    let evidence_obj = args
        .get("gate_evidence")
        .and_then(Value::as_object)
        .ok_or_else(|| Failure::params("argument `gate_evidence` must be an object".to_string()))?;
    let (_lock, lock_note) = acquire_writer_lock(cfg, "enrol")?;
    let mut queue = load_queue(cfg)?;
    let Some(position) = queue
        .iter()
        .position(|q| q.get("id").and_then(Value::as_str) == Some(queue_id.as_str()))
    else {
        return Err(Failure::domain(
            "GUN-CAT-NO-SUCH-QUEUE",
            format!("no queue entry named {queue_id}"),
        ));
    };
    let queued = queue[position].clone();
    if queued.get("status").and_then(Value::as_str) != Some("queued") {
        return Err(Failure::domain(
            "GUN-CAT-STALE-BASE",
            format!("queue entry {queue_id} is already landed; queue a fresh supersession"),
        ));
    }
    let cell = queued
        .get("cell")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let base_ref = queued
        .get("base_ref")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let required: Vec<String> = queued
        .get("required_gates")
        .and_then(Value::as_array)
        .map(|gates| {
            gates
                .iter()
                .filter_map(|g| g.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let catalogue = read_catalogue(cfg)?;
    let entry = find_cell(&catalogue, &cell)?;
    if entry.git_ref != base_ref {
        return Err(Failure::domain(
            "GUN-CAT-STALE-BASE",
            format!(
                "{cell} sits at {} but queue entry {queue_id} was based on {base_ref}; re-queue against the new base",
                entry.git_ref
            ),
        ));
    }
    if new_ref == entry.git_ref {
        return Err(Failure::domain(
            "GUN-CAT-INPLACE",
            format!("new ref for {cell} equals its current ref — a supersession must move the ref"),
        ));
    }
    let mut evidence_map: BTreeMap<String, String> = BTreeMap::new();
    for (gate, evidence) in evidence_obj {
        if !gate_known(gate) {
            return Err(Failure::params(format!(
                "unknown gate `{gate}` in gate_evidence; gates: {}, {ADAPT_GATE}",
                GATES.join(", ")
            )));
        }
        let text = evidence
            .as_str()
            .ok_or_else(|| Failure::params(format!("gate_evidence.{gate} must be a string")))?;
        check_text("gate_evidence", text)?;
        evidence_map.insert(gate.clone(), text.to_string());
    }
    let missing: Vec<&str> = required
        .iter()
        .map(String::as_str)
        .filter(|gate| {
            evidence_map
                .get(*gate)
                .map(|text| text.trim().is_empty())
                .unwrap_or(true)
        })
        .collect();
    if !missing.is_empty() {
        return Err(Failure::domain(
            "GUN-CAT-GATE-EVIDENCE",
            format!(
                "queue entry {queue_id} lacks gate evidence for: {}",
                missing.join(", ")
            ),
        ));
    }
    // The adapt gate: when required, its evidence must be a
    // sealed adapt-check run whose verdict is ADAPTED. A
    // NOT-YET verdict refuses naming the failing checks the
    // run named; evidence with no verdict line is not a run
    // and refuses the same way.
    if required.iter().any(|gate| gate == ADAPT_GATE) {
        let evidence = evidence_map
            .get(ADAPT_GATE)
            .map(String::as_str)
            .unwrap_or("");
        check_adapt_evidence(&queue_id, evidence)?;
    }
    if !commit_exists(&cfg.catalogue_root, &new_ref) {
        return Err(Failure::domain(
            "GUN-CAT-REF-INVALID",
            format!("new ref {new_ref} is not a commit in the catalogue tree"),
        ));
    }
    let manifest = format!("{cell}/wannier.yml");
    if !file_at_ref(&cfg.catalogue_root, &new_ref, &manifest) {
        return Err(Failure::domain(
            "GUN-CAT-REF-INVALID",
            format!("{manifest} does not exist at {new_ref} (the check_catalogue condition)"),
        ));
    }
    let Some(rewritten) = replace_ref(&catalogue.text, &cell, &new_ref) else {
        return Err(invalid(format!(
            "catalogue.yml entry for {cell} has no ref line to move"
        )));
    };
    let catalogue_path = cfg.catalogue_root.join("catalogue.yml");
    let temp_path = cfg.catalogue_root.join("catalogue.yml.gunsmith-tmp");
    fs::write(&temp_path, &rewritten).map_err(|e| io_failure("write catalogue.yml", e))?;
    fs::rename(&temp_path, &catalogue_path).map_err(|e| io_failure("rename catalogue.yml", e))?;
    let message = format!(
        "catalogue: supersede {cell} {}..{} ({queue_id})",
        &base_ref[..base_ref.len().min(12)],
        &new_ref[..new_ref.len().min(12)]
    );
    let committed = git(&cfg.catalogue_root, &["add", "catalogue.yml"])
        .and_then(|_| git(&cfg.catalogue_root, &["commit", "-m", &message]));
    if let Err(error) = committed {
        // Roll the working tree back: a failed landing must
        // leave the catalogue exactly as it was found.
        let _ = git(&cfg.catalogue_root, &["checkout", "--", "catalogue.yml"]);
        return Err(Failure::domain(
            "GUN-CAT-COMMIT-FAILED",
            format!("ref-move commit failed: {error}"),
        ));
    }
    let catalogue_commit = git(&cfg.catalogue_root, &["rev-parse", "HEAD"])
        .map_err(|e| Failure::domain("GUN-CAT-COMMIT-FAILED", format!("read HEAD: {e}")))?;
    let enrolments = load_enrolments(cfg)?;
    let enrolment = json!({
        "seq": enrolments.len() + 1,
        "queue_id": queue_id,
        "cell": cell,
        "kind": queued.get("kind").and_then(Value::as_str),
        "old_ref": base_ref,
        "new_ref": new_ref,
        "catalogue_commit": catalogue_commit,
        "gates": evidence_map,
        "enrolled_at": crate::today(),
        "enrolled_by": "gunsmith",
    });
    append_enrolment(cfg, &enrolment)?;
    queue[position]["status"] = json!("landed");
    queue[position]["landed_ref"] = json!(new_ref);
    queue[position]["catalogue_commit"] = json!(catalogue_commit);
    queue[position]["landed_at"] = json!(crate::today());
    save_queue(cfg, &queue)?;
    Ok(json!({"enrolled": enrolment, "writer_lock_note": lock_note}))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
# Wannier cell catalogue — folded standalone template repos (2026-11-30).
# ref = the wannier commit that introduced the cell (pinned, per SPEC E-1.5).
cells:
  - path: cells/android-template
    ref: 0a6903ce2e560e7fb4cef1c2cf8ab2430559c3cc
    source: qompassai/android-template@c3a4c7821c0c14c0bb1f4ff03cfdc3ad290b8d44
  - path: cells/rust/templates/ratatui/tui
    ref: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
";

    #[test]
    fn parses_folded_and_native_entries() {
        let entries = parse_catalogue(SAMPLE).expect("sample parses");
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].path, "cells/android-template");
        assert_eq!(
            entries[0].source.as_deref(),
            Some("qompassai/android-template@c3a4c7821c0c14c0bb1f4ff03cfdc3ad290b8d44")
        );
        assert_eq!(entries[1].source, None);
        assert_eq!(
            entries[1].git_ref,
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
        );
    }

    #[test]
    fn rejects_a_catalogue_without_cells() {
        assert!(parse_catalogue("# only a comment\n").is_err());
        assert!(parse_catalogue("cells:\n  bogus: true\n").is_err());
    }

    #[test]
    fn replace_ref_moves_only_the_named_entry() {
        let moved = replace_ref(
            SAMPLE,
            "cells/rust/templates/ratatui/tui",
            "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
        )
        .expect("entry found");
        assert!(moved.contains("ref: bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"));
        assert!(moved.contains("ref: 0a6903ce2e560e7fb4cef1c2cf8ab2430559c3cc"));
        assert!(moved.ends_with('\n'));
        assert!(replace_ref(SAMPLE, "cells/absent", "bbbb").is_none());
    }

    #[test]
    fn gate_mapping_is_closed_and_kind_bound() {
        for kind in CHANGE_KINDS {
            let gates = required_gates(kind).expect("known kind");
            assert!(!gates.is_empty());
            for gate in gates {
                assert!(
                    GATES.contains(gate) || *gate == ADAPT_GATE,
                    "{gate} is a §7 gate or the adapt gate"
                );
            }
        }
        assert!(required_gates("in-place").is_none());
        // A payload change carries all six §7 gates plus the
        // adapt gate; a source update carries the adapt gate
        // too; the mechanical kinds do not.
        assert_eq!(
            required_gates("payload-change").map(|g| g.len()),
            Some(GATES.len() + 1)
        );
        assert!(
            required_gates("payload-change")
                .expect("known kind")
                .contains(&ADAPT_GATE)
        );
        assert!(
            required_gates("source-update")
                .expect("known kind")
                .contains(&ADAPT_GATE)
        );
        assert!(
            !required_gates("pin-bump")
                .expect("known kind")
                .contains(&ADAPT_GATE)
        );
    }

    #[test]
    fn adapt_evidence_verdict_line_decides() {
        assert!(check_adapt_evidence("q1", "checks…\nVERDICT: ADAPTED\n").is_ok());
        let not_yet = check_adapt_evidence(
            "q1",
            "VERDICT: NOT-YET — failing: AC-08 ADAPT-NO-BLOCH-LABEL\n",
        )
        .expect_err("a NOT-YET run refuses");
        assert_eq!(not_yet.code, "GUN-CAT-ADAPT-FAILED");
        assert!(not_yet.message.contains("AC-08"), "{}", not_yet.message);
        let no_line = check_adapt_evidence("q1", "ran the checks, all good")
            .expect_err("evidence without a verdict line refuses");
        assert_eq!(no_line.code, "GUN-CAT-ADAPT-FAILED");
    }
}
