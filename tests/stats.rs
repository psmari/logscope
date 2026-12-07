use logscope::parser::Level;
use logscope::stats::Stats;

const SAMPLE: &str = "\
2026-12-06T14:03:20Z INFO  Server started
2026-12-06T14:03:22Z WARN  Slow query
2026-12-06T14:03:25Z ERROR Database connection failed
2026-12-06T14:02:00Z DEBUG Early debug line

not a log line
2026-12-06T14:04:01Z ERROR Database connection failed
2026-12-06T14:04:05Z ERROR Disk full
";

fn stats_for(input: &str, min: Option<Level>) -> Stats {
    let mut stats = Stats::new(min);
    stats.add_reader(input.as_bytes()).unwrap();
    stats
}

#[test]
fn counts_lines_levels_and_malformed() {
    let s = stats_for(SAMPLE, None);
    assert_eq!(s.total_lines, 7); // blank line ignored
    assert_eq!(s.malformed, 1);
    assert_eq!(s.counted(), 6);
    assert_eq!(s.level_counts[&Level::Error], 3);
    assert_eq!(s.level_counts[&Level::Debug], 1);
}

#[test]
fn tracks_time_range_even_when_unsorted() {
    let s = stats_for(SAMPLE, None);
    assert_eq!(s.first_timestamp.as_deref(), Some("2026-12-06T14:02:00Z"));
    assert_eq!(s.last_timestamp.as_deref(), Some("2026-12-06T14:04:05Z"));
}

#[test]
fn ranks_top_errors() {
    let s = stats_for(SAMPLE, None);
    assert_eq!(
        s.top_errors(5),
        vec![("Database connection failed", 2), ("Disk full", 1)]
    );
    assert_eq!(s.top_errors(1).len(), 1);
}

#[test]
fn min_level_filters_entries() {
    let s = stats_for(SAMPLE, Some(Level::Warn));
    assert_eq!(s.counted(), 4);
    assert_eq!(s.filtered_out, 2);
    assert!(!s.level_counts.contains_key(&Level::Info));
}

#[test]
fn empty_input_produces_empty_stats() {
    let s = stats_for("", None);
    assert_eq!(s.total_lines, 0);
    assert_eq!(s.first_timestamp, None);
    assert!(s.top_errors(5).is_empty());
}

#[test]
fn invalid_utf8_does_not_abort() {
    let input: &[u8] = b"2026-12-06T14:03:25Z ERROR bad \xff byte\n\
2026-12-06T14:03:26Z INFO  fine\r\n\
\xff\xfe not a log line\n";
    let mut s = Stats::new(None);
    s.add_reader(input).unwrap();
    assert_eq!(s.total_lines, 3);
    assert_eq!(s.counted(), 2);
    assert_eq!(s.malformed, 1);
    assert_eq!(s.top_errors(1), vec![("bad \u{fffd} byte", 1)]);
}

#[test]
fn collects_malformed_lines_with_line_numbers() {
    let mut s = Stats::new(None).with_malformed(true);
    s.add_reader_named("app.log", SAMPLE.as_bytes()).unwrap();
    assert_eq!(s.malformed_lines.len(), 1);
    let m = &s.malformed_lines[0];
    assert_eq!(m.source, "app.log");
    assert_eq!(m.line_no, 6); // the blank line before it still counts
    assert_eq!(m.text, "not a log line");
    assert!(m.reason.contains("invalid timestamp"), "{}", m.reason);
}

#[test]
fn malformed_lines_not_collected_by_default() {
    let s = stats_for(SAMPLE, None);
    assert_eq!(s.malformed, 1);
    assert!(s.malformed_lines.is_empty());
}
