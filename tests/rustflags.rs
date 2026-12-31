#![allow(missing_docs)]
#![cfg(not(windows))]

use crate::support::Test;
mod support;

/// Makes the target `test` compiles for Cargo's `TARGET`, since cc inherits
/// `CARGO_ENCODED_RUSTFLAGS` only for that target.
fn cargo_target(mut test: Test) -> Test {
    let target = test.target();
    test.env.set("TARGET", target);
    test
}

#[test]
fn sanity() {
    // Sanity check - no flags
    let mut test = cargo_target(Test::gnu());
    test.env.set("CARGO_ENCODED_RUSTFLAGS", "");
    test.gcc().file("foo.c").compile("foo");
    test.cmd(0)
        .must_not_have("-fno-omit-frame-pointer")
        .must_not_have("-mno-omit-leaf-frame-pointer")
        .must_not_have("-mcmodel=small")
        .must_not_have("-msoft-float")
        .must_not_have("-fstack-protector-strong");
}

#[test]
fn inherits_rustflags() {
    // Correctly inherits flags from rustc
    let mut test = cargo_target(Test::gnu());
    test.env.set(
        "CARGO_ENCODED_RUSTFLAGS",
        "-Cforce-frame-pointers=true\u{1f}-Ccode-model=small\u{1f}-Csoft-float\u{1f}-Cdwarf-version=5\u{1f}-Zstack-protector=strong",
    );
    test.gcc().debug(true).file("foo.c").compile("foo");
    test.cmd(0)
        .must_have("-fno-omit-frame-pointer")
        .must_have("-mno-omit-leaf-frame-pointer")
        .must_have("-mcmodel=small")
        .must_have("-msoft-float")
        .must_have("-gdwarf-5")
        .must_have("-fstack-protector-strong");
}

/// GCC and Clang spell the flags that turn vectorization off differently.
#[test]
fn inherits_no_vectorize_in_the_compiler_spelling() {
    const GNU: [&str; 2] = ["-fno-tree-loop-vectorize", "-fno-tree-slp-vectorize"];
    const CLANG: [&str; 2] = ["-fno-vectorize", "-fno-slp-vectorize"];
    for (compiler, passed, not_passed) in [("cc", GNU, CLANG), ("clang", CLANG, GNU)] {
        let mut test = cargo_target(Test::gnu());
        test.shim("clang");
        test.env.set("CC", test.td.path().join(compiler));
        test.env.set(
            "CARGO_ENCODED_RUSTFLAGS",
            "-Cno-vectorize-loops\u{1f}-Cno-vectorize-slp",
        );
        test.gcc().file("foo.c").compile("foo");
        let cmd = test.cmd(0);
        for flag in passed {
            cmd.must_have(flag);
        }
        for flag in not_passed {
            cmd.must_not_have(flag);
        }
    }
}

