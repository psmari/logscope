# Log Scope

A small, fast command-line tool that summarizes application log files: how many
entries there are per level, the time range they cover, and which error
messages occur most often.

It reads files (or standard input) in a single streaming pass, so memory use
stays flat no matter how large the logs are.

## Install

Requires Rust 1.85 or newer.

```sh
cargo install --path .
```

## Log format

One entry per line: an RFC 3339 UTC timestamp, a level, then the message.

```text
2026-12-06T14:03:22Z ERROR Database connection failed
```

- Levels: `TRACE`, `DEBUG`, `INFO`, `WARN` (or `WARNING`), `ERROR`, case-insensitive.
- Extra whitespace between fields and `\r\n` line endings are fine.
- Blank lines are ignored. Any other line that doesn't match is counted as
  *malformed* and skipped.
- Bytes that aren't valid UTF-8 are replaced with `�` instead of stopping the run.

## Usage

```text
logscope [OPTIONS] <FILES>...

  <FILES>...              Log files to analyze; `-` reads standard input
  -l, --level <LEVEL>     Only count entries at or above this level
  -t, --top <N>           How many frequent error messages to show [default: 5]
  -f, --format <FORMAT>   text or json [default: text]
      --show-malformed    List each malformed line with file, line number and reason
```

### Text report

```console
$ logscope samples/app.log
File(s):      samples/app.log
Time range:   2026-12-06 14:03:20 UTC → 2026-12-06 14:11:52 UTC
Total lines:  50   (3 malformed, skipped)

Level     Count
ERROR        10
WARN          7
INFO         21
DEBUG         6
TRACE         3

Top errors:
     6× Database connection failed
     4× Payment provider timeout
```

### Filtering by level

```console
$ logscope samples/app.log --level warn --top 3
File(s):      samples/app.log
Time range:   2026-12-06 14:04:26 UTC → 2026-12-06 14:11:28 UTC
Total lines:  50   (3 malformed, skipped; 30 below level filter)

Level     Count
ERROR        10
WARN          7

Top errors:
     6× Database connection failed
     4× Payment provider timeout
```

The time range covers only the entries that pass the filter.

### Finding malformed lines

```console
$ logscope samples/app.log --show-malformed
...
Malformed lines:
  samples/app.log:13  invalid timestamp: "this"  │ this line is garbage
  samples/app.log:26  invalid timestamp: "2026-12-06"  │ 2026-12-06 14:10 ERROR wrong timestamp format
  samples/app.log:39  unknown log level: "FATAL"  │ 2026-12-06T14:12:00Z FATAL unknown level
```

Line numbers count blank lines, so they match what your editor shows.

### Multiple files and standard input

```sh
logscope app-1.log app-2.log            # combined into one report
kubectl logs my-pod | logscope -        # read from a pipe
```

The files don't need to be in time order. The range is computed across all of them.

### JSON output

```console
$ logscope samples/app.log --format json --top 1
{
  "files": ["samples/app.log"],
  "first_timestamp": "2026-12-06T14:03:20Z",
  "last_timestamp": "2026-12-06T14:11:52Z",
  "total_lines": 50,
  "malformed_lines": 3,
  "filtered_out": 0,
  "levels": [
    { "level": "ERROR", "count": 10 },
    ...
  ],
  "top_errors": [
    { "message": "Database connection failed", "count": 6 }
  ]
}
```

(Shown compacted. The real output is pretty-printed.)

| Field | Meaning |
| --- | --- |
| `files` | Inputs in the order given (`<stdin>` for `-`) |
| `first_timestamp`, `last_timestamp` | Earliest and latest counted entry, or `null` if none |
| `total_lines` | Non-blank lines read, valid or not |
| `malformed_lines` | Lines that couldn't be parsed |
| `filtered_out` | Valid lines below `--level` |
| `levels` | Per-level counts, most severe first; levels with no entries are left out |
| `top_errors` | Most frequent `ERROR` messages; ties sorted alphabetically |
| `malformed` | Only with `--show-malformed`: `{file, line, reason, text}` for each malformed line |

The counts add up: `total_lines = malformed_lines + filtered_out + sum(levels[].count)`.

## Exit status

`0` on success, even when some lines are malformed. Non-zero if a file can't
be opened or read, or the arguments are invalid. The error goes to stderr.

## Development

```sh
cargo test                                 # unit + end-to-end CLI tests
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

CI (`.github/workflows/ci.yml`) runs all three on every push and pull request,
and also checks that the crate builds on Rust 1.85.

The code is split into three modules. `parser` turns a line into a typed
`LogEntry`, `stats` aggregates entries in one pass, and `report` renders text
or JSON.

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.
