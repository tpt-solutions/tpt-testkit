//! `conformance`: aggregates suite results from several repositories into one report.
//!
//! Each repository's CI job writes one result file per suite (schema 1, see
//! `schemas/conformance-result.schema.json`). This command reads those files, lists them in one
//! table, and exits 1 when any suite has a failing test.
//!
//! Benchmarks are aggregated the same way: each repository's `bench-summarize` output
//! (`schemas/bench-summary.schema.json`) is passed as `--bench REPO=PATH` and summarised into one
//! row per repository. Benchmark rows never affect the exit code; regressions are `bench-compare`'s
//! job.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::summary::Summary;

/// Supported result file schema version.
const RESULT_SCHEMA: u32 = 1;

#[derive(Debug, Deserialize)]
struct ResultFile {
    schema: u32,
    repo: String,
    suite: String,
    passed: u64,
    failed: u64,
    #[serde(default)]
    skipped: u64,
}

/// One suite result.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Row {
    pub repo: String,
    pub suite: String,
    pub passed: u64,
    pub failed: u64,
    pub skipped: u64,
    /// Passed as a percentage of passed plus failed. Zero when nothing ran.
    pub pass_rate: f64,
}

/// Sums across all rows.
#[derive(Debug, Default, Serialize)]
pub struct Totals {
    pub passed: u64,
    pub failed: u64,
    pub skipped: u64,
}

/// One repository's benchmark summary.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct BenchRow {
    pub repo: String,
    /// Number of benchmarks in the summary.
    pub benchmarks: usize,
    /// Median of the per-benchmark mean times, in nanoseconds. Zero when there are none.
    pub median_mean_ns: f64,
    /// Name of the benchmark with the largest mean. Empty when there are none.
    pub slowest: String,
    /// Mean time of `slowest`, in nanoseconds.
    pub slowest_mean_ns: f64,
}

/// The aggregated report.
#[derive(Debug, Serialize)]
pub struct Report {
    /// Output schema version.
    pub schema: u32,
    /// Rows sorted by repository, then suite.
    pub rows: Vec<Row>,
    pub totals: Totals,
    /// Suites with at least one failing test.
    pub failing_suites: usize,
    /// One row per repository with a benchmark summary, sorted by repository.
    pub benches: Vec<BenchRow>,
}

/// Summarises one repository's benchmark results.
///
/// # Errors
///
/// Returns an error when the file cannot be read or is not a supported benchmark summary.
pub fn bench_row(repo: &str, path: &Path) -> Result<BenchRow, String> {
    let text =
        fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let summary = Summary::from_json(&text).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut means: Vec<f64> = summary.benchmarks.iter().map(|b| b.mean_ns).collect();
    means.sort_by(f64::total_cmp);
    let median_mean_ns = match means.len() {
        0 => 0.0,
        n if n % 2 == 1 => means[n / 2],
        n => f64::midpoint(means[n / 2 - 1], means[n / 2]),
    };
    let slowest = summary
        .benchmarks
        .iter()
        .max_by(|a, b| a.mean_ns.total_cmp(&b.mean_ns));
    Ok(BenchRow {
        repo: repo.to_owned(),
        benchmarks: summary.benchmarks.len(),
        median_mean_ns,
        slowest: slowest.map(|b| b.name.clone()).unwrap_or_default(),
        slowest_mean_ns: slowest.map_or(0.0, |b| b.mean_ns),
    })
}

/// Reads and combines the result files and the benchmark summaries.
///
/// # Errors
///
/// Returns an error for an unreadable or malformed file, an unsupported schema, a repository
/// and suite that appears twice, or a repository that appears twice in `benches`.
pub fn build(paths: &[PathBuf], benches: &[(String, PathBuf)]) -> Result<Report, String> {
    let mut bench_rows = Vec::with_capacity(benches.len());
    let mut bench_repos = BTreeSet::new();
    for (repo, path) in benches {
        if !bench_repos.insert(repo.clone()) {
            return Err(format!("benchmarks for {repo} given more than once"));
        }
        bench_rows.push(bench_row(repo, path)?);
    }
    bench_rows.sort_by(|a, b| a.repo.cmp(&b.repo));
    let mut report = build_results(paths)?;
    report.benches = bench_rows;
    Ok(report)
}

