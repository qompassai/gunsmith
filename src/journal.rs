//! The remote-serving access journal (remote-consumers
//! determination V4, journal poisoning): an append-only JSONL
//! log whose entries form a hash chain.
//!
//! Properties, by construction:
//!
//! - **Server-assigned identity.** The `client` field is the
//!   identity the server authenticated the request under (or
//!   `unauthenticated` for a refusal), never anything the
//!   request payload claimed. A client cannot write itself
//!   into the journal under another name.
//! - **Structured append-only.** Entries are complete JSON
//!   objects, one per line, written under a lock; there is no
//!   free-text field a request could use to inject a forged
//!   line, and credential material is never journalled.
//! - **Hash-chained.** Each entry carries `prev` (the previous
//!   entry's hash) and `hash` (SHA-256 over the entry's
//!   canonical JSON without the hash field; `serde_json`'s
//!   default map ordering makes the serialization canonical).
//!   Opening a journal re-verifies the whole chain before any
//!   append is accepted, so tampering with a stored entry is
//!   detectable and blocks further writes until an operator
//!   rules on it.
//! - **PHI-free by construction** (the HIPAA determination's
//!   journal precondition): entries carry method, URI, byte
//!   counts, and outcome — never served bodies, never request
//!   payloads, never tokens.

use std::path::Path;
use std::sync::Mutex;

use serde_json::{Value, json};

use crate::hash::sha256_hex;

/// The chain's genesis `prev` value: a fixed marker, not a
/// hash, so a truncated-to-empty journal cannot masquerade as
/// a complete one.
pub const GENESIS: &str = "gunsmith-journal/1:genesis";

/// One journalled event. `uri`, `snapshot`, and `bytes` are
/// set for serving calls and absent otherwise.
#[derive(Debug, Clone)]
pub struct Entry {
    pub client: String,
    pub method: String,
    pub uri: Option<String>,
    pub snapshot: Option<String>,
    pub bytes: Option<u64>,
    /// `ok`, or a refusal/error class (`refused:auth`,
    /// `error:-32602`, …) — a class, never a payload.
    pub outcome: String,
}

struct State {
    seq: u64,
    last_hash: String,
    file: std::fs::File,
}

/// An open, chain-verified journal. Appends are serialized by
/// the internal lock; the handle is shareable across tasks.
pub struct Journal {
    state: Mutex<State>,
}

fn entry_json(entry: &Entry, seq: u64, prev: &str) -> Value {
    let mut obj = json!({
        "seq": seq,
        "ts": crate::now_utc(),
        "client": entry.client,
        "method": entry.method,
        "outcome": entry.outcome,
        "prev": prev,
    });
    if let Some(uri) = &entry.uri {
        obj["uri"] = json!(uri);
    }
    if let Some(snapshot) = &entry.snapshot {
        obj["snapshot"] = json!(snapshot);
    }
    if let Some(bytes) = entry.bytes {
        obj["bytes"] = json!(bytes);
    }
    obj
}

fn hash_of(entry: &Value) -> String {
    sha256_hex(entry.to_string().as_bytes())
}

/// Verify a journal file's whole chain: sequence numbers from
/// 0, `prev` links intact, every `hash` recomputing. Returns
/// the entry count and the last hash (the genesis marker for
/// an empty journal).
pub fn verify_chain(path: &Path) -> Result<(u64, String), String> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok((0, GENESIS.to_string()));
        }
        Err(e) => return Err(format!("read {}: {e}", path.display())),
    };
    let mut prev = GENESIS.to_string();
    let mut count: u64 = 0;
    for (line_no, line) in text.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let mut entry: Value = serde_json::from_str(line)
            .map_err(|e| format!("journal line {}: {e}", line_no + 1))?;
        if entry["seq"] != count {
            return Err(format!(
                "journal line {}: seq is {}, expected {count}",
                line_no + 1,
                entry["seq"]
            ));
        }
        if entry["prev"] != prev {
            return Err(format!(
                "journal line {}: prev does not match the chain",
                line_no + 1
            ));
        }
        let claimed = entry["hash"]
            .as_str()
            .ok_or_else(|| format!("journal line {}: no hash", line_no + 1))?
            .to_string();
        entry
            .as_object_mut()
            .map(|o| o.remove("hash"));
        if hash_of(&entry) != claimed {
            return Err(format!(
                "journal line {}: hash does not recompute",
                line_no + 1
            ));
        }
        prev = claimed;
        count += 1;
    }
    Ok((count, prev))
}

impl Journal {
    /// Open (creating if absent) and verify the chain before
    /// accepting appends. A journal that fails verification is
    /// refused, not repaired: its state is evidence.
    pub fn open(path: &Path) -> Result<Journal, String> {
        let (count, last_hash) = verify_chain(path)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
        }
        let file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .map_err(|e| format!("open {}: {e}", path.display()))?;
        Ok(Journal {
            state: Mutex::new(State {
                seq: count,
                last_hash,
                file,
            }),
        })
    }

    /// Append one entry. Best-effort by contract: a journal
    /// write failure is returned for the caller to log, never
    /// a reason to serve unverified bytes or to crash the
    /// serving loop mid-request.
    pub fn append(&self, entry: Entry) -> Result<(), String> {
        use std::io::Write;
        let mut state = self
            .state
            .lock()
            .map_err(|_| "journal lock poisoned".to_string())?;
        let mut obj = entry_json(&entry, state.seq, &state.last_hash);
        let hash = hash_of(&obj);
        obj["hash"] = json!(hash);
        let line = format!("{obj}\n");
        state
            .file
            .write_all(line.as_bytes())
            .and_then(|()| state.file.flush())
            .map_err(|e| format!("journal append: {e}"))?;
        state.seq += 1;
        state.last_hash = hash;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(client: &str) -> Entry {
        Entry {
            client: client.to_string(),
            method: "skills/get".to_string(),
            uri: Some("skill://x/SKILL.md".to_string()),
            snapshot: Some("a".repeat(64)),
            bytes: Some(42),
            outcome: "ok".to_string(),
        }
    }

    #[test]
    fn chain_verifies_and_detects_tamper() {
        let dir = std::env::temp_dir().join(format!("gunsmith-journal-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("journal.jsonl");
        let journal = Journal::open(&path).unwrap();
        journal.append(entry("client-a")).unwrap();
        journal.append(entry("client-b")).unwrap();
        drop(journal);
        let (count, _) = verify_chain(&path).unwrap();
        assert_eq!(count, 2);
        // Tamper with the first entry's outcome: the chain
        // must refuse.
        let text = std::fs::read_to_string(&path).unwrap();
        let tampered = text.replacen("\"outcome\":\"ok\"", "\"outcome\":\"forged\"", 1);
        std::fs::write(&path, tampered).unwrap();
        assert!(verify_chain(&path).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
