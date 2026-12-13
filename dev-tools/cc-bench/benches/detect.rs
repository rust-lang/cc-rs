//! Benchmarks of compiler detection and flag support checks using a fake compiler.

use criterion::{criterion_group, criterion_main, BatchSize, BenchmarkId, Criterion};

mod common;

use common::{config, new_build, CpuTime};

fn flag_names(count: usize) -> Vec<String> {
    (0..count).map(|i| format!("-fbench-flag-{i}")).collect()
}

fn bench_detect_compiler(c: &mut Criterion<CpuTime>) {
    let dir = tempfile::tempdir().expect("failed to create temporary directory");
    c.bench_function("detect_compiler", |b| {
        b.iter_batched(
            || new_build(&dir, &[]),
            |build| build.try_get_compiler().expect("failed to get compiler"),
            BatchSize::SmallInput,
        );
    });
}

fn bench_flag_check_cold(c: &mut Criterion<CpuTime>) {
    let mut group = c.benchmark_group("flag_check_cold");
    for count in [1, 2, 10] {
        let dir = tempfile::tempdir().expect("failed to create temporary directory");
        let flags = flag_names(count);
        group.bench_with_input(BenchmarkId::from_parameter(count), &flags, |b, flags| {
            b.iter_batched(
                || {
                    let mut build = new_build(&dir, &[]);
                    for flag in flags {
                        build.flag_if_supported(flag);
                    }
                    build
                },
                |build| build.try_get_compiler().expect("failed to get compiler"),
                BatchSize::SmallInput,
            );
        });
    }
    group.finish();
}

fn bench_flag_check_warm(c: &mut Criterion<CpuTime>) {
    c.bench_function("flag_check_warm", |b| {
        let dir = tempfile::tempdir().expect("failed to create temporary directory");
        let build = new_build(&dir, &[]);
        assert!(build
            .is_flag_supported("-fbench-flag")
            .expect("failed to check flag"));
        b.iter(|| build.is_flag_supported("-fbench-flag"));
    });
}

#[allow(missing_docs)]
mod harness {
    use super::*;

    criterion_group! {
        name = benches;
        config = config();
        targets = bench_detect_compiler, bench_flag_check_cold, bench_flag_check_warm
    }
}

criterion_main!(harness::benches);
