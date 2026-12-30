//! Benchmark summary: reads the tpt-benchmark JSON export and writes the machine-readable
//! JSON/CSV files that `bench-compare` consumes.
//!
//! Schema version 1 (`summary.json`):
//!
//! ```json
//! { "schema": 1, "benchmarks": [ { "name": "golden/text/small", "mean_ns": 895.8, "std_dev_ns": 27.1 } ] }
//! ```
//!
//! Entries are sorted by name so the file diffs cleanly.

use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Current `summary.json` schema version. Bump it when the layout changes.
pub const SCHEMA_VERSION: u32 = 1;

/// One benchmark's result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    /// Full benchmark id, for example `parse/json/small`.
    pub name: String,
    /// Mean time per iteration, in nanoseconds.
    pub mean_ns: f64,
    /// Standard deviation of the per-iteration time, in nanoseconds.
    pub std_dev_ns: f64,
}

/// A set of benchmark results.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Summary {
    /// Schema version the file was written with.
    pub schema: u32,
    /// Results, sorted by name.
    pub benchmarks: Vec<Entry>,
}

impl Summary {
    /// Builds a summary, sorting entries by name.
    #[must_use]
    pub fn new(mut benchmarks: Vec<Entry>) -> Self {
        benchmarks.sort_by(|a, b| a.name.cmp(&b.name));
        Self {
            schema: SCHEMA_VERSION,
            benchmarks,
        }
    }

    /// Pretty JSON with a trailing newline.
    #[must_use]
    pub fn to_json(&self) -> String {
        let mut s = serde_json::to_string_pretty(self).expect("summary always serializes");
        s.push('\n');
        s
    }

    /// CSV with the header `name,mean_ns,std_dev_ns`.
    #[must_use]
    pub fn to_csv(&self) -> String {
        let mut s = String::from("name,mean_ns,std_dev_ns\n");
        for e in &self.benchmarks {
            s.push_str(&format!("{},{},{}\n", e.name, e.mean_ns, e.std_dev_ns));
        }
        s
    }

    /// Parses a `summary.json` document, rejecting unknown schema versions.
    ///
    /// # Errors
    ///
    /// Returns a message when the text is not a valid summary or the schema differs.
    pub fn from_json(text: &str) -> Result<Self, String> {
        let summary: Self =
            serde_json::from_str(text).map_err(|e| format!("invalid summary JSON: {e}"))?;
        if summary.schema != SCHEMA_VERSION {
            return Err(format!(
                "unsupported summary schema {} (expected {SCHEMA_VERSION})",
                summary.schema
            ));
        }
        Ok(summary)
    }

    /// Reads and parses a summary file.
    ///
    /// # Errors
    ///
    /// Returns a message when the file cannot be read or parsed.
    pub fn load(path: &Path) -> Result<Self, String> {
        let text =
            fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        Self::from_json(&text).map_err(|e| format!("{}: {e}", path.display()))
    }
}

/// Schema version of the tpt-benchmark JSON export this reader understands.
pub const TPT_BENCHMARK_SCHEMA: u64 = 2;

/// Layer whose timings are summarised. Other layers (allocations, hardware counters) are not
/// part of `summary.json`.
const WALL_CLOCK: &str = "WallClock";

/// Reads a tpt-benchmark JSON export (`target/tpt-benchmark/tpt-benchmark.json`) and returns one
/// wall-clock entry per benchmark.
///
/// # Errors
///
/// Returns a message when the file cannot be read or parsed, the schema version is unsupported,
/// a benchmark has no wall-clock result, two results share a name, or the file has no results.
pub fn collect(results: &Path) -> Result<Vec<Entry>, String> {
    let doc = read_json(results)?;
    let schema = doc
        .get("schema_version")
        .and_then(serde_json::Value::as_u64);
    if schema != Some(TPT_BENCHMARK_SCHEMA) {
        return Err(format!(
            "{}: unsupported tpt-benchmark schema {schema:?} (expected {TPT_BENCHMARK_SCHEMA})",
            results.display()
        ));
    }
    let benchmarks = doc
        .get("benchmarks")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| format!("{} has no benchmarks array", results.display()))?;
    if benchmarks.is_empty() {
        return Err(format!(
            "no benchmark results in {} (run `cargo bench --features bench` first)",
            results.display()
        ));
    }
    let entries = benchmarks
        .iter()
        .map(entry)
        .collect::<Result<Vec<_>, _>>()?;
    let mut names: Vec<&str> = entries.iter().map(|e| e.name.as_str()).collect();
    names.sort_unstable();
    if let Some(dup) = names.windows(2).find(|w| w[0] == w[1]) {
        return Err(format!("benchmark {} was found more than once", dup[0]));
    }
    Ok(entries)
}

