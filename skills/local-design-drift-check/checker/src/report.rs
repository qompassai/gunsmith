//! The report: one line per finding (`path:line  message  [id]`),
//! grouped by tier, a kept-as-theirs list, coverage notes for rule
//! classes that could not run, and the score line last — exactly
//! the shape the skill's checker contract specifies. No timestamps,
//! no absolute paths beyond what the caller passed: same tree +
//! same lock + same invocation → byte-identical report.

use crate::registry::Tier;

#[derive(Debug, Clone)]
pub struct Finding {
    pub path: String,
    pub line: usize,
    pub id: String,
    pub tier: Tier,
    pub message: String,
}

#[derive(Debug)]
pub struct Report {
    pub lock_path: String,
    pub findings: Vec<Finding>,
    /// Kept-as-theirs lines: (description, lock path, lock line).
    pub kept: Vec<(String, String, usize)>,
    pub coverage: Vec<String>,
}

impl Report {
    pub fn counts(&self) -> (usize, usize, usize) {
        let mut m = 0;
        let mut d = 0;
        let mut t = 0;
        for f in &self.findings {
            match f.tier {
                Tier::Must => m += 1,
                Tier::Drift => d += 1,
                Tier::Taste => t += 1,
            }
        }
        (m, d, t)
    }

    pub fn score(&self) -> u32 {
        self.findings.iter().map(|f| f.tier.weight()).sum()
    }

    pub fn band(score: u32) -> &'static str {
        match score {
            0 => "clean",
            1..=10 => "light",
            11..=25 => "noticeable",
            _ => "heavy",
        }
    }

    pub fn has_must(&self) -> bool {
        self.findings.iter().any(|f| f.tier == Tier::Must)
    }

    pub fn exit_code(&self) -> i32 {
        if self.has_must() { 1 } else { 0 }
    }

    pub fn render(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("baseline: {}\n", self.lock_path));
        out.push_str("note: static check — reads code, renders nothing; hierarchy, density, and on-screen contrast are rendered-evidence questions\n");
        let mut current_tier: Option<Tier> = None;
        for f in &self.findings {
            if current_tier != Some(f.tier) {
                current_tier = Some(f.tier);
                out.push_str(&format!("[{}]\n", f.tier.name()));
            }
            out.push_str(&format!(
                "{}:{}  {}  [{}]\n",
                f.path, f.line, f.message, f.id
            ));
        }
        if !self.kept.is_empty() {
            out.push_str("[kept as theirs]\n");
            for (desc, path, line) in &self.kept {
                out.push_str(&format!("{path}:{line}  {desc}\n"));
            }
        }
        if !self.coverage.is_empty() {
            out.push_str("[coverage]\n");
            for note in &self.coverage {
                out.push_str(&format!("- {note}\n"));
            }
        }
        let (m, d, t) = self.counts();
        let score = self.score();
        out.push_str(&format!(
            "score: {} ({}) — must {}, drift {}, taste {}\n",
            score,
            Self::band(score),
            m,
            d,
            t
        ));
        out
    }
}
