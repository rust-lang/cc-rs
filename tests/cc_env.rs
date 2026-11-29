#![allow(missing_docs)]

use std::env;
use std::ffi::{OsStr, OsString};
use std::path::Path;

mod support;
use crate::support::Test;

#[test]
fn ccache() {
    let mut test = Test::gnu();

    test.env.set("CC", "ccache cc");
    let compiler = test.gcc().file("foo.c").get_compiler();

    assert_eq!(compiler.path(), Path::new("cc"));
}

#[test]
fn ccache_spaces() {
    let mut test = Test::gnu();
    test.shim("ccache");

    test.env.set("CC", "ccache        cc");
    let compiler = test.gcc().file("foo.c").get_compiler();
    assert_eq!(compiler.path(), Path::new("cc"));
}

#[test]
fn distcc() {
    let mut test = Test::gnu();
    test.shim("distcc");

    test.env.set("CC", "distcc cc");
    let compiler = test.gcc().file("foo.c").get_compiler();
    assert_eq!(compiler.path(), Path::new("cc"));
}

#[test]
fn ccache_env_flags() {
    let mut test = Test::gnu();
    test.shim("ccache");

    test.env.set("CC", "ccache lol-this-is-not-a-compiler");
    let compiler = test.gcc().file("foo.c").get_compiler();
    assert_eq!(compiler.path(), Path::new("lol-this-is-not-a-compiler"));
    assert_eq!(
        compiler.cc_env(),
        OsString::from("ccache lol-this-is-not-a-compiler")
    );
    assert!(!compiler
        .cflags_env()
        .into_string()
        .unwrap()
        .contains("ccache"));
    assert!(!compiler
        .cflags_env()
        .into_string()
        .unwrap()
        .contains(" lol-this-is-not-a-compiler"));

    test.env.set("CC", "");
}

#[test]
fn leading_spaces() {
    let mut test = Test::gnu();
    test.shim("ccache");

    test.env.set("CC", " test ");
    let compiler = test.gcc().file("foo.c").get_compiler();
    assert_eq!(compiler.path(), Path::new("test"));

    test.env.set("CC", "");
}

#[test]
fn extra_flags() {
    let mut test = Test::gnu();
    test.shim("ccache");

    test.env.set("CC", "ccache cc -m32");
    let compiler = test.gcc().file("foo.c").get_compiler();
    assert_eq!(compiler.path(), Path::new("cc"));
}

#[test]
fn path_to_ccache() {
    let mut test = Test::gnu();
    test.shim("ccache");

    test.env.set("CC", "/path/to/ccache.exe cc -m32");
    let compiler = test.gcc().file("foo.c").get_compiler();
    assert_eq!(compiler.path(), Path::new("cc"));
    assert_eq!(
        compiler.cc_env(),
        OsString::from("/path/to/ccache.exe cc -m32"),
    );
}

#[test]
fn wrapper_name_ignores_case() {
    for (wrapper, custom) in [
        ("SCCACHE", None),
        ("/path/to/Ccache.EXE", None),
        ("MY-WRAPPER", Some("My-Wrapper")),
    ] {
        let mut test = Test::clang();
        if let Some(custom) = custom {
            test.env.set("CC_KNOWN_WRAPPER_CUSTOM", custom);
        }
        test.env.set("CC", format!("{wrapper} clang"));
        let compiler = test
            .gcc()
            .target("x86_64-unknown-linux-gnu")
            .host("x86_64-unknown-linux-gnu")
            .get_compiler();

        assert_eq!(compiler.path(), Path::new("clang"), "{wrapper}");
        assert!(compiler.is_like_clang(), "{wrapper}");
        let cmd = compiler.to_command();
        assert_eq!(cmd.get_program(), wrapper);
        assert_eq!(cmd.get_args().next(), Some(OsStr::new("clang")));
    }
}

#[test]
fn rustc_wrapper_name_ignores_case() {
    let mut test = Test::clang();
    test.env.set("RUSTC_WRAPPER", "SCCACHE.EXE");
    test.env.set("CC", "clang");
    let compiler = test
        .gcc()
        .target("x86_64-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu")
        .get_compiler();

    let cmd = compiler.to_command();
    assert_eq!(cmd.get_program(), "SCCACHE.EXE");
    assert_eq!(cmd.get_args().next(), Some(OsStr::new("clang")));
}

#[test]
fn rustc_wrapper_applies_to_default_compiler_and_nvcc() {
    let mut test = Test::gnu();
    test.env.set("RUSTC_WRAPPER", "sccache");
    for cuda in [false, true] {
        let compiler = test
            .gcc()
            .target("x86_64-unknown-linux-gnu")
            .host("x86_64-unknown-linux-gnu")
            .cuda(cuda)
            .cargo_warnings(false)
            .get_compiler();
        let cmd = compiler.to_command();
        assert_eq!(cmd.get_program(), "sccache", "cuda: {cuda}");
        assert_eq!(
            cmd.get_args().next(),
            Some(compiler.path().as_os_str()),
            "cuda: {cuda}"
        );
    }
}

