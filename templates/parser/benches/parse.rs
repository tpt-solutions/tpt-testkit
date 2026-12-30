//! Benchmark. Names follow `area/format/size` so `tpt-testkit-cli bench-compare` can track them.
//!
//! Run with `cargo bench`. The summary CI reads is written by `tpt-testkit-cli bench-summarize`.

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use tpt_testkit::bench::bench_named;
use {{crate_ident}}::parse_pairs;

fn parse(c: &mut Criterion) {
    let input = "name = tpt\nversion = 1.0\n".repeat(100);
    bench_named(c, "parse/pairs/small", |b| {
        b.iter(|| parse_pairs(black_box(&input)))
    });
}

criterion_group!(benches, parse);
criterion_main!(benches);