fn build_results(paths: &[PathBuf]) -> Result<Report, String> {
    let mut rows = Vec::with_capacity(paths.len());
    let mut seen = BTreeSet::new();
    for path in paths {
        let text =
            fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let file: ResultFile = serde_json::from_str(&text)
            .map_err(|e| format!("{} is not a conformance result: {e}", path.display()))?;
        if file.schema != RESULT_SCHEMA {
            return Err(format!(
                "{} has schema {}, expected {RESULT_SCHEMA}",
                path.display(),
                file.schema
            ));
        }
        if !seen.insert((file.repo.clone(), file.suite.clone())) {
            return Err(format!(
                "{} / {} appears more than once",
                file.repo, file.suite
            ));
        }
        let ran = file.passed + file.failed;
        let pass_rate = if ran == 0 {
            0.0
        } else {
            file.passed as f64 / ran as f64 * 100.0
        };
        rows.push(Row {
            repo: file.repo,
            suite: file.suite,
            passed: file.passed,
            failed: file.failed,
            skipped: file.skipped,
            pass_rate,
        });
    }
    rows.sort_by(|a, b| (&a.repo, &a.suite).cmp(&(&b.repo, &b.suite)));
    let mut totals = Totals::default();
    for row in &rows {
        totals.passed += row.passed;
        totals.failed += row.failed;
        totals.skipped += row.skipped;
    }
    let failing_suites = rows.iter().filter(|r| r.failed > 0).count();
    Ok(Report {
        schema: RESULT_SCHEMA,
        rows,
        totals,
        failing_suites,
        benches: Vec::new(),
    })
}

/// Renders the report as a Markdown table, ready to paste into a pull request or a wiki.
#[must_use]
pub fn render_markdown(report: &Report) -> String {
    let mut out = String::from(
        "## Conformance\n\n| Repository | Suite | Passed | Failed | Skipped | Pass rate | Status |\n| --- | --- | ---: | ---: | ---: | ---: | --- |\n",
    );
    for row in &report.rows {
        let _ = writeln!(
            out,
            "| {} | {} | {} | {} | {} | {:.1}% | {} |",
            row.repo,
            row.suite,
            row.passed,
            row.failed,
            row.skipped,
            row.pass_rate,
            if row.failed == 0 { "pass" } else { "**FAIL**" }
        );
    }
    let _ = writeln!(
        out,
        "\n{} suite(s), {} passed, {} failed, {} skipped. {} failing suite(s).",
        report.rows.len(),
        report.totals.passed,
        report.totals.failed,
        report.totals.skipped,
        report.failing_suites
    );
    if !report.benches.is_empty() {
        out.push_str(
            "\n## Benchmarks\n\n| Repository | Benchmarks | Median mean (ns) | Slowest | Slowest mean (ns) |\n| --- | ---: | ---: | --- | ---: |\n",
        );
        for row in &report.benches {
            let _ = writeln!(
                out,
                "| {} | {} | {:.1} | {} | {:.1} |",
                row.repo, row.benchmarks, row.median_mean_ns, row.slowest, row.slowest_mean_ns
            );
        }
    }
    out
}

