//! Parsing of individual log lines.
//!
//! Expected format (one entry per line):
//!
//! ```text
//! 2026-12-06T14:03:22Z ERROR Database connection failed
//! ```

use std::fmt;
use std::str::FromStr;

use serde::Serialize;
use thiserror::Error;

/// Severity level of a log entry, ordered from least to most severe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Level {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

impl Level {
    /// All levels, from most to least severe (the order used in reports).
    pub const ALL_DESC: [Level; 5] = [
        Level::Error,
        Level::Warn,
        Level::Info,
        Level::Debug,
        Level::Trace,
    ];
}

impl FromStr for Level {
    type Err = ParseError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_uppercase().as_str() {
            "TRACE" => Ok(Level::Trace),
            "DEBUG" => Ok(Level::Debug),
            "INFO" => Ok(Level::Info),
            "WARN" | "WARNING" => Ok(Level::Warn),
            "ERROR" => Ok(Level::Error),
            _ => Err(ParseError::UnknownLevel(s.to_string())),
        }
    }
}

impl fmt::Display for Level {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Level::Trace => "TRACE",
            Level::Debug => "DEBUG",
            Level::Info => "INFO",
            Level::Warn => "WARN",
            Level::Error => "ERROR",
        };
        f.pad(s)
    }
}

/// A single successfully parsed log line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogEntry<'a> {
    /// RFC 3339 UTC timestamp (`YYYY-MM-DDTHH:MM:SSZ`). Kept as text because
    /// this fixed-width format sorts chronologically as a plain string.
    pub timestamp: &'a str,
    pub level: Level,
    pub message: &'a str,
}

/// Reasons a line can fail to parse.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParseError {
    #[error("line is empty")]
    Empty,
    #[error("missing field: {0}")]
    MissingField(&'static str),
    #[error("invalid timestamp: {0:?}")]
    InvalidTimestamp(String),
    #[error("unknown log level: {0:?}")]
    UnknownLevel(String),
}

/// Parses one log line. Borrows from the input, so no allocation on success.
pub fn parse_line(line: &str) -> Result<LogEntry<'_>, ParseError> {
    let line = line.trim();
    if line.is_empty() {
        return Err(ParseError::Empty);
    }

    let (timestamp, rest) = split_token(line).ok_or(ParseError::MissingField("level"))?;
    if !is_valid_timestamp(timestamp) {
        return Err(ParseError::InvalidTimestamp(timestamp.to_string()));
    }

    let (level, message) = split_token(rest).ok_or(ParseError::MissingField("message"))?;
    let level = level.parse()?;

    Ok(LogEntry {
        timestamp,
        level,
        message,
    })
}

/// Splits off the first whitespace-separated token, returning `(token, rest)`
/// with `rest` trimmed. Returns `None` if nothing follows the token.
fn split_token(s: &str) -> Option<(&str, &str)> {
    let (head, tail) = s.split_once(char::is_whitespace)?;
    let tail = tail.trim_start();
    (!tail.is_empty()).then_some((head, tail))
}

/// Checks the shape `YYYY-MM-DDTHH:MM:SSZ` and basic value ranges.
fn is_valid_timestamp(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 20 {
        return false;
    }
    let shape_ok = b.iter().enumerate().all(|(i, &c)| match i {
        4 | 7 => c == b'-',
        10 => c == b'T',
        13 | 16 => c == b':',
        19 => c == b'Z',
        _ => c.is_ascii_digit(),
    });
    if !shape_ok {
        return false;
    }
    let num = |range: std::ops::Range<usize>| s[range].parse::<u32>().unwrap_or(u32::MAX);
    (1..=12).contains(&num(5..7))
        && (1..=31).contains(&num(8..10))
        && num(11..13) < 24
        && num(14..16) < 60
        && num(17..19) < 61 // allow leap second
}
