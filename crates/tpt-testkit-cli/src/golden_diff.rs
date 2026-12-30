//! `golden-diff`: summarises how golden fixtures changed between two checkouts, for PR comments.
//!
//! A fixture is any file with a `tests/fixtures/` directory in its path. Fixtures are matched by
//! their path relative to the checkout root, so a moved fixture shows up as one removal and one
//! addition. JSON fixtures report the largest numeric change and where it is. Text fixtures
//! report how many lines differ.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::Value;

/// Marker placed at the top of the rendered comment, so CI can find and update its own comment.
pub const COMMENT_MARKER: &str = "<!-- tpt-golden-diff -->";

/// How a fixture changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Change {
    Added,
    Removed,
    Changed,
}

/// One fixture that differs between the two checkouts.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FileChange {
    /// Path relative to the checkout root, with `/` separators.
    pub path: String,
    pub change: Change,
    /// JSON fixtures: the largest absolute difference between two numbers at the same path.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worst_delta: Option<f64>,
    /// JSON fixtures: where `worst_delta` occurs, for example `$.matrix[1][2]`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub worst_path: Option<String>,
    /// Text fixtures: lines that differ, compared by position. Length differences count too.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub differing_lines: Option<usize>,
    /// Anything a reviewer should look at that the numbers do not show.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

impl FileChange {
    fn bare(path: &str, change: Change) -> Self {
        Self {
            path: path.to_owned(),
            change,
            worst_delta: None,
            worst_path: None,
            differing_lines: None,
            note: None,
        }
    }
}

/// The full comparison.
#[derive(Debug, Default, Serialize)]
pub struct Diff {
    /// Every fixture that differs, sorted by path.
    pub changes: Vec<FileChange>,
    /// Fixtures present on both sides with identical bytes.
    pub unchanged: usize,
}

/// Compares the fixtures under `base` with those under `head`.
///
/// # Errors
///
/// Returns an error if either root or a fixture cannot be read.
pub fn diff(base: &Path, head: &Path) -> Result<Diff, String> {
    let base_files = collect(base)?;
    let head_files = collect(head)?;
    let mut out = Diff::default();
    for (key, base_path) in &base_files {
        match head_files.get(key) {
            None => out.changes.push(FileChange::bare(key, Change::Removed)),
            Some(head_path) => {
                let old = read(base_path)?;
                let new = read(head_path)?;
                if old == new {
                    out.unchanged += 1;
                } else {
                    out.changes.push(compare(key, &old, &new));
                }
            }
        }
    }
    for key in head_files.keys().filter(|k| !base_files.contains_key(*k)) {
        out.changes.push(FileChange::bare(key, Change::Added));
    }
    out.changes.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(out)
}

/// Renders the diff as a Markdown section. The first line is [`COMMENT_MARKER`].
#[must_use]
pub fn render_markdown(diff: &Diff) -> String {
    let mut out = format!("{COMMENT_MARKER}\n## Golden fixture changes\n\n");
    if diff.changes.is_empty() {
        let _ = writeln!(
            out,
            "No golden fixture changed ({} unchanged).",
            diff.unchanged
        );
        return out;
    }
    out.push_str("| Fixture | Change | Detail |\n| --- | --- | --- |\n");
    for change in &diff.changes {
        let _ = writeln!(
            out,
            "| `{}` | {} | {} |",
            change.path,
            match change.change {
                Change::Added => "added",
                Change::Removed => "removed",
                Change::Changed => "changed",
            },
            detail(change)
        );
    }
    let _ = writeln!(
        out,
        "\n{} fixture(s) unchanged. Review every change before accepting it.",
        diff.unchanged
    );
    out
}

fn detail(change: &FileChange) -> String {
    let mut parts: Vec<String> = Vec::new();
    match change.change {
        Change::Added => parts.push("new fixture".to_owned()),
        Change::Removed => parts.push("fixture removed".to_owned()),
        Change::Changed => {}
    }
    if let (Some(delta), Some(path)) = (change.worst_delta, &change.worst_path) {
        parts.push(format!("largest numeric change {delta:.6} at `{path}`"));
    }
    if let Some(lines) = change.differing_lines {
        parts.push(format!("{lines} line(s) differ"));
    }
    if let Some(note) = &change.note {
        parts.push(note.clone());
    }
    parts.join("; ")
}

