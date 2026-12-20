//! Digest-checked skill snapshots: the only serving source
//! either face reads (remote-consumers determination §3,
//! V5 — supply-chain substitution).
//!
//! A face serving from the live tree, re-read per call, may
//! not be trusted the same way: a tree modified after census would
//! serve modified bytes with freshly-matching digests, and the
//! manifest's digests — travelling from the same server as the
//! bodies — prove integrity against the manifest, not
//! authenticity of the manifest. The snapshot closes both gaps:
//!
//! - [`build`] collects the served set from the census
//!   ([`crate::skillserve::collect_served`]), applies the
//!   label gate (a skill whose Bloch content label — top-level
//!   or `metadata:`-nested — is anything but `sfw` or absent is
//!   withheld and named in the build report; gunsmith is the
//!   SFW twin and NSFW-labelled bodies are never in its served
//!   set), and writes the bytes plus a manifest under a
//!   content-addressed directory named by the snapshot digest.
//! - The snapshot digest is SHA-256 over canonical lines
//!   (`<uri> <digest> <size>` per file, skills and files in URI
//!   order) — the value a consumer pins out-of-band at
//!   enrolment and checks the served manifest against (the
//!   two-sided V5 verification).
//! - [`Snapshot::load`] recomputes the digest from the manifest
//!   and re-verifies every stored file's size and digest before
//!   serving anything; [`Snapshot::read`] re-verifies the one
//!   file again at read time. Any mismatch is a hard refusal —
//!   the snapshot is fail-closed at both seams.
//!
//! Stored paths are derived, never trusted: a file's path in
//! the snapshot is `files/<skill-path>/<rel>`, and `load`
//! refuses a manifest whose `rel` is not a clean relative path
//! (no `..`, no leading `/`, no backslash) — the V6 confinement
//! rule, enforced where the manifest enters.

use std::collections::HashSet;
use std::path::{Component, Path, PathBuf};

use rmcp::model::{Resource, ResourceContents};
use serde_json::{Value, json};

use crate::Config;
use crate::hash::sha256_hex;
use crate::ops;
use crate::skillserve::{self, SkillError};

pub const FORMAT: &str = "gunsmith-skill-snapshot/1";

/// Entries per `skills/list` page (the stdio face's bound).
const PAGE_SIZE: usize = 50;
/// Resources per `resources/list` page (the stdio face's bound).
const RESOURCE_PAGE_SIZE: usize = 100;
/// SEP-2549 freshness hint, as the stdio face reports it.
const LIST_TTL_MS: u64 = 300_000;

const INVALID_PARAMS: i32 = -32602;
const INTERNAL_ERROR: i32 = -32603;

fn invalid(message: impl Into<String>) -> SkillError {
    SkillError {
        code: INVALID_PARAMS,
        message: message.into(),
        data: None,
    }
}

fn internal(message: impl Into<String>) -> SkillError {
    SkillError {
        code: INTERNAL_ERROR,
        message: message.into(),
        data: None,
    }
}

type SnapResult<T> = Result<T, SkillError>;

/// Which of the snapshot's skills one client may see. Scoping
/// is by skill name (the final segment of the skill path);
/// an out-of-scope skill is indistinguishable from an unknown
/// one — the scoped list is the client's whole catalogue (V1).
#[derive(Debug, Clone)]
pub enum Scope {
    All,
    Only(HashSet<String>),
}

impl Scope {
    pub fn from_names(names: Option<&[String]>) -> Scope {
        match names {
            None => Scope::All,
            Some(list) => Scope::Only(list.iter().cloned().collect()),
        }
    }

    fn allows(&self, name: &str) -> bool {
        match self {
            Scope::All => true,
            Scope::Only(set) => set.contains(name),
        }
    }
}

/// One file of a snapshotted skill: manifest facts plus the
/// derived stored path (relative to the snapshot directory).
#[derive(Debug, Clone)]
pub struct SnapshotFile {
    pub rel: String,
    pub uri: String,
    pub size: u64,
    /// `sha256:<64 lowercase hex>`.
    pub digest: String,
    pub stored: PathBuf,
}

