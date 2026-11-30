//! Tests for inheriting path remap from cargo's unstable `-Ztrim-paths` feature.

mod support;

use crate::support::Test;
use std::env;
use std::ffi::OsString;
use std::path::Path;

const REMAP_PAIRS: &[&str] = &[
    "/path/to/pkg=foo-0.1.0",
    "/path/to/sysroot/lib/rustlib/src/rust=/rustc/1234567890abcdef",
];

const MACRO_FLAGS: &[&str] = &[
    "-fmacro-prefix-map=/path/to/pkg=foo-0.1.0",
    "-fmacro-prefix-map=/path/to/sysroot/lib/rustlib/src/rust=/rustc/1234567890abcdef",
];

const OBJECT_FLAGS: &[&str] = &[
    "-fdebug-prefix-map=/path/to/pkg=foo-0.1.0",
    "-fdebug-prefix-map=/path/to/sysroot/lib/rustlib/src/rust=/rustc/1234567890abcdef",
];

fn remap() -> OsString {
    env::join_paths(REMAP_PAIRS.iter().map(Path::new)).unwrap()
}

#[cfg(not(windows))]
#[test]
fn scope_all() {
    let mut test = Test::gnu();
    test.env.set("CARGO_TRIM_PATHS_SCOPE", "all");
    test.env.set("CARGO_TRIM_PATHS_REMAP", remap());

    test.gcc().file("foo.c").compile("foo");

    let cmd = test.cmd(0);
    for flag in MACRO_FLAGS.iter().chain(OBJECT_FLAGS) {
        cmd.must_have(flag);
    }
}

#[cfg(not(windows))]
#[test]
fn scope_macro() {
    let mut test = Test::gnu();
    test.env.set("CARGO_TRIM_PATHS_SCOPE", "macro");
    test.env.set("CARGO_TRIM_PATHS_REMAP", remap());

    test.gcc().file("foo.c").compile("foo");

    let cmd = test.cmd(0);
    for flag in MACRO_FLAGS {
        cmd.must_have(flag);
    }
    for flag in OBJECT_FLAGS {
        cmd.must_not_have(flag);
    }
}

#[cfg(not(windows))]
#[test]
fn scope_object() {
    let mut test = Test::gnu();
    test.env.set("CARGO_TRIM_PATHS_SCOPE", "object");
    test.env.set("CARGO_TRIM_PATHS_REMAP", remap());

    test.gcc().file("foo.c").compile("foo");

    let cmd = test.cmd(0);
    for flag in OBJECT_FLAGS {
        cmd.must_have(flag);
    }
    for flag in MACRO_FLAGS {
        cmd.must_have(flag);
    }
}

/// `diagnostics` has no C compiler equivalent; combined with `macro` only
/// the macro remap flags apply.
#[cfg(not(windows))]
#[test]
fn scope_macro_and_diagnostics() {
    let mut test = Test::gnu();
    test.env.set("CARGO_TRIM_PATHS_SCOPE", "diagnostics,macro");
    test.env.set("CARGO_TRIM_PATHS_REMAP", remap());

    test.gcc().file("foo.c").compile("foo");

    let cmd = test.cmd(0);
    for flag in MACRO_FLAGS {
        cmd.must_have(flag);
    }
    for flag in OBJECT_FLAGS {
        cmd.must_not_have(flag);
    }
}

/// `none` disables path sanitization; no remap flags should ever be emitted.
#[cfg(not(windows))]
#[test]
fn scope_none() {
    let mut test = Test::gnu();
    test.env.set("CARGO_TRIM_PATHS_SCOPE", "none");
    test.env.set("CARGO_TRIM_PATHS_REMAP", remap());

    test.gcc().file("foo.c").compile("foo");

    let cmd = test.cmd(0);
    for flag in MACRO_FLAGS.iter().chain(OBJECT_FLAGS) {
        cmd.must_not_have(flag);
    }
}

/// Without the cargo-provided env vars nothing is emitted.
#[cfg(not(windows))]
#[test]
fn no_env_vars() {
    let mut test = Test::gnu();
    test.env.remove("CARGO_TRIM_PATHS_SCOPE");
    test.env.remove("CARGO_TRIM_PATHS_REMAP");

    test.gcc().file("foo.c").compile("foo");

    let cmd = test.cmd(0);
    for flag in MACRO_FLAGS.iter().chain(OBJECT_FLAGS) {
        cmd.must_not_have(flag);
    }
}

