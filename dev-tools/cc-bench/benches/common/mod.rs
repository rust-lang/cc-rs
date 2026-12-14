#![allow(dead_code)]

use std::any::Any;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use cc::{BuildMessage, BuildMessageKind, BuildMessageLogger};
use criterion::Criterion;
use tempfile::TempDir;

mod cpu_time;

pub use cpu_time::CpuTime;

pub const FAKE_COMPILER: &str = env!("CARGO_BIN_EXE_fake_compiler");
pub const TARGET: &str = "x86_64-unknown-linux-gnu";

pub fn config() -> Criterion<CpuTime> {
    Criterion::default()
        .with_measurement(CpuTime)
        .significance_level(0.01)
        .noise_threshold(0.10)
        .measurement_time(Duration::from_secs(10))
}

pub struct DiscardLogger;

impl BuildMessageLogger for DiscardLogger {
    fn log(&self, _kind: BuildMessageKind, _msg: BuildMessage<'_>, _extra: &dyn Any) {}
}

pub fn write_sources(dir: &TempDir, count: usize) -> Vec<PathBuf> {
    (0..count)
        .map(|i| {
            let path = dir.path().join(format!("file{i}.c"));
            fs::write(&path, format!("int f{i}(void) {{ return {i}; }}\n"))
                .expect("failed to write source file");
            path
        })
        .collect()
}

pub fn new_build(dir: &TempDir, sources: &[PathBuf]) -> cc::Build {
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
