//! Benchmarks for tpt-testkit itself. Also exercises the bench pipeline end to end in CI.

use std::hint::black_box;
use std::process::ExitCode;

use tpt_benchmark::{Config, LayerKind, Summary, WallClock, measure};
use tpt_testkit::bench::bench_named;
use tpt_testkit::golden::normalize_newlines;

fn golden_text_small(_: LayerKind, config: &Config) -> Option<Summary> {
    let small = "line\r\n".repeat(16);
    Some(measure(config, WallClock::new(), |b| {
        b.iter(|| normalize_newlines(black_box(&small)));
    }))
}

fn golden_text_large(_: LayerKind, config: &Config) -> Option<Summary> {
    let large = "line\r\n".repeat(16 * 1024);
    Some(measure(config, WallClock::new(), |b| {
        b.iter(|| normalize_newlines(black_box(&large)));
    }))
}

fn main() -> ExitCode {
    let benches = [
        bench_named("golden/text/small", golden_text_small),
        bench_named("golden/text/large", golden_text_large),
    ];
    tpt_benchmark::runner::main(&benches)
}
