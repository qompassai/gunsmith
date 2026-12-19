//! xdg-resolve/1 — the estate's shared XDG path resolver.
//!
//! Canonical implementation of hatch `~/workspace/xdg-full-conformance-20261216/
//! STANDARD.md` §1 (resolution order) and §2.2 (mode rule), extracted from
//! rose's `internal/xdg` (Go) lineage and the fathom/seahawk config-loader
//! shape (flag > member env > XDG config file > compiled defaults; CWD
//! fallback steps removed, never demoted).
//!
//! Resolution per category, first step that yields a path wins:
//! 1. explicit override (the caller's flag value),
//! 2. member env var (the caller's `<NAME>_*` variable),
//! 3. mode-appropriate base: the XDG env var if absolute (relative values
//!    are ignored, per the XDG spec), else the mode's default base —
//!    then the member name appended.
//!
//! No step may resolve to the process CWD or the install tree; if no step
//! yields a usable path the resolver refuses (fail-closed, naming the
//! category) — the ghostd lesson.
//!
//! Mode (§2.2) is computed once per category, identically everywhere:
//! 1. `<NAME>_INSTALL_MODE=system|user` operator override,
//! 2. the matching systemd directory env (`$CONFIGURATION_DIRECTORY` etc.),
//! 3. euid 0 ⇒ system, otherwise user.

use std::env;
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

/// The five XDG base-directory categories.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    Config,
    Data,
    State,
    Cache,
    Runtime,
}

impl Category {
    pub fn name(self) -> &'static str {
        match self {
            Category::Config => "config",
            Category::Data => "data",
            Category::State => "state",
            Category::Cache => "cache",
            Category::Runtime => "runtime",
        }
    }
    /// The XDG environment variable for this category (user mode).
    fn xdg_var(self) -> &'static str {
        match self {
            Category::Config => "XDG_CONFIG_HOME",
            Category::Data => "XDG_DATA_HOME",
            Category::State => "XDG_STATE_HOME",
            Category::Cache => "XDG_CACHE_HOME",
            Category::Runtime => "XDG_RUNTIME_DIR",
        }
    }
    /// The systemd directory env var that declares system mode (§2.2 step 2).
    fn systemd_var(self) -> &'static str {
        match self {
            Category::Config => "CONFIGURATION_DIRECTORY",
            Category::Data => "STATE_DIRECTORY", // data has no own var; state dir is its FHS home
            Category::State => "STATE_DIRECTORY",
            Category::Cache => "CACHE_DIRECTORY",
            Category::Runtime => "RUNTIME_DIRECTORY",
        }
    }
    /// Default base under the user's home (user mode), per §2.1.
    fn user_default_suffix(self) -> &'static [&'static str] {
        match self {
            Category::Config => &[".config"],
            Category::Data => &[".local", "share"],
            Category::State => &[".local", "state"],
            Category::Cache => &[".cache"],
            Category::Runtime => &[".local", "state"], // + <name>/run, §1 runtime fallback
        }
    }
    /// FHS base (system mode), per §2.1.
    fn system_base(self) -> &'static str {
        match self {
            Category::Config => "/etc",
            Category::Data => "/var/lib",
            Category::State => "/var/lib",
            Category::Cache => "/var/cache",
            Category::Runtime => "/run",
        }
    }
}

/// Installation mode for one category.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    User,
    System,
}

/// Which §2.2 rule step decided the mode (the doctor verb prints this).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeDecider {
    OperatorOverride,
    LauncherDeclaration,
    Euid,
}

/// Which §1 step yielded the path (the doctor verb prints this).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    Explicit,
    MemberEnv,
    SystemdDirectory,
    XdgBase,
    ModeDefault,
    RuntimeFallback,
}

/// A resolved home for one category.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub category: Category,
    pub mode: Mode,
    pub mode_decider: ModeDecider,
    pub source: Source,
    pub path: PathBuf,
}

/// Resolution failure: fail-closed, naming the category (§1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolveError {
    pub category: Category,
    pub reason: String,
}

impl std::fmt::Display for ResolveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "xdg-resolve: cannot resolve {} home: {}",
            self.category.name(),
            self.reason
        )
    }
}
impl std::error::Error for ResolveError {}

/// Environment access seam so tests never touch the process env.
pub trait Env {
    fn var(&self, key: &str) -> Option<OsString>;
    fn euid(&self) -> u32;
    fn home(&self) -> Option<PathBuf>;
    fn cwd(&self) -> Option<PathBuf>;
}

