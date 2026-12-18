# RON Reference Module — Detail

Detail for `TIGER_STYLE_RON.md`: the reference document and harness.
Open when copying the parse/validate/round-trip shape into a loader.

The reference is a bounded job-runner configuration document and the
Rust harness that loads it. The document states its bounds as data
(the loader enforces its own, separately); every limit in the text is
one the harness's types can hold, `fallback_endpoint` names an entry
of `endpoints`, and absence is explicit: `notes: None`, never omitted.

```ron
// Bounded job-runner configuration; the reference document for the
// Tiger Style RON guide. Every value here is checked by the harness.
(
    schema_version: 1,
    job_name: "nightly-report",
    limits: (
        input_bytes_max: 1048576,
        item_count_max: 1024,
        timeout_ms_max: 30000,
    ),
    retry: (
        attempts_max: 3,
        backoff_ms: 250,
    ),
    endpoints: [
        ("ingest", "https://example.invalid/ingest"),
        ("archive", "https://example.invalid/archive"),
    ],
    features: {
        "audit": true,
        "compress": false,
    },
    fallback_endpoint: Some("ingest"),
    notes: None,
)
```

The harness (complete; `ron = "0.12"`, `serde` with `derive`): parse
into owned structs, assert three contract points, re-emit with the
pinned pretty configuration, parse again, and require equality — the
round-trip gate in executable form.

```rust
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Deserialize, PartialEq, Serialize)]
struct Limits {
    input_bytes_max: u64,
    item_count_max: u32,
    timeout_ms_max: u64,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
struct Retry {
    attempts_max: u32,
    backoff_ms: u64,
}

#[derive(Debug, Deserialize, PartialEq, Serialize)]
struct JobConfig {
    schema_version: u32,
    job_name: String,
    limits: Limits,
    retry: Retry,
    endpoints: Vec<(String, String)>,
    features: BTreeMap<String, bool>,
    fallback_endpoint: Option<String>,
    notes: Option<String>,
}

fn main() {
    let text = std::fs::read_to_string("ref.ron").expect("read ref.ron");
    let parsed: JobConfig = ron::from_str(&text).expect("parse ref.ron");
    assert_eq!(parsed.schema_version, 1);
    assert_eq!(parsed.limits.item_count_max, 1024);
    assert_eq!(parsed.fallback_endpoint.as_deref(), Some("ingest"));
    assert_eq!(parsed.notes, None);
    let config = ron::ser::PrettyConfig::new().struct_names(true);
    let pretty = ron::ser::to_string_pretty(&parsed, config).expect("serialize pretty");
    let reparsed: JobConfig = ron::from_str(&pretty).expect("reparse pretty");
    assert_eq!(parsed, reparsed);
    println!("ron harness: round-trip OK");
}
```

Run on the house toolchain (cargo 1.99, `ron` 0.12 as resolved by the
lockfile): `cargo run --release` prints `ron harness: round-trip OK`.
This is a deliberately small reference for the parse/validate/round-trip
contract, not a claim to implement the filesystem or reload policies
described in the guide; a production loader replaces the `expect` calls
with the two error families (parse vs domain) and adds the byte bound.
