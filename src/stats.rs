//! Aggregation of log entries into summary statistics.

use std::collections::HashMap;
use std::io::BufRead;

use crate::parser::{Level, parse_line};

/// Source name used by [`Stats::add_reader`] and [`Stats::add_line`] when the
/// caller does not supply one.
pub const DEFAULT_SOURCE: &str = "<input>";

/// A line that could not be parsed, kept when malformed-line collection is
/// enabled (see [`Stats::with_malformed`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Malformed {
    /// Name of the file (or `<stdin>`) the line came from.
    pub source: String,
    /// 1-based line number within `source`, counting blank lines.
    pub line_no: usize,
    /// Why parsing failed.
    pub reason: String,
    /// The offending line, trimmed.
    pub text: String,
}

/// Running statistics over a stream of log lines.
#[derive(Debug, Default)]
pub struct Stats {
    /// Every non-empty line seen, valid or not.
    pub total_lines: usize,
    /// Lines that could not be parsed.
    pub malformed: usize,
    /// Valid lines dropped by the minimum-level filter.
    pub filtered_out: usize,
    /// Count of entries per level (after filtering).
    pub level_counts: HashMap<Level, usize>,
    /// How often each ERROR message occurred.
    error_messages: HashMap<String, usize>,
    pub first_timestamp: Option<String>,
    pub last_timestamp: Option<String>,
    /// Details of malformed lines; only filled when collection is enabled.
    pub malformed_lines: Vec<Malformed>,
    collect_malformed: bool,
    min_level: Option<Level>,
}

impl Stats {
    /// Creates empty stats. Entries below `min_level` (if given) are not counted.
    #[must_use]
    pub fn new(min_level: Option<Level>) -> Self {
        Stats {
            min_level,
            ..Default::default()
        }
    }

    /// Enables or disables keeping the details of each malformed line.
    /// Off by default so memory use stays independent of input size.
    #[must_use]
    pub fn with_malformed(mut self, collect: bool) -> Self {
        self.collect_malformed = collect;
        self
    }

    /// Whether malformed-line details are being collected.
    #[must_use]
    pub fn collects_malformed(&self) -> bool {
        self.collect_malformed
    }

    /// Feeds a single raw line into the statistics.
    pub fn add_line(&mut self, line: &str) {
        self.add_line_at(DEFAULT_SOURCE, 0, line);
    }

    fn add_line_at(&mut self, source: &str, line_no: usize, line: &str) {
        if line.trim().is_empty() {
            return;
        }
        self.total_lines += 1;

        let entry = match parse_line(line) {
            Ok(entry) => entry,
            Err(err) => {
                self.malformed += 1;
                if self.collect_malformed {
                    self.malformed_lines.push(Malformed {
                        source: source.to_string(),
                        line_no,
                        reason: err.to_string(),
                        text: line.trim().to_string(),
                    });
                }
                return;
            }
        };

        if self.min_level.is_some_and(|min| entry.level < min) {
            self.filtered_out += 1;
            return;
        }

        *self.level_counts.entry(entry.level).or_default() += 1;

        if entry.level == Level::Error {
            *self
                .error_messages
                .entry(entry.message.to_string())
                .or_default() += 1;
        }

        // ISO-8601 UTC timestamps compare correctly as strings, so files
        // don't need to be sorted.
        update_if(&mut self.first_timestamp, entry.timestamp, |new, old| {
            new < old
        });
        update_if(&mut self.last_timestamp, entry.timestamp, |new, old| {
            new > old
        });
    }

    /// Consumes a reader line by line. See [`Stats::add_reader_named`].
    ///
    /// # Errors
    /// Returns any I/O error from the underlying reader.
    pub fn add_reader<R: BufRead>(&mut self, reader: R) -> std::io::Result<()> {
        self.add_reader_named(DEFAULT_SOURCE, reader)
    }

    /// Consumes a reader line by line, attributing lines to `source`.
    ///
    /// Memory use stays constant regardless of input size (apart from the
    /// distinct error messages kept, and malformed lines if collected).
    /// Bytes that are not valid UTF-8 are replaced with `�` rather than
    /// aborting the run.
    ///
    /// # Errors
    /// Returns any I/O error from the underlying reader.
    pub fn add_reader_named<R: BufRead>(
        &mut self,
        source: &str,
        mut reader: R,
    ) -> std::io::Result<()> {
        let mut buf = Vec::new();
        let mut line_no = 0;
        loop {
            buf.clear();
            if reader.read_until(b'\n', &mut buf)? == 0 {
                return Ok(());
            }
            line_no += 1;
            let bytes = buf.strip_suffix(b"\n").unwrap_or(&buf);
            let bytes = bytes.strip_suffix(b"\r").unwrap_or(bytes);
            let line = String::from_utf8_lossy(bytes);
            self.add_line_at(source, line_no, &line);
        }
    }

    /// Number of entries that passed parsing and filtering.
    #[must_use]
    pub fn counted(&self) -> usize {
        self.level_counts.values().sum()
    }

    /// The `n` most frequent error messages, most frequent first.
    /// Ties are broken alphabetically so output is deterministic.
    #[must_use]
    pub fn top_errors(&self, n: usize) -> Vec<(&str, usize)> {
        let mut errors: Vec<(&str, usize)> = self
            .error_messages
            .iter()
            .map(|(msg, &count)| (msg.as_str(), count))
            .collect();
        errors.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
        errors.truncate(n);
        errors
    }
}

fn update_if(slot: &mut Option<String>, candidate: &str, better: impl Fn(&str, &str) -> bool) {
    match slot {
        Some(current) if !better(candidate, current) => {}
        _ => *slot = Some(candidate.to_string()),
    }
}
