#![allow(missing_docs)]

mod support;

use support::Test;

fn must_have_pair(tool: &cc::Tool, flag: &str, path: &str) {
    assert!(
        tool.args()
            .windows(2)
            .any(|pair| pair[0] == flag && pair[1] == path),
        "missing argument pair {flag:?}, {path:?}: {:?}",
        tool.args()
    );
}

#[test]
fn external_gnu_and_clang_includes() {
    for (new_test, c, cxx) in [
        (Test::gnu as fn() -> Test, "cc", "c++"),
        (Test::clang, "clang", "clang++"),
    ] {
        for cpp in [false, true] {
            let test = new_test();
            let mut build = test.gcc();
            build
                .compiler(test.td.path().join(if cpp { cxx } else { c }))
                .cpp(cpp)
                .include("local headers")
                .include_external("vendor headers")
                .include_external("other headers");
            let compiler = build.clone().get_compiler();
            must_have_pair(&compiler, "-I", "local headers");
            must_have_pair(&compiler, "-isystem", "vendor headers");
            must_have_pair(&compiler, "-isystem", "other headers");
            assert!(!compiler.args().iter().any(|arg| arg == "-external:W0"));
            build.file("foo.c").compile("foo");
            test.cmd(0).must_have("vendor headers");
        }
    }
}

#[test]
fn external_msvc_includes() {
    for cpp in [false, true] {
        let test = Test::msvc();
        let compiler = test
            .gcc()
            .cpp(cpp)
            .include("local headers")
            .include_external("vendor headers")
            .get_compiler();
        must_have_pair(&compiler, "-I", "local headers");
        must_have_pair(&compiler, "-external:I", "vendor headers");
        assert!(compiler.args().iter().any(|arg| arg == "-external:W0"));
    }
}

#[test]
fn external_msvc_unsupported_falls_back() {
    let test = Test::msvc();
    let compiler = test
        .gcc()
        .env("CC_SHIM_FAIL_IF_ARG", "-external:W0")
        .include_external("vendor headers")
        .get_compiler();
    must_have_pair(&compiler, "-I", "vendor headers");
    assert!(!compiler.args().iter().any(|arg| arg == "-external:W0"));
    assert!(!compiler.args().iter().any(|arg| arg == "-external:I"));
}

#[test]
fn external_clang_cl_includes() {
    let test = Test::msvc();
    test.shim("clang-cl");
    let compiler = test
        .gcc()
        .compiler(test.td.path().join("clang-cl"))
        .include_external("vendor headers")
        .get_compiler();
    assert!(compiler.is_like_clang_cl());
    must_have_pair(&compiler, "-imsvc", "vendor headers");
    assert!(!compiler.args().iter().any(|arg| arg == "-external:W0"));
}

#[test]
fn external_includes_preprocess() {
    let test = Test::gnu();
    assert!(test
        .gcc()
        .include_external("vendor headers")
        .file("foo.c")
        .try_expand()
        .is_err()); // The shim records the invocation but cannot preprocess.
    test.cmd(0)
        .must_have("-E")
        .must_have_in_order("-isystem", "vendor headers");
}

#[test]
fn external_includes_msvc_assembly() {
    let mut test = Test::msvc();
    test.shim("ml64.exe");
    test.env.set("CC_MASM_ASM", test.td.path().join("ml64.exe"));
    test.gcc()
        .include_external("vendor headers")
        .file("foo.asm")
        .compile("foo");
    test.cmd(0)
        .must_have_in_order("-I", "vendor headers")
        .must_not_have("-external:I")
        .must_not_have("-external:W0");
}

#[test]
fn ordinary_includes_stay_ordinary() {
    let test = Test::msvc();
    let compiler = test.gcc().include("local headers").get_compiler();
    must_have_pair(&compiler, "-I", "local headers");
    assert!(!compiler.args().iter().any(|arg| arg == "-external:W0"));
}

#[test]
fn external_cuda_includes() {
    let mut test = Test::gnu();
    test.shim("nvcc");
    test.env.set("NVCC", test.td.path().join("nvcc"));
    let compiler = test
        .gcc()
        .cuda(true)
        .include_external("vendor headers")
        .get_compiler();
    must_have_pair(&compiler, "-isystem", "vendor headers");
}

#[cfg(all(windows, target_arch = "x86_64"))]
#[test]
fn external_native_msvc_warnings() {
    let _env = support::GlobalEnv::lock();
    let temp = tempfile::tempdir().unwrap();
    let headers = temp.path().join("vendor headers");
    std::fs::create_dir(&headers).unwrap();
    std::fs::write(
        headers.join("external.h"),
        "static int external_helper(int unused) { return 7; }\n",
    )
    .unwrap();
    for cpp in [false, true] {
        let source = temp.path().join(if cpp { "test.cpp" } else { "test.c" });
        std::fs::write(
            &source,
            "#include <external.h>\nint local_function(void) { return external_helper(0); }\n",
        )
        .unwrap();
        let mut build = cc::Build::new();
        build
            .host("x86_64-pc-windows-msvc")
            .target("x86_64-pc-windows-msvc")
            .out_dir(temp.path())
            .opt_level(0)
            .debug(false)
            .inherit_rustflags(false)
            .cpp(cpp)
            .flag("-W4")
            .warnings_into_errors(true)
            .cargo_metadata(false)
            .file(&source);
        // Other native compilers and old MSVC are covered by command tests.
        let compiler = build.get_compiler();
        if !compiler.is_like_msvc()
            || compiler.is_like_clang_cl()
            || !build.is_flag_supported("-external:W0").unwrap()
        {
            return;
        }
        assert!(build
            .clone()
            .include(&headers)
            .try_compile("ordinary")
            .is_err());
        let mut external = build.clone();
        external.include_external(&headers);
        external.try_compile("external").unwrap();
        // Suppressing external-header warnings must preserve user-code warnings.
        std::fs::write(
            &source,
            "#include <external.h>\nint local_function(int unused) { return external_helper(0); }\n",
        )
        .unwrap();
        assert!(external.try_compile("local_warning").is_err());
    }
}
