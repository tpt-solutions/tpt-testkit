# Changelog

All notable changes to `tpt-testkit` are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). For the workspace as a whole, see the
[root changelog](../../CHANGELOG.md).

## [Unreleased]

### Added
- `property::save_regression` and `property::load_regressions`: keep failing proptest inputs as
  `<fnv1a64>.bin` files and replay them in ordinary tests. Saving the same input twice writes it once.
- `golden` feature (default): `tpt_assert_golden!` (text, LF/CRLF-normalized), `tpt_assert_golden_bytes!`
  (hex-in-JSON), and `tpt_assert_golden_float!` (JSON tree walk with absolute and relative epsilon,
  NaN/Inf/-0.0 handling). Mismatches print unified or per-path diffs; `TPT_UPDATE_GOLDEN=1` regenerates.
- `bench` feature: `bench::bench_named` with `area/format/size` name validation, `warm_up`,
  `thrash_caches`, and per-OS thread pinning behind `platform-isolation`.
- `fuzz` feature: `fuzz::Engine`, a deterministic in-process mutation loop with feature-driven
  corpus growth and a dictionary hook; `read_corpus` / `save_corpus` / `minimize_corpus`.
- `fuzz` feature: `minimize` and `minimize_crash` (1-minimal shrinking), `dedup` and
  `unknown_groups` (crash signatures that ignore digits and hex), and crash report read/write.
- `fuzz` feature: shared dictionaries (JSON, PDF, CSV, Unicode scripts, bidi controls), a
  libFuzzer-format dictionary writer, a malformed-input generator (truncation, invalid UTF-8,
  out-of-bounds lengths), an in-process no-panic harness, and crash saving with content-hash names.
- `sancov` feature: `fuzz::sancov` edge-coverage feedback from nightly inline-8bit-counter
  instrumentation. Linux only; verified only by the `sancov` CI job.
- `suite` feature: manifest parsing and validation, SHA-256 verification, a shared cache, offline mode
  (`TPT_SUITE_OFFLINE=1`), `suite::fetch_with_curl` (HTTPS only), and a `build.rs` helper
  (`suite::prepare_build`). Re-exports the `tpt_suite_tests!` macro from `tpt-testkit-macros`.
- `property` feature: proptest strategies `valid_utf8`, `ieee754_special_floats`, `valid_json`,
  `invalid_json`, `valid_csv`, `invalid_csv`, `valid_pdf_stream`, `malformed_pdf_stream`, and the
  `check_round_trip` helper.
- `nostd` feature: builds as `#![no_std]` (core + alloc) when enabled alone, checked in CI on
  `thumbv7em-none-eabihf`. `nostd::Budget` is a host-side fixed-heap emulator whose `alloc_vec` returns
  `OutOfBudget` instead of aborting.

### Known limitations
- The PDFBox test-file suite is not included. The `pdfbox-testfiles` repo has no PDF files at master
  or in any mirror commit, so there is nothing to pin. Deferred until a corpus source exists.
