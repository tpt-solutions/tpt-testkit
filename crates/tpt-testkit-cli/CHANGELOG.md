# Changelog

All notable changes to `tpt-testkit-cli` are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). For the workspace as a whole, see the
[root changelog](../../CHANGELOG.md).

## [Unreleased]

### Added
- `bench-summarize`: writes a JSON summary of tpt-benchmark results, with an optional CSV
  (`--csv`). Reads the export named by `--results`. Supports `--format text|json`.
- `bench-compare`: compares a current summary against a baseline. A benchmark regresses only when
  the slowdown exceeds both `--threshold-pct` (default 5%) and `--noise-sigmas` times the combined
  standard deviation (default 2). Supports `--format text|markdown|json` and `--strict`, which fails
  on benchmarks missing from the current run.
- `conformance --bench REPO=PATH`: adds one benchmark row per repository (count, median mean, slowest
  benchmark) from `bench-summarize` output. Reported only; never changes the exit code.
- `crash-dedup`: groups a JSON fuzz crash report by signature and fails on groups not listed in
  `--known`. Supports `--format text|json`.
- Exit codes: `0` success, `1` regression or policy failure, `2` usage or I/O error.
