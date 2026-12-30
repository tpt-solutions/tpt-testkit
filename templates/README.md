# Starter templates

These are the crates that `tpt-testkit-cli init` writes. Each one builds and tests on its own, so
you can read them as examples and run them directly.

| Template | Shows |
| --- | --- |
| [parser](parser/) | Golden test with a committed fixture, an in-process fuzz test, and a tpt-benchmark benchmark named `area/format/size`. |
| [format](format/) | Property-based round-trip tests with `check_round_trip` and the `valid_utf8` generator. |
| [numeric](numeric/) | Float-tolerant golden test with `tpt_assert_golden_float!`. |

The files contain placeholders (`{{crate_name}}`, `{{crate_ident}}`, `{{tpt_testkit_source}}`).
They are filled in when `init` writes them, so these copies do not build until you do that. To test
a template from this checkout, run the CLI:

```sh
cargo run -p tpt-testkit-cli -- init --template parser --dir ../scratch/parser --path "$(pwd)/crates/tpt-testkit"
cd ../scratch/parser && cargo test
```

CI does the same for all three templates (see the `templates` job in `.github/workflows/ci.yml`).
The workspace excludes this directory, so `cargo` from the repository root does not build it.
