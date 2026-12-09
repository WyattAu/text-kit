//! Deterministic instruction-count benchmarks (ADR-0022): iai gates
//! counter regressions, criterion-style wall clock does not.
// the group macro generates undocumented pub items; bench target only
#![allow(missing_docs)]

use std::hint::black_box;

use iai_callgrind::{library_benchmark, library_benchmark_group, main};
use text_kit::{escape_html, percent_encode, slugify, truncate_ellipsis};

/// Mixed markup in the shape the docs stack feeds the escaper.
const SAMPLE: &str = "The quick brown fox & the lazy dog <jumped> \"over\" it's 100% done";

/// URL-ish path in the shape the route resolver sees.
const PATH: &str = "/docs/algo survey 2026/section two.html";

#[library_benchmark]
#[benches::sample()]
fn bench_escape_html() -> String {
    black_box(escape_html(black_box(SAMPLE)))
}

#[library_benchmark]
#[benches::sample()]
fn bench_slugify() -> String {
    black_box(slugify(black_box(SAMPLE)))
}

#[library_benchmark]
#[benches::sample()]
fn bench_percent_encode() -> String {
    black_box(percent_encode(black_box(PATH), black_box("/")))
}

#[library_benchmark]
#[benches::sample()]
fn bench_truncate_ellipsis() -> String {
    black_box(truncate_ellipsis(
        black_box(SAMPLE),
        black_box(24),
        black_box("…"),
    ))
}

library_benchmark_group!(
    name = bench_text_primitives;
    benchmarks = bench_escape_html, bench_slugify, bench_percent_encode, bench_truncate_ellipsis
);
main!(library_benchmark_groups = bench_text_primitives);
