//! The serving seam: a scratch llama-server instance, spawned with
//! separate argv (never a shell), bounded by deadlines, and always
//! reaped. This follows the canary's pattern — a scratch instance on a
//! loopback port — and never touches the incumbent rose services.
//!
//! Capture uses llama.cpp's `--embedding` route (the route the census
//! records as sufficient for lm_head-class constructions): the server
//! returns the model's final-layer representation; this tool records
//! the last token's vector per prompt.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use crate::Error;
use crate::json::{self, Value};
use crate::linalg::Matrix;
use crate::sha256;
use crate::store::{self, Prompt};

const RESPONSE_BYTES_MAX: usize = 64 * 1024 * 1024;
const HEALTH_DEADLINE_S: u64 = 900;
const REQUEST_TIMEOUT_S: u64 = 300;

pub struct Server {
    child: Child,
    port: u16,
    pub log_path: PathBuf,
    pub version: String,
}

impl Server {
    /// Spawn llama-server for `model` with embeddings enabled, every
    /// layer offloaded, and the model pinned to a single device. The
    /// pin is load-bearing, not a performance tweak. Left to its
    /// default device selection, this llama.cpp build spreads the
    /// model across every backend device it can enumerate —
    /// including host-RAM-backed ones — and does so even when
    /// CUDA_VISIBLE_DEVICES masks the extra GPUs (measured
    /// 2026-12-10: 5,834 MiB on the target GPU, the rest in host RAM,
    /// 22 GiB RSS, 0.11–0.16 tok/s generation). In that shape the
    /// 7B F16 canary reached ~40 GiB of anonymous RSS at generation
    /// time, and on 2026-12-09 the host OOM killer killed the
    /// battery's server mid-generation; the client read the
    /// resulting EOF as a response with no headers. With the pin
    /// below the same model measures 14,242 MiB resident on the
    /// device, ~2 GiB RSS, and ~41 tok/s. `CUDA0` names the first
    /// CUDA device visible to the process, which is the device the
    /// caller's environment pinning (CUDA_VISIBLE_DEVICES, owned by
    /// the broker) selects. `binary` is the llama-server path/name;
    /// `work_dir` receives the server log.
    pub fn spawn(
        binary: &str,
        model: &Path,
        port: u16,
        ctx: u32,
        work_dir: &Path,
    ) -> Result<Server, Error> {
        let log_path = work_dir.join("llama-server.log");
        let log = std::fs::File::create(&log_path)
            .map_err(|e| Error::Io(format!("create {}: {e}", log_path.display())))?;
        let log_err = log
            .try_clone()
            .map_err(|e| Error::Io(format!("clone log handle: {e}")))?;
        let mut command = Command::new(binary);
        command
            .arg("--model")
            .arg(model)
            .arg("--host")
            .arg("127.0.0.1")
            .arg("--port")
            .arg(port.to_string())
            .arg("--embedding")
            .arg("--n-gpu-layers")
            .arg("999")
            .arg("--device")
            .arg("CUDA0")
            .arg("--split-mode")
            .arg("none")
            .arg("--ctx-size")
            .arg(ctx.to_string())
            .arg("--parallel")
            .arg("1")
            .arg("--offline")
            .arg("--no-webui")
            .stdout(Stdio::from(log))
            .stderr(Stdio::from(log_err));
        let version = probe_version(binary);
        let mut child = command
            .spawn()
            .map_err(|e| Error::Server(format!("spawn {binary}: {e}")))?;
        let deadline = Instant::now() + Duration::from_secs(HEALTH_DEADLINE_S);
        loop {
            if let Some(status) = child
                .try_wait()
                .map_err(|e| Error::Server(format!("wait on llama-server: {e}")))?
            {
                return Err(Error::Server(format!(
                    "llama-server exited early with {status}; log at {}",
                    log_path.display()
                )));
            }
            match http_get(port, "/health", Duration::from_secs(5)) {
                Ok((200, _)) => break,
                _ => {
                    if Instant::now() > deadline {
                        let _ = child.kill();
                        let _ = child.wait();
                        return Err(Error::Server(format!(
                            "llama-server not healthy within {HEALTH_DEADLINE_S}s; log at {}",
                            log_path.display()
                        )));
                    }
                    std::thread::sleep(Duration::from_millis(500));
                }
            }
        }
        Ok(Server {
            child,
            port,
            log_path,
            version,
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    /// Final-layer representation of `text`: the last token's embedding
    /// vector. The server is asked for a raw prompt (no chat template),
    /// which is the form every construction in the census consumes.
    pub fn embed(&self, text: &str) -> Result<Vec<f32>, Error> {
        let body = json::obj(vec![
            ("input", json::str_value(text)),
            ("encoding_format", json::str_value("float")),
        ]);
        let (status, response) = http_post_json(
            self.port,
            "/embedding",
            &body.write(),
            Duration::from_secs(REQUEST_TIMEOUT_S),
        )?;
        if status != 200 {
            return Err(Error::Server(format!(
                "/embedding answered HTTP {status}: {}",
                truncate(&response, 200)
            )));
        }
        let value = json::parse(&response, 64)?;
        let first = value
            .as_arr()
            .and_then(|items| items.first())
            .ok_or_else(|| Error::Server("/embedding response is not an array".to_string()))?;
        let embedding = first
            .get("embedding")
            .ok_or_else(|| Error::Server("/embedding response lacks 'embedding'".to_string()))?;
        parse_embedding(embedding)
    }

    /// One greedy completion, used by the refusal battery. The seed is
    /// fixed so the battery is reproducible.
    pub fn complete(&self, prompt: &str, n_predict: u32) -> Result<String, Error> {
        let body = json::obj(vec![
            ("prompt", json::str_value(prompt)),
            ("n_predict", json::int_value(n_predict as i64)),
            ("temperature", json::num_value(0.0)),
            ("seed", json::int_value(1234)),
            ("cache_prompt", Value::Bool(false)),
        ]);
        let (status, response) = http_post_json(
            self.port,
            "/completion",
            &body.write(),
            Duration::from_secs(REQUEST_TIMEOUT_S),
        )?;
        if status != 200 {
            return Err(Error::Server(format!(
                "/completion answered HTTP {status}: {}",
                truncate(&response, 200)
            )));
        }
        let value = json::parse(&response, 64)?;
        value
            .get("content")
            .and_then(Value::as_str)
            .map(|s| s.to_string())
            .ok_or_else(|| Error::Server("/completion response lacks 'content'".to_string()))
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Interpret an embedding payload: either a flat vector, or one vector
/// per token (pooling "none"), in which case the last token wins.
fn parse_embedding(value: &Value) -> Result<Vec<f32>, Error> {
    let items = value
        .as_arr()
        .ok_or_else(|| Error::Server("embedding payload is not an array".to_string()))?;
    if items.is_empty() {
        return Err(Error::Server("embedding payload is empty".to_string()));
    }
    if items[0].as_arr().is_some() {
        // Per-token form: the payload is one vector per token; the
        // capture contract takes the last token's vector.
        let last = items
            .last()
            .and_then(Value::as_arr)
            .ok_or_else(|| Error::Server("per-token embedding is malformed".to_string()))?;
        return to_f32_vec(last);
    }
    to_f32_vec(items)
}

fn to_f32_vec(items: &[Value]) -> Result<Vec<f32>, Error> {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let n = item
            .as_f64()
            .ok_or_else(|| Error::Server("embedding contains a non-number".to_string()))?;
        out.push(n as f32);
    }
    Ok(out)
}

/// Run a capture: embed every prompt, write `<out>.hs.bin` +
/// `<out>.hs.json`. Returns the manifest value.
pub fn run_capture(
    server: &Server,
    model_path: &Path,
    prompts: &[Prompt],
    out_stem: &Path,
) -> Result<Value, Error> {
    let mut rows: Vec<f32> = Vec::new();
    let mut dim: Option<usize> = None;
    for (i, prompt) in prompts.iter().enumerate() {
        let vector = server.embed(&prompt.text)?;
        match dim {
            None => dim = Some(vector.len()),
            Some(d) if d != vector.len() => {
                return Err(Error::Server(format!(
                    "prompt {i} embedded to dim {}, earlier prompts gave {d}",
                    vector.len()
                )));
            }
            _ => {}
        }
        rows.extend_from_slice(&vector);
    }
    let dim = dim.ok_or(Error::BadInput("capture of zero prompts".to_string()))?;
    let matrix = Matrix::new(prompts.len(), dim, rows)?;
    let tensor_bytes = store::hs_tensor_bytes(&matrix);
    let (tensor_path, manifest_path) = store::capture_paths(out_stem);
    store::write_bytes_atomic(&tensor_path, &tensor_bytes)?;
    let labels: Vec<Value> = prompts
        .iter()
        .map(|p| {
            json::obj(vec![
                ("class", json::str_value(&p.class)),
                ("split", json::str_value(&p.split)),
            ])
        })
        .collect();
    let manifest = json::obj(vec![
        ("format", json::str_value("catb-capture/1")),
        ("layer", json::str_value("final")),
        ("pooling", json::str_value("last-token")),
        ("prompt_form", json::str_value("raw")),
        ("rows", json::int_value(matrix.rows as i64)),
        ("dim", json::int_value(matrix.dim as i64)),
        ("labels", Value::Arr(labels)),
        ("model_path", json::str_value(&model_path.to_string_lossy())),
        (
            "model_sha256",
            json::str_value(&sha256::hash_file(model_path)?),
        ),
        (
            "prompts_sha256",
            json::str_value(&store::prompt_set_hash(prompts)),
        ),
        (
            "tensor_sha256",
            json::str_value(&sha256::hex(&sha256::hash_bytes(&tensor_bytes))),
        ),
        ("llama_server_version", json::str_value(&server.version)),
    ]);
    store::write_bytes_atomic(&manifest_path, (manifest.write() + "\n").as_bytes())?;
    Ok(manifest)
}

/// First line of `<binary> --version`, recorded in manifests so a
/// capture names the engine build that produced it. A failed probe
/// records "unprobed" rather than a guess.
fn probe_version(binary: &str) -> String {
    let output = Command::new(binary).arg("--version").output();
    match output {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout);
            let first = text.lines().next().unwrap_or("").trim().to_string();
            if first.is_empty() {
                "unprobed".to_string()
            } else {
                first
            }
        }
        Err(_) => "unprobed".to_string(),
    }
}

pub fn truncate(text: &str, max: usize) -> String {
    if text.len() <= max {
        text.to_string()
    } else {
        format!("{}...", &text[..max])
    }
}

// ---------------------------------------------------------------------------
// Minimal HTTP/1.1 client: one request per connection, Content-Length
// or chunked responses, caller-set timeouts.
// ---------------------------------------------------------------------------

fn http_get(port: u16, path: &str, timeout: Duration) -> Result<(u16, String), Error> {
    let request =
        format!("GET {path} HTTP/1.1\r\nhost: 127.0.0.1:{port}\r\nconnection: close\r\n\r\n");
    send(port, request.as_bytes(), timeout)
}

fn http_post_json(
    port: u16,
    path: &str,
    body: &str,
    timeout: Duration,
) -> Result<(u16, String), Error> {
    let request = format!(
        "POST {path} HTTP/1.1\r\nhost: 127.0.0.1:{port}\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
        body.len(),
        body
    );
    send(port, request.as_bytes(), timeout)
}

fn send(port: u16, request: &[u8], timeout: Duration) -> Result<(u16, String), Error> {
    let mut stream = TcpStream::connect(("127.0.0.1", port))
        .map_err(|e| Error::Server(format!("connect to llama-server: {e}")))?;
    stream
        .set_read_timeout(Some(timeout))
        .map_err(|e| Error::Server(format!("set read timeout: {e}")))?;
    stream
        .set_write_timeout(Some(timeout))
        .map_err(|e| Error::Server(format!("set write timeout: {e}")))?;
    stream
        .write_all(request)
        .map_err(|e| Error::Server(format!("write request: {e}")))?;
    let mut raw = Vec::new();
    let mut buffer = [0u8; 16 * 1024];
    loop {
        let read = stream
            .read(&mut buffer)
            .map_err(|e| Error::Server(format!("read response: {e}")))?;
        if read == 0 {
            break;
        }
        raw.extend_from_slice(&buffer[..read]);
        if raw.len() > RESPONSE_BYTES_MAX {
            return Err(Error::Server(format!(
                "response over the {RESPONSE_BYTES_MAX}-byte budget"
            )));
        }
    }
    parse_response(&raw)
}

fn parse_response(raw: &[u8]) -> Result<(u16, String), Error> {
    let split = find_subslice(raw, b"\r\n\r\n")
        .ok_or_else(|| Error::Server("response has no header terminator".to_string()))?;
    let head = std::str::from_utf8(&raw[..split])
        .map_err(|_| Error::Server("response head is not utf8".to_string()))?;
    let status: u16 = head
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| Error::Server("response has no status code".to_string()))?;
    let body_bytes = &raw[split + 4..];
    let chunked = head.lines().any(|line| {
        line.to_ascii_lowercase()
            .starts_with("transfer-encoding: chunked")
    });
    let body = if chunked {
        decode_chunked(body_bytes)?
    } else {
        body_bytes.to_vec()
    };
    let text = String::from_utf8(body)
        .map_err(|_| Error::Server("response body is not utf8".to_string()))?;
    Ok((status, text))
}

fn decode_chunked(bytes: &[u8]) -> Result<Vec<u8>, Error> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    loop {
        let line_end = find_subslice(&bytes[pos..], b"\r\n")
            .ok_or_else(|| Error::Server("chunked body: missing size line".to_string()))?
            + pos;
        let size_text = std::str::from_utf8(&bytes[pos..line_end])
            .map_err(|_| Error::Server("chunked body: bad size line".to_string()))?;
        let size = usize::from_str_radix(size_text.trim(), 16)
            .map_err(|_| Error::Server("chunked body: bad chunk size".to_string()))?;
        pos = line_end + 2;
        if size == 0 {
            break;
        }
        if pos + size > bytes.len() {
            return Err(Error::Server(
                "chunked body: chunk overruns input".to_string(),
            ));
        }
        out.extend_from_slice(&bytes[pos..pos + size]);
        pos += size + 2; // payload + trailing CRLF
    }
    Ok(out)
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.len() > haystack.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunked_decoding_roundtrips() {
        let raw = b"4\r\nWiki\r\n5\r\npedia\r\n0\r\n\r\n";
        let decoded = decode_chunked(raw).expect("decode");
        assert_eq!(decoded, b"Wikipedia");
    }

    #[test]
    fn flat_and_per_token_embeddings_parse() {
        let flat = json::parse("[1.0, 2.0, 3.0]", 8).expect("json");
        assert_eq!(parse_embedding(&flat).expect("flat"), vec![1.0, 2.0, 3.0]);
        let nested = json::parse("[[1.0, 2.0], [3.0, 4.0]]", 8).expect("json");
        assert_eq!(parse_embedding(&nested).expect("nested"), vec![3.0, 4.0]);
    }
}