fn entry(bench: &serde_json::Value) -> Result<Entry, String> {
    let name = bench
        .get("name")
        .and_then(serde_json::Value::as_str)
        .ok_or("benchmark without a name")?;
    let layers = bench
        .get("layers")
        .and_then(serde_json::Value::as_array)
        .ok_or_else(|| format!("{name}: no layers array"))?;
    let wall = layers
        .iter()
        .find(|l| l.get("layer").and_then(serde_json::Value::as_str) == Some(WALL_CLOCK))
        .ok_or_else(|| format!("{name}: no {WALL_CLOCK} layer"))?;
    let number = |key: &str| {
        wall.get(key)
            .and_then(serde_json::Value::as_f64)
            .ok_or_else(|| format!("{name}: {WALL_CLOCK} layer is missing a finite {key}"))
    };
    Ok(Entry {
        name: name.to_owned(),
        mean_ns: number("mean")?,
        std_dev_ns: number("std_dev")?,
    })
}

fn read_json(path: &Path) -> Result<serde_json::Value, String> {
    let text =
        fs::read_to_string(path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("invalid JSON in {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_round_trips_and_sorts() {
        let summary = Summary::new(vec![
            Entry {
                name: "b/x/1".into(),
                mean_ns: 2.0,
                std_dev_ns: 0.5,
            },
            Entry {
                name: "a/x/1".into(),
                mean_ns: 1.0,
                std_dev_ns: 0.25,
            },
        ]);
        assert_eq!(summary.benchmarks[0].name, "a/x/1");
        let parsed = Summary::from_json(&summary.to_json()).unwrap();
        assert_eq!(parsed, summary);
    }

    #[test]
    fn csv_has_header_and_rows() {
        let summary = Summary::new(vec![Entry {
            name: "a/b/c".into(),
            mean_ns: 10.0,
            std_dev_ns: 1.5,
        }]);
        assert_eq!(summary.to_csv(), "name,mean_ns,std_dev_ns\na/b/c,10,1.5\n");
    }

    #[test]
    fn rejects_other_schema_versions() {
        let err = Summary::from_json(r#"{"schema": 99, "benchmarks": []}"#).unwrap_err();
        assert!(err.contains("unsupported summary schema 99"), "{err}");
    }

    fn export(dir: &Path, text: &str) -> std::path::PathBuf {
        fs::create_dir_all(dir).unwrap();
        let path = dir.join("tpt-benchmark.json");
        fs::write(&path, text).unwrap();
        path
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("tpt-cli-summary-{name}-{}", std::process::id()))
    }

    #[test]
    fn collect_reads_wall_clock_layer_of_each_benchmark() {
        let path = export(
            &scratch("ok"),
            r#"{
              "schema_version": 2,
              "benchmarks": [
                {"name": "golden/text/small", "layers": [
                  {"layer": "Allocations", "mean": 0.0, "std_dev": 0.0},
                  {"layer": "WallClock", "mean": 260.5, "std_dev": 10.25}
                ]},
                {"name": "golden/text/large", "layers": [
                  {"layer": "WallClock", "mean": 78000.0, "std_dev": 3000.0}
                ]}
              ]
            }"#,
        );
        let entries = collect(&path).unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].name, "golden/text/small");
        assert_eq!(entries[0].mean_ns, 260.5);
        assert_eq!(entries[0].std_dev_ns, 10.25);
    }

    #[test]
    fn collect_rejects_empty_and_unsupported_exports() {
        let empty = export(
            &scratch("empty"),
            r#"{"schema_version": 2, "benchmarks": []}"#,
        );
        assert!(
            collect(&empty)
                .unwrap_err()
                .contains("no benchmark results")
        );

        let old = export(
            &scratch("old"),
            r#"{"schema_version": 1, "benchmarks": []}"#,
        );
        assert!(
            collect(&old)
                .unwrap_err()
                .contains("unsupported tpt-benchmark schema")
        );
    }
}
