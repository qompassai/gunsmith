//! The signature registry, as data.
//!
//! The registry ships as `registry.tsv` at the crate root and is
//! embedded at build time. It is the single source of truth for each
//! signature's tier and stack applicability; the matchers in
//! `scan.rs` are keyed by the registry's pattern-class strings. A
//! signature whose pattern class has no matcher is a build-time
//! defect caught by the registry integrity test, never a silent gap.

use crate::InputError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tier {
    Must,
    Drift,
    Taste,
}

impl Tier {
    pub fn name(self) -> &'static str {
        match self {
            Tier::Must => "must",
            Tier::Drift => "drift",
            Tier::Taste => "taste",
        }
    }
    pub fn weight(self) -> u32 {
        match self {
            Tier::Must => 5,
            Tier::Drift => 2,
            Tier::Taste => 1,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Signature {
    pub id: String,
    pub tier: Tier,
    pub applies: String,
    pub pattern_class: String,
    pub evidence: String,
    pub instance: String,
}

#[derive(Debug)]
pub struct Registry {
    sigs: Vec<Signature>,
}

const REGISTRY_TSV: &str = include_str!("../registry.tsv");

impl Registry {
    pub fn load() -> Result<Registry, InputError> {
        let mut sigs = Vec::new();
        for (idx, raw) in REGISTRY_TSV.lines().enumerate() {
            let line = raw.trim_end();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() != 6 {
                return Err(InputError(format!(
                    "registry.tsv line {}: expected 6 tab-separated columns, found {}",
                    idx + 1,
                    cols.len()
                )));
            }
            let tier = match cols[1] {
                "must" => Tier::Must,
                "drift" => Tier::Drift,
                "taste" => Tier::Taste,
                other => {
                    return Err(InputError(format!(
                        "registry.tsv line {}: unknown tier '{other}'",
                        idx + 1
                    )));
                }
            };
            sigs.push(Signature {
                id: cols[0].to_string(),
                tier,
                applies: cols[2].to_string(),
                pattern_class: cols[3].to_string(),
                evidence: cols[4].to_string(),
                instance: cols[5].to_string(),
            });
        }
        if sigs.is_empty() {
            return Err(InputError("registry.tsv: no signatures parsed".to_string()));
        }
        Ok(Registry { sigs })
    }

    pub fn get(&self, id: &str) -> Option<&Signature> {
        self.sigs.iter().find(|s| s.id == id)
    }

    pub fn tier_of(&self, id: &str) -> Tier {
        // Matchers only emit ids present in the registry; a missing
        // id is a build defect (the integrity test pins this), so the
        // fallback is unreachable in a gated build.
        self.get(id).map(|s| s.tier).unwrap_or(Tier::Taste)
    }

    pub fn all(&self) -> &[Signature] {
        &self.sigs
    }

    /// Pattern classes that have a matcher in `scan.rs`. The
    /// integrity test asserts registry == this set, both ways.
    pub fn implemented_classes() -> &'static [&'static str] {
        &[
            "transition-all",
            "focus-outline-removed",
            "zoom-disabled",
            "contrast-below-aa",
            "raw-colour-literal",
            "spacing-off-scale",
            "radius-off-scale",
            "component-reimplemented",
            "entrance-from-hidden",
            "placeholder-copy",
            "repeated-card-grid",
            "type-below-minimum",
            "unresolvable-token",
            "portal-x11-path",
            "portal-service-unwired",
        ]
    }
}
