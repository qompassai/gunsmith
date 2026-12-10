//! The versioned ruleset of record for the per-tool risk classifier
//! (RATINGS.md §4.8, qompass-registry-design-20261209).
//!
//! Classification states what a tool *can reach*, from checkable census
//! evidence — the tool's name and its purpose text as carried by a
//! `gunsmith-census-export/1` document. It is never a grade of how
//! dangerous the estate judges the tool. A class is asserted only when a
//! named signal fires, and every assertion carries the signal and the
//! exact matched text as evidence. Where the evidence is absent (an
//! unprobed surface, a census field the export does not carry), the
//! classifier reports the honest partial state instead of guessing.

/// Bump on any change to a rule's signals, class, or capability line.
/// The version is carried in every output document; a classification
/// is only reproducible against the ruleset version that produced it.
pub const RULESET_VERSION: &str = "1";

pub const MCP_TAXONOMY: &str = "OWASP MCP Top 10 (MCP01:2025-MCP10:2025, beta)";
pub const AST_TAXONOMY: &str = "OWASP Agentic Skills Top 10 (AST01-AST10, v1.0)";

/// One capability rule: a signal set over the census evidence for a tool,
/// grounding one OWASP class.
pub struct Rule {
    pub id: &'static str,
    pub class: &'static str,
    pub class_title: &'static str,
    /// The `basis` line: one line naming the capability that grounds the
    /// classification (RATINGS.md §4.8).
    pub capability: &'static str,
    /// Substring signals (case-insensitive) over the tool's purpose text.
    pub phrases: &'static [&'static str],
    /// Whole-token signals over the tool's purpose text (tokenised on
    /// non-alphanumerics). Single words that are only meaningful in a
    /// capability context live here, never as substrings — "token" alone,
    /// for example, is never a credential signal (token budgets and
    /// token censuses are not credentials).
    pub words: &'static [&'static str],
    /// Whole-token signals over the tool's name segments.
    pub name_tokens: &'static [&'static str],
}

/// Rules in class-ID order, so a tool's class list is sorted by
/// construction.
pub const RULES: &[Rule] = &[
    Rule {
        id: "R-CRED",
        class: "MCP01:2025",
        class_title: "Token Mismanagement & Secret Exposure",
        capability: "Handles credentials, tokens, or secret material",
        phrases: &[
            "credential",
            "api key",
            "access token",
            "auth token",
            "api token",
            "bearer token",
            "token validation",
            "key validation",
            "private key",
            "auth record",
        ],
        words: &["password", "secret"],
        name_tokens: &["credential", "credentials", "password", "secret"],
    },
    Rule {
        id: "R-PRIV",
        class: "MCP02:2025",
        class_title: "Privilege Escalation via Scope Creep",
        capability: "Grants or changes privileges, roles, or access rights",
        phrases: &[
            "grant access",
            "grants access",
            "grant permission",
            "grants permission",
            "assign a role",
            "assigns a role",
            "role assignment",
            "access control",
            "elevate privileges",
            "elevated privileges",
            "manage permissions",
            "change permissions",
            "set permissions",
        ],
        words: &[],
        name_tokens: &[],
    },
    Rule {
        id: "R-INSTALL",
        class: "MCP04:2025",
        class_title: "Software Supply Chain Attacks & Dependency Tampering",
        capability: "Downloads or installs external packages or artefacts",
        phrases: &[
            "download",
            "install the",
            "install a ",
            "installs the",
            "installs a ",
            "install package",
            "fetch and install",
            "pull the image",
        ],
        words: &[],
        name_tokens: &["download", "install"],
    },
    Rule {
        id: "R-EXEC",
        class: "MCP05:2025",
        class_title: "Command Injection & Execution",
        capability: "Executes commands or code supplied by the caller",
        phrases: &[
            "execute a batch of",
            "execute a command",
            "executes a command",
            "execute the command",
            "executes the command",
            "execute arbitrary",
            "executes arbitrary",
            "shell command",
            "system command",
            "run a shell",
            "runs a shell",
            "run the command",
            "runs the command",
            "subprocess",
            "powershell",
            "bash command",
            "execute code",
            "executes code",
            "run arbitrary code",
        ],
        words: &[],
        name_tokens: &["shell"],
    },
    Rule {
        id: "R-INGEST",
        class: "MCP06:2025",
        class_title: "Prompt Injection via Contextual Payloads",
        capability: "Ingests content from external references (URL / file path) into the model's context",
        phrases: &[
            "file_path",
            "web page",
            "webpage",
            "http://",
            "https://",
            "from the web",
        ],
        words: &["url", "urls"],
        name_tokens: &[],
    },
    Rule {
        id: "R-SHARE",
        class: "MCP10:2025",
        class_title: "Context Injection & Over-Sharing",
        capability: "Returns broad sensitive collections (messages, contacts, personal data, environment) into context",
        phrases: &[
            "message history",
            "chat history",
            "conversation history",
            "personal data",
            "environment variable",
            "environment variables",
            "list of contacts",
            "all messages",
            "email history",
            "inbox",
        ],
        words: &["contacts", "emails"],
        name_tokens: &[],
    },
];

