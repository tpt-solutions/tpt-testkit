# tpt-testkit-macros

Procedural macros for [tpt-testkit](../tpt-testkit). This crate provides `tpt_suite_tests!`, which
generates one `#[test]` per file in a compatibility-suite manifest.

You do not depend on this crate directly. The macro is re-exported by `tpt-testkit`, so use it as
`tpt_testkit::suite::tpt_suite_tests!`.

> **Dev-dependency only.** Like `tpt-testkit`, this must never appear in a production dependency
> graph.

## Usage

Enable the `suite` feature of `tpt-testkit` in your `[dev-dependencies]`:

```toml
[dev-dependencies]
tpt-testkit = { git = "https://github.com/tpt-solutions/tpt-testkit", tag = "v1.0.0", features = ["suite"] }
```

Then, in a test file:

```rust
tpt_testkit::suite::tpt_suite_tests!("tests/suites/unicode-bidi.json", check = check_bidi);

fn check_bidi(bytes: &[u8]) {
    // parse `bytes` and assert on the result
}
```

The macro emits one test per manifest entry, named `suite_<path>`, with non-alphanumeric characters
mapped to `_`.

## Arguments

| Argument | Meaning |
| --- | --- |
| First (string literal) | Path to the suite manifest, relative to the calling crate's `CARGO_MANIFEST_DIR`. |
| `check = <path>` | A function with signature `fn(&[u8])` that is called with each file's contents. |

## How it works

- **At expansion time** the macro reads the manifest and extracts the `files[].path` entries. Full
  validation (names, URLs, SHA-256 format, duplicate paths) happens at test runtime in
  `tpt_testkit::suite::Manifest::from_json`. Each test calls it, and then
  `tpt_testkit::suite::ensure_file` fetches or reuses the file from the shared cache and verifies
  its SHA-256 before the check runs.
- **Rebuilds:** the expansion includes the manifest with `include_str!`, so editing the manifest
  makes Cargo rebuild the crate.
- **Errors:** an unreadable manifest or invalid JSON is reported as a compile error at the macro's
  string literal, with the message `invalid suite manifest`.

The manifest format, cache layout and offline mode (`TPT_SUITE_OFFLINE=1`) are described in
[docs/suite.md](https://github.com/tpt-solutions/tpt-testkit/blob/master/docs/suite.md).

## Example manifest

```json
{
  "name": "unicode-bidi",
  "version": "16.0.0",
  "license": "Unicode-3.0",
  "files": [
    {
      "path": "BidiTest.txt",
      "url": "https://www.unicode.org/Public/16.0.0/ucd/BidiTest.txt",
      "sha256": "<64 hex digits>"
    }
  ]
}
```

Manifests for the shipped suites are in the repository's
[`suites/`](https://github.com/tpt-solutions/tpt-testkit/tree/master/suites) directory.

## Minimum supported Rust version

Rust 1.97, edition 2024.

## License

Licensed under either of MIT or Apache-2.0, at your option.