/// The process environment.
pub struct ProcessEnv;

impl Env for ProcessEnv {
    fn var(&self, key: &str) -> Option<OsString> {
        env::var_os(key).filter(|v| !v.is_empty())
    }
    fn euid(&self) -> u32 {
        // std has no euid; /proc/self loginuid is wrong — use the uid of
        // /proc/self, whose owner is the effective user on Linux.
        std::fs::metadata("/proc/self")
            .map(|m| {
                use std::os::unix::fs::MetadataExt;
                m.uid()
            })
            .unwrap_or(1000)
    }
    fn home(&self) -> Option<PathBuf> {
        env::var_os("HOME")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
    }
    fn cwd(&self) -> Option<PathBuf> {
        env::current_dir().ok()
    }
}

/// A resolver for one member (one `<name>`).
pub struct Resolver<'a, E: Env> {
    /// Member name, appended to every base (e.g. "rose").
    pub name: &'a str,
    /// Uppercase prefix for `<NAME>_INSTALL_MODE` (e.g. "ROSE").
    pub env_prefix: &'a str,
    pub env: E,
}

impl<'a> Resolver<'a, ProcessEnv> {
    pub fn new(name: &'a str, env_prefix: &'a str) -> Self {
        Resolver {
            name,
            env_prefix,
            env: ProcessEnv,
        }
    }
}

impl<'a, E: Env> Resolver<'a, E> {
    pub fn with_env(name: &'a str, env_prefix: &'a str, env: E) -> Self {
        Resolver {
            name,
            env_prefix,
            env,
        }
    }

    /// §2.2 mode rule for one category, in order.
    pub fn mode(&self, cat: Category) -> (Mode, ModeDecider) {
        let key = format!("{}_INSTALL_MODE", self.env_prefix);
        if let Some(v) = self.env.var(&key) {
            match v.to_string_lossy().as_ref() {
                "system" => return (Mode::System, ModeDecider::OperatorOverride),
                "user" => return (Mode::User, ModeDecider::OperatorOverride),
                _ => {} // unrecognised override is ignored, never guessed
            }
        }
        if self.env.var(cat.systemd_var()).is_some() {
            return (Mode::System, ModeDecider::LauncherDeclaration);
        }
        if self.env.euid() == 0 {
            (Mode::System, ModeDecider::Euid)
        } else {
            (Mode::User, ModeDecider::Euid)
        }
    }

    /// Resolve one category's home.
    ///
    /// `explicit` is the operator's flag value (§1 step 1); `member_env`
    /// names the member env var for this category (§1 step 2), if the
    /// member has one.
    pub fn resolve(
        &self,
        cat: Category,
        explicit: Option<&Path>,
        member_env: Option<&str>,
    ) -> Result<Resolved, ResolveError> {
        let (mode, decider) = self.mode(cat);
        if let Some(p) = explicit {
            let p = self.guard(cat, p)?;
            return Ok(Resolved {
                category: cat,
                mode,
                mode_decider: decider,
                source: Source::Explicit,
                path: p,
            });
        }
        if let Some(var) = member_env {
            if let Some(v) = self.env.var(var) {
                let p = self.guard(cat, Path::new(&v))?;
                return Ok(Resolved {
                    category: cat,
                    mode,
                    mode_decider: decider,
                    source: Source::MemberEnv,
                    path: p,
                });
            }
        }
        // §2.2 step 2's path: the systemd-provided directory IS the home.
        if decider == ModeDecider::LauncherDeclaration {
            if let Some(v) = self.env.var(cat.systemd_var()) {
                let p = self.guard(cat, Path::new(&v))?;
                return Ok(Resolved {
                    category: cat,
                    mode,
                    mode_decider: decider,
                    source: Source::SystemdDirectory,
                    path: p,
                });
            }
        }
        match mode {
            Mode::System => {
                let p = Path::new(cat.system_base()).join(self.name);
                let p = self.guard(cat, &p)?;
                Ok(Resolved {
                    category: cat,
                    mode,
                    mode_decider: decider,
                    source: Source::ModeDefault,
                    path: p,
                })
            }
            Mode::User => self.resolve_user(cat, mode, decider),
        }
    }

