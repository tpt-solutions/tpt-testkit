//! `conformance`: aggregates suite results from several repositories into one report.
//!
//! Each repository's CI job writes one result file per suite (schema 1, see
//! `schemas/conformance-result.schema.json`). This command reads those files, lists them in one
//! table, and exits 1 when any suite has a failing test.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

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
}

/// Reads and combines the result files.
///
/// # Errors
///
/// Returns an error for an unreadable or malformed file, an unsupported schema, or a repository
/// and suite that appears twice.
pub fn build(paths: &[PathBuf]) -> Result<Report, String> {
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
        let report = build(&[a, b]).unwrap();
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
            build(&[ok.clone(), dup])
                .unwrap_err()
                .contains("more than once")
        );
        let future = write_result(
            &dir,
            "future.json",
            r#"{"schema":2,"repo":"r","suite":"t","passed":1,"failed":0}"#,
        );
        assert!(build(&[future]).unwrap_err().contains("schema 2"));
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
        let report = build(&[path]).unwrap();
        assert_eq!(report.rows[0].pass_rate, 0.0);
        assert_eq!(report.failing_suites, 0);
        fs::remove_dir_all(&dir).unwrap();
    }
}
