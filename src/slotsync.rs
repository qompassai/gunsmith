//! slotsync — `.agents/skills` is canonical; `.claude/skills` is
//! a generated, hash-gated copy (Owner ruling, 2027-01-01).
//!
//! Two operations over one repo tree:
//!
//! - [`sync`] rebuilds `.claude/skills` from `.agents/skills`
//!   byte-exact: every file under the canonical slot except the
//!   slot's own `README.md` is copied (manual read/write, never a
//!   link), and any file under the generated slot with no
//!   canonical counterpart — again except its own `README.md` —
//!   is removed. Both slots' `README.md` files are slot-owned
//!   and never touched: each carries its own marker text.
//! - [`check`] recomputes SHA-256 over both trees (the slot
//!   `README.md` files excluded) and names every divergence: a
//!   file missing on either side, or a hash mismatch. The trees
//!   agree iff the divergence list is empty.
//!
//! A `README.md` deeper inside a skill is skill content and is
//! gated like any other file; only the top-level slot README is
//! exempt. Symlinks are refused on both sides: estate copies are
//! regular files only, so a link inside a slot is an error, not
//! a copy source.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::hash::sha256_hex;

/// The canonical slot, relative to a repo root.
pub const CANONICAL_SLOT: &str = ".agents/skills";
/// The generated slot, relative to a repo root.
pub const GENERATED_SLOT: &str = ".claude/skills";
/// The one file each slot owns outright: never synced, never gated.
const SLOT_README: &str = "README.md";

/// One divergent path, named relative to its slot root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Divergence {
    /// Present in `.agents/skills`, absent in `.claude/skills`.
    MissingInGenerated(PathBuf),
    /// Present in `.claude/skills`, absent in `.agents/skills`.
    ExtraInGenerated(PathBuf),
    /// Present on both sides, different bytes.
    HashMismatch(PathBuf),
}

impl Divergence {
    /// The divergent path, relative to its slot root.
    pub fn path(&self) -> &Path {
        match self {
            Divergence::MissingInGenerated(p)
            | Divergence::ExtraInGenerated(p)
            | Divergence::HashMismatch(p) => p,
        }
    }
}

impl std::fmt::Display for Divergence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Divergence::MissingInGenerated(p) => {
                write!(f, "missing in {GENERATED_SLOT}: {}", p.display())
            }
            Divergence::ExtraInGenerated(p) => {
                write!(f, "extra in {GENERATED_SLOT}: {}", p.display())
            }
            Divergence::HashMismatch(p) => {
                write!(f, "hash mismatch: {}", p.display())
            }
        }
    }
}

/// Why a sync or check could not run at all.
#[derive(Debug)]
pub enum SlotError {
    /// `.agents/skills` does not exist under the repo root.
    NoCanonicalSlot(PathBuf),
    /// A symlink inside a slot (slots hold regular files only).
    Symlink(PathBuf),
    /// An underlying filesystem failure.
    Io(std::io::Error),
}

impl std::fmt::Display for SlotError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SlotError::NoCanonicalSlot(p) => {
                write!(f, "no canonical slot at {}", p.display())
            }
            SlotError::Symlink(p) => write!(f, "symlink in slot: {}", p.display()),
            SlotError::Io(e) => write!(f, "io error: {e}"),
        }
    }
}

impl std::error::Error for SlotError {}

impl From<std::io::Error> for SlotError {
    fn from(e: std::io::Error) -> Self {
        SlotError::Io(e)
    }
}

type SlotResult<T> = Result<T, SlotError>;

/// Map of relative path → SHA-256 hex for every regular file
/// under `slot`, excluding the slot's own top-level README.md.
/// A missing slot directory maps to an empty tree.
fn collect(slot: &Path) -> SlotResult<BTreeMap<PathBuf, String>> {
    let mut out = BTreeMap::new();
    if !slot.is_dir() {
        return Ok(out);
    }
    let mut stack = vec![slot.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            let kind = entry.file_type()?;
            if kind.is_symlink() {
                return Err(SlotError::Symlink(path));
            }
            if kind.is_dir() {
                stack.push(path);
            } else if kind.is_file() {
                let rel = path
                    .strip_prefix(slot)
                    .expect("walk stays under the slot root")
                    .to_path_buf();
                if rel == Path::new(SLOT_README) {
                    continue;
                }
                let bytes = fs::read(&path)?;
                out.insert(rel, sha256_hex(&bytes));
            }
        }
    }
    Ok(out)
}

