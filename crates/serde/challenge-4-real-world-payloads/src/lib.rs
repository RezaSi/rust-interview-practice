use std::borrow::Cow;
use std::collections::BTreeMap;

use serde_json::Value;
use serde_json::value::RawValue;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

/// One record of a log export. It borrows from the text it was parsed from
/// wherever it can.
#[derive(Debug, Clone, PartialEq)]
pub struct LogRecord<'a> {
    pub timestamp: u64,
    pub level: Level,
    pub service: &'a str,
    pub message: Cow<'a, str>,
    /// Every other key of the record, with its value.
    pub fields: BTreeMap<String, Value>,
}

/// Parses one record.
pub fn parse_record(line: &str) -> Result<LogRecord<'_>, serde_json::Error> {
    todo!("parse a record from {} bytes of JSON", line.len())
}

/// The records of an export, and the lines that couldn't be read.
#[derive(Debug, Default)]
pub struct Export<'a> {
    pub records: Vec<LogRecord<'a>>,
    /// The line number, counting from 1, and the error message for every
    /// line that isn't a valid record.
    pub errors: Vec<(usize, String)>,
}

/// Reads an export with one JSON record per line, skipping blank lines.
pub fn parse_export(input: &str) -> Export<'_> {
    todo!("read {} lines", input.lines().count())
}

/// How many records of each level an export has, counting every line that is
/// a JSON object with a known `level`, whatever the rest of it looks like.
pub fn count_levels(input: &str) -> BTreeMap<Level, usize> {
    todo!("count the levels in {} lines", input.lines().count())
}

/// A webhook delivery, with its payload exactly as it was sent.
#[derive(Debug)]
pub struct Delivery<'a> {
    pub id: &'a str,
    pub event: &'a str,
    pub payload: &'a RawValue,
}

/// Parses a webhook delivery.
pub fn parse_delivery(json: &str) -> Result<Delivery<'_>, serde_json::Error> {
    todo!("parse a delivery from {} bytes of JSON", json.len())
}
