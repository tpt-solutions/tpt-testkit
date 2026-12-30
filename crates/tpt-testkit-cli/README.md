# tpt-testkit-cli

Command-line tool for [tpt-testkit](../tpt-testkit). It turns benchmark output into summaries,
compares a run against a stored baseline so CI can block regressions, and deduplicates fuzz crashes
against a list of known signatures. It also summarises golden fixture changes for pull requests,
aggregates suite results across repositories, and writes starter crates.

Run `tpt-testkit-cli --help`, or `--help` after a command, for the full option list.

Every command that prints a result supports `--format json`. Errors go to stderr, and the exit code
tells CI what happened, so pipelines can parse stdout and branch on the code.

## Installation

The crate is distributed through git, not crates.io:

```sh
cargo install --git https://github.com/tpt-solutions/tpt-testkit tpt-testkit-cli
```

Pin a `--tag` once a release exists.

Or run it from a checkout of the repository with `cargo run -p tpt-testkit-cli -- <command>`.

## Commands

### `bench-summarize`

Reads the tpt-benchmark JSON export (schema version 2) and writes a summary of every benchmark's
wall-clock result.

```sh
cargo bench -p your-crate --features tpt-testkit/bench
tpt-testkit-cli bench-summarize --results target/tpt-benchmark/tpt-benchmark.json --out target/tpt-bench/summary.json
```

```text
tpt-testkit-cli bench-summarize --results <tpt-benchmark.json> --out <summary.json> [--csv <file>]
                [--format text|json]
```

- Reads the latest run (`new/`) of every benchmark.
- Fails if no results exist, or if a benchmark name appears twice.
- `--csv` writes a CSV alongside the JSON summary.

### `bench-compare`

Compares a current summary against a baseline and fails on regressions.

```sh
tpt-testkit-cli bench-compare \
  --baseline baseline/summary.json \
  --current target/tpt-bench/summary.json \
  --format markdown
```

```text
tpt-testkit-cli bench-compare --baseline <summary.json> --current <summary.json>
                [--threshold-pct <n>] [--noise-sigmas <n>] [--format text|markdown|json]
                [--strict]
```

A benchmark is a regression only when both of these hold:

1. Its mean grew by more than `--threshold-pct` (default 5%).
2. The growth is more than `--noise-sigmas` times the combined standard deviation of the baseline
   and current runs (default 2). This stops a noisy benchmark from failing a PR on a single unlucky
   run.

With `--strict`, a benchmark that is present in the baseline but missing from the current run also
fails the comparison.

`--format markdown` produces a table that CI can post as a pull-request comment.

### `crash-dedup`

Groups a JSON crash report by signature and fails on any group that is not in a known list.

```sh
tpt-testkit-cli crash-dedup --report target/fuzz/report.json --known testdata/known-crashes.txt
```

```text
tpt-testkit-cli crash-dedup --report <report.json> [--known <signatures.txt>]
                [--format text|json]
```

Signatures are computed from panic messages, with digits and hex ignored. They are not stack hashes.
The `--known` file holds one hex signature per line. Blank lines and lines starting with `#` are
ignored, so you can note why each crash was triaged. Known crashes are reported but do not fail the
command; only new groups do.

### `harvest-crashes`

Writes the shortest input of every crash group that is not known to `--out` as
`crash-<signature>.bin`. The files are raw bytes, so they can be replayed directly. Files that
already exist are left alone.

```sh
tpt-testkit-cli harvest-crashes --report target/fuzz/report.json \
  --out tests/fixtures/regressions --known testdata/known-crashes.txt
```

Commit the files, then replay them in a test with `tpt_testkit::fuzz::read_corpus`.

### `golden-diff`

Summarises how golden fixtures differ between two checkouts. A fixture is any file under a
`tests/fixtures/` directory. JSON fixtures report the largest numeric change and where it is; text
fixtures report the number of differing lines. `.github/workflows/golden-diff.yml` posts this as a
pull-request comment.

```sh
tpt-testkit-cli golden-diff --base ../base --head . --format markdown
```

### `conformance`

Combines per-suite results from several repositories into one table. Each result is a small JSON
file written by a CI job, described by `schemas/conformance-result.schema.json`:

```json
{ "schema": 1, "repo": "tpt-doc", "suite": "unicode-bidi", "passed": 1200, "failed": 0, "skipped": 0 }
```

```sh
tpt-testkit-cli conformance --input results/tpt-doc-bidi.json --input results/tpt-color-icc.json
```

Exits `1` when any suite has a failing test.

Benchmark summaries from `bench-summarize` (`schemas/bench-summary.schema.json`) can be added with
`--bench REPO=PATH`, one per repository. Each becomes a row with the benchmark count, the median
mean time and the slowest benchmark. These rows are reported only and never change the exit code;
use `bench-compare` to gate regressions.

```sh
tpt-testkit-cli conformance --input results/tpt-doc-bidi.json --bench tpt-doc=target/tpt-bench/summary.json
```

### `init`

Writes a starter crate with working tests into a directory. Templates are `parser` (golden, fuzz
and benchmark), `format` (property round trip) and `numeric` (float golden).

```sh
tpt-testkit-cli init --template parser --dir ../my-parser
tpt-testkit-cli init --template numeric --dir ../scratch --path ../tpt-testkit
```

`--path` depends on a local checkout instead of the git repository. Existing files are not
overwritten unless `--force` is given.

## JSON output

Every command that prints JSON has a schema in the repository's `schemas/` directory:

| Command | Schema |
| --- | --- |
| `bench-summarize` (summary file) | `bench-summary.schema.json` |
| `bench-compare --format json` | `bench-compare.schema.json` |
| `crash-dedup --format json` | `crash-report.schema.json` |
| `conformance --format json` | `conformance-report.schema.json` |
| `conformance` input files | `conformance-result.schema.json` |

## Exit codes

| Code | Meaning |
| --- | --- |
| `0` | Success. |
| `1` | Regression found; or, with `--strict`, a missing benchmark; or, for `crash-dedup`, a crash group not in `--known`; or, for `conformance`, a failing test. |
| `2` | Usage or I/O error. |

## Example CI step

```yaml
- name: Compare benchmarks against baseline
  run: |
    tpt-testkit-cli bench-summarize --results target/tpt-benchmark/tpt-benchmark.json \
      --out target/tpt-bench/summary.json
    tpt-testkit-cli bench-compare --baseline baseline/summary.json \
      --current target/tpt-bench/summary.json --format markdown --strict
```

The repository's own workflow is in `.github/workflows/bench.yml`. A regression fails the job only
after a second measurement of the head confirms it.

## Minimum supported Rust version

Rust 1.97, edition 2024.

## License

Licensed under either of MIT or Apache-2.0, at your option.