/// The compile runs nvcc through the compiler cache from `RUSTC_WRAPPER`, and
/// a flag check runs nvcc without it, like every flag check.
#[test]
fn rustc_wrapper_skips_cuda_flag_check() {
    let target = "x86_64-unknown-linux-gnu";
    let mut test = Test::gnu();
    test.shim("nvcc").shim("sccache");
    test.env.set("NVCC", test.td.path().join("nvcc"));
    test.env.set("CXX", "c++");
    test.env.set("RUSTC_WRAPPER", "sccache");
    test.collect_flag_supported_probes();
    test.gcc()
        .target(target)
        .host(target)
        .cuda(true)
        .cudart("none")
        // Like nvcc, the shim rejects a host compiler flag given to it
        // directly.
        .env("CC_SHIM_FAIL_IF_ARG_WITHOUT_XCOMPILER", "-Wchecked")
        .flag_if_supported("-Wchecked")
        .file("foo.cu")
        .try_compile("foo")
        .unwrap();

    test.get_flag_supported_probes(0).must_run("nvcc");
    let compile = test.cmd_for_source("foo.cu");
    compile.must_run("sccache");
    assert_eq!(
        compile.args[0],
        test.td.path().join("nvcc").to_str().unwrap()
    );
    assert!(
        compile
            .args
            .windows(2)
            .any(|pair| pair == ["-Xcompiler", "-Wchecked"]),
        "{:?}",
        compile.args
    );
}

#[test]
fn cc_wrapper_wins_over_rustc_wrapper() {
    let mut test = Test::gnu();
    test.env.set("RUSTC_WRAPPER", "sccache");
    test.env.set("CC", "ccache cc");
    let cmd = test
        .gcc()
        .target("x86_64-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu")
        .get_compiler()
        .to_command();
    assert_eq!(cmd.get_program(), "ccache");
    assert_eq!(cmd.get_args().next(), Some(OsStr::new("cc")));
}

#[test]
fn more_spaces() {
    let mut test = Test::gnu();
    test.shim("ccache");

    test.env.set("CC", "cc -m32");
    let compiler = test.gcc().file("foo.c").get_compiler();
    assert_eq!(compiler.path(), Path::new("cc"));
}

#[test]
fn clang_cl() {
    for exe_suffix in ["", ".exe"] {
        let mut test = Test::clang();
        let bin = format!("clang{exe_suffix}");
        test.env.set("CC", format!("{bin} --driver-mode=cl"));
        let test_compiler = |build: cc::Build| {
            let compiler = build.get_compiler();
            assert_eq!(compiler.path(), Path::new(&*bin));
            assert!(compiler.is_like_msvc());
            assert!(compiler.is_like_clang_cl());
            let cmd = compiler.to_command();
            let args = cmd.get_args().collect::<Vec<_>>();
            assert!(args.contains(&OsStr::new("--driver-mode=cl")), "{args:?}");
        };
        test_compiler(test.gcc());
    }
}

#[test]
fn env_var_alternatives_override() {
    let compiler1 = format!("clang1{}", env::consts::EXE_SUFFIX);
    let compiler2 = format!("clang2{}", env::consts::EXE_SUFFIX);
    let compiler3 = format!("clang3{}", env::consts::EXE_SUFFIX);
    let compiler4 = format!("clang4{}", env::consts::EXE_SUFFIX);
    let compiler5 = format!("clang5{}", env::consts::EXE_SUFFIX);

    let mut test = Test::new();
    test.shim(&compiler1);
    test.shim(&compiler2);
    test.shim(&compiler3);
    test.shim(&compiler4);
    test.shim(&compiler5);

    test.env.set("CC", &compiler1);
    let compiler = test.gcc().target("x86_64-unknown-none").get_compiler();
    assert_eq!(compiler.path(), Path::new(&compiler1));

    test.env.set("HOST_CC", &compiler2);
    test.env.set("TARGET_CC", &compiler2);
    let compiler = test.gcc().target("x86_64-unknown-none").get_compiler();
    assert_eq!(compiler.path(), Path::new(&compiler2));

    test.env.set("CC_x86_64_unknown_none", &compiler3);
    let compiler = test.gcc().target("x86_64-unknown-none").get_compiler();
    assert_eq!(compiler.path(), Path::new(&compiler3));

    test.env.set("CC_x86_64-unknown-none", &compiler4);
    let compiler = test.gcc().target("x86_64-unknown-none").get_compiler();
    assert_eq!(compiler.path(), Path::new(&compiler4));

    test.env.set("CC_thumbv8m_main_none_eabi", &compiler5);
    let compiler = test.gcc().target("thumbv8m.main-none-eabi").get_compiler();
    assert_eq!(compiler.path(), Path::new(&compiler5));
}
