//! `logscope`: summarize application log files.
//!
//! The library is split into three small modules:
//! - [`parser`] turns a raw line into a typed [`parser::LogEntry`],
//! - [`stats`] aggregates entries in a single streaming pass,
//! - [`report`] renders the result as text or JSON.

pub mod parser;
pub mod report;
pub mod stats;
