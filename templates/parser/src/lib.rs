//! A small parser for `key = value` lines. The starter tests exercise it.

/// Parses `key = value` lines. Blank lines and lines starting with `#` are skipped.
///
/// # Errors
///
/// Returns the line number and a message for a line without `=`, or with an empty key.
pub fn parse_pairs(input: &str) -> Result<Vec<(String, String)>, String> {
    let mut pairs = Vec::new();
    for (index, line) in input.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (key, value) = line
            .split_once('=')
            .ok_or_else(|| format!("line {}: expected key = value", index + 1))?;
        let key = key.trim();
        if key.is_empty() {
            return Err(format!("line {}: empty key", index + 1));
        }
        pairs.push((key.to_owned(), value.trim().to_owned()));
    }
    Ok(pairs)
}
