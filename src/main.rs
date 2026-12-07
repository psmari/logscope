use std::fs::File;
use std::io::{self, BufReader};
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::{Parser, ValueEnum};

use logscope::parser::Level;
use logscope::report::{render_json, render_text};
use logscope::stats::Stats;

/// Summarize application log files: level counts, time range and the most
/// frequent errors.
///
/// Expected line format: `2026-12-06T14:03:22Z ERROR Database connection failed`
#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    /// Log files to analyze. Use `-` to read from standard input.
    #[arg(required = true)]
    files: Vec<PathBuf>,

    /// Only count entries at or above this level (trace, debug, info, warn, error).
    #[arg(short, long, value_parser = parse_level)]
    level: Option<Level>,

    /// How many of the most frequent error messages to show.
    #[arg(short, long, default_value_t = 5)]
    top: usize,

    /// Output format.
    #[arg(short, long, value_enum, default_value_t = Format::Text)]
    format: Format,

    /// List each malformed line (file, line number and reason) in the report.
    #[arg(long)]
    show_malformed: bool,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Json,
}

fn parse_level(s: &str) -> Result<Level, String> {
    s.parse().map_err(|e| format!("{e}"))
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let mut stats = Stats::new(cli.level).with_malformed(cli.show_malformed);

    let names: Vec<String> = cli
        .files
        .iter()
        .map(|p| {
            if p.as_os_str() == "-" {
                "<stdin>".to_string()
            } else {
                p.display().to_string()
            }
        })
        .collect();

    for (path, name) in cli.files.iter().zip(&names) {
        if path.as_os_str() == "-" {
            stats
                .add_reader_named(name, io::stdin().lock())
                .context("failed to read standard input")?;
        } else {
            let file = File::open(path).with_context(|| format!("cannot open {name}"))?;
            stats
                .add_reader_named(name, BufReader::new(file))
                .with_context(|| format!("failed to read {name}"))?;
        }
    }

    let output = match cli.format {
        Format::Text => render_text(&stats, &names, cli.top),
        Format::Json => render_json(&stats, &names, cli.top)? + "\n",
    };
    print!("{output}");
    Ok(())
}