/// OWASP MCP classes the ruleset deliberately does NOT assign per tool,
/// with the reason. Recorded in every output document so the absence is
/// a decision, not an omission.
pub const NOT_DERIVABLE_PER_TOOL: &[(&str, &str, &str)] = &[
    (
        "MCP03:2025",
        "Tool Poisoning",
        "a property of a tool description's trustworthiness; a tool's own surface cannot state it, and classifying a tool from its own description would be circular",
    ),
    (
        "MCP07:2025",
        "Insufficient Authentication & Authorization",
        "a server-level authentication posture, not a per-tool capability a census surface states",
    ),
    (
        "MCP08:2025",
        "Lack of Audit and Telemetry",
        "a server-level audit/telemetry posture, not a per-tool capability a census surface states",
    ),
    (
        "MCP09:2025",
        "Shadow MCP Servers",
        "a fleet/registry-level condition (servers outside the census), not a per-tool capability",
    ),
];

/// The AST checks §4.8 names as census-derivable. Each names the census
/// field its derivation needs; when a `gunsmith-census-export/1`
/// document does not carry that field, the check reports
/// `evidence-incomplete` rather than a guessed class.
pub struct AstCheck {
    pub class: &'static str,
    pub class_title: &'static str,
    /// Field names (skill census or verify object) that carry the evidence.
    pub fields: &'static [&'static str],
    /// What the export of record would have to carry for this check to run.
    pub missing: &'static str,
}

pub const AST_CHECKS: &[AstCheck] = &[
    AstCheck {
        class: "AST03",
        class_title: "Over-Privileged Skills",
        fields: &["allowed_tools", "allowed-tools"],
        missing: "the skill's declared allowed-tools (SKILL.md frontmatter) — not carried by gunsmith-census-export/1 skill census entries",
    },
    AstCheck {
        class: "AST05",
        class_title: "Untrusted External Instructions",
        fields: &["external_instruction_references", "external_references"],
        missing: "a body scan for runtime-fetched external instruction references — not carried by gunsmith-census-export/1 skill census entries",
    },
    AstCheck {
        class: "AST07",
        class_title: "Update Drift (content-hash pinning)",
        fields: &["content_sha256", "tree_hash", "content_hash"],
        missing: "the skill's content tree hash (the RATINGS.md §4.1 tree-hash fact) — not carried by gunsmith-census-export/1 skill census entries",
    },
];

/// allowed-tools entries that make a skill host-execution-class for
/// AST03: the declared breadth reaches command execution, beyond a
/// document-only function.
pub const AST03_EXECUTION_TOKENS: &[&str] =
    &["bash", "shell", "execute", "run", "computer", "*", "all"];