/// One skill in a snapshot: its served entry facts.
#[derive(Debug, Clone)]
pub struct SnapshotSkill {
    pub name: String,
    pub uri_path: String,
    /// `skill://<uri_path>/SKILL.md`.
    pub uri: String,
    pub frontmatter: Value,
    pub files: Vec<SnapshotFile>,
}

impl SnapshotSkill {
    /// The served entry, in exactly the shape `skills/list`
    /// and `skills/get` carry on the stdio face.
    pub fn entry(&self) -> Value {
        json!({
            "uri": self.uri,
            "frontmatter": self.frontmatter,
            "resources": self
                .files
                .iter()
                .map(|f| json!({"uri": f.uri, "digest": f.digest, "size": f.size}))
                .collect::<Vec<_>>(),
        })
    }

    /// Total bytes across the skill's files.
    pub fn total_bytes(&self) -> u64 {
        self.files.iter().map(|f| f.size).sum()
    }
}

/// A loaded, verified snapshot.
#[derive(Debug, Clone)]
pub struct Snapshot {
    /// The snapshot digest (64 lowercase hex): the pinning root
    /// a consumer checks the served manifest against.
    pub id: String,
    pub dir: PathBuf,
    pub created_at: String,
    pub skills: Vec<SnapshotSkill>,
}

/// The canonical digest lines: one `<uri> <digest> <size>`
/// line per file, skills sorted by entry URI, files sorted by
/// URI. The snapshot digest is the SHA-256 of these bytes.
fn digest_lines(skills: &[SnapshotSkill]) -> String {
    let mut out = String::new();
    for skill in skills {
        let mut files: Vec<&SnapshotFile> = skill.files.iter().collect();
        files.sort_by(|a, b| a.uri.cmp(&b.uri));
        for file in files {
            out.push_str(&format!("{} {} {}\n", file.uri, file.digest, file.size));
        }
    }
    out
}

/// A clean relative path: no parent, root, prefix, or
/// backslash components. The confinement test `load` applies
/// to every manifest `rel` before deriving a stored path.
fn clean_rel(rel: &str) -> bool {
    if rel.is_empty() || rel.contains('\\') {
        return false;
    }
    Path::new(rel)
        .components()
        .all(|c| matches!(c, Component::Normal(_)))
}

