//! Gunsmith's XDG config file:
//! `$XDG_CONFIG_HOME/gunsmith/gunsmith.toml` (XDG_CONFIG_HOME
//! resolved env-first; `~/.config` when it is unset or empty).
//!
//! Precedence for every setting: explicit flag / environment
//! override > this file > compiled-in default. A missing file is
//! not an error — the defaults apply, exactly as before this file
//! existed. A file that exists but does not parse is a hard
//! failure (the caller refuses to start): a config the operator
//! wrote and the server silently ignored would be worse than no
//! config at all.

use std::path::PathBuf;

/// The settings gunsmith reads from its config file. Every field
/// is optional; an absent field falls through to the next
/// precedence layer.
#[derive(Debug, Default, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileConfig {
    /// The /opt root holding one directory per fleet member
    /// (env `GUNSMITH_OPT_ROOT` outranks this).
    pub opt_root: Option<PathBuf>,
    /// The fleet manifest of record (env `GUNSMITH_MANIFEST`
    /// outranks this).
    pub manifest_path: Option<PathBuf>,
    /// Mirror roots holding member repos (replaces the compiled
    /// default list when present).
    pub mirror_roots: Option<Vec<PathBuf>>,
    /// Skill corpus roots (replaces the compiled default list
    /// when present).
    pub skills_roots: Option<Vec<PathBuf>>,
    /// The wannier checkout whose `catalogue.yml` the template
    /// write path governs (env `GUNSMITH_CATALOGUE_ROOT` outranks
    /// this).
    pub catalogue_root: Option<PathBuf>,
    /// Gunsmith's own state dir (env `GUNSMITH_DATA_DIR` outranks
    /// this; the XDG data-home derivation sits below this file).
    pub data_dir: Option<PathBuf>,
    /// The skillscan checker binary (env `GUNSMITH_SKILLSCAN_BIN`
    /// outranks this; see `skillscan`).
    pub skillscan_bin: Option<PathBuf>,
    /// Gunsmith's own skillscan intel cache (env
    /// `GUNSMITH_SKILLSCAN_INTEL` outranks this). Each server
    /// keeps its own cache; refresh with
    /// `skillscan --intel <cache> refresh`.
    pub skillscan_intel: Option<PathBuf>,
    /// The advisory assess model name (env
    /// `GUNSMITH_SKILLSCAN_ASSESS_MODEL` outranks this; see
    /// `skillscan`). Absent = the advisory stamp wiring is
    /// inactive: no stamp, no hold line, no error.
    pub skillscan_assess_model: Option<String>,
    /// The rose base URL for the advisory assess stage (env
    /// `GUNSMITH_SKILLSCAN_ROSE_URL` outranks this; see
    /// `skillscan`). Absent = the checker's own default.
    pub skillscan_assess_rose_url: Option<String>,
    /// The skillcompat checker binary (env
    /// `GUNSMITH_SKILLCOMPAT_BIN` outranks this; see
    /// `skillcompat`).
    pub skillcompat_bin: Option<PathBuf>,
    /// The skillcompat dispositions file (env
    /// `GUNSMITH_SKILLCOMPAT_DISPOSITIONS` outranks this;
    /// see `skillcompat`).
    pub skillcompat_dispositions: Option<PathBuf>,
}

/// Resolve the config file path: an explicit `--config` path wins;
/// otherwise `$XDG_CONFIG_HOME/gunsmith/gunsmith.toml`, with
/// `$HOME/.config` as the XDG fallback. `None` when neither
/// XDG_CONFIG_HOME nor HOME is set (no file layer then).
pub fn config_path(explicit: Option<&std::path::Path>) -> Option<PathBuf> {
    if let Some(path) = explicit {
        return Some(path.to_path_buf());
    }
    let base = match std::env::var_os("XDG_CONFIG_HOME") {
        Some(v) if !v.is_empty() => PathBuf::from(v),
        _ => PathBuf::from(std::env::var_os("HOME")?).join(".config"),
    };
    Some(base.join("gunsmith").join("gunsmith.toml"))
}

/// Load the config file at the resolved path. Missing file →
/// all-default `FileConfig`. Unreadable or malformed file → `Err`
/// carrying a message for the caller to refuse startup with.
pub fn load(explicit: Option<&std::path::Path>) -> Result<FileConfig, String> {
    let Some(path) = config_path(explicit) else {
        return Ok(FileConfig::default());
    };
    if !path.exists() {
        return Ok(FileConfig::default());
    }
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("gunsmith: cannot read config {}: {e}", path.display()))?;
    toml::from_str(&text).map_err(|e| format!("gunsmith: invalid config {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_known_keys_and_rejects_unknown() {
        let cfg: FileConfig =
            toml::from_str("opt_root = \"/srv/opt\"\nmirror_roots = [\"/a\", \"/b\"]\n")
                .expect("valid file parses");
        assert_eq!(cfg.opt_root, Some(PathBuf::from("/srv/opt")));
        assert_eq!(
            cfg.mirror_roots,
            Some(vec![PathBuf::from("/a"), PathBuf::from("/b")])
        );
        assert!(toml::from_str::<FileConfig>("bogus = 1\n").is_err());
        assert!(FileConfig::default().data_dir.is_none());
    }
}
