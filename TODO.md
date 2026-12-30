# tpt-testkit TODO

Decisions locked in: Cargo workspace · edition 2024 / MSRV 1.97 · MIT OR Apache-2.0 · GitHub Actions · GitHub-only distribution (git deps) · own golden fixture I/O (insta/similar for diffs only) · pure-Rust fuzz engine with sancov feedback · `unsafe` forbidden except in isolated `platform-isolation` feature.

Org: `tpt-solutions` (repository URLs and sibling-crate git deps).

## Phase 0 — Scaffold
- [x] Workspace `Cargo.toml` (resolver 3, shared package metadata, lints)
- [x] Crates: `tpt-testkit`, `tpt-testkit-macros`, `tpt-testkit-cli`
- [x] Feature flags: golden, bench, fuzz, suite, property, platform-isolation
- [x] `cargo check --workspace` passes
- [x] Fill in `<ORG>` once known — `tpt-solutions`
- [x] Add `rust-toolchain.toml`, `rustfmt.toml`, `clippy` config, `deny.toml` (cargo-deny: pure-Rust, license check)
- [x] CI: GitHub Actions for fmt, clippy, test on Linux/macOS/Windows
- [x] CI check that tpt-testkit never appears in a normal (non-dev) dependency graph
- [x] README with dev-dependency usage and workflow

## Phase 1 — Golden (weeks 1–2)
- [x] Fixture path resolution: `tests/fixtures/<name>` relative to caller crate (`CARGO_MANIFEST_DIR`)
- [x] `TPT_UPDATE_GOLDEN=1` create/update behavior; fail with clear message when fixture missing
- [x] Text mode: exact match, LF/CRLF normalization so files are byte-identical on all OSes
- [x] Binary mode: exact match, hex/base64-in-JSON encoding
- [x] Float-tolerant mode: JSON tree walk with epsilon (abs + rel), NaN/Inf/-0.0 handling
- [x] Readable diffs (pretty-assertions / similar)
- [x] `tpt_assert_golden!` macro
- [x] `tpt_assert_golden_float!` macro with `epsilon =`
- [x] Decide insta's role (optional adapter vs. diff-only) and document
- [x] Cross-OS CI test proving byte-for-byte reproducibility
- [x] Unit + integration tests for every mode, including update flow
- [x] Document `tests/fixtures/` convention; migration guide for existing repos
- [x] Milestone: golden coverage for the two parser repos — *tpt-doc (hl7v2, edi, fhir, xlsx, docx, ubl) and tpt-data-parsers (all 5) done and merged. Scoped to these for v1.0.0; tpt-doc-pdf/layout/sign and other org parser repos (tpt-text, tpt-raster, ...) are post-1.0 work*

## Phase 2 — Bench and CI (weeks 3–4)
- [x] tpt-benchmark wrapper with standard group naming (`area/format/size`) and name validation
- [x] Machine-readable JSON + CSV summary output
- [x] Baseline storage format and location
- [x] CLI `bench-compare` subcommand: fail on >5% regression (threshold configurable, noise-aware)
- [x] Thread pinning (platform-isolation feature, per-OS)
- [x] Cache clearing / warm-up utilities
- [x] GitHub Actions workflow: run benches, compare to baseline, comment/fail on PR
- [x] Tests for compare logic using fixture summaries
- [ ] Milestone: regressions automatically block PRs (the bench job fails on a confirmed regression; blocking the merge needs the job marked as a required check in branch protection, a repository setting)

## Phase 3 — Fuzz and Suites (weeks 5–7)
### Suite manager (Module D)
- [x] build.rs helper: download, cache (shared cache dir), verify SHA-256, offline mode — `suite::prepare_build`, `suite::fetch_with_curl` (curl, HTTPS only)
- [x] Manifest format for suites (URL, hash, version) — `docs/suite.md`
- [x] Proc-macro test generator: one `#[test]` per file in a suite — `tpt_suite_tests!`
- [x] Add suites: Unicode BiDi and LineBreak and ICC test profiles are done (`suites/`); PDFBox corpus is dropped from v1.0.0 scope: the `pdfbox-testfiles` repo (Google Git and GitHub mirror) has no PDF files at master or in any mirror commit, so there is nothing to pin (noted in CHANGELOG under Known limitations)
- [x] Decide licensing/redistribution handling for downloaded corpora — *confirmed: corpora are never committed or redistributed; manifests record the license and files are fetched into the local cache.*
### Fuzz (Module C)
- [x] Harness API (`fuzz_target`-style, 10-line harness) — `fuzz::Engine` plus the template in `docs/fuzz.md`; in-process, no cargo-fuzz wrapper
- [x] Pure-Rust in-process fuzz engine: mutators, corpus, scheduling — *uniform parent scheduling; feature-driven corpus growth*
- [x] Sancov coverage feedback (nightly only for instrumentation) — `fuzz::sancov` (feature `sancov`); *verified only by the `sancov` CI job, which runs on Linux: MSVC and Mach-O (macOS) lack the `__start___sancov_cntrs`/`__stop___sancov_cntrs` section-bound symbols, so instrumented builds do not link there (uninstrumented builds work everywhere)*
- [x] Corpus management and minimization — `read_corpus` / `save_corpus` / `minimize_corpus`
- [x] Crash artifacts: save, replay, minify to smallest failing input
- [x] CLI: crash dedup against known issues (stack/signature hashing) — `tpt-testkit-cli crash-dedup`; signatures are over panic messages, not stack hashes
- [x] Shared dictionaries: JSON tokens, PDF keywords, Unicode scripts, CSV
- [x] Malformed-input generator: truncation, invalid UTF-8, out-of-bounds lengths, etc.
- [x] Harness templates for crates — `docs/fuzz.md`
- [x] GitHub Actions: continuous / scheduled fuzzing with corpus caching — `.github/workflows/fuzz.yml` (weekly since the schedule change; confirmed running on GitHub)
- [x] Milestone: tpt-doc and tpt-data-parsers fuzzing continuously in CI — *merged in both repos (`testkit/` crate + `.github/workflows/testkit.yml`, nightly corpus-cached fuzz); first CI runs were still in progress when recorded*