/// Build a snapshot of the census's served set under
/// `out_root`, applying the label gate. The snapshot lands in
/// `out_root/<snapshot-id>`; an existing directory with the
/// same id is verified and reused, never rewritten. Returns
/// the build report (the CLI's JSON): identity, counts, and
/// every withheld skill with its label.
pub fn build(cfg: &Config, out_root: &Path) -> ops::OpResult {
    let collected = skillserve::collect_served(cfg);
    let mut skills: Vec<SnapshotSkill> = Vec::new();
    let mut withheld: Vec<Value> = Vec::new();
    let mut bytes_by_uri: std::collections::HashMap<String, Vec<u8>> =
        std::collections::HashMap::new();
    for skill in collected {
        match &skill.content_label {
            None => {}
            Some(label) if label.eq_ignore_ascii_case("sfw") => {}
            Some(label) => {
                withheld.push(json!({
                    "name": skill.name,
                    "content_label": label,
                    "reason": "label gate: gunsmith serves sfw + unlabelled only",
                }));
                continue;
            }
        }
        let mut files: Vec<SnapshotFile> = Vec::with_capacity(skill.files.len());
        for f in skill.files {
            bytes_by_uri.insert(f.uri.clone(), f.bytes);
            files.push(SnapshotFile {
                stored: Path::new("files").join(&skill.uri_path).join(&f.rel),
                rel: f.rel,
                uri: f.uri,
                size: f.size,
                digest: f.digest,
            });
        }
        skills.push(SnapshotSkill {
            uri: format!("skill://{}/SKILL.md", skill.uri_path),
            name: skill.name,
            uri_path: skill.uri_path,
            frontmatter: skill.frontmatter,
            files,
        });
    }
    skills.sort_by(|a, b| a.uri.cmp(&b.uri));
    let id = sha256_hex(digest_lines(&skills).as_bytes());
    let dir = out_root.join(&id);
    let file_count: usize = skills.iter().map(|s| s.files.len()).sum();
    let total_bytes: u64 = skills.iter().map(SnapshotSkill::total_bytes).sum();

    if dir.exists() {
        // Same content address: verify what is there rather
        // than trusting the name, then reuse it.
        let existing = Snapshot::load(&dir).map_err(|e| {
            ops::Failure::domain(
                "GUN-SNAPSHOT",
                format!("existing snapshot {id} fails verification: {}", e.message),
            )
        })?;
        if existing.id != id {
            return Err(ops::Failure::domain(
                "GUN-SNAPSHOT",
                format!("existing snapshot directory {id} holds {}", existing.id),
            ));
        }
        return Ok(json!({
            "format": FORMAT,
            "snapshot_id": id,
            "snapshot_dir": dir.to_string_lossy(),
            "reused": true,
            "skills": skills.len(),
            "files": file_count,
            "bytes": total_bytes,
            "withheld": withheld,
        }));
    }

    // Write to a staging sibling, then rename into place: a
    // content-addressed directory is never observed half-built.
    std::fs::create_dir_all(out_root).map_err(|e| {
        ops::Failure::domain(
            "GUN-SNAPSHOT",
            format!("mkdir {}: {e}", out_root.display()),
        )
    })?;
    let staging = out_root.join(format!(".build-{id}"));
    let _ = std::fs::remove_dir_all(&staging);
    std::fs::create_dir_all(&staging).map_err(|e| {
        ops::Failure::domain(
            "GUN-SNAPSHOT",
            format!("mkdir {}: {e}", staging.display()),
        )
    })?;
    let write = (|| -> Result<(), String> {
        for skill in &skills {
            for file in &skill.files {
                let target = staging.join(&file.stored);
                if let Some(parent) = target.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
                }
                let bytes = bytes_by_uri
                    .get(&file.uri)
                    .ok_or_else(|| format!("collected bytes missing for {}", file.uri))?;
                std::fs::write(&target, bytes)
                    .map_err(|e| format!("write {}: {e}", target.display()))?;
            }
        }
        let manifest = json!({
            "format": FORMAT,
            "snapshot_id": id,
            "created_at": crate::now_utc(),
            "skills": skills.iter().map(SnapshotSkill::entry).collect::<Vec<_>>(),
        });
        let text = serde_json::to_string_pretty(&manifest).map_err(|e| e.to_string())?;
        std::fs::write(staging.join("manifest.json"), format!("{text}\n"))
            .map_err(|e| format!("write manifest: {e}"))?;
        Ok(())
    })();
    if let Err(message) = write {
        let _ = std::fs::remove_dir_all(&staging);
        return Err(ops::Failure::domain("GUN-SNAPSHOT", message));
    }
    std::fs::rename(&staging, &dir).map_err(|e| {
        ops::Failure::domain(
            "GUN-SNAPSHOT",
            format!("land snapshot {}: {e}", dir.display()),
        )
    })?;
    // Verify the landed snapshot before reporting it built.
    Snapshot::load(&dir).map_err(|e| {
        ops::Failure::domain(
            "GUN-SNAPSHOT",
            format!("built snapshot fails verification: {}", e.message),
        )
    })?;
    Ok(json!({
        "format": FORMAT,
        "snapshot_id": id,
        "snapshot_dir": dir.to_string_lossy(),
        "reused": false,
        "skills": skills.len(),
        "files": file_count,
        "bytes": total_bytes,
        "withheld": withheld,
    }))
}

