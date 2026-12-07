//! Rendering of [`Stats`] as human-readable text or JSON.

use std::fmt::Write;

use serde::Serialize;

use crate::parser::Level;
use crate::stats::{Malformed, Stats};

/// Longest malformed-line excerpt shown in the text report, in characters.
const MAX_EXCERPT: usize = 80;

#[derive(Serialize)]
struct LevelCount {
    level: Level,
    count: usize,
}

#[derive(Serialize)]
struct ErrorCount<'a> {
    message: &'a str,
    count: usize,
}

#[derive(Serialize)]
struct MalformedLine<'a> {
    file: &'a str,
    line: usize,
    reason: &'a str,
    text: &'a str,
}

impl<'a> From<&'a Malformed> for MalformedLine<'a> {
    fn from(m: &'a Malformed) -> Self {
        MalformedLine {
            file: &m.source,
            line: m.line_no,
            reason: &m.reason,
            text: &m.text,
        }
    }
}

/// Serializable view of a report.
#[derive(Serialize)]
struct Report<'a> {
    files: &'a [String],
    first_timestamp: Option<&'a str>,
    last_timestamp: Option<&'a str>,
    total_lines: usize,
    malformed_lines: usize,
    filtered_out: usize,
    levels: Vec<LevelCount>,
    top_errors: Vec<ErrorCount<'a>>,
    /// Present only when malformed-line collection was enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    malformed: Option<Vec<MalformedLine<'a>>>,
}

impl<'a> Report<'a> {
    fn new(stats: &'a Stats, files: &'a [String], top: usize) -> Self {
        let levels = Level::ALL_DESC
            .iter()
            .filter_map(|&level| {
                stats
                    .level_counts
                    .get(&level)
                    .map(|&count| LevelCount { level, count })
            })
            .collect();
        let top_errors = stats
            .top_errors(top)
            .into_iter()
            .map(|(message, count)| ErrorCount { message, count })
            .collect();
        Report {
            files,
            first_timestamp: stats.first_timestamp.as_deref(),
            last_timestamp: stats.last_timestamp.as_deref(),
            total_lines: stats.total_lines,
            malformed_lines: stats.malformed,
            filtered_out: stats.filtered_out,
            levels,
            top_errors,
            malformed: stats
                .collects_malformed()
                .then(|| stats.malformed_lines.iter().map(Into::into).collect()),
        }
    }
}

/// Renders the report as pretty-printed JSON.
///
/// # Errors
/// Returns an error if serialization fails (not expected in practice).
pub fn render_json(stats: &Stats, files: &[String], top: usize) -> serde_json::Result<String> {
    serde_json::to_string_pretty(&Report::new(stats, files, top))
}

/// Renders the report as an aligned plain-text summary.
pub fn render_text(stats: &Stats, files: &[String], top: usize) -> String {
    let r = Report::new(stats, files, top);
    let mut out = String::new();

    // `write!` to a String never fails, so the results are ignored.
    let _ = writeln!(out, "File(s):      {}", r.files.join(", "));
    let range = match (r.first_timestamp, r.last_timestamp) {
        (Some(first), Some(last)) => format!("{} → {}", pretty_ts(first), pretty_ts(last)),
        _ => "n/a".to_string(),
    };
    let _ = writeln!(out, "Time range:   {range}");

    let mut notes = Vec::new();
    if r.malformed_lines > 0 {
        notes.push(format!("{} malformed, skipped", r.malformed_lines));
    }
    if r.filtered_out > 0 {
        notes.push(format!("{} below level filter", r.filtered_out));
    }
    let notes = if notes.is_empty() {
        String::new()
    } else {
        format!("   ({})", notes.join("; "))
    };
    let _ = writeln!(out, "Total lines:  {}{notes}", r.total_lines);

    let _ = writeln!(out, "\n{:<7} {:>7}", "Level", "Count");
    if r.levels.is_empty() {
        let _ = writeln!(out, "(no matching entries)");
    }
    for LevelCount { level, count } in &r.levels {
        let _ = writeln!(out, "{level:<7} {count:>7}");
    }

    if !r.top_errors.is_empty() {
        let _ = writeln!(out, "\nTop errors:");
        for ErrorCount { message, count } in &r.top_errors {
            let _ = writeln!(out, "  {count:>4}× {message}");
        }
    }

    if let Some(malformed) = r.malformed.as_deref().filter(|m| !m.is_empty()) {
        let _ = writeln!(out, "\nMalformed lines:");
        for m in malformed {
            let _ = writeln!(
                out,
                "  {}:{}  {}  │ {}",
                m.file,
                m.line,
                m.reason,
                excerpt(m.text)
            );
        }
    }

    out
}

/// Shortens `text` to at most [`MAX_EXCERPT`] characters, marking cuts with `…`.
fn excerpt(text: &str) -> String {
    if text.chars().count() <= MAX_EXCERPT {
        return text.to_string();
    }
    let cut: String = text.chars().take(MAX_EXCERPT - 1).collect();
    format!("{cut}…")
}

/// `2026-12-06T14:03:20Z` → `2026-12-06 14:03:20 UTC`
fn pretty_ts(ts: &str) -> String {
    format!("{} UTC", ts.trim_end_matches('Z').replacen('T', " ", 1))
}
