# tpt-testkit

Unified testing, benchmarking and fuzzing infrastructure for the TPT ecosystem. This is the
library crate: golden files, benchmarks, an in-process fuzz engine, compatibility suites,
property-test strategies and `no_std` helpers, all behind feature flags.

> **Dev-dependency only.** `tpt-testkit` must never appear in a production dependency graph.
> CI enforces this with `scripts/check-prod-footprint.sh`.

## Installation

Add it under `[dev-dependencies]`, and enable only the features you use:

```toml
[dev-dependencies]
tpt-testkit = { git = "https://github.com/tpt-solutions/tpt-testkit", tag = "v0.1.0" }
```

The crate is distributed through git, not crates.io.

## Features

| Feature | Default | What it enables |
| --- | --- | --- |
| `golden` | yes | Golden fixture files: text, binary and float-tolerant comparison, with readable diffs. |
| `bench` | no | tpt-benchmark wrapper with validated `area/format/size` names, warm-up and cache-clearing helpers. |
| `fuzz` | no | In-process fuzz engine, corpus I/O, crash minimization and dedup, dictionaries, malformed-input generators. |
| `sancov` | no | Edge-coverage feedback from nightly sancov instrumentation. Implies `fuzz`. Linux only in CI. |
| `suite` | no | Compatibility-suite manifests, SHA-256 verification, shared cache, offline mode, and `tpt_suite_tests!`. |
| `property` | no | proptest strategies for UTF-8, IEEE-754 specials, JSON, CSV and PDF streams, plus a round-trip helper. |
| `nostd` | no | `#![no_std]` + `alloc` build support and a host-side heap-budget emulator (`nostd::Budget`). |
| `platform-isolation` | no | Thread pinning and cache clearing. The only module where `unsafe` is permitted. |

With only `nostd` enabled, the crate builds without `std`. CI checks this on
`thumbv7em-none-eabihf`.

## Quick start

### Golden files

```rust
#[test]
fn layout_matches_fixture() {
    let output = render_layout();
    tpt_testkit::tpt_assert_golden!(output, "layout.expected.txt");
}
```

Fixtures live in `tests/fixtures/` of the calling crate and are committed to git. To create or
update them:

```sh
TPT_UPDATE_GOLDEN=1 cargo test -p your-crate
git diff -- tests/fixtures/   # review every change before committing
```

Modes:

| Macro | Compares |
| --- | --- |
| `tpt_assert_golden!` | Text, with LF/CRLF normalization so files are byte-identical on every OS. |
| `tpt_assert_golden_bytes!` | Binary, stored as hex or base64 inside JSON. |
| `tpt_assert_golden_float!` | JSON trees of floats, with `epsilon` (absolute and relative), and NaN, Inf and -0.0 handling. |

A missing fixture fails with a message that says how to create it. A mismatch prints a unified
diff (text and binary) or a list of mismatched paths (float). Details are in
[docs/golden.md](https://github.com/tpt-solutions/tpt-testkit/blob/master/docs/golden.md).

### Benchmarks

```rust
use std::hint::black_box;
use std::process::ExitCode;
use tpt_benchmark::{Config, LayerKind, Summary, WallClock, measure};
use tpt_testkit::bench::bench_named;

fn parse_json_small(_: LayerKind, config: &Config) -> Option<Summary> {
    Some(measure(config, WallClock::new(), |b| b.iter(|| parse(black_box(INPUT)))))
}

fn main() -> ExitCode {
    tpt_benchmark::runner::main(&[bench_named("parse/json/small", parse_json_small)])
}
```

`bench_named` panics on an invalid name, so CI never receives a benchmark it cannot track. Each
segment matches `[a-z0-9][a-z0-9_-]*`. See
[docs/bench.md](https://github.com/tpt-solutions/tpt-testkit/blob/master/docs/bench.md), and
the `tpt-testkit-cli` crate for turning the tpt-benchmark export into summaries and comparing them.

### Fuzzing

```rust
use tpt_testkit::fuzz::Engine;

#[test]
fn parser_never_panics() {
    let seeds = vec![b"{}".to_vec(), b"[1,2,3]".to_vec()];
    let mut engine = Engine::new(0x5EED, seeds).with_dictionary(&[b"{", b"}", b"\""]);
    engine.run(100_000, |input| {
        let _ = my_parser::parse(input);
        Vec::new() // features exercised by `input`; return coverage keys if you have them
    });
    assert!(engine.crashes().is_empty(), "crashes: {:?}", engine.crashes());
}
```

The engine is deterministic for a given seed. It keeps inputs that add coverage, and
`minimize_crash` shrinks failing inputs to a 1-minimal reproducer. `dedup` groups crashes by a
signature over panic messages, with digits and hex ignored. Reports can be written with
`write_report` and checked by `tpt-testkit-cli crash-dedup`. Harness templates are in
[docs/fuzz.md](https://github.com/tpt-solutions/tpt-testkit/blob/master/docs/fuzz.md).

### Compatibility suites

```rust
tpt_testkit::suite::tpt_suite_tests!("tests/suites/unicode-bidi.json", check = check_bidi);

fn check_bidi(bytes: &[u8]) {
    // parse `bytes` and assert on the result
}
```

Suite files are never committed. Manifests list a URL and a SHA-256 for each file. Files are
fetched through the system `curl` into a shared cache, and every use re-hashes them. Set
`TPT_SUITE_OFFLINE=1` to forbid network access. Manifest format and cache layout are in
[docs/suite.md](https://github.com/tpt-solutions/tpt-testkit/blob/master/docs/suite.md). The
manifests for the shipped suites (Unicode BidiTest and LineBreakTest, and ICC profiles) are in
[`suites/`](https://github.com/tpt-solutions/tpt-testkit/tree/master/suites).

### Property strategies

```rust
use proptest::prelude::*;
use tpt_testkit::property::{check_round_trip, valid_utf8};

proptest! {
    #[test]
    fn encode_decode_round_trips(s in valid_utf8()) {
        check_round_trip(&s, |v| encode(v), |bytes| decode(bytes)).unwrap();
    }
}
```

Available strategies: `valid_utf8`, `ieee754_special_floats`, `valid_json`, `invalid_json`,
`valid_csv`, `invalid_csv`, `valid_pdf_stream`, `malformed_pdf_stream`.

### no_std heap budgets

```rust
use tpt_testkit::nostd::Budget;

let budget = Budget::new(1024);
let buf = budget.alloc_vec(512, 0u8)?;   // Err(OutOfBudget) instead of aborting
```

## Minimum supported Rust version

Rust 1.97, edition 2024. The toolchain is pinned in the repository's `rust-toolchain.toml`.

## Safety

`unsafe` is denied across the crate. The only exception is the `platform-isolation` feature,
where `#[allow(unsafe_code)]` is used for thread pinning and cache clearing. `sancov`
instrumentation also has isolated `unsafe` code.

## Related crates in this workspace

- `tpt-testkit-macros`: the `tpt_suite_tests!` procedural macro, re-exported by this crate.
- `tpt-testkit-cli`: benchmark summaries, baseline comparison and crash deduplication for CI.

## License

Licensed under either of MIT or Apache-2.0, at your option.
