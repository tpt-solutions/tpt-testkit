# Changelog

All notable changes to this project are documented here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Changed
- Benchmarks run on [tpt-benchmark](https://github.com/tpt-solutions/tpt-benchmark) (pinned by
  git revision) instead of criterion. `tpt_testkit::bench::bench_named` now returns a
  `BenchDef` for `tpt_benchmark::runner::main`; benches use `harness = false` with that runner.
- `bench-summarize` reads `target/tpt-benchmark/tpt-benchmark.json`. The `--criterion-dir` flag is
  replaced by `--results`.
- Golden text diffs are rendered by an in-house line diff. The `similar` dependency is removed.
- `deny.toml` no longer allows Apache-2.0 on its own. Apache-2.0 is accepted only as part of
  `Apache-2.0 OR MIT`, and git sources are limited to the tpt-benchmark repository.

### Added
- `tpt-testkit-cli` moved to `clap`, with `--help` for every command. New commands:
  `harvest-crashes` (writes unknown crash groups as raw inputs for a regression corpus),
  `golden-diff` (summarises fixture changes between two checkouts, with the largest numeric
  deviation for JSON fixtures), `conformance` (aggregates per-suite results across repositories),
  and `init` (writes a starter crate from `templates/`).
- JSON Schemas for the CLI's machine-readable output in `schemas/`. A test checks that the output
  of each command matches its schema.
- Starter templates in `templates/`: `parser` (golden, fuzz and benchmark), `format` (property
  round trip) and `numeric` (float golden). CI generates and tests all three against the checkout.
- `Engine::run_traced` (feature `sancov`): feeds sancov edge counters to the engine as features.
- Runnable examples: `fuzz_engine`, `property_round_trip` and `nostd_budget`.
- Reusable workflow `.github/workflows/testkit-consumer.yml` for consumer repositories.
- `.github/workflows/golden-diff.yml` posts a fixture-change summary on pull requests.
- `.github/workflows/update-golden.yml`: `/update-golden` on a pull request regenerates fixtures.
- `.github/workflows/suite-bump.yml` and `scripts/bump_suite.py` open pull requests when a new
  Unicode version is published.
- `docs/quickstart.md`, with the output of each example.

- `sancov` feature: `fuzz::sancov` edge-coverage feedback from nightly inline-8bit-counter
  instrumentation (Linux only; CI-verified only).
- `nostd` feature builds as `#![no_std]` (core + alloc) when enabled alone; CI checks it on
  `thumbv7em-none-eabihf`.
- CLI: `bench-summarize --format json`.
- `property` feature: proptest strategies `valid_utf8`, `ieee754_special_floats`, `valid_json`,
  `invalid_json`, `valid_csv`, `invalid_csv`, `valid_pdf_stream`, `malformed_pdf_stream`, and the
  `check_round_trip` helper.
- `fuzz` feature: shared dictionaries (JSON, PDF, CSV, Unicode scripts, bidi controls), a
  libFuzzer-format dictionary writer, a malformed-input generator (truncation, invalid UTF-8,
  out-of-bounds lengths), an in-process no-panic harness, and crash saving with content-hash names.
- `suite` feature: manifest parsing and validation, SHA-256 verification, shared cache, offline
  mode (`TPT_SUITE_OFFLINE=1`), and the `tpt_suite_tests!` macro that generates one test per file.
  Downloads go through the system `curl` (see the `suite` entry below).
- Fuzz engine: deterministic in-process mutation loop (`fuzz::Engine`) with feature-driven corpus
  growth, `minimize` / `minimize_crash` (1-minimal shrinking), `dedup` / `unknown_groups` (crash
  signatures that ignore digits and hex), `minimize_corpus`, and `read_corpus` / `save_corpus`.
  Scheduled workflow `.github/workflows/fuzz.yml` runs it nightly with a persisted corpus.
- `tpt-testkit-cli crash-dedup`: groups a JSON crash report by signature and fails on groups not
  in a known-signature list. The engine integration test writes the report via `TPT_FUZZ_REPORT`.
- Suite downloads via the system `curl` (`suite::fetch_with_curl`, HTTPS only), a `build.rs`
  helper (`suite::prepare_build`), and manifests for Unicode 17.0.0 BidiTest and LineBreakTest
  under `suites/`, plus an ICC manifest (`PRMG_RGB-sRGB_based.icc` and the `Probev2.zip` probe archive).
- `nostd` feature: `nostd::Budget`, a host-side fixed-heap emulator whose `alloc_vec` fails with
  `OutOfBudget` instead of aborting, for testing `no_std` + `alloc` failure paths.

### Changed
- `TPT_UPDATE_GOLDEN` accepts `1`, `true`, `yes` and `on` (any case). Other values are ignored with a warning.
- Fuzz parents are chosen by a tournament weighted toward rare features, instead of uniformly.
- The bench regression check is confirmed by a second measurement of the head before the job fails.
- The fuzz corpus cache keeps the seven newest corpora and deletes the rest.

### Fixed
- The changelog no longer says downloads are unimplemented; the `suite` feature downloads through `curl`.
- The `sancov` CI job is named by toolchain rather than labelled "nightly".

### Known limitations
- The PDFBox test-file suite is not included. The `pdfbox-testfiles` repo has no PDF files at
  master or in any mirror commit, so there is nothing to pin. Deferred until a corpus source exists.