#[test]
fn cuda_inherits_rustflags_through_xcompiler() {
    // nvcc takes only its own options, so it gets the inherited flags after
    // `-Xcompiler`, and the checks for them pass them that way too.
    let target = "x86_64-unknown-linux-gnu";
    let mut test = Test::gnu();
    test.shim("nvcc");
    test.env.set("NVCC", test.td.path().join("nvcc"));
    test.env.set("CXX", "c++");
    test.env
        .set("CARGO_ENCODED_RUSTFLAGS", "-Cforce-frame-pointers=true");
    test.env.set("TARGET", target);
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
        .file("foo.cu")
        .try_compile("foo")
        .unwrap();
    let compile = test.cmd_for_source("foo.cu");
    for flag in ["-fno-omit-frame-pointer", "-mno-omit-leaf-frame-pointer"] {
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
fn dwarf_version_without_debug_info() {
    // `-gdwarf-N` turns debug info on in the C compiler, while
    // `-Cdwarf-version` alone doesn't for rustc, so a release build must not
    // get it.
    let mut test = cargo_target(Test::gnu());
    test.env.set("CARGO_ENCODED_RUSTFLAGS", "-Cdwarf-version=5");
    test.gcc().debug(false).file("foo.c").compile("foo");
    test.cmd(0).must_not_have("-gdwarf-5");
}

#[test]
fn dwarf_version_with_debug_info() {
    let mut test = cargo_target(Test::gnu());
    test.env.set("CARGO_ENCODED_RUSTFLAGS", "-Cdwarf-version=5");
    test.gcc().debug(true).file("foo.c").compile("foo");
    // Replaces the target's default version instead of following it.
    test.cmd(0)
        .must_have("-gdwarf-5")
        .must_not_have("-gdwarf-4");
}

#[test]
fn inherits_target_features() {
    let mut test = cargo_target(Test::gnu());
    test.env.set(
        "CARGO_ENCODED_RUSTFLAGS",
        "-Ctarget-feature=+ssse3,+avx\u{1f}-C\u{1f}target-feature=+avx2,-sse4a,-sse2,+crt-static,+not-a-feature",
    );
    test.gcc().file("foo.c").compile("foo");
    test.cmd(0)
        .must_have("-mssse3")
        .must_have("-mavx")
        .must_have("-mavx2")
        .must_have("-mno-sse4a")
        .must_have_in_order("-mssse3", "-mno-sse4a")
        .must_not_have("-mno-sse2")
        .must_not_have("-mcrt-static")
        .must_not_have("-mnot-a-feature");
}

#[test]
fn inherits_target_features_msvc() {
    // `cl.exe` only has levels, so it gets the highest one that the features allow.
    let mut test = cargo_target(Test::msvc());
    test.env.set(
        "CARGO_ENCODED_RUSTFLAGS",
        "-Ctarget-feature=+ssse3,+avx\u{1f}-Ctarget-feature=+avx2,-sse4a",
    );
    test.gcc().file("foo.c").compile("foo");
    test.cmd(0)
        .must_have("/arch:AVX2")
        .must_not_have("/arch:AVX")
        .must_not_have("-mavx2");
}

#[test]
fn inherits_target_features_clang_cl() {
    // `clang-cl` takes the same flags as Clang.
    let mut test = cargo_target(Test::msvc());
    test.shim("clang-cl");
    test.env
        .set("CARGO_ENCODED_RUSTFLAGS", "-Ctarget-feature=+avx2,-sse4a");
    test.gcc()
        .compiler(test.td.path().join("clang-cl"))
        .file("foo.c")
        .compile("foo");
    test.cmd(0)
        .must_run("clang-cl")
        .must_have_in_order("-mavx2", "-mno-sse4a")
        .must_not_have("/arch:AVX2");
}

#[test]
fn target_cpu_keeps_compiler_default() {
    // The CPU is not passed on, but it tells cc-rs that rustc is not on the target's
    // default, so the `-march=x86-64` pin for x86_64 Linux no longer applies.
    let mut test = Test::gnu();
    test.env
        .set("CARGO_ENCODED_RUSTFLAGS", "-Ctarget-cpu=x86-64-v3");
    test.env.set("TARGET", "x86_64-unknown-linux-gnu");
    test.gcc()
        .target("x86_64-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu")
        .file("foo.c")
        .compile("foo");
    test.cmd(0)
        .must_not_have("-march=x86-64")
        .must_not_have("-march=x86-64-v3");
}

#[test]
fn default_target_cpu_still_pins_march() {
    // `-Ctarget-cpu=x86-64` is the target's default CPU, so the pin still applies.
    let mut test = Test::gnu();
    test.env
        .set("CARGO_ENCODED_RUSTFLAGS", "-Ctarget-cpu=x86-64");
    test.env.set("TARGET", "x86_64-unknown-linux-gnu");
    test.gcc()
        .target("x86_64-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu")
        .file("foo.c")
        .compile("foo");
    test.cmd(0).must_have("-march=x86-64");
}

#[test]
fn target_cpu_is_ignored_without_inherit_rustflags() {
    // Neither another CPU nor a flag that doesn't parse matters then.
    for flags in ["-Ctarget-cpu=x86-64-v3", "-Ctarget-cpu"] {
        let mut test = Test::gnu();
        test.env.set("CARGO_ENCODED_RUSTFLAGS", flags);
        test.env.set("TARGET", "x86_64-unknown-linux-gnu");
        test.gcc()
            .target("x86_64-unknown-linux-gnu")
            .host("x86_64-unknown-linux-gnu")
            .inherit_rustflags(false)
            .file("foo.c")
            .compile("foo");
        test.cmd(0).must_have("-march=x86-64");
    }
}

#[test]
fn no_stack_protector() {
    // Do *not* propagate -Zstack-protector=none
    let mut test = cargo_target(Test::gnu());
    test.env.set(
        "CARGO_ENCODED_RUSTFLAGS",
        "-Cforce-frame-pointers=true\u{1f}-Ccode-model=small\u{1f}-Csoft-float\u{1f}-Cdwarf-version=5\u{1f}-Zstack-protector=none",
    );
    test.gcc().debug(true).file("foo.c").compile("foo");
    test.cmd(0)
        .must_have("-fno-omit-frame-pointer")
        .must_have("-mno-omit-leaf-frame-pointer")
        .must_have("-mcmodel=small")
        .must_have("-msoft-float")
        .must_have("-gdwarf-5")
        .must_not_have("-fno-stack-protector");
}

#[test]
fn does_not_inherit_profile_flags() {
    // Do *not* propagate `-Cprofile-generate` / `-Cprofile-use`, not even to clang: the
    // C compiler's LLVM instrprof runtime and profile format may not match rustc's.
    // https://github.com/rust-lang/cc-rs/issues/1986
    fn check(mut test: Test) {
        test.env.set(
            "CARGO_ENCODED_RUSTFLAGS",
            "-Cprofile-generate=/tmp/pgo-data\u{1f}-Cprofile-use=/tmp/merged.profdata\u{1f}-Cforce-frame-pointers=true",
        );
        test.gcc().file("foo.c").compile("foo");
        test.cmd(0)
            // Other inherited flags are unaffected.
            .must_have("-fno-omit-frame-pointer")
            .must_not_have("-fprofile-generate=/tmp/pgo-data")
            .must_not_have("-fprofile-use=/tmp/merged.profdata");
    }

    // Each `Test` holds the process environment lock, so run them one at a time.
    check(cargo_target(Test::gnu()));

    let mut clang = cargo_target(Test::clang());
    clang.env.set("CC", "clang");
    check(clang);
}

#[test]
fn disabled_linker_plugin_lto_does_not_enable_clang_lto() {
    for value in ["n", "no", "off", "false"] {
        let mut test = cargo_target(Test::clang());
        test.env.set("CC", "clang");
        test.env.set(
            "CARGO_ENCODED_RUSTFLAGS",
            format!("-Clinker-plugin-lto={value}"),
        );
        test.gcc().file("foo.c").compile("foo");
        test.cmd_for_source("foo.c").must_not_have("-flto=thin");
    }
}

#[test]
fn enabled_linker_plugin_lto_preserves_clang_lto() {
    for flags in [
        "-Clinker-plugin-lto",
        "-Clinker-plugin-lto=yes",
        "-Clinker-plugin-lto=/path/to/LLVMgold.so",
        "-Clinker-plugin-lto=no\u{1f}-Clinker-plugin-lto",
    ] {
        let mut test = cargo_target(Test::clang());
        test.env.set("CC", "clang");
        test.env.set("CARGO_ENCODED_RUSTFLAGS", flags);
        test.gcc().file("foo.c").compile("foo");
        test.cmd_for_source("foo.c").must_have("-flto=thin");
    }
}

/// With nvcc the host compiler's objects stay native code, since nvcc's
/// `--device-link` step may not take LLVM bitcode. Other inherited flags still
/// reach the compile.
#[test]
fn linker_plugin_lto_does_not_enable_clang_lto_with_nvcc() {
    let target = "x86_64-unknown-linux-gnu";
    for cuda in [false, true] {
        let mut test = Test::clang();
        test.env.set("TARGET", target);
        test.shim("nvcc");
        test.env.set("NVCC", test.td.path().join("nvcc"));
        test.env.set("CXX", "clang++");
        test.env.set(
            "CARGO_ENCODED_RUSTFLAGS",
            "-Clinker-plugin-lto\u{1f}-Cforce-frame-pointers=true",
        );
        test.gcc()
            .target(target)
            .host(target)
            .cpp(true)
            .cuda(cuda)
            .cudart("none")
            .file("foo.cu")
            .compile("foo");
        let compile = test.cmd_for_source("foo.cu");
        compile
            .must_run(if cuda { "nvcc" } else { "clang++" })
            // Only a Clang gets `--target`, so the host compiler's family is
            // Clang in both builds.
            .must_have("--target=x86_64-unknown-linux-gnu")
            .must_have("-fno-omit-frame-pointer");
        if cuda {
            compile
                .must_not_have("-flto=thin")
                .must_have("-ccbin=clang++");
        } else {
            compile.must_have("-flto=thin");
        }
    }
}

/// cc looks for Clang first for linker-plugin LTO, but not as nvcc's host
/// compiler, which gets no `-flto=thin`.
#[test]
fn linker_plugin_lto_does_not_prefer_clang_for_nvcc() {
    let target = "x86_64-unknown-linux-gnu";
    for (cuda, ccbin) in [(false, true), (true, true), (true, false)] {
        let mut test = Test::gnu();
        test.shim("clang++").shim("nvcc");
        // cc looks for `clang++` on the inherited `PATH`, not on the one set
        // with `Build::env`.
        test.env.set("PATH", test.td.path());
        test.env.set("NVCC", test.td.path().join("nvcc"));
        // The build is for Cargo's `TARGET`, as in a build script.
        test.env.set("TARGET", target);
        test.env
            .set("CARGO_ENCODED_RUSTFLAGS", "-Clinker-plugin-lto");
        test.collect_flag_supported_probes();
        test.gcc()
            .target(target)
            .host(target)
            .cpp(true)
            .cuda(cuda)
            .cudart("none")
            .ccbin(ccbin)
            .flag_if_supported("-Wchecked")
            .file("foo.cu")
            .compile("foo");
        let compile = test.cmd_for_source("foo.cu");
        if cuda {
            // The flag check looks up the host compiler the same way.
            let check = test.get_flag_supported_probes(0);
            for cmd in [&compile, &check] {
                cmd.must_run("nvcc")
                    // The flags are those of `c++`, not Clang's: only a Clang
                    // gets `--target`. Without `-ccbin` they go to nvcc's own
                    // default host compiler.
                    .must_not_have("--target=x86_64-unknown-linux-gnu");
                if ccbin {
                    cmd.must_have("-ccbin=c++");
                }
            }
        } else {
            compile.must_run("clang++");
        }
    }
}

#[test]
fn linker_plugin_lto_prefers_clang() {
    for (flags, program) in [
        ("-Clinker-plugin-lto", "clang"),
        ("-Clinker-plugin-lto=yes", "clang"),
        ("-Clinker-plugin-lto=/path/to/LLVMgold.so", "clang"),
        ("-C\u{1f}linker-plugin-lto", "clang"),
        ("-Clinker-plugin-lto=no\u{1f}-Clinker-plugin-lto", "clang"),
        ("-Clinker-plugin-lto=n", "cc"),
        ("-Clinker-plugin-lto=no", "cc"),
        ("-Clinker-plugin-lto=off", "cc"),
        ("-Clinker-plugin-lto=false", "cc"),
        ("--codegen\u{1f}linker-plugin-lto=no", "cc"),
        ("-Clinker-plugin-lto\u{1f}-Clinker-plugin-lto=no", "cc"),
        ("-L/opt/linker-plugin-lto/lib", "cc"),
        ("", "cc"),
    ] {
        let mut test = cargo_target(Test::gnu());
        test.shim("clang");
        // cc looks for `clang` on the inherited `PATH`, not on the one set
        // with `Build::env`.
        test.env.set("PATH", test.td.path());
        test.env.set("CARGO_ENCODED_RUSTFLAGS", flags);
        test.gcc().file("foo.c").compile("foo");
        test.cmd_for_source("foo.c").must_run(program);
    }
}

#[test]
fn no_rustflags_does_not_prefer_clang() {
    let mut test = cargo_target(Test::gnu());
    test.shim("clang");
    test.env.set("PATH", test.td.path());
    test.env.remove("CARGO_ENCODED_RUSTFLAGS");
    test.gcc().file("foo.c").compile("foo");
    test.cmd_for_source("foo.c").must_run("cc");
}

#[test]
fn rustflags_are_not_inherited_for_another_target() {
    // Cargo's RUSTFLAGS are for Cargo's target. A build for another target, such as a
    // tool for the host while cross compiling, gets none of them.
    let mut test = Test::gnu();
    test.shim("clang");
    test.env.set("PATH", test.td.path());
    test.env.set("TARGET", "aarch64-unknown-linux-gnu");
    test.env.set(
        "CARGO_ENCODED_RUSTFLAGS",
        "-Cforce-frame-pointers=true\u{1f}-Clinker-plugin-lto\u{1f}-Ctarget-cpu=x86-64-v3\u{1f}-Cdwarf-version=5",
    );
    test.gcc()
        .target("x86_64-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu")
        .debug(true)
        .force_frame_pointer(false)
        .file("foo.c")
        .compile("foo");
    test.cmd_for_source("foo.c")
        // No linker-plugin LTO, so the default compiler and no `-flto=thin`.
        .must_run("cc")
        .must_not_have("-flto=thin")
        .must_not_have("-fno-omit-frame-pointer")
        // The other target's `-Ctarget-cpu` doesn't lift the pin.
        .must_have("-march=x86-64")
        // The target's default DWARF version, not the other target's.
        .must_have("-gdwarf-4")
        .must_not_have("-gdwarf-5");
}

#[test]
fn linker_plugin_lto_without_inherit_rustflags_does_not_prefer_clang() {
    let mut test = cargo_target(Test::gnu());
    test.shim("clang");
    test.env.set("PATH", test.td.path());
    test.env
        .set("CARGO_ENCODED_RUSTFLAGS", "-Clinker-plugin-lto");
    test.gcc()
        .inherit_rustflags(false)
        .file("foo.c")
        .compile("foo");
    test.cmd_for_source("foo.c")
        .must_run("cc")
        .must_not_have("-flto=thin");
}
