//! tpt-testkit CLI: benchmark summaries, baseline comparison, crash triage, golden fixture diffs,
//! conformance reports and project scaffolding for CI.
//!
//! Run `tpt-testkit-cli --help` or `tpt-testkit-cli <command> --help` for the full options.
//!
//! Every command that prints a result supports `--format`, and errors go to stderr with a
//! non-zero exit code, so CI can parse stdout and branch on the exit code.
//!
//! Exit codes: `0` success, `1` a check failed (regression, new crash group, failing suite, or a
//! missing benchmark with `--strict`), `2` usage or I/O error.

mod compare;
mod conformance;
mod crash;
mod golden_diff;
mod init;
#[cfg(test)]
mod schema;
mod summary;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};
use compare::{Thresholds, compare, render_markdown, render_text};
use summary::Summary;

/// Output formats. Each command accepts the subset that makes sense for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum Format {
    Text,
    Markdown,
    Json,
}

#[derive(Debug, Parser)]
#[command(
    name = "tpt-testkit-cli",
    version,
    about = "Tooling for tpt-testkit in CI"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Reads tpt-benchmark results and writes a benchmark summary (and optionally a CSV).
    BenchSummarize {
        /// tpt-benchmark JSON export, usually `target/tpt-benchmark/tpt-benchmark.json`.
        #[arg(long)]
        results: PathBuf,
        /// Where to write the JSON summary.
        #[arg(long)]
        out: PathBuf,
        /// Also write a CSV summary.
        #[arg(long)]
        csv: Option<PathBuf>,
        /// Text or JSON on stdout.
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
    /// Compares a current summary against a baseline and fails on regressions.
    BenchCompare {
        #[arg(long)]
        baseline: PathBuf,
        #[arg(long)]
        current: PathBuf,
        /// Minimum mean growth, in percent, before a slowdown counts.
        #[arg(long, default_value_t = 5.0)]
        threshold_pct: f64,
        /// Growth must also exceed this many combined standard deviations.
        #[arg(long, default_value_t = 2.0)]
        noise_sigmas: f64,
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
        /// Also fail when a baseline benchmark is missing from the current run.
        #[arg(long)]
        strict: bool,
    },
    /// Groups a fuzz crash report by signature and fails on groups not in `--known`.
    CrashDedup {
        #[arg(long)]
        report: PathBuf,
        /// One hex signature per line. Blank lines and `#` comments are ignored.
        #[arg(long)]
        known: Option<PathBuf>,
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
    /// Writes the crash groups that are not known as raw input files, for a regression corpus.
    HarvestCrashes {
        #[arg(long)]
        report: PathBuf,
        /// Directory to write `crash-<signature>.bin` files into.
        #[arg(long)]
        out: PathBuf,
        /// Signatures already triaged. Groups in this list are not harvested.
        #[arg(long)]
        known: Option<PathBuf>,
        #[arg(long, value_enum, default_value_t = Format::Text)]
        format: Format,
    },
    /// Summarises how golden fixtures under two checkouts differ, for PR comments.
    GoldenDiff {
        /// Root of the base checkout. Fixtures are found under any `tests/fixtures/` directory.
        #[arg(long)]
        base: PathBuf,
        /// Root of the head checkout.
        #[arg(long)]
        head: PathBuf,
        #[arg(long, value_enum, default_value_t = Format::Markdown)]
        format: Format,
    },
    /// Aggregates suite results from several repositories into one report.
    Conformance {
        /// A result file written by a CI job (see `schemas/conformance-result.schema.json`).
        #[arg(long = "input", required = true)]
        inputs: Vec<PathBuf>,
        /// A repository's `bench-summarize` output, as `REPO=PATH`. Repeatable. Reported, not gated.
        #[arg(long = "bench", value_name = "REPO=PATH")]
        benches: Vec<String>,
        #[arg(long, value_enum, default_value_t = Format::Markdown)]
        format: Format,
    },
    /// Writes a starter crate (golden, fuzz, property or bench tests) into a directory.
    Init {
        /// Which starter to write.
        #[arg(long, value_enum, default_value_t = init::Template::Parser)]
        template: init::Template,
        /// Target directory. Created if missing. Existing files are not overwritten.
        #[arg(long, default_value = ".")]
        dir: PathBuf,
        /// Depend on a local checkout of tpt-testkit at this path instead of the git repository.
        #[arg(long)]
        path: Option<PathBuf>,
        /// Overwrite files that already exist.
        #[arg(long)]
        force: bool,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match run(cli.command) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(command: Command) -> Result<ExitCode, String> {
    match command {
        Command::BenchSummarize {
            results,
            out,
            csv,
            format,
        } => {
            reject(format, &[Format::Text, Format::Json], "bench-summarize")?;
            summarize(&results, &out, csv.as_deref(), format)
        }
        Command::BenchCompare {
            baseline,
            current,
            threshold_pct,
            noise_sigmas,
            format,
            strict,
        } => {
            reject(
                format,
                &[Format::Text, Format::Markdown, Format::Json],
                "bench-compare",
            )?;
            bench_compare(
                &baseline,
                &current,
                threshold_pct,
                noise_sigmas,
                format,
                strict,
            )
        }
        Command::CrashDedup {
            report,
            known,
            format,
        } => {
            reject(format, &[Format::Text, Format::Json], "crash-dedup")?;
            crash_dedup(&report, known.as_deref(), format)
        }
        Command::HarvestCrashes {
            report,
            out,
            known,
            format,
        } => {
            reject(format, &[Format::Text, Format::Json], "harvest-crashes")?;
            harvest_crashes(&report, &out, known.as_deref(), format)
        }
        Command::GoldenDiff { base, head, format } => {
            reject(format, &[Format::Markdown, Format::Json], "golden-diff")?;
            golden_diff_command(&base, &head, format)
        }
        Command::Conformance {
            inputs,
            benches,
            format,
        } => {
            reject(
                format,
                &[Format::Text, Format::Markdown, Format::Json],
                "conformance",
            )?;
            conformance_command(&inputs, &benches, format)
        }
        Command::Init {
            template,
            dir,
            path,
            force,
        } => {
            let written = init::write_template(template, &dir, path.as_deref(), force)?;
            for file in &written {
                println!("wrote {}", file.display());
            }
            println!(
                "created the {} starter in {}. Run `cargo test` there.",
                template.name(),
                dir.display()
            );
            Ok(ExitCode::SUCCESS)
        }
    }
}

/// Rejects a format the command does not support, before it does any work.
fn reject(format: Format, allowed: &[Format], command: &str) -> Result<(), String> {
    if allowed.contains(&format) {
        Ok(())
    } else {
        let names: Vec<String> = allowed
            .iter()
            .filter_map(|f| f.to_possible_value().map(|v| v.get_name().to_owned()))
            .collect();
        Err(format!(
            "{command} does not support --format {}; use one of: {}",
            format
                .to_possible_value()
                .map_or_else(String::new, |v| v.get_name().to_owned()),
            names.join(", ")
        ))
    }
}

fn summarize(
    results: &Path,
    out: &Path,
    csv: Option<&Path>,
    format: Format,
) -> Result<ExitCode, String> {
    let entries = summary::collect(results)?;
    let summary = Summary::new(entries);
    write(out, &summary.to_json())?;
    if let Some(csv) = csv {
        write(csv, &summary.to_csv())?;
    }
    match format {
        Format::Json => println!(
            "{}",
            serde_json::json!({
                "benchmarks": summary.benchmarks.len(),
                "json": out.display().to_string(),
                "csv": csv.map(|p| p.display().to_string()),
            })
        ),
        _ => {
            println!(
                "wrote {} benchmarks to {}",
                summary.benchmarks.len(),
                out.display()
            );
            if let Some(csv) = csv {
                println!("wrote {}", csv.display());
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn bench_compare(
    baseline: &Path,
    current: &Path,
    threshold_pct: f64,
    noise_sigmas: f64,
    format: Format,
    strict: bool,
) -> Result<ExitCode, String> {
    validate_non_negative("--threshold-pct", threshold_pct)?;
    validate_non_negative("--noise-sigmas", noise_sigmas)?;
    let baseline = Summary::load(baseline)?;
    let current = Summary::load(current)?;
    let thresholds = Thresholds {
        pct: threshold_pct,
        sigmas: noise_sigmas,
    };
    let report = compare(&baseline, &current, thresholds);
    let rendered = match format {
        Format::Text => render_text(&report),
        Format::Markdown => render_markdown(&report),
        Format::Json => {
            let mut s = serde_json::to_string_pretty(&compare::to_json(&report))
                .map_err(|e| e.to_string())?;
            s.push('\n');
            s
        }
    };
    print!("{rendered}");
    if report.failed(strict) {
        eprintln!(
            "bench-compare: {} regression(s), {} missing benchmark(s)",
            report.regressions(),
            report.missing()
        );
        return Ok(ExitCode::from(1));
    }
    Ok(ExitCode::SUCCESS)
}

fn crash_dedup(report: &Path, known: Option<&Path>, format: Format) -> Result<ExitCode, String> {
    let outcome = crash::dedup(report, known)?;
    let rendered = match format {
        Format::Json => {
            let mut s = serde_json::to_string_pretty(&outcome).map_err(|e| e.to_string())?;
            s.push('\n');
            s
        }
        _ => crash::render_text(&outcome),
    };
    print!("{rendered}");
    if outcome.new_groups > 0 {
        eprintln!("crash-dedup: {} new crash group(s)", outcome.new_groups);
        return Ok(ExitCode::from(1));
    }
    Ok(ExitCode::SUCCESS)
}

fn harvest_crashes(
    report: &Path,
    out: &Path,
    known: Option<&Path>,
    format: Format,
) -> Result<ExitCode, String> {
    let harvest = crash::harvest(report, out, known)?;
    match format {
        Format::Json => {
            let mut s = serde_json::to_string_pretty(&harvest).map_err(|e| e.to_string())?;
            s.push('\n');
            print!("{s}");
        }
        _ => {
            println!(
                "wrote {} new crash input(s) to {}, {} already present, {} known",
                harvest.written.len(),
                out.display(),
                harvest.already_present,
                harvest.known
            );
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn golden_diff_command(base: &Path, head: &Path, format: Format) -> Result<ExitCode, String> {
    let diff = golden_diff::diff(base, head)?;
    match format {
        Format::Json => {
            let mut s = serde_json::to_string_pretty(&diff).map_err(|e| e.to_string())?;
            s.push('\n');
            print!("{s}");
        }
        _ => print!("{}", golden_diff::render_markdown(&diff)),
    }
    Ok(ExitCode::SUCCESS)
}

fn conformance_command(
    inputs: &[PathBuf],
    benches: &[String],
    format: Format,
) -> Result<ExitCode, String> {
    let benches = benches
        .iter()
        .map(|arg| {
            let (repo, path) = arg
                .split_once('=')
                .filter(|(repo, path)| !repo.is_empty() && !path.is_empty())
                .ok_or_else(|| format!("--bench expects REPO=PATH, got {arg:?}"))?;
            Ok((repo.to_owned(), PathBuf::from(path)))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let report = conformance::build(inputs, &benches)?;
    match format {
        Format::Json => {
            let mut s = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
            s.push('\n');
            print!("{s}");
        }
        Format::Markdown => print!("{}", conformance::render_markdown(&report)),
        Format::Text => print!("{}", conformance::render_text(&report)),
    }
    if report.failing_suites > 0 {
        eprintln!(
            "conformance: {} suite(s) with failing tests",
            report.failing_suites
        );
        return Ok(ExitCode::from(1));
    }
    Ok(ExitCode::SUCCESS)
}

fn validate_non_negative(flag: &str, value: f64) -> Result<(), String> {
    if value.is_finite() && value >= 0.0 {
        Ok(())
    } else {
        Err(format!("{flag} must be a non-negative number, got {value}"))
    }
}

fn write(path: &Path, contents: &str) -> Result<(), String> {
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    fs::write(path, contents).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_definition_is_valid() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    #[test]
    fn unsupported_format_is_rejected_before_work() {
        let err = reject(
            Format::Markdown,
            &[Format::Text, Format::Json],
            "crash-dedup",
        )
        .unwrap_err();
        assert!(err.contains("crash-dedup"), "{err}");
        assert!(err.contains("json"), "{err}");
    }
}