/// Every divergence between the two slots of `repo`, sorted by
/// path. Empty iff `.claude/skills` is a byte-exact copy of
/// `.agents/skills` (slot README.md files excluded).
pub fn check(repo: &Path) -> SlotResult<Vec<Divergence>> {
    let canonical_dir = repo.join(CANONICAL_SLOT);
    if !canonical_dir.is_dir() {
        return Err(SlotError::NoCanonicalSlot(canonical_dir));
    }
    let canonical = collect(&canonical_dir)?;
    let generated = collect(&repo.join(GENERATED_SLOT))?;
    let mut out = Vec::new();
    for (rel, hash) in &canonical {
        match generated.get(rel) {
            None => out.push(Divergence::MissingInGenerated(rel.clone())),
            Some(other) if other != hash => {
                out.push(Divergence::HashMismatch(rel.clone()));
            }
            _ => {}
        }
    }
    for rel in generated.keys() {
        if !canonical.contains_key(rel) {
            out.push(Divergence::ExtraInGenerated(rel.clone()));
        }
    }
    out.sort_by(|a, b| a.path().cmp(b.path()));
    Ok(out)
}

/// Outcome of a [`sync`]: files copied and files removed.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SyncReport {
    /// Files written into the generated slot.
    pub copied: usize,
    /// Generated-only files removed.
    pub removed: usize,
}

/// Rebuild `.claude/skills` under `repo` from `.agents/skills`,
/// byte-exact. Files already byte-exact are left alone, so a
/// second sync over an agreeing tree copies nothing. The
/// generated slot's own README.md is preserved untouched.
pub fn sync(repo: &Path) -> SlotResult<SyncReport> {
    let canonical_dir = repo.join(CANONICAL_SLOT);
    if !canonical_dir.is_dir() {
        return Err(SlotError::NoCanonicalSlot(canonical_dir));
    }
    let generated_dir = repo.join(GENERATED_SLOT);
    // collect() refuses symlinks, so a linked generated tree
    // stops the sync before anything is written over it.
    let before = collect(&generated_dir)?;
    let canonical = collect(&canonical_dir)?;
    let mut report = SyncReport::default();
    // Remove generated-only files first, so a renamed or deleted
    // skill leaves nothing behind.
    for rel in before.keys() {
        if !canonical.contains_key(rel) {
            fs::remove_file(generated_dir.join(rel))?;
            report.removed += 1;
        }
    }
    for rel in canonical.keys() {
        if before.get(rel) == canonical.get(rel) {
            continue; // already byte-exact
        }
        let dst = generated_dir.join(rel);
        if let Some(parent) = dst.parent() {
            fs::create_dir_all(parent)?;
        }
        let bytes = fs::read(canonical_dir.join(rel))?;
        fs::write(&dst, bytes)?;
        report.copied += 1;
    }
    prune_empty_dirs(&generated_dir)?;
    Ok(report)
}

