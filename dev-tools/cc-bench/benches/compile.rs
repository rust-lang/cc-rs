//! Benchmarks of `cc::Build::try_compile` using a fake compiler.

use std::any::Any;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use cc::{BuildMessage, BuildMessageKind, BuildMessageLogger};
use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use tempfile::TempDir;

const FAKE_COMPILER: &str = env!("CARGO_BIN_EXE_fake_compiler");
const TARGET: &str = "x86_64-unknown-linux-gnu";

struct DiscardLogger;

impl BuildMessageLogger for DiscardLogger {
    fn log(&self, _kind: BuildMessageKind, _msg: BuildMessage<'_>, _extra: &dyn Any) {}
}

fn write_sources(dir: &TempDir, count: usize) -> Vec<PathBuf> {
    (0..count)
        .map(|i| {
            let path = dir.path().join(format!("file{i}.c"));
            fs::write(&path, format!("int f{i}(void) {{ return {i}; }}\n"))
                .expect("failed to write source file");
            path
        })
        .collect()
}

fn new_build(dir: &TempDir, sources: &[PathBuf]) -> cc::Build {
    let mut build = cc::Build::new();
    build
        .compiler(FAKE_COMPILER)
        .archiver(FAKE_COMPILER)
        .out_dir(dir.path())
        .target(TARGET)
        .host(TARGET)
        .opt_level(0)
        .cargo_metadata(false)
        .cargo_warnings(false)
        .files(sources);
    build
}

fn bench_file_count(c: &mut Criterion) {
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

fn bench_stderr_size(c: &mut Criterion) {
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

    criterion_group!(benches, bench_file_count, bench_stderr_size);
}

criterion_main!(harness::benches);