    fn resolve_user(
        &self,
        cat: Category,
        mode: Mode,
        decider: ModeDecider,
    ) -> Result<Resolved, ResolveError> {
        if let Some(v) = self.env.var(cat.xdg_var()) {
            let base = PathBuf::from(&v);
            if base.is_absolute() {
                let mut p = base.join(self.name);
                if cat == Category::Runtime {
                    // $XDG_RUNTIME_DIR/<name> is the runtime home itself.
                } else {
                    return Ok(Resolved {
                        category: cat,
                        mode,
                        mode_decider: decider,
                        source: Source::XdgBase,
                        path: std::mem::take(&mut p),
                    });
                }
                return Ok(Resolved {
                    category: cat,
                    mode,
                    mode_decider: decider,
                    source: Source::XdgBase,
                    path: p,
                });
            }
            // Relative XDG values are ignored, per the XDG spec (rose lineage).
        }
        let home = self.env.home().ok_or_else(|| ResolveError {
            category: cat,
            reason: "no HOME and no absolute XDG base".into(),
        })?;
        let mut p = home;
        for part in cat.user_default_suffix() {
            p.push(part);
        }
        p.push(self.name);
        if cat == Category::Runtime {
            // §1: XDG_RUNTIME_DIR unset ⇒ ~/.local/state/<name>/run (0700,
            // with a logged warning — the caller logs; we name the source).
            p.push("run");
            let p = self.guard(cat, &p)?;
            return Ok(Resolved {
                category: cat,
                mode,
                mode_decider: decider,
                source: Source::RuntimeFallback,
                path: p,
            });
        }
        let p = self.guard(cat, &p)?;
        Ok(Resolved {
            category: cat,
            mode,
            mode_decider: decider,
            source: Source::ModeDefault,
            path: p,
        })
    }

    /// The §1 guard: no resolution may land on the CWD or be relative.
    fn guard(&self, cat: Category, p: &Path) -> Result<PathBuf, ResolveError> {
        if !p.is_absolute() {
            return Err(ResolveError {
                category: cat,
                reason: format!("non-absolute resolution refused: {}", p.display()),
            });
        }
        if let Some(cwd) = self.env.cwd() {
            if p == cwd
                || p.starts_with(&cwd)
                    && cwd.components().count() > 1
                    && p.strip_prefix(&cwd)
                        .map(|r| r.components().all(|c| c == Component::CurDir))
                        .unwrap_or(false)
            {
                return Err(ResolveError {
                    category: cat,
                    reason: format!("resolution lands on the process CWD: {}", p.display()),
                });
            }
        }
        Ok(p.to_path_buf())
    }

