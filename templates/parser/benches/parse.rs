//! Benchmark. Names follow `area/format/size` so `tpt-testkit-cli bench-compare` can track them.
//!
//! Run with `cargo bench`. The summary CI reads is written by `tpt-testkit-cli bench-summarize`.

use std::hint::black_box;
use std::process::ExitCode;

use tpt_testkit::bench::{Config, LayerKind, Summary, WallClock, bench_named, measure, runner};
use {{crate_ident}}::parse_pairs;

fn parse_pairs_small(_: LayerKind, config: &Config) -> Option<Summary> {
    let input = "name = tpt\nversion = 1.0\n".repeat(100);
    Some(measure(config, WallClock::new(), |b| {
        b.iter(|| parse_pairs(black_box(&input)));
    }))
}

fn main() -> ExitCode {
    runner::main(&[bench_named("parse/pairs/small", parse_pairs_small)])
}
