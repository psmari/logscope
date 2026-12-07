//! End-to-end tests that run the compiled `logscope` binary.

use assert_cmd::Command;
use predicates::prelude::*;

fn logscope() -> Command {
    Command::cargo_bin("logscope").unwrap()
}

#[test]
fn summarizes_sample_file() {
    logscope()
        .arg("samples/app.log")
        .assert()
        .success()
        .stdout(predicate::str::contains("Top errors:"))
        .stdout(predicate::str::contains("Database connection failed"))
        .stdout(predicate::str::contains("malformed, skipped"));
}

#[test]
fn reads_from_stdin() {
    logscope()
        .arg("-")
        .write_stdin("2026-12-06T14:03:25Z ERROR Disk full\n")
        .assert()
        .success()
        .stdout(predicate::str::contains("<stdin>"))
        .stdout(predicate::str::contains("1× Disk full"));
}

#[test]
fn json_output_with_level_filter() {
    let out = logscope()
        .args(["samples/app.log", "--format", "json", "--level", "warn"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let levels: Vec<&str> = v["levels"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| l["level"].as_str().unwrap())
        .collect();
    assert!(levels.iter().all(|l| *l == "ERROR" || *l == "WARN"));
}

#[test]
fn missing_file_is_a_clear_error() {
    logscope()
        .arg("does-not-exist.log")
        .assert()
        .failure()
        .stderr(predicate::str::contains("cannot open does-not-exist.log"));
}

#[test]
fn invalid_level_is_rejected() {
    logscope()
        .args(["samples/app.log", "--level", "loud"])
        .assert()
        .failure()
        .stderr(predicate::str::contains("unknown log level"));
}

#[test]
fn show_malformed_lists_skipped_lines() {
    logscope()
        .args(["samples/app.log", "--show-malformed"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Malformed lines:"))
        .stdout(predicate::str::contains("samples/app.log:13"))
        .stdout(predicate::str::contains("wrong timestamp format"))
        .stdout(predicate::str::contains("unknown log level: \"FATAL\""));
}

#[test]
fn malformed_section_hidden_by_default() {
    logscope()
        .arg("samples/app.log")
        .assert()
        .success()
        .stdout(predicate::str::contains("Malformed lines:").not());
}

#[test]
fn json_show_malformed() {
    let out = logscope()
        .args(["samples/app.log", "--format", "json", "--show-malformed"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let malformed = v["malformed"].as_array().unwrap();
    assert_eq!(malformed.len(), 3);
    assert_eq!(malformed[0]["file"], "samples/app.log");
    assert_eq!(malformed[0]["line"], 13);
    assert_eq!(malformed[0]["text"], "this line is garbage");
}

#[test]
fn json_omits_malformed_by_default() {
    let out = logscope()
        .args(["samples/app.log", "--format", "json"])
        .output()
        .unwrap();
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert!(v.get("malformed").is_none());
}

#[test]
fn stdin_with_invalid_utf8_succeeds() {
    logscope()
        .arg("-")
        .write_stdin(&b"2026-12-06T14:03:25Z ERROR bad \xff byte\n"[..])
        .assert()
        .success()
        .stdout(predicate::str::contains("ERROR         1"));
}
