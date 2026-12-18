//! The design lock (`DESIGN.md`) parser.
//!
//! The lock format is fixed by the local-design-lock skill
//! (`references/lock-format.md`): a `# <Surface> — Design Lock`
//! title, then `## Palette / Type / Space / Shape / Elevation /
//! Platform / Motion / Locked / Rejected / History` sections. This
//! parser is deliberately line-oriented and forgiving about prose:
//! it extracts the machine-checkable facts (palette values and
//! roles, space/shape/type scales, platform service declarations)
//! and treats everything else as declared prose. A file with no
//! recognisable section at all is not a lock — the run refuses it
//! (exit 2), because checking against nothing would be a silent pass.

use crate::InputError;

#[derive(Debug, Clone)]
pub struct PaletteEntry {
    /// Normalised `#rrggbb`, when the line carries a hex value.
    pub hex: Option<String>,
    /// The line's prose (role names live here).
    pub text: String,
    pub line: usize,
}

#[derive(Debug, Clone)]
pub struct PlatformInfo {
    pub section_line: usize,
    /// Declared services: (service name, lock line of declaration).
    pub services: Vec<(String, usize)>,
    /// The lock declares portal mediation for its services.
    pub portal: bool,
}

#[derive(Debug)]
pub struct Lock {
    pub path: String,
    pub palette: Vec<PaletteEntry>,
    /// Every colour value the lock itself declares (palette hexes).
    /// A checked file using one of these is using the surface's own
    /// system — never a raw-literal finding.
    pub declared_colours: Vec<String>,
    pub space_base: Option<f64>,
    pub space_steps: Vec<f64>,
    pub shape_radii: Vec<f64>,
    pub shape_pill: bool,
    pub type_sizes: Vec<f64>,
    pub type_min_px: Option<f64>,
    pub platform: Option<PlatformInfo>,
    /// Lines that declare deliberate "kept as theirs" material
    /// (gradients, blurs, pill shapes, shadows, separation
    /// techniques): (lock line, trimmed text).
    pub kept_candidates: Vec<(usize, String)>,
    pub has_palette: bool,
    pub has_space: bool,
    pub has_shape: bool,
    pub has_type: bool,
}

const KEPT_KEYWORDS: &[&str] = &["gradient", "blur", "pill", "shadow", "separation"];

const KNOWN_SERVICES: &[&str] = &["file chooser", "share", "sharing", "notification"];