/// Remove empty directories under `root`, deepest first. The
/// root itself is never removed; `remove_dir` only succeeds on
/// an empty directory, so populated dirs are left alone.
fn prune_empty_dirs(root: &Path) -> SlotResult<()> {
    if !root.is_dir() {
        return Ok(());
    }
    let mut dirs = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                dirs.push(entry.path());
                stack.push(entry.path());
            }
        }
    }
    dirs.sort_by_key(|d| std::cmp::Reverse(d.components().count()));
    for dir in dirs {
        let _ = fs::remove_dir(&dir);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn scratch(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir =
            std::env::temp_dir().join(format!("slotsync-{tag}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&dir).expect("scratch dir");
        dir
    }

    fn write(path: &Path, bytes: &[u8]) {
        fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        fs::write(path, bytes).expect("write");
    }

    fn seeded_repo(tag: &str) -> PathBuf {
        let repo = scratch(tag);
        write(
            &repo.join(CANONICAL_SLOT).join("README.md"),
            b"agents readme\n",
        );
        write(
            &repo.join(CANONICAL_SLOT).join("skill-a/SKILL.md"),
            b"skill a\n",
        );
        write(
            &repo.join(CANONICAL_SLOT).join("skill-a/references/r.md"),
            b"reference\n",
        );
        write(
            &repo.join(GENERATED_SLOT).join("README.md"),
            b"claude readme\n",
        );
        repo
    }

    #[test]
    fn sync_then_check_agrees_and_readmes_survive() {
        let repo = seeded_repo("roundtrip");
        let report = sync(&repo).expect("sync");
        assert_eq!(report.copied, 2);
        assert_eq!(report.removed, 0);
        assert!(check(&repo).expect("check").is_empty());
        // Each slot kept its own README, byte for byte.
        assert_eq!(
            fs::read(repo.join(CANONICAL_SLOT).join("README.md")).expect("read"),
            b"agents readme\n"
        );
        assert_eq!(
            fs::read(repo.join(GENERATED_SLOT).join("README.md")).expect("read"),
            b"claude readme\n"
        );
        // A second sync over an agreeing tree is a no-op.
        let again = sync(&repo).expect("sync again");
        assert_eq!(again, SyncReport::default());
        fs::remove_dir_all(&repo).expect("cleanup");
    }

    #[test]
    fn check_names_each_divergence() {
        let repo = seeded_repo("diverge");
        sync(&repo).expect("sync");
        // Tamper one file, delete one, add one the canonical
        // slot does not carry.
        write(
            &repo.join(GENERATED_SLOT).join("skill-a/SKILL.md"),
            b"tampered\n",
        );
        fs::remove_file(repo.join(GENERATED_SLOT).join("skill-a/references/r.md")).expect("remove");
        write(
            &repo.join(GENERATED_SLOT).join("skill-b/SKILL.md"),
            b"extra\n",
        );
        let divergences = check(&repo).expect("check");
        assert_eq!(
            divergences,
            vec![
                Divergence::HashMismatch(PathBuf::from("skill-a/SKILL.md")),
                Divergence::MissingInGenerated(PathBuf::from("skill-a/references/r.md")),
                Divergence::ExtraInGenerated(PathBuf::from("skill-b/SKILL.md")),
            ]
        );
        // And sync cures all three classes.
        let report = sync(&repo).expect("resync");
        assert_eq!(report.copied, 2);
        assert_eq!(report.removed, 1);
        assert!(check(&repo).expect("check").is_empty());
        fs::remove_dir_all(&repo).expect("cleanup");
    }

    #[test]
    fn nested_skill_readme_is_gated_unlike_slot_readme() {
        let repo = seeded_repo("nested");
        write(
            &repo.join(CANONICAL_SLOT).join("skill-a/README.md"),
            b"skill readme\n",
        );
        sync(&repo).expect("sync");
        write(
            &repo.join(GENERATED_SLOT).join("skill-a/README.md"),
            b"edited\n",
        );
        let divergences = check(&repo).expect("check");
        assert_eq!(
            divergences,
            vec![Divergence::HashMismatch(PathBuf::from("skill-a/README.md"))]
        );
        fs::remove_dir_all(&repo).expect("cleanup");
    }

    #[test]
    fn missing_canonical_slot_is_an_error() {
        let repo = scratch("noslot");
        assert!(matches!(check(&repo), Err(SlotError::NoCanonicalSlot(_))));
        assert!(matches!(sync(&repo), Err(SlotError::NoCanonicalSlot(_))));
        fs::remove_dir_all(&repo).expect("cleanup");
    }

    #[cfg(unix)]
    #[test]
    fn symlink_in_a_slot_is_refused() {
        let repo = seeded_repo("link");
        std::os::unix::fs::symlink(
            repo.join(CANONICAL_SLOT).join("skill-a/SKILL.md"),
            repo.join(GENERATED_SLOT).join("linked.md"),
        )
        .expect("symlink");
        assert!(matches!(check(&repo), Err(SlotError::Symlink(_))));
        assert!(matches!(sync(&repo), Err(SlotError::Symlink(_))));
        fs::remove_dir_all(&repo).expect("cleanup");
    }
}
