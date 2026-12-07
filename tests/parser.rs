use logscope::parser::{Level, ParseError, parse_line};

#[test]
fn parses_valid_line() {
    let entry = parse_line("2026-12-06T14:03:22Z ERROR Database connection failed").unwrap();
    assert_eq!(entry.timestamp, "2026-12-06T14:03:22Z");
    assert_eq!(entry.level, Level::Error);
    assert_eq!(entry.message, "Database connection failed");
}

#[test]
fn tolerates_extra_whitespace_and_lowercase_level() {
    let entry = parse_line("  2026-12-06T14:03:22Z   warn    Slow query  ").unwrap();
    assert_eq!(entry.level, Level::Warn);
    assert_eq!(entry.message, "Slow query");
}

#[test]
fn rejects_empty_line() {
    assert_eq!(parse_line("   "), Err(ParseError::Empty));
}

#[test]
fn rejects_bad_timestamp() {
    assert!(matches!(
        parse_line("yesterday ERROR boom"),
        Err(ParseError::InvalidTimestamp(_))
    ));
    assert!(matches!(
        parse_line("2026-13-06T14:03:22Z ERROR boom"),
        Err(ParseError::InvalidTimestamp(_))
    ));
}

#[test]
fn rejects_unknown_level() {
    assert_eq!(
        parse_line("2026-12-06T14:03:22Z FATAL boom"),
        Err(ParseError::UnknownLevel("FATAL".into()))
    );
}

#[test]
fn rejects_missing_message() {
    assert_eq!(
        parse_line("2026-12-06T14:03:22Z ERROR"),
        Err(ParseError::MissingField("message"))
    );
}

#[test]
fn levels_are_ordered_by_severity() {
    assert!(Level::Error > Level::Warn);
    assert!(Level::Warn > Level::Info);
    assert!(Level::Debug > Level::Trace);
}
