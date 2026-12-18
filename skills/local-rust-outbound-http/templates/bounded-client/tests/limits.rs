//! Each test talks to a real local server that misbehaves in one way.
#![allow(clippy::unwrap_used, clippy::expect_used)]
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use bounded_client::{FetchError, Fetcher, Limits};

const LIMITS: Limits = Limits {
    deadline: Duration::from_millis(1500),
    attempts: 3,
    body_bytes: 1024,
    backoff: Duration::from_millis(20),
};

/// Answer request number n with `replies[n]`, repeating the last one.
fn serve(replies: Vec<String>, hold: Duration) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/", listener.local_addr().unwrap());
    let seen = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&seen);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut request = [0_u8; 2048];
            let _ = stream.read(&mut request);
            let n = count.fetch_add(1, Ordering::SeqCst);
            std::thread::sleep(hold);
            let reply = replies.get(n).or_else(|| replies.last()).unwrap();
            let _ = stream.write_all(reply.as_bytes());
        }
    });
    (address, seen)
}

fn reply(head: &str, body: &str) -> String {
    format!("HTTP/1.1 {head}\r\nConnection: close\r\n\r\n{body}")
}

fn get(replies: Vec<String>) -> (Result<Vec<u8>, FetchError>, usize) {
    let (url, seen) = serve(replies, Duration::ZERO);
    let result = Fetcher::new(LIMITS).unwrap().get(&url);
    (result, seen.load(Ordering::SeqCst))
}

#[test]
fn a_good_answer_takes_one_request() {
    assert_eq!(
        get(vec![reply("200 OK", "tide")]),
        (Ok(b"tide".to_vec()), 1)
    );
}

#[test]
fn a_body_of_exactly_the_limit_is_accepted() {
    let (result, _) = get(vec![reply("200 OK", &"x".repeat(1024))]);
    assert_eq!(result.unwrap().len(), 1024);
}

#[test]
fn a_passing_fault_is_retried() {
    let (result, seen) = get(vec![reply("503 Busy", ""), reply("200 OK", "tide")]);
    assert_eq!((result, seen), (Ok(b"tide".to_vec()), 2));
}

#[test]
fn one_byte_over_the_limit_is_refused() {
    assert_eq!(
        get(vec![reply("200 OK", &"x".repeat(1025))]).0,
        Err(FetchError::TooLarge)
    );
}

#[test]
fn a_redirect_is_not_followed() {
    let (url, seen) = serve(vec![reply("200 OK", "secret")], Duration::ZERO);
    let (result, _) = get(vec![reply(&format!("302 Found\r\nLocation: {url}"), "")]);
    assert_eq!(
        (result, seen.load(Ordering::SeqCst)),
        (Err(FetchError::Status(302)), 0)
    );
}

#[test]
fn a_refusal_is_not_retried() {
    assert_eq!(
        get(vec![reply("401 No", "")]),
        (Err(FetchError::Status(401)), 1)
    );
}

#[test]
fn retries_stop_at_the_attempt_limit() {
    assert_eq!(
        get(vec![reply("503 Busy", "")]),
        (Err(FetchError::Status(503)), 3)
    );
}

#[test]
fn a_server_cannot_make_the_client_wait_past_its_deadline() {
    let start = Instant::now();
    let (result, seen) = get(vec![reply("429 Slow\r\nRetry-After: 86400", "")]);
    assert_eq!((result, seen), (Err(FetchError::Status(429)), 1));
    assert!(start.elapsed() < LIMITS.deadline);
}

#[test]
fn a_silent_server_hits_the_deadline() {
    let (url, _) = serve(vec![reply("200 OK", "late")], Duration::from_secs(5));
    let start = Instant::now();
    assert_eq!(
        Fetcher::new(LIMITS).unwrap().get(&url),
        Err(FetchError::Deadline)
    );
    assert!(start.elapsed() < Duration::from_secs(3));
}

#[test]
fn an_error_message_does_not_repeat_the_address() {
    let result = Fetcher::new(LIMITS)
        .unwrap()
        .get("http://127.0.0.1:1/?token=hunter2");
    assert!(!format!("{result:?}").contains("hunter2"));
}

#[test]
fn limits_of_zero_are_refused() {
    assert!(matches!(
        Fetcher::new(Limits {
            attempts: 0,
            ..LIMITS
        }),
        Err(FetchError::BadLimits)
    ));
}
