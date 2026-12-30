//! `init`: writes a starter crate into a directory.
//!
//! The starters live in the repository's `templates/` directory and are embedded here at build
//! time, so the CLI works from a git install with no extra files. Placeholders in each file are
//! filled in when it is written:
//!
//! - `{{crate_name}}`: a package name derived from the target directory.
//! - `{{crate_ident}}`: the same name with `_`, for `use` statements.
//! - `{{tpt_testkit_source}}`: the body of the tpt-testkit dependency, either the git repository
//!   or a local path given with `--path`.

use std::fs;
use std::path::{Path, PathBuf};

use clap::ValueEnum;

/// A starter crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Template {
    /// A `key = value` parser with a golden test, an in-process fuzz test and a benchmark.
    Parser,
    /// A binary record codec with property-based round-trip tests.
    Format,
    /// A numeric function with a float-tolerant golden test.
    Numeric,
}

/// Dependency body used when `--path` is not given.
const GIT_SOURCE: &str = r#"git = "https://github.com/tpt-solutions/tpt-testkit""#;

impl Template {
    /// The template's name as used on the command line.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Parser => "parser",
            Self::Format => "format",
            Self::Numeric => "numeric",
        }
    }

    /// Files to write, relative to the target directory, with their contents.
    fn files(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Parser => &[
                (
                    "Cargo.toml",
                    include_str!("../../../templates/parser/Cargo.toml"),
                ),
                (
                    "src/lib.rs",
                    include_str!("../../../templates/parser/src/lib.rs"),
                ),
                (
                    "tests/golden.rs",
                    include_str!("../../../templates/parser/tests/golden.rs"),
                ),
                (
                    "tests/fuzz.rs",
                    include_str!("../../../templates/parser/tests/fuzz.rs"),
                ),
                (
                    "tests/fixtures/parse_pairs.expected.txt",
                    include_str!(
                        "../../../templates/parser/tests/fixtures/parse_pairs.expected.txt"
                    ),
                ),
                (
                    "benches/parse.rs",
                    include_str!("../../../templates/parser/benches/parse.rs"),
                ),
            ],
            Self::Format => &[
                (
                    "Cargo.toml",
                    include_str!("../../../templates/format/Cargo.toml"),
                ),
                (
                    "src/lib.rs",
                    include_str!("../../../templates/format/src/lib.rs"),
                ),
                (
                    "tests/property.rs",
                    include_str!("../../../templates/format/tests/property.rs"),
                ),
            ],
            Self::Numeric => &[
                (
                    "Cargo.toml",
                    include_str!("../../../templates/numeric/Cargo.toml"),
                ),
                (
                    "src/lib.rs",
                    include_str!("../../../templates/numeric/src/lib.rs"),
                ),
                (
                    "tests/golden_float.rs",
                    include_str!("../../../templates/numeric/tests/golden_float.rs"),
                ),
                (
                    "tests/fixtures/unit_vector.expected.json",
                    include_str!(
                        "../../../templates/numeric/tests/fixtures/unit_vector.expected.json"
                    ),
                ),
            ],
        }
    }
}

/// Writes `template` into `dir` and returns the paths written.
///
/// Nothing is written if any target file already exists and `force` is false.
///
/// # Errors
///
/// Returns an error when files would be overwritten without `force`, or when a file or directory
/// cannot be written.
pub fn write_template(
    template: Template,
    dir: &Path,
    path_source: Option<&Path>,
    force: bool,
) -> Result<Vec<PathBuf>, String> {
    let crate_name = crate_name(dir);
    let source = match path_source {
        Some(path) => format!(
            "path = \"{}\"",
            path.display().to_string().replace('\\', "/")
        ),
        None => GIT_SOURCE.to_owned(),
    };
    let rendered: Vec<(PathBuf, String)> = template
        .files()
        .iter()
        .map(|(relative, body)| (dir.join(relative), render(body, &crate_name, &source)))
        .collect();
    if !force {
        let existing: Vec<String> = rendered
            .iter()
            .filter(|(path, _)| path.exists())
            .map(|(path, _)| path.display().to_string())
            .collect();
        if !existing.is_empty() {
            return Err(format!(
                "refusing to overwrite {}; pass --force to replace them",
                existing.join(", ")
            ));
        }
    }
    for (path, body) in &rendered {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
        }
        fs::write(path, body).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }
    Ok(rendered.into_iter().map(|(path, _)| path).collect())
}

fn render(body: &str, crate_name: &str, source: &str) -> String {
    body.replace("{{crate_name}}", crate_name)
        .replace("{{crate_ident}}", &crate_name.replace('-', "_"))
        .replace("{{tpt_testkit_source}}", source)
}

/// Derives a valid package name from the target directory's name.
fn crate_name(dir: &Path) -> String {
    let resolved = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
    let raw = resolved
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let cleaned: String = raw
        .to_ascii_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches(['-', '_']);
    match trimmed.chars().next() {
        Some(first) if !first.is_ascii_digit() => trimmed.to_owned(),
        _ => "tpt-starter".to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_derived_from_the_directory() {
        assert_eq!(crate_name(Path::new("My Parser!")), "my-parser");
        assert_eq!(crate_name(Path::new("__")), "tpt-starter");
        assert_eq!(crate_name(Path::new("2fast")), "tpt-starter");
    }

    #[test]
    fn placeholders_are_all_replaced() {
        let out = render(
            "{{crate_name}} {{crate_ident}} {{tpt_testkit_source}}",
            "a-b",
            "git = \"x\"",
        );
        assert_eq!(out, "a-b a_b git = \"x\"");
    }

    #[test]
    fn every_template_has_no_leftover_placeholders_after_rendering() {
        for template in [Template::Parser, Template::Format, Template::Numeric] {
            for (relative, body) in template.files() {
                let rendered = render(body, "demo", GIT_SOURCE);
                assert!(
                    !rendered.contains("{{"),
                    "{} still has a placeholder",
                    relative
                );
            }
        }
    }
}
