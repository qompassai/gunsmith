//! Token evidence: definitions harvested from token files, the
//! lock's palette, and the checked files themselves.
//!
//! What counts as a *token* (the surface's declared system):
//!
//! - every definition in a file passed with `--tokens`;
//! - CSS custom properties defined inside a `:root` block in a
//!   checked file;
//! - properties of a Slint `global` (the theme singleton) in a
//!   checked file;
//! - the lock's own palette values.
//!
//! A custom property defined anywhere else is a *local variable*:
//! it resolves `var()` references (so resolved values are what get
//! checked), but its literal value is not exempt from the
//! raw-literal signature — moving a value into a local variable is
//! not joining the token system.

use crate::lock::{Lock, find_hexes};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarvestMode {
    TokenFile,
    CheckedFile,
}

#[derive(Debug, Clone)]
pub struct TokenDef {
    /// Lookup key: `--name` for CSS custom properties, bare
    /// property name for Slint globals, empty for lock palette rows
    /// (those are evidence for values/roles, not referenceable).
    pub key: String,
    pub value: String,
    pub hex: Option<String>,
    pub path: String,
    pub line: usize,
    /// Role-bearing text (the def's name plus any lock prose).
    pub label: String,
    pub is_token: bool,
}

#[derive(Debug, Default)]
pub struct TokenSet {
    pub defs: Vec<TokenDef>,
}

impl TokenSet {
    pub fn new() -> TokenSet {
        TokenSet { defs: Vec::new() }
    }

    pub fn harvest_lock(&mut self, lock: &Lock) {
        for entry in &lock.palette {
            if let Some(hex) = &entry.hex {
                self.defs.push(TokenDef {
                    key: String::new(),
                    value: hex.clone(),
                    hex: Some(hex.clone()),
                    path: lock.path.clone(),
                    line: entry.line,
                    label: entry.text.clone(),
                    is_token: true,
                });
            }
        }
    }

    pub fn harvest(&mut self, path: &str, text: &str, mode: HarvestMode) {
        let lower_path = path.to_ascii_lowercase();
        if lower_path.ends_with(".slint") {
            self.harvest_slint(path, text, mode);
        } else {
            self.harvest_css(path, text, mode);
        }
    }

    fn harvest_css(&mut self, path: &str, text: &str, mode: HarvestMode) {
        let stripped = strip_css_comments(text);
        let mut in_root = false;
        let mut depth = 0i32;
        let mut root_depth = 0i32;
        for (idx, line) in stripped.lines().enumerate() {
            let line_no = idx + 1;
            let trimmed = line.trim();
            if trimmed.contains(":root") && line.contains('{') {
                in_root = true;
                root_depth = depth + 1;
            }
            let is_token_ctx = mode == HarvestMode::TokenFile || in_root;
            for (key, value) in css_var_defs(line) {
                let hex = find_hexes(&value).into_iter().next();
                self.defs.push(TokenDef {
                    key: key.clone(),
                    value: value.clone(),
                    hex,
                    path: path.to_string(),
                    line: line_no,
                    label: key,
                    is_token: is_token_ctx,
                });
            }
            for c in line.chars() {
                match c {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
            }
            if in_root && depth < root_depth {
                in_root = false;
            }
        }
    }

    fn harvest_slint(&mut self, path: &str, text: &str, mode: HarvestMode) {
        let stripped = strip_line_comments(text);
        let mut in_global = false;
        let mut depth = 0i32;
        let mut global_depth = 0i32;
        for (idx, line) in stripped.lines().enumerate() {
            let line_no = idx + 1;
            let trimmed = line.trim();
            if trimmed.starts_with("global ") && line.contains('{') {
                in_global = true;
                global_depth = depth + 1;
            }
            let is_token_ctx = mode == HarvestMode::TokenFile || in_global;
            if is_token_ctx && let Some((key, value)) = slint_property_def(trimmed) {
                let hex = find_hexes(&value).into_iter().next();
                self.defs.push(TokenDef {
                    key: key.clone(),
                    value: value.clone(),
                    hex,
                    path: path.to_string(),
                    line: line_no,
                    label: key,
                    is_token: true,
                });
            }
            for c in line.chars() {
                match c {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
            }
            if in_global && depth < global_depth {
                in_global = false;
            }
        }
    }

    /// Resolve a reference key (`--name` or a Slint property name)
    /// to its first definition, in harvest order (token files, then
    /// the lock, then checked files in input order).
    pub fn resolve(&self, key: &str) -> Option<&TokenDef> {
        self.defs.iter().find(|d| d.key == key)
    }

    pub fn is_defined(&self, key: &str) -> bool {
        self.resolve(key).is_some()
    }

    /// Token (system) definitions carrying a given colour value —
    /// the names DD-05 points at when a raw literal duplicates one.
    pub fn token_names_for_hex(&self, hex: &str) -> Vec<String> {
        let mut names: Vec<String> = self
            .defs
            .iter()
            .filter(|d| d.is_token && d.hex.as_deref() == Some(hex) && !d.key.is_empty())
            .map(|d| d.key.clone())
            .collect();
        names.sort();
        names.dedup();
        names
    }

    /// All token definitions that carry a colour value.
    pub fn colour_defs(&self) -> Vec<&TokenDef> {
        self.defs
            .iter()
            .filter(|d| d.is_token && d.hex.is_some())
            .collect()
    }
}

/// `--name: value` definitions on one line (value up to `;`).
pub fn css_var_defs(line: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let bytes = line.as_bytes();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'-' && bytes[i + 1] == b'-' {
            let start = i;
            let mut end = i + 2;
            while end < bytes.len()
                && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'-' || bytes[end] == b'_')
            {
                end += 1;
            }
            if end < bytes.len() && bytes[end] == b':' {
                let mut vend = end + 1;
                while vend < bytes.len() && bytes[vend] != b';' && bytes[vend] != b'}' {
                    vend += 1;
                }
                let key = line[start..end].to_string();
                let value = line[end + 1..vend].trim().to_string();
                if !value.is_empty() {
                    out.push((key, value));
                }
                i = vend;
                continue;
            }
            i = end;
        } else {
            i += 1;
        }
    }
    out
}