## Phase 4 — Property (weeks 8–9)
- [x] `strategy::valid_utf8()` — `property::valid_utf8`
- [x] `strategy::ieee754_special_floats()` — `property::ieee754_special_floats`
- [x] `strategy::malformed_pdf_stream()` — `property::malformed_pdf_stream`
- [x] Valid + invalid generators for JSON, CSV, PDF
- [x] Round-trip helper for serialization (tpt-uir, tpt-primitives) — `property::check_round_trip`
- [x] `no_std` support utilities: alloc-backed fixtures, host-side emulators — `nostd::Budget`; the `nostd`-only build is `#![no_std]` and CI checks it on `thumbv7em-none-eabihf` — *no real no_std downstream crate to test against yet*
- [x] Full docs (rustdoc, examples per module), CHANGELOG — `cargo doc -D warnings` passes; runnable examples in bench, suite, property, fuzz, nostd; golden examples are `ignore` (need fixture files)
- [ ] Tag and release v1.0.0 (git tag; GitHub release)

## Post-review backlog (v1.0.0 review)

### Bugs and inconsistencies
- [x] `TPT_UPDATE_GOLDEN` accepts `1`, `true`, `yes`, `on` (any case); unrecognised values warn on stderr and count as off
- [ ] Cut the v1.0.0 tag and update the install snippet in `README.md` and `crates/tpt-testkit/README.md` (both say `tag = "v0.1.0"`, and no git tags exist) — *snippets now say `v1.0.0` (also in `tpt-testkit-macros/README.md`); the tag itself is a publish step, left for the release*
- [x] CHANGELOG: remove "Downloading is not implemented yet" under `suite`; curl downloads are shipped (`suite::fetch_with_curl`)
- [ ] Decide how "regressions automatically block PRs" is enforced: make the bench compare job a required check in branch protection, then tick this milestone
- [x] Decide a policy for noisy bench failures on shared runners (confirmation rerun vs. dedicated runner)
- [x] Rename or move the sancov CI job: it is labelled "nightly" but runs on every push and PR
- [x] Clear the false "modified" entries from line-ending noise (24 files; real change is 3 `Cargo.toml` metadata blocks), then commit or discard those metadata blocks
- [x] Prune the fuzz corpus cache: the key is unique per run, so a new cache is written every run

### Engine and CLI
- [x] Fuzz parent scheduling: weight parents by the rarity of the features they reached, not uniform
- [x] First-class sancov wiring in `fuzz::Engine` so instrumented targets do not need manual `trace` plumbing
- [x] Publish JSON Schemas for every CLI JSON output (the fuzz report already carries a `schema` version)
- [x] CLI: move to a proper argument parser and add an `init` command that scaffolds a consumer crate

### Innovative additions
- [x] Golden-diff PR comment: summarise changed fixtures, with the worst float deviation per path
- [ ] Auto-harvest proptest failures and fuzz crashes into `tests/fixtures/regressions/` so each bug becomes a permanent golden test (fuzz: the scheduled workflow harvests new crashes into a downloadable artifact; committing them is manual. Proptest: `property::save_regression` / `load_regressions` store and replay failing inputs, but a test must call save explicitly; there is no automatic capture and no workflow step yet)
- [ ] Ecosystem conformance report: aggregate suite pass rates and bench summaries across TPT repos (`conformance` command and schemas are done; `conformance --bench REPO=PATH` aggregates bench summaries; per-repo upload from each repo's CI is not done)
- [x] Suite manifest bumper: scheduled workflow that opens PRs when upstream Unicode or ICC releases change (version and SHA-256)
- [x] `/update-golden` PR comment command that runs `TPT_UPDATE_GOLDEN=1` and pushes the result

### Adoption
- [x] `templates/` with three starter crates: parser (golden + fuzz + bench), data-format round-trip (property tests), numeric (float golden with epsilon)
- [ ] Mark the repo as a GitHub template repository (repository setting; not changed here)
- [ ] Reusable workflow (`on: workflow_call`) for consumer repos; move tpt-doc and tpt-data-parsers onto it instead of copied YAML (workflow added in `.github/workflows/testkit-consumer.yml`; migrating those two repos is pending)
- [x] Copy-paste quick start for each feature, with the expected output shown
- [x] Fix the `docs/` and README claim of "runnable examples": there is no `examples/` directory, only doc-tests

## Ongoing
- [x] Keep every output CI-parseable (JSON) — every CLI command that prints a result supports `--format json`
- [x] Verify zero production footprint on each release — *`scripts/check-prod-footprint.sh` passes on the current tree (re-run in this pass)*