/// `Build::inherit_trim_paths(false)` opts out of the inheritance.
#[cfg(not(windows))]
#[test]
fn opt_out() {
    let mut test = Test::gnu();
    test.env.set("CARGO_TRIM_PATHS_SCOPE", "all");
    test.env.set("CARGO_TRIM_PATHS_REMAP", remap());

    test.gcc()
        .inherit_trim_paths(false)
        .file("foo.c")
        .compile("foo");

    let cmd = test.cmd(0);
    for flag in MACRO_FLAGS.iter().chain(OBJECT_FLAGS) {
        cmd.must_not_have(flag);
    }
}

/// nvcc passes the remap flags, from `-Ztrim-paths` and from
/// `Build::remap_source_path`, on to the host compiler after `-Xcompiler`, and
/// the checks for them run nvcc the same way.
#[test]
fn cuda_scope_all_and_remap_source_path() {
    let target = "x86_64-unknown-linux-gnu";
    let mut test = Test::gnu();
    test.shim("nvcc");
    test.env.set("NVCC", test.td.path().join("nvcc"));
    test.env.set("CXX", "c++");
    test.env.set("CARGO_TRIM_PATHS_SCOPE", "all");
    test.env.set("CARGO_TRIM_PATHS_REMAP", remap());
    test.collect_flag_supported_probes();
    test.gcc()
        .target(target)
        .host(target)
        .cuda(true)
        .cudart("none")
        // Like nvcc, the shim rejects a host compiler flag given to it
        // directly.
        .env(
            "CC_SHIM_FAIL_IF_ARG_WITHOUT_XCOMPILER",
            "-ffunction-sections",
        )
        .remap_source_path("/fixture/src", ".")
        .file("foo.cu")
        .try_compile("foo")
        .unwrap();

    for (i, probe) in ["-fmacro-prefix-map", "-fdebug-prefix-map"]
        .iter()
        .enumerate()
    {
        let check = test.get_flag_supported_probes(i);
        check.must_run("nvcc").must_have("-ccbin=c++");
        let probe = format!("{probe}=/probe=/probe");
        assert!(
            check
                .args
                .windows(2)
                .any(|pair| pair == ["-Xcompiler", probe.as_str()]),
            "{:?}",
            check.args
        );
    }
    let compile = test.cmd_for_source("foo.cu");
    let remap_flags = [
        "-fmacro-prefix-map=/fixture/src=.",
        "-fdebug-prefix-map=/fixture/src=.",
    ];
    for flag in MACRO_FLAGS.iter().chain(OBJECT_FLAGS).chain(&remap_flags) {
        assert!(
            compile
                .args
                .windows(2)
                .any(|pair| pair == ["-Xcompiler", flag]),
            "{flag}: {:?}",
            compile.args
        );
    }
}

#[test]
fn msvc_cl_scope_all() {
    let mut test = Test::msvc();
    test.env.set("CARGO_TRIM_PATHS_SCOPE", "all");
    test.env.set("CARGO_TRIM_PATHS_REMAP", remap());

    test.gcc().file("foo.c").compile("foo");

    let cmd = test.cmd(0);
    for flag in MACRO_FLAGS.iter().chain(OBJECT_FLAGS) {
        cmd.must_not_have(flag)
            .must_not_have(format!("/clang:{flag}"));
    }
}

#[test]
fn clang_cl_scope_all() {
    let mut test = Test::msvc();
    test.shim("clang-cl.exe");
    test.env.set("CARGO_TRIM_PATHS_SCOPE", "all");
    test.env.set("CARGO_TRIM_PATHS_REMAP", remap());
    test.collect_flag_supported_probes();
    let mut build = test.gcc();
    build
        .compiler(test.td.path().join("clang-cl.exe"))
        .file("foo.c")
        .compile("foo");

    // clang-cl forwards Clang driver options through `/clang:<arg>`:
    // https://releases.llvm.org/8.0.0/tools/clang/docs/UsersManual.html#the-clang-option
    // The two probes that establish this are recorded where this test asked for
    // them, so the compile it is really asserting on is still `cmd(0)`.
    test.get_flag_supported_probes(0)
        .must_have("/clang:-fmacro-prefix-map=/probe=/probe");
    test.get_flag_supported_probes(1)
        .must_have("/clang:-fdebug-prefix-map=/probe=/probe");

    let cmd = test.cmd(0);
    for flag in MACRO_FLAGS.iter().chain(OBJECT_FLAGS) {
        cmd.must_not_have(flag).must_have(format!("/clang:{flag}"));
    }
}
