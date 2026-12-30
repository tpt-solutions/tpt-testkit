# Changelog

All notable changes to `tpt-testkit-macros` are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). For the workspace as a whole, see the
[root changelog](../../CHANGELOG.md).

## [Unreleased]

### Added
- `tpt_suite_tests!` procedural macro: reads a suite manifest at expansion time and generates one
  `#[test]` per file, named `suite_<path>`, that calls the given `check = <fn>` on the verified file
  contents. Manifest edits trigger a rebuild through `include_str!`.
- Compile-time errors for a missing `check = ...` argument and an invalid suite manifest.