/// Renders the report as plain text, one line per suite.
#[must_use]
pub fn render_text(report: &Report) -> String {
    let mut out = String::new();
    for row in &report.rows {
        let _ = writeln!(
            out,
            "{:<20} {:<28} passed {:>5}  failed {:>5}  skipped {:>5}  {:>6.1}%  {}",
            row.repo,
            row.suite,
            row.passed,
            row.failed,
            row.skipped,
            row.pass_rate,
            if row.failed == 0 { "pass" } else { "FAIL" }
        );
    }
    let _ = writeln!(out, "{} failing suite(s)", report.failing_suites);
    for row in &report.benches {
        let _ = writeln!(
            out,
            "bench {:<20} {:>5} benchmark(s)  median {:>12.1} ns  slowest {} ({:.1} ns)",
            row.repo, row.benchmarks, row.median_mean_ns, row.slowest, row.slowest_mean_ns
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write_result(dir: &std::path::Path, name: &str, body: &str) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, body).unwrap();
        path
    }

    fn scratch(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("tpt-conformance-{tag}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn combines_results_and_counts_failing_suites() {
        let dir = scratch("combine");
        let a = write_result(
            &dir,
            "a.json",
            r#"{"schema":1,"repo":"tpt-doc","suite":"ubl","passed":9,"failed":1}"#,
        );
        let b = write_result(
            &dir,
            "b.json",
            r#"{"schema":1,"repo":"tpt-color","suite":"icc","passed":4,"failed":0,"skipped":2}"#,
        );
        let report = build(&[a, b], &[]).unwrap();
        assert_eq!(report.rows[0].repo, "tpt-color", "sorted by repository");
        assert_eq!(report.failing_suites, 1);
        assert_eq!(report.totals.passed, 13);
        assert!((report.rows[1].pass_rate - 90.0).abs() < 1e-9);
        assert!(render_markdown(&report).contains("**FAIL**"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn rejects_duplicates_and_unknown_schemas() {
        let dir = scratch("reject");
        let ok = write_result(
            &dir,
            "ok.json",
            r#"{"schema":1,"repo":"r","suite":"s","passed":1,"failed":0}"#,
        );
        let dup = write_result(
            &dir,
            "dup.json",
            r#"{"schema":1,"repo":"r","suite":"s","passed":1,"failed":0}"#,
        );
        assert!(
            build(&[ok.clone(), dup], &[])
                .unwrap_err()
                .contains("more than once")
        );
        let future = write_result(
            &dir,
            "future.json",
            r#"{"schema":2,"repo":"r","suite":"t","passed":1,"failed":0}"#,
        );
        assert!(build(&[future], &[]).unwrap_err().contains("schema 2"));
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_suite_that_ran_nothing_has_a_zero_pass_rate() {
        let dir = scratch("empty");
        let path = write_result(
            &dir,
            "empty.json",
            r#"{"schema":1,"repo":"r","suite":"s","passed":0,"failed":0,"skipped":5}"#,
        );
        let report = build(&[path], &[]).unwrap();
        assert_eq!(report.rows[0].pass_rate, 0.0);
        assert_eq!(report.failing_suites, 0);
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn summarises_benchmarks_per_repository() {
        let dir = scratch("bench");
        let summary = write_result(
            &dir,
            "summary.json",
            r#"{"schema":1,"benchmarks":[
                {"name":"parse/a","mean_ns":100.0,"std_dev_ns":1.0},
                {"name":"parse/b","mean_ns":300.0,"std_dev_ns":1.0},
                {"name":"parse/c","mean_ns":200.0,"std_dev_ns":1.0},
                {"name":"parse/d","mean_ns":400.0,"std_dev_ns":1.0}]}"#,
        );
        let empty = write_result(&dir, "empty.json", r#"{"schema":1,"benchmarks":[]}"#);
        let report = build(
            &[],
            &[
                ("tpt-doc".to_owned(), summary),
                ("tpt-color".to_owned(), empty),
            ],
        )
        .unwrap();
        assert_eq!(report.benches[0].repo, "tpt-color", "sorted by repository");
        assert_eq!(report.benches[0].median_mean_ns, 0.0);
        let doc = &report.benches[1];
        assert_eq!(doc.benchmarks, 4);
        assert!(
            (doc.median_mean_ns - 250.0).abs() < 1e-9,
            "even count takes the midpoint"
        );
        assert_eq!(doc.slowest, "parse/d");
        assert!(render_markdown(&report).contains("| tpt-doc | 4 |"));
        assert_eq!(report.failing_suites, 0, "benches never fail the report");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn rejects_a_repository_given_two_benchmark_summaries() {
        let dir = scratch("bench-dup");
        let one = write_result(&dir, "one.json", r#"{"schema":1,"benchmarks":[]}"#);
        let two = write_result(&dir, "two.json", r#"{"schema":1,"benchmarks":[]}"#);
        let err = build(&[], &[("r".to_owned(), one), ("r".to_owned(), two)]).unwrap_err();
        assert!(err.contains("more than once"));
        fs::remove_dir_all(&dir).unwrap();
    }
}
