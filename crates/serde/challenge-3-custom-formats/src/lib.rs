use std::fmt;
use std::time::Duration;

/// A job for a task scheduler, as its JSON config describes it.
#[derive(Debug, Clone, PartialEq)]
pub struct Job {
    pub name: String,
    pub timeout: Duration,
    pub retry_delay: Duration,
    pub owner: Email,
    pub color: Color,
    pub checksum: Vec<u8>,
}

/// An email address that passed `Email::try_from`'s checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Email(String);

impl Email {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for Email {
    type Error = InvalidEmail;

    /// Accepts an address with exactly one `@`, something before it, a domain
    /// after it that contains a dot and doesn't start or end with one, and no
    /// whitespace anywhere.
    fn try_from(text: String) -> Result<Self, Self::Error> {
        todo!("check the address {text:?}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvalidEmail(pub String);

impl fmt::Display for InvalidEmail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid email address `{}`", self.0)
    }
}

impl std::error::Error for InvalidEmail {}

/// A color, written as `"#rrggbb"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DurationError(pub String);

impl fmt::Display for DurationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid duration `{}`", self.0)
    }
}

impl std::error::Error for DurationError {}

/// Writes a duration the way job files do, like `1h30m` or `250ms`: hours,
/// minutes, seconds and milliseconds, largest first, leaving out the ones
/// that are zero. Zero is `0s`. Anything below a millisecond is dropped.
pub fn format_duration(duration: Duration) -> String {
    todo!("format {duration:?}")
}

/// Reads a duration written as one or more numbers, each followed by a unit:
/// `h`, `m`, `s` or `ms`, in that order, each unit at most once.
pub fn parse_duration(text: &str) -> Result<Duration, DurationError> {
    todo!("parse the duration {text:?}")
}

/// Parses a job's JSON config.
pub fn parse_job(json: &str) -> Result<Job, serde_json::Error> {
    todo!("parse a job from {} bytes of JSON", json.len())
}

/// The compact JSON config for `job`.
pub fn job_to_json(job: &Job) -> String {
    todo!("write the job {:?} as JSON", job.name)
}
