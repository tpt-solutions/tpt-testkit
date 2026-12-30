# Quick start

This page gets a crate from nothing to passing tests for each tpt-testkit feature. Each step shows
the output you should see. Work through them in any order.

## 1. Add the dependency

tpt-testkit is a dev-dependency only. It is distributed through git, not crates.io:

```toml
[dev-dependencies]
tpt-testkit = { git = "https://github.com/tpt-solutions/tpt-testkit", features = ["golden", "fuzz"] }
```

Pin a `tag` or `rev` in production. Enable only the features you use. The table in the
[crate README](../crates/tpt-testkit/README.md) lists them.

Or skip the manual setup and generate a starter crate, which is described in step 7.

## 2. Golden test

A golden test compares output with a committed fixture file.

```rust
// tests/golden.rs
use tpt_testkit::tpt_assert_golden;

#[test]
fn layout_matches_fixture() {
    let output = "name: tpt\nversion: 1.0\n";
    tpt_assert_golden!(output, "layout.expected.txt");
}
```

The first run fails because the fixture is missing. Create it, review it, and commit it:

```sh
TPT_UPDATE_GOLDEN=1 cargo test
git diff -- tests/fixtures/
```

Later runs compare against the fixture. Use `tpt_assert_golden_float!` for floating-point output,
and `tpt_assert_golden_bytes!` for binary output. See [golden.md](golden.md).

## 3. Fuzz test

The in-process engine runs on stable Rust. It mutates a corpus, keeps inputs that reach new
features, and records any input that makes the target panic.

```rust
use tpt_testkit::fuzz::Engine;

#[test]
fn parser_never_panics() {
    let mut engine = Engine::new(1, vec![b"name = tpt\n".to_vec()]);
    engine.run(20_000, |data| {
        let _ = std::str::from_utf8(data).map(my_parser::parse);
        Vec::new() // features; return outcome kinds here to guide the search
    });
    assert!(engine.crashes().is_empty(), "{:?}", engine.crashes());
}
```

Run the example with a planted bug to see what a finding looks like:

```text
$ cargo run -p tpt-testkit --example fuzz_engine --features fuzz
executions: 50001
corpus entries: 66
distinct features: 65
distinct crashing inputs: 578
shortest crash: "\"]" (unbalanced quote before ])
```

## 4. Property test

`check_round_trip` checks that a value survives an encode and decode round trip. The
`property` feature adds generators such as `valid_utf8` and `valid_json`.

```text
$ cargo run -p tpt-testkit --example property_round_trip --features property
correct codec: Ok(())
broken codec: Err("round trip changed the value: 3735928559 became 4022250974")
```

## 5. Benchmark

Name benchmarks `area/format/size` with `bench_named`, which rejects invalid names, then compare
the run with the base commit in CI:

```sh
cargo bench -p your-crate --features tpt-testkit/bench
tpt-testkit-cli bench-summarize --results target/tpt-benchmark/tpt-benchmark.json --out target/tpt-bench/summary.json
tpt-testkit-cli bench-compare --baseline base/summary.json --current target/tpt-bench/summary.json
```

See [bench.md](bench.md).

## 6. Compatibility suites

Suite manifests describe external test files by URL and SHA-256. `tpt_suite_tests!` generates one
test per file. Downloads are cached and verified, and `TPT_SUITE_OFFLINE=1` forbids network
access. See [suite.md](suite.md).

## 7. no_std budget

`Budget` emulates a fixed heap on the host, so you can test allocation failures without an
embedded target:

```text
$ cargo run -p tpt-testkit --example nostd_budget --features nostd
small request: Ok(512)
large request: Err("requested 16384 bytes but only 4096 are available")
```

## Starter crates

`tpt-testkit-cli init` writes a complete crate with working tests:

```sh
cargo run -p tpt-testkit-cli -- init --template parser --dir ../my-parser
cd ../my-parser && cargo test
```

| Template | What you get |
| --- | --- |
| `parser` | A parser with a golden test, an in-process fuzz test and a benchmark. |
| `format` | A codec with property-based round-trip tests. |
| `numeric` | A numeric function with a float-tolerant golden test. |

Add `--path <checkout>` to depend on a local checkout instead of the git repository. Existing files
are not overwritten unless you pass `--force`.

## CI

Repositories that use tpt-testkit can call the reusable workflow instead of copying YAML:

```yaml
jobs:
  testkit:
    uses: tpt-solutions/tpt-testkit/.github/workflows/testkit-consumer.yml@v1.0.0
    with:
      toolchain: "1.97.0"
```

It runs `cargo test` and fails if tpt-testkit appears in a normal dependency graph. The `v1.0.0` tag
does not exist until the release is cut.