/// The environment variable naming an explicit snapshot
/// directory for the stdio face. The `--skills-snapshot`
/// flag is the same choice in flag form and wins over it.
pub const SNAPSHOT_DIR_ENV: &str = "GUNSMITH_SKILLS_SNAPSHOT_DIR";

/// Resolve the snapshot the stdio face serves, in order:
///
/// 1. an explicit directory (the `--skills-snapshot` flag, or
///    [`SNAPSHOT_DIR_ENV`]) — loaded and fully verified, so a
///    stdio session and a remote session pointed at the same
///    directory serve the same snapshot bytes under the same
///    pin (the two faces' parity contract);
/// 2. otherwise a snapshot built from the live census into
///    `data_dir/snapshots` at first use — content-addressed,
///    verified on build and re-verified on load, and reused
///    while the census's served set is unchanged.
///
/// Either way the stdio face serves snapshot bytes, never the
/// live tree: the divergence the step-1 record named is
/// closed, and a snapshot that fails verification refuses
/// every skills method (fail-closed, as on the remote face).
pub fn serving_snapshot(cfg: &Config, explicit: Option<&Path>) -> SnapResult<Snapshot> {
    let named = explicit.map(Path::to_path_buf).or_else(|| {
        std::env::var_os(SNAPSHOT_DIR_ENV)
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    });
    if let Some(dir) = named {
        return Snapshot::load(&dir);
    }
    let root = cfg.data_dir.join("snapshots");
    let report = build(cfg, &root).map_err(|f| internal(f.message))?;
    let dir = report["snapshot_dir"]
        .as_str()
        .ok_or_else(|| internal("snapshot build report carries no snapshot_dir".to_string()))?;
    Snapshot::load(Path::new(dir))
}

impl Snapshot {
    /// Load and fully verify a snapshot directory: the
    /// manifest's digest recomputes to its claimed id, every
    /// manifest `rel` is a clean relative path, and every
    /// stored file exists with matching size and digest.
    /// Any failure refuses the whole snapshot (fail-closed).
    pub fn load(dir: &Path) -> SnapResult<Snapshot> {
        let manifest_path = dir.join("manifest.json");
        let text = std::fs::read_to_string(&manifest_path).map_err(|e| {
            internal(format!("read {}: {e}", manifest_path.display()))
        })?;
        let manifest: Value = serde_json::from_str(&text)
            .map_err(|e| internal(format!("parse {}: {e}", manifest_path.display())))?;
        if manifest["format"] != FORMAT {
            return Err(internal(format!(
                "snapshot format is not {FORMAT}: {}",
                manifest["format"]
            )));
        }
        let claimed = manifest["snapshot_id"].as_str().unwrap_or_default();
        let created_at = manifest["created_at"]
            .as_str()
            .unwrap_or("unknown")
            .to_string();
        let entries = manifest["skills"].as_array().ok_or_else(|| {
            internal("snapshot manifest carries no skills array".to_string())
        })?;
        let mut skills: Vec<SnapshotSkill> = Vec::new();
        for entry in entries {
            let uri = entry["uri"].as_str().unwrap_or_default();
            let uri_path = uri
                .strip_prefix("skill://")
                .and_then(|rest| rest.strip_suffix("/SKILL.md"))
                .filter(|p| !p.is_empty())
                .ok_or_else(|| internal(format!("snapshot entry has a bad uri: {uri}")))?;
            let mut files: Vec<SnapshotFile> = Vec::new();
            let empty: &[Value] = &[];
            let resources = entry["resources"].as_array().map_or(empty, Vec::as_slice);
            for file in resources {
                let file_uri = file["uri"].as_str().unwrap_or_default();
                let rel = file_uri
                    .strip_prefix(&format!("skill://{uri_path}/"))
                    .ok_or_else(|| {
                        internal(format!("snapshot file uri outside its skill: {file_uri}"))
                    })?;
                if !clean_rel(rel) {
                    return Err(internal(format!(
                        "snapshot file path is not confined: {rel}"
                    )));
                }
                files.push(SnapshotFile {
                    rel: rel.to_string(),
                    uri: file_uri.to_string(),
                    size: file["size"].as_u64().unwrap_or(0),
                    digest: file["digest"].as_str().unwrap_or_default().to_string(),
                    stored: Path::new("files").join(uri_path).join(rel),
                });
            }
            files.sort_by(|a, b| a.uri.cmp(&b.uri));
            let name = uri_path
                .rsplit('/')
                .next()
                .unwrap_or(uri_path)
                .to_string();
            skills.push(SnapshotSkill {
                name,
                uri_path: uri_path.to_string(),
                uri: uri.to_string(),
                frontmatter: entry["frontmatter"].clone(),
                files,
            });
        }
        skills.sort_by(|a, b| a.uri.cmp(&b.uri));
        let recomputed = sha256_hex(digest_lines(&skills).as_bytes());
        if recomputed != claimed {
            return Err(internal(format!(
                "snapshot manifest digest mismatch: claimed {claimed}, recomputed {recomputed}"
            )));
        }
        // Every stored file verifies against the manifest.
        for skill in &skills {
            for file in &skill.files {
                let bytes = std::fs::read(dir.join(&file.stored)).map_err(|e| {
                    internal(format!("snapshot file missing: {}: {e}", file.uri))
                })?;
                if bytes.len() as u64 != file.size
                    || format!("sha256:{}", sha256_hex(&bytes)) != file.digest
                {
                    return Err(internal(format!(
                        "snapshot file fails digest verification: {}",
                        file.uri
                    )));
                }
            }
        }
        Ok(Snapshot {
            id: claimed.to_string(),
            dir: dir.to_path_buf(),
            created_at,
            skills,
        })
    }