impl Lock {
    pub fn parse(path: &str, text: &str) -> Result<Lock, InputError> {
        let mut lock = Lock {
            path: path.to_string(),
            palette: Vec::new(),
            declared_colours: Vec::new(),
            space_base: None,
            space_steps: Vec::new(),
            shape_radii: Vec::new(),
            shape_pill: false,
            type_sizes: Vec::new(),
            type_min_px: None,
            platform: None,
            kept_candidates: Vec::new(),
            has_palette: false,
            has_space: false,
            has_shape: false,
            has_type: false,
        };

        let mut section = String::new();
        let mut platform_services: Vec<(String, usize)> = Vec::new();
        let mut platform_line = 0usize;
        let mut platform_portal = false;
        let mut in_platform = false;

        for (idx, raw) in text.lines().enumerate() {
            let line_no = idx + 1;
            let line = raw.trim_end();
            let trimmed = line.trim();

            let lower = trimmed.to_ascii_lowercase();
            for kw in KEPT_KEYWORDS {
                if lower.contains(kw) {
                    lock.kept_candidates.push((line_no, trimmed.to_string()));
                    break;
                }
            }

            if let Some(rest) = trimmed.strip_prefix("## ") {
                section = rest.trim().to_ascii_lowercase();
                in_platform = section == "platform";
                if in_platform {
                    platform_line = line_no;
                }
                match section.as_str() {
                    "palette" => lock.has_palette = true,
                    "space" => lock.has_space = true,
                    "shape" => lock.has_shape = true,
                    "type" => lock.has_type = true,
                    _ => {}
                }
                continue;
            }
            if trimmed.starts_with("# ") {
                section.clear();
                continue;
            }

            match section.as_str() {
                "palette" => {
                    if trimmed.is_empty() {
                        continue;
                    }
                    let hex = find_hexes(trimmed).into_iter().next();
                    if let Some(h) = &hex {
                        lock.declared_colours.push(h.clone());
                    }
                    lock.palette.push(PaletteEntry {
                        hex,
                        text: trimmed.to_string(),
                        line: line_no,
                    });
                }
                "space" => {
                    let nums = find_numbers(trimmed);
                    if (lower.starts_with("base") || lower.contains("base "))
                        && let Some(n) = nums.first()
                    {
                        lock.space_base = Some(*n);
                    }
                    if lower.contains("steps") {
                        // Numbers after the word "steps" are the scale.
                        if let Some(pos) = lower.find("steps") {
                            let after = &trimmed[pos + "steps".len()..];
                            lock.space_steps.extend(find_numbers(after));
                        }
                    }
                }
                "shape" => {
                    if lower.contains("pill") {
                        lock.shape_pill = true;
                    }
                    lock.shape_radii.extend(find_numbers(trimmed));
                }
                "type" => {
                    let nums = find_numbers(trimmed);
                    lock.type_sizes.extend(nums.iter().copied());
                    if lower.contains("min")
                        && let Some(n) = nums.iter().min_by(|a, b| a.total_cmp(b))
                    {
                        lock.type_min_px = Some(*n);
                    }
                }
                "platform" => {
                    if lower.contains("portal") {
                        platform_portal = true;
                    }
                    // "services: none" (the lock format's explicit
                    // no-services value) declares nothing: if `none`
                    // precedes every service name on the line, the
                    // line names no service.
                    let none_pos = lower.find("none");
                    let first_svc_pos = KNOWN_SERVICES.iter().filter_map(|s| lower.find(s)).min();
                    let line_declares_none = match (none_pos, first_svc_pos) {
                        (Some(n), Some(s)) => n < s,
                        (Some(_), None) => true,
                        _ => false,
                    };
                    if !line_declares_none {
                        for svc in KNOWN_SERVICES {
                            if lower.contains(svc)
                                && !platform_services.iter().any(|(s, _)| s == svc)
                            {
                                platform_services.push((svc.to_string(), line_no));
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        if in_platform || platform_line > 0 {
            lock.platform = Some(PlatformInfo {
                section_line: platform_line,
                services: platform_services,
                portal: platform_portal,
            });
        }

        if lock.type_min_px.is_none() && !lock.type_sizes.is_empty() {
            lock.type_min_px = lock
                .type_sizes
                .iter()
                .copied()
                .min_by(|a, b| a.total_cmp(b));
        }

        if !(lock.has_palette
            || lock.has_space
            || lock.has_shape
            || lock.has_type
            || lock.platform.is_some())
        {
            return Err(InputError(format!(
                "design lock '{path}': no recognisable lock sections (Palette / Type / Space / Shape / Platform) — not a DESIGN.md lock; refusing to check against nothing"
            )));
        }
        Ok(lock)
    }

    /// Is `value` (px) on the lock's spacing scale? On-scale means:
    /// zero, one of the declared steps, or — when only a base is
    /// declared — a whole multiple of the base.
    pub fn space_on_scale(&self, value: f64) -> bool {
        if value == 0.0 {
            return true;
        }
        if self.space_steps.iter().any(|s| approx(*s, value)) {
            return true;
        }
        if self.space_steps.is_empty()
            && let Some(base) = self.space_base
            && base > 0.0
        {
            let q = value / base;
            return approx(q, q.round());
        }
        false
    }

    /// Is `value` (px) on the lock's radius scale? A declared pill
    /// admits the conventional pill values (999px, 50% handled by
    /// the caller as a percentage, which never reaches here).
    pub fn radius_on_scale(&self, value: f64) -> bool {
        if value == 0.0 {
            return true;
        }
        if self.shape_pill && value >= 999.0 {
            return true;
        }
        self.shape_radii.iter().any(|s| approx(*s, value))
    }
}

pub fn approx(a: f64, b: f64) -> bool {
    (a - b).abs() < 0.001
}

/// All hex colour literals in a text fragment, normalised to
/// lowercase `#rrggbb` (`#rgb` expands by digit doubling).
pub fn find_hexes(text: &str) -> Vec<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'#' {
            let start = i + 1;
            let mut end = start;
            while end < bytes.len() && bytes[end].is_ascii_hexdigit() && end - start < 8 {
                end += 1;
            }
            let n = end - start;
            if n == 3 || n == 6 {
                // Boundary: not part of a longer identifier/word.
                let before_ok = i == 0 || !is_ident_byte(bytes[i - 1]);
                let after_ok = end >= bytes.len() || !is_ident_byte(bytes[end]);
                if before_ok && after_ok {
                    let raw = &text[start..end];
                    out.push(normalise_hex(raw));
                    i = end;
                    continue;
                }
            }
            i = end.max(i + 1);
        } else {
            i += 1;
        }
    }
    out
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_' || b == b'-'
}

pub fn normalise_hex(raw: &str) -> String {
    let lower = raw.to_ascii_lowercase();
    if lower.len() == 3 {
        let mut s = String::with_capacity(7);
        s.push('#');
        for c in lower.chars() {
            s.push(c);
            s.push(c);
        }
        s
    } else {
        format!("#{lower}")
    }
}

/// All plain numbers in a fragment (`4`, `4px`, `1.5`, `0.5`).
/// Numbers glued to identifier characters (e.g. `h1`, `v2`) are
/// skipped so prose words do not pollute the scales.
pub fn find_numbers(text: &str) -> Vec<f64> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b.is_ascii_digit() && (i == 0 || !is_ident_byte(bytes[i - 1])) {
            let start = i;
            let mut end = i;
            let mut seen_dot = false;
            while end < bytes.len() {
                let c = bytes[end];
                if c.is_ascii_digit() {
                    end += 1;
                } else if c == b'.' && !seen_dot {
                    seen_dot = true;
                    end += 1;
                } else {
                    break;
                }
            }
            if let Ok(v) = text[start..end].parse::<f64>() {
                out.push(v);
            }
            i = end.max(start + 1);
        } else {
            i += 1;
        }
    }
    out
}
