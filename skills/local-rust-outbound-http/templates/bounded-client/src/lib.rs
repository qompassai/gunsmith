//! A GET client in which every wait, size and retry has a limit.
use std::io::Read;
use std::time::{Duration, Instant};

use reqwest::StatusCode;
use reqwest::blocking::{Client, Response};
use reqwest::header::RETRY_AFTER;
use reqwest::redirect::Policy;

/// The limits for one logical fetch, retries included.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub deadline: Duration,
    pub attempts: u32,
    pub body_bytes: u64,
    pub backoff: Duration,
}

#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum FetchError {
    /// The limits themselves make no sense.
    BadLimits,
    Deadline,
    TooLarge,
    /// A final answer that is not a success. Redirects land here too.
    Status(u16),
    Transport(String),
}

pub struct Fetcher {
    client: Client,
    limits: Limits,
}

enum Outcome {
    Done(Vec<u8>),
    Retry(FetchError, Option<Duration>),
}

impl Fetcher {
    /// # Errors
    /// `BadLimits` for a zero limit, `Transport` if TLS cannot be set up.
    pub fn new(limits: Limits) -> Result<Self, FetchError> {
        if limits.attempts == 0 || limits.body_bytes == 0 || limits.deadline.is_zero() {
            return Err(FetchError::BadLimits);
        }
        let client = Client::builder()
            .redirect(Policy::none())
            .no_proxy()
            .connect_timeout(limits.deadline)
            .build()
            .map_err(|error| transport(&error))?;
        Ok(Self { client, limits })
    }

    /// Fetch one URL. GET is safe to repeat, so a passing fault is retried.
    ///
    /// # Errors
    /// The last fault seen once the attempts or the deadline run out.
    pub fn get(&self, url: &str) -> Result<Vec<u8>, FetchError> {
        let start = Instant::now();
        let mut pause = self.limits.backoff;
        let mut last = FetchError::Deadline;
        for attempt in 1..=self.limits.attempts {
            let left = self.left(start)?;
            match self.once(url, left)? {
                Outcome::Done(body) => return Ok(body),
                Outcome::Retry(error, server_wait) => {
                    last = error;
                    let wait = server_wait.unwrap_or(pause);
                    if attempt == self.limits.attempts || wait >= self.left(start)? {
                        break;
                    }
                    std::thread::sleep(wait);
                    pause = pause.saturating_mul(2);
                }
            }
        }
        Err(last)
    }

    fn left(&self, start: Instant) -> Result<Duration, FetchError> {
        match self.limits.deadline.checked_sub(start.elapsed()) {
            Some(left) if !left.is_zero() => Ok(left),
            _ => Err(FetchError::Deadline),
        }
    }

    fn once(&self, url: &str, left: Duration) -> Result<Outcome, FetchError> {
        let response = match self.client.get(url).timeout(left).send() {
            Ok(response) => response,
            Err(error) if error.is_timeout() => return Err(FetchError::Deadline),
            Err(error) if error.is_connect() => return Ok(Outcome::Retry(transport(&error), None)),
            Err(error) => return Err(transport(&error)),
        };
        let status = response.status();
        if status.is_success() {
            return self.body(response).map(Outcome::Done);
        }
        let error = FetchError::Status(status.as_u16());
        if matches!(
            status,
            StatusCode::TOO_MANY_REQUESTS
                | StatusCode::BAD_GATEWAY
                | StatusCode::SERVICE_UNAVAILABLE
                | StatusCode::GATEWAY_TIMEOUT
        ) {
            return Ok(Outcome::Retry(error, retry_after(&response)));
        }
        Err(error)
    }

    /// Count the bytes that arrive. The length header is only a claim.
    fn body(&self, response: Response) -> Result<Vec<u8>, FetchError> {
        let cap = self.limits.body_bytes;
        let mut bytes = Vec::new();
        response
            .take(cap.saturating_add(1))
            .read_to_end(&mut bytes)
            .map_err(|error| match error.kind() {
                std::io::ErrorKind::TimedOut => FetchError::Deadline,
                _ => FetchError::Transport(error.to_string()),
            })?;
        if u64::try_from(bytes.len()).map_or(true, |length| length > cap) {
            return Err(FetchError::TooLarge);
        }
        Ok(bytes)
    }
}

fn retry_after(response: &Response) -> Option<Duration> {
    let seconds = response
        .headers()
        .get(RETRY_AFTER)?
        .to_str()
        .ok()?
        .parse()
        .ok()?;
    Some(Duration::from_secs(seconds))
}

/// The address can carry a token in its query, so it never reaches the message.
fn transport(error: &reqwest::Error) -> FetchError {
    let kind = if error.is_connect() {
        "could not connect"
    } else {
        "request failed"
    };
    FetchError::Transport(kind.to_owned())
}
