//! Benchmarks of `cc::Build::try_compile` using a fake compiler.

use std::sync::Arc;

use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};

mod common;

use common::{config, new_build, write_sources, CpuTime, DiscardLogger};

fn bench_file_count(c: &mut Criterion<CpuTime>) {
    let mut group = c.benchmark_group("file_count");
    for count in [1, 20] {
        let dir = tempfile::tempdir().expect("failed to create temporary directory");
        let sources = write_sources(&dir, count);
        let mut build = new_build(&dir, &sources);
        build.env("FAKE_SLEEP_MS", "0");
        group.bench_with_input(BenchmarkId::from_parameter(count), &build, |b, build| {
            b.iter(|| build.try_compile("fake").expect("failed to compile"));
        });
    }
    group.finish();
}

fn bench_stderr_size(c: &mut Criterion<CpuTime>) {
    let mut group = c.benchmark_group("stderr_size");
    for bytes in [0, 1024, 100 * 1024] {
        let dir = tempfile::tempdir().expect("failed to create temporary directory");
        let sources = write_sources(&dir, 1);
        let mut build = new_build(&dir, &sources);
        build
            .env("FAKE_SLEEP_MS", "0")
            .env("FAKE_STDERR_BYTES", bytes.to_string())
            .message_logger(Some(Arc::new(DiscardLogger)));
        group.bench_with_input(BenchmarkId::from_parameter(bytes), &build, |b, build| {
            b.iter(|| build.try_compile("fake").expect("failed to compile"));
        });
    }
    group.finish();
}

#[allow(missing_docs)]
mod harness {
    use super::*;

    criterion_group! {
        name = benches;
        config = config();
        targets = bench_file_count, bench_stderr_size
    }
}

criterion_main!(harness::benches);
