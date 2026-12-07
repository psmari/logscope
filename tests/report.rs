use logscope::report::{render_json, render_text};
use logscope::stats::Stats;

fn sample_stats() -> Stats {
    let mut s = Stats::new(None);
    for line in [
        "2026-12-06T14:03:20Z INFO  Server started",
        "2026-12-06T14:03:25Z ERROR Database connection failed",
        "garbage",
    ] {
        s.add_line(line);
    }
    s
}

#[test]
fn text_report_contains_key_facts() {
    let text = render_text(&sample_stats(), &["app.log".into()], 5);
    assert!(text.contains("File(s):      app.log"));
    assert!(text.contains("2026-12-06 14:03:20 UTC → 2026-12-06 14:03:25 UTC"));
    assert!(text.contains("1 malformed, skipped"));
    assert!(text.contains("1× Database connection failed"));
}

#[test]
fn json_report_is_valid_and_ordered() {
    let json = render_json(&sample_stats(), &["app.log".into()], 5).unwrap();
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v["total_lines"], 3);
    assert_eq!(v["malformed_lines"], 1);
    assert_eq!(v["levels"][0]["level"], "ERROR");
    assert_eq!(v["top_errors"][0]["message"], "Database connection failed");
}