    fn visible<'a>(&'a self, scope: &Scope) -> Vec<&'a SnapshotSkill> {
        self.skills
            .iter()
            .filter(|s| scope.allows(&s.name))
            .collect()
    }

    /// `skills/list` over the snapshot, scoped: one page of
    /// served entries in URI order.
    pub fn list(&self, params: &Value, scope: &Scope) -> SnapResult<Value> {
        if !params.is_null() && !params.is_object() {
            return Err(invalid("skills/list params must be an object"));
        }
        let offset = skillserve::decode_cursor(params)?;
        let visible = self.visible(scope);
        let entries: Vec<Value> = visible.iter().map(|s| s.entry()).collect();
        let (page_entries, next) = skillserve::page(&entries, offset, PAGE_SIZE);
        let mut result = json!({
            "resultType": "complete",
            "skills": page_entries,
            "ttlMs": LIST_TTL_MS,
            "cacheScope": "public",
            "snapshot": self.id,
        });
        if let Some(next) = next {
            result["nextCursor"] = json!(next);
        }
        Ok(result)
    }

    /// `skills/get` over the snapshot, scoped: one skill's
    /// entry by its `SKILL.md` URI. Out-of-scope is unknown.
    pub fn get(&self, params: &Value, scope: &Scope) -> SnapResult<Value> {
        let Some(uri) = params.get("uri").and_then(Value::as_str) else {
            return Err(invalid("skills/get requires a uri"));
        };
        let Some(skill) = self
            .skills
            .iter()
            .find(|s| s.uri == uri && scope.allows(&s.name))
        else {
            return Err(invalid(format!("unknown skill: {uri}")));
        };
        Ok(json!({"resultType": "complete", "skill": skill.entry()}))
    }

    /// `resources/list` over the snapshot's skill namespace,
    /// scoped, one page.
    pub fn list_resources(
        &self,
        params: &Value,
        scope: &Scope,
    ) -> SnapResult<(Vec<Resource>, Option<String>)> {
        let offset = skillserve::decode_cursor(params)?;
        let mut out: Vec<Resource> = Vec::new();
        for skill in self.visible(scope) {
            for file in &skill.files {
                let mut resource = Resource::new(
                    file.uri.clone(),
                    file.rel
                        .rsplit('/')
                        .next()
                        .unwrap_or(&file.rel)
                        .to_string(),
                );
                if file.rel == "SKILL.md" {
                    resource.name = skill.name.clone();
                    if let Some(desc) = skill.frontmatter["description"].as_str() {
                        resource.description = Some(desc.to_string());
                    }
                }
                resource.mime_type = skillserve::mime_for(&file.rel).map(str::to_string);
                resource.size = Some(file.size);
                out.push(resource);
            }
        }
        out.sort_by(|a, b| a.uri.cmp(&b.uri));
        let (slice, next) = skillserve::page(&out, offset, RESOURCE_PAGE_SIZE);
        Ok((slice.to_vec(), next))
    }

    /// `resources/read` over the snapshot: the bytes of one
    /// file, re-verified against the manifest digest at read
    /// time before they are served. A digest failure is an
    /// integrity error, never served bytes.
    pub fn read(&self, uri: &str, scope: &Scope) -> SnapResult<ResourceContents> {
        let rest = uri
            .strip_prefix("skill://")
            .ok_or_else(|| invalid(format!("unknown resource: {uri}")))?;
        let mut owner: Option<&SnapshotSkill> = None;
        for skill in &self.skills {
            if rest.starts_with(&format!("{}/", skill.uri_path))
                && owner.is_none_or(|o| skill.uri_path.len() > o.uri_path.len())
            {
                owner = Some(skill);
            }
        }
        let Some(skill) = owner.filter(|s| scope.allows(&s.name)) else {
            return Err(invalid(format!("unknown resource: {uri}")));
        };
        let Some(file) = skill.files.iter().find(|f| f.uri == uri) else {
            return Err(invalid(format!("unknown resource: {uri}")));
        };
        let bytes = std::fs::read(self.dir.join(&file.stored))
            .map_err(|e| internal(format!("read {}: {e}", file.rel)))?;
        if bytes.len() as u64 != file.size
            || format!("sha256:{}", sha256_hex(&bytes)) != file.digest
        {
            return Err(internal(format!(
                "snapshot integrity failure at read: {uri}"
            )));
        }
        let mime = skillserve::mime_for(&file.rel).map(str::to_string);
        match String::from_utf8(bytes) {
            Ok(text) => Ok(ResourceContents::TextResourceContents {
                uri: uri.to_string(),
                mime_type: mime,
                text,
                meta: None,
            }),
            Err(e) => Ok(ResourceContents::BlobResourceContents {
                uri: uri.to_string(),
                mime_type: mime,
                blob: skillserve::base64_encode(e.as_bytes()),
                meta: None,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_rel_confines() {
        assert!(clean_rel("SKILL.md"));
        assert!(clean_rel("references/guide.md"));
        assert!(!clean_rel("../escape"));
        assert!(!clean_rel("a/../../escape"));
        assert!(!clean_rel("/abs/path"));
        assert!(!clean_rel("a\\windows"));
        assert!(!clean_rel(""));
    }

    #[test]
    fn digest_lines_are_uri_ordered() {
        let file = |uri: &str, size: u64| SnapshotFile {
            rel: "SKILL.md".to_string(),
            uri: uri.to_string(),
            size,
            digest: format!("sha256:{}", "a".repeat(64)),
            stored: PathBuf::from("files/x/SKILL.md"),
        };
        let skill = SnapshotSkill {
            name: "x".to_string(),
            uri_path: "x".to_string(),
            uri: "skill://x/SKILL.md".to_string(),
            frontmatter: json!({}),
            files: vec![file("skill://x/b.md", 2), file("skill://x/a.md", 1)],
        };
        let lines = digest_lines(&[skill]);
        let mut sorted: Vec<&str> = lines.lines().collect();
        let original = sorted.clone();
        sorted.sort();
        assert_eq!(original, sorted);
    }
}