fn compare(path: &str, old: &[u8], new: &[u8]) -> FileChange {
    let mut change = FileChange::bare(path, Change::Changed);
    if path.ends_with(".json")
        && let (Ok(a), Ok(b)) = (
            serde_json::from_slice::<Value>(old),
            serde_json::from_slice::<Value>(new),
        )
    {
        let mut walk = Walk::default();
        walk.visit("$", &a, &b);
        if let Some((delta, at)) = walk.worst {
            change.worst_delta = Some(delta);
            change.worst_path = Some(at);
        }
        if walk.structural > 0 {
            change.note = Some(format!(
                "{} structural difference(s) (keys, lengths or types)",
                walk.structural
            ));
        } else if walk.other > 0 {
            change.note = Some(format!("{} non-numeric value(s) changed", walk.other));
        }
        return change;
    }
    match (std::str::from_utf8(old), std::str::from_utf8(new)) {
        (Ok(a), Ok(b)) => change.differing_lines = Some(differing_lines(a, b)),
        _ => change.note = Some("binary content changed".to_owned()),
    }
    change
}

/// Counts line positions that differ, plus any difference in line count.
fn differing_lines(old: &str, new: &str) -> usize {
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    let mismatched = a.iter().zip(&b).filter(|(x, y)| x != y).count();
    mismatched + a.len().abs_diff(b.len())
}

/// Walks two JSON trees side by side, recording numeric deltas and structural differences.
#[derive(Default)]
struct Walk {
    worst: Option<(f64, String)>,
    structural: usize,
    other: usize,
}

impl Walk {
    fn visit(&mut self, path: &str, a: &Value, b: &Value) {
        match (a, b) {
            (Value::Number(x), Value::Number(y)) => {
                if let (Some(x), Some(y)) = (x.as_f64(), y.as_f64())
                    && x != y
                {
                    let delta = (x - y).abs();
                    let beats = self.worst.as_ref().is_none_or(|(d, _)| delta > *d);
                    if beats {
                        self.worst = Some((delta, path.to_owned()));
                    }
                }
            }
            (Value::Array(x), Value::Array(y)) => {
                if x.len() != y.len() {
                    self.structural += 1;
                }
                for (i, (p, q)) in x.iter().zip(y).enumerate() {
                    self.visit(&format!("{path}[{i}]"), p, q);
                }
            }
            (Value::Object(x), Value::Object(y)) => {
                for (key, value) in x {
                    match y.get(key) {
                        Some(other) => self.visit(&format!("{path}.{key}"), value, other),
                        None => self.structural += 1,
                    }
                }
                self.structural += y.keys().filter(|key| !x.contains_key(*key)).count();
            }
            _ if a == b => {}
            _ if std::mem::discriminant(a) != std::mem::discriminant(b) => {
                self.structural += 1;
            }
            _ => self.other += 1,
        }
    }
}

/// Maps each fixture's relative path (with `/` separators) to its file.
fn collect(root: &Path) -> Result<BTreeMap<String, PathBuf>, String> {
    let mut out = BTreeMap::new();
    walk(root, root, &mut out)?;
    Ok(out)
}

fn walk(root: &Path, dir: &Path, out: &mut BTreeMap<String, PathBuf>) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        let path = entry.path();
        let kind = entry
            .file_type()
            .map_err(|e| format!("cannot stat {}: {e}", path.display()))?;
        if kind.is_dir() {
            let name = entry.file_name();
            if name == ".git" || name == "target" {
                continue;
            }
            walk(root, &path, out)?;
        } else if kind.is_file() {
            let relative = path.strip_prefix(root).unwrap_or(&path);
            let parts: Vec<String> = relative
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect();
            let in_fixtures = parts
                .windows(2)
                .any(|pair| pair[0] == "tests" && pair[1] == "fixtures");
            if in_fixtures {
                out.insert(parts.join("/"), path);
            }
        }
    }
    Ok(())
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(|e| format!("cannot read {}: {e}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_positional_line_differences() {
        assert_eq!(differing_lines("a\nb\nc\n", "a\nX\nc\n"), 1);
        assert_eq!(differing_lines("a\n", "a\nb\n"), 1);
        assert_eq!(differing_lines("a\n", "a\n"), 0);
    }

    #[test]
    fn reports_the_largest_numeric_change_and_where() {
        let old = br#"{"m": [1.0, 2.0], "k": 5}"#;
        let new = br#"{"m": [1.0, 2.5], "k": 5.001}"#;
        let change = compare("x.json", old, new);
        assert_eq!(change.worst_path.as_deref(), Some("$.m[1]"));
        assert!((change.worst_delta.unwrap() - 0.5).abs() < 1e-12);
        assert!(change.note.is_none());
    }

    #[test]
    fn flags_structural_changes_as_notes() {
        let change = compare("x.json", br#"{"a": 1}"#, br#"{"a": 1, "b": 2}"#);
        assert!(change.note.unwrap().contains("structural"));
    }

    #[test]
    fn renders_an_empty_diff_as_no_change() {
        let text = render_markdown(&Diff {
            changes: Vec::new(),
            unchanged: 3,
        });
        assert!(text.starts_with(COMMENT_MARKER));
        assert!(text.contains("No golden fixture changed (3 unchanged)."));
    }
}