/// A Slint property definition inside a global: `[in|out|in-out]
/// property <type> name: value;` or `property name: value;`.
/// Returns (name, value).
pub fn slint_property_def(trimmed: &str) -> Option<(String, String)> {
    let mut s = trimmed;
    for prefix in ["in-out ", "in ", "out "] {
        if let Some(rest) = s.strip_prefix(prefix) {
            s = rest;
            break;
        }
    }
    let s = s.strip_prefix("property ")?;
    // Optional `<type>` group.
    let s = if let Some(rest) = s.strip_prefix('<') {
        let close = rest.find('>')?;
        rest[close + 1..].trim_start()
    } else {
        s
    };
    // Optional bare type word (e.g. `property color bg: #fff;`).
    let s = match s.split_once(char::is_whitespace) {
        Some((first, rest))
            if !first.contains(':') && !first.ends_with(';') && is_type_word(first) =>
        {
            rest.trim_start()
        }
        _ => s,
    };
    let (name, value) = s.split_once(':')?;
    let name = name.trim();
    if name.is_empty()
        || !name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return None;
    }
    let value = value.trim().trim_end_matches(';').trim().to_string();
    if value.is_empty() {
        return None;
    }
    Some((name.to_string(), value))
}

fn is_type_word(w: &str) -> bool {
    matches!(
        w,
        "color"
            | "brush"
            | "length"
            | "int"
            | "float"
            | "bool"
            | "string"
            | "angle"
            | "duration"
            | "percent"
    )
}

/// Replace `/* ... */` comment bodies with spaces, preserving
/// newlines (and therefore line numbers).
pub fn strip_css_comments(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    let mut in_comment = false;
    while let Some(c) = chars.next() {
        if in_comment {
            if c == '*' && chars.peek() == Some(&'/') {
                chars.next();
                in_comment = false;
                out.push(' ');
                out.push(' ');
            } else if c == '\n' {
                out.push('\n');
            } else {
                out.push(' ');
            }
        } else if c == '/' && chars.peek() == Some(&'*') {
            chars.next();
            in_comment = true;
            out.push(' ');
            out.push(' ');
        } else {
            out.push(c);
        }
    }
    out
}

/// Replace `//` line comments with spaces (Slint / host code),
/// preserving line structure. Strings are not tracked — a `//`
/// inside a string literal would be stripped too; the estate's
/// surfaces do not carry URL literals in checked positions, and the
/// trade is named in the record.
pub fn strip_line_comments(text: &str) -> String {
    text.lines()
        .map(|line| match line.find("//") {
            Some(pos) => {
                let mut s = line[..pos].to_string();
                s.extend(std::iter::repeat_n(' ', line.len() - pos));
                s
            }
            None => line.to_string(),
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// WCAG 2.x contrast ratio between two `#rrggbb` colours, in
/// [1.0, 21.0]. Deterministic f64 arithmetic.
pub fn contrast_ratio(hex_a: &str, hex_b: &str) -> Option<f64> {
    let la = relative_luminance(hex_a)?;
    let lb = relative_luminance(hex_b)?;
    let (hi, lo) = if la >= lb { (la, lb) } else { (lb, la) };
    Some((hi + 0.05) / (lo + 0.05))
}

fn relative_luminance(hex: &str) -> Option<f64> {
    let h = hex.strip_prefix('#')?;
    if h.len() != 6 {
        return None;
    }
    let r = u8::from_str_radix(&h[0..2], 16).ok()?;
    let g = u8::from_str_radix(&h[2..4], 16).ok()?;
    let b = u8::from_str_radix(&h[4..6], 16).ok()?;
    let f = |v: u8| -> f64 {
        let c = v as f64 / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    Some(0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b))
}

/// Role classification for contrast pairing, from a def's label.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Text,
    Background,
    Focus,
    Other,
}

pub fn classify_role(label: &str) -> Role {
    let l = label.to_ascii_lowercase();
    if l.contains("focus") {
        Role::Focus
    } else if l.contains("text") || l.contains("foreground") || l.contains("ink") {
        Role::Text
    } else if l.contains("background")
        || l.contains("surface")
        || l.contains("page")
        || l.contains("canvas")
    {
        Role::Background
    } else {
        Role::Other
    }
}