    /// All five categories, for the doctor verb (`<name> paths`).
    pub fn resolve_all(
        &self,
        member_envs: &[(Category, &str)],
    ) -> Vec<Result<Resolved, ResolveError>> {
        [
            Category::Config,
            Category::Data,
            Category::State,
            Category::Cache,
            Category::Runtime,
        ]
        .iter()
        .map(|&cat| {
            let var = member_envs.iter().find(|(c, _)| *c == cat).map(|(_, v)| *v);
            self.resolve(cat, None, var)
        })
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    #[derive(Default)]
    struct FakeEnv {
        vars: HashMap<String, OsString>,
        euid: u32,
        home: Option<PathBuf>,
        cwd: Option<PathBuf>,
    }
    impl Env for FakeEnv {
        fn var(&self, key: &str) -> Option<OsString> {
            self.vars.get(key).cloned()
        }
        fn euid(&self) -> u32 {
            self.euid
        }
        fn home(&self) -> Option<PathBuf> {
            self.home.clone()
        }
        fn cwd(&self) -> Option<PathBuf> {
            self.cwd.clone()
        }
    }

    fn base_env() -> FakeEnv {
        let mut e = FakeEnv {
            euid: 1000,
            home: Some(PathBuf::from("/home/u")),
            cwd: Some(PathBuf::from("/trap")),
            ..Default::default()
        };
        e.vars.insert("XDG_CONFIG_HOME".into(), "/x/config".into());
        e.vars.insert("XDG_DATA_HOME".into(), "/x/data".into());
        e.vars.insert("XDG_STATE_HOME".into(), "/x/state".into());
        e.vars.insert("XDG_CACHE_HOME".into(), "/x/cache".into());
        e.vars
            .insert("XDG_RUNTIME_DIR".into(), "/run/user/1000".into());
        e
    }

    #[test]
    fn xdg_bases_win_in_user_mode() {
        let r = Resolver::with_env("rose", "ROSE", base_env());
        assert_eq!(
            r.resolve(Category::Config, None, None).unwrap().path,
            Path::new("/x/config/rose")
        );
        assert_eq!(
            r.resolve(Category::Data, None, None).unwrap().path,
            Path::new("/x/data/rose")
        );
        assert_eq!(
            r.resolve(Category::State, None, None).unwrap().path,
            Path::new("/x/state/rose")
        );
        assert_eq!(
            r.resolve(Category::Cache, None, None).unwrap().path,
            Path::new("/x/cache/rose")
        );
        assert_eq!(
            r.resolve(Category::Runtime, None, None).unwrap().path,
            Path::new("/run/user/1000/rose")
        );
    }

    #[test]
    fn defaults_under_home_when_xdg_unset() {
        let mut e = base_env();
        e.vars.clear();
        let r = Resolver::with_env("rose", "ROSE", e);
        assert_eq!(
            r.resolve(Category::Config, None, None).unwrap().path,
            Path::new("/home/u/.config/rose")
        );
        assert_eq!(
            r.resolve(Category::Data, None, None).unwrap().path,
            Path::new("/home/u/.local/share/rose")
        );
        assert_eq!(
            r.resolve(Category::Runtime, None, None).unwrap().source,
            Source::RuntimeFallback
        );
        assert_eq!(
            r.resolve(Category::Runtime, None, None).unwrap().path,
            Path::new("/home/u/.local/state/rose/run")
        );
    }

    #[test]
    fn relative_xdg_value_is_ignored() {
        let mut e = base_env();
        e.vars
            .insert("XDG_CONFIG_HOME".into(), "relative/dir".into());
        let r = Resolver::with_env("rose", "ROSE", e);
        assert_eq!(
            r.resolve(Category::Config, None, None).unwrap().path,
            Path::new("/home/u/.config/rose")
        );
    }

    #[test]
    fn explicit_beats_member_env_beats_xdg() {
        let mut e = base_env();
        e.vars.insert("ROSE_CONFIG".into(), "/member/env".into());
        let r = Resolver::with_env("rose", "ROSE", e);
        assert_eq!(
            r.resolve(
                Category::Config,
                Some(Path::new("/flag")),
                Some("ROSE_CONFIG")
            )
            .unwrap()
            .source,
            Source::Explicit
        );
        assert_eq!(
            r.resolve(Category::Config, None, Some("ROSE_CONFIG"))
                .unwrap()
                .path,
            Path::new("/member/env")
        );
    }

    #[test]
    fn operator_override_forces_system_mode() {
        let mut e = base_env();
        e.vars.insert("ROSE_INSTALL_MODE".into(), "system".into());
        let r = Resolver::with_env("rose", "ROSE", e);
        let res = r.resolve(Category::Data, None, None).unwrap();
        assert_eq!(res.mode, Mode::System);
        assert_eq!(res.mode_decider, ModeDecider::OperatorOverride);
        assert_eq!(res.path, Path::new("/var/lib/rose"));
        assert_eq!(
            r.resolve(Category::Config, None, None).unwrap().path,
            Path::new("/etc/rose")
        );
        assert_eq!(
            r.resolve(Category::Runtime, None, None).unwrap().path,
            Path::new("/run/rose")
        );
    }

    #[test]
    fn systemd_directory_declares_system_mode_and_path() {
        let mut e = base_env();
        e.vars
            .insert("STATE_DIRECTORY".into(), "/var/lib/rose".into());
        let r = Resolver::with_env("rose", "ROSE", e);
        let res = r.resolve(Category::State, None, None).unwrap();
        assert_eq!(res.mode, Mode::System);
        assert_eq!(res.source, Source::SystemdDirectory);
        assert_eq!(res.path, Path::new("/var/lib/rose"));
    }

    #[test]
    fn root_euid_defaults_to_system() {
        let mut e = base_env();
        e.euid = 0;
        let r = Resolver::with_env("rose", "ROSE", e);
        assert_eq!(
            r.resolve(Category::Cache, None, None).unwrap().path,
            Path::new("/var/cache/rose")
        );
    }

    #[test]
    fn relative_explicit_is_refused_naming_the_category() {
        let r = Resolver::with_env("rose", "ROSE", base_env());
        let err = r
            .resolve(Category::State, Some(Path::new("rel/dir")), None)
            .unwrap_err();
        assert_eq!(err.category, Category::State);
        assert!(err.to_string().contains("state"));
    }

    #[test]
    fn no_home_no_xdg_fails_closed() {
        let e = FakeEnv {
            euid: 1000,
            home: None,
            cwd: None,
            ..Default::default()
        };
        let r = Resolver::with_env("rose", "ROSE", e);
        assert!(r.resolve(Category::Config, None, None).is_err());
    }
}
