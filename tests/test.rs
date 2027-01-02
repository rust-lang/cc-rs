#![allow(deprecated)]
#![allow(missing_docs)]
#![allow(clippy::disallowed_methods)]

use std::env;
use std::process::Command;

use crate::support::{GlobalEnv, Test};

mod support;

#[test]
fn gnu_smoke() {
    let test = Test::gnu();
    test.gcc().file("foo.c").compile("foo");

    test.cmd(0)
        .must_have("-O2")
        .must_have("foo.c")
        .must_not_have("-gdwarf-4")
        .must_have("-c")
        .must_have("-ffunction-sections")
        .must_have("-fdata-sections");
    test.cmd(1)
        .must_have(test.td.path().join("9bb0a3195b9dd27a-foo.o"));
}

#[test]
fn gnu_opt_level_1() {
    let test = Test::gnu();
    test.gcc().opt_level(1).file("foo.c").compile("foo");

    test.cmd(0).must_have("-O1").must_not_have("-O2");
}

#[test]
fn gnu_opt_level_s() {
    let test = Test::gnu();
    test.gcc().opt_level_str("s").file("foo.c").compile("foo");

    test.cmd(0)
        .must_have("-Os")
        .must_not_have("-O1")
        .must_not_have("-O2")
        .must_not_have("-O3")
        .must_not_have("-Oz");
}

#[test]
fn gnu_debug() {
    let test = Test::gnu();
    test.gcc()
        .target("x86_64-unknown-linux-none")
        .debug(true)
        .file("foo.c")
        .compile("foo");
    test.cmd(0)
        .must_have("-g")
        .must_not_have("-g1")
        .must_have("-gdwarf-4");
    drop(test);

    let test = Test::gnu();
    test.gcc()
        .target("x86_64-apple-darwin")
        .debug(true)
        .file("foo.c")
        .compile("foo");
    test.cmd(0)
        .must_have("-g")
        .must_not_have("-g1")
        .must_have("-gdwarf-2");
}

#[test]
fn gnu_debug_limited() {
    let test = Test::gnu();
    test.gcc().debug_str("limited").file("foo.c").compile("foo");
    test.cmd(0).must_not_have("-g").must_have("-g1");
}

#[test]
fn gnu_debug_none() {
    let test = Test::gnu();
    test.gcc().debug_str("none").file("foo.c").compile("foo");
    test.cmd(0).must_not_have("-g").must_not_have("-g1");
}

#[test]
fn gnu_debug_unknown() {
    let test = Test::gnu();
    test.gcc().debug_str("99").file("foo.c").compile("foo");
    test.cmd(0).must_have("-g").must_not_have("-g1");
}

#[test]
fn gnu_debug_fp_auto() {
    let test = Test::gnu();
    test.gcc()
        .target("x86_64-unknown-linux-none")
        .debug(true)
        .file("foo.c")
        .compile("foo");
    test.cmd(0).must_have("-gdwarf-4");
    test.cmd(0).must_have("-fno-omit-frame-pointer");
    test.cmd(0).must_have("-mno-omit-leaf-frame-pointer");
}

#[test]
fn gnu_debug_fp() {
    let test = Test::gnu();
    test.gcc()
        .target("x86_64-unknown-linux-none")
        .debug(true)
        .file("foo.c")
        .compile("foo");
    test.cmd(0).must_have("-gdwarf-4");
    test.cmd(0).must_have("-fno-omit-frame-pointer");
    test.cmd(0).must_have("-mno-omit-leaf-frame-pointer");
}

#[test]
fn gnu_debug_nofp() {
    let test = Test::gnu();
    test.gcc()
        .target("x86_64-unknown-linux-none")
        .debug(true)
        .force_frame_pointer(false)
        .file("foo.c")
        .compile("foo");
    test.cmd(0).must_have("-gdwarf-4");
    test.cmd(0).must_not_have("-fno-omit-frame-pointer");
    test.cmd(0).must_not_have("-mno-omit-leaf-frame-pointer");
    drop(test);

    let test = Test::gnu();
    test.gcc()
        .target("x86_64-unknown-linux-none")
        .force_frame_pointer(false)
        .debug(true)
        .file("foo.c")
        .compile("foo");
    test.cmd(0).must_have("-gdwarf-4");
    test.cmd(0).must_not_have("-fno-omit-frame-pointer");
    test.cmd(0).must_not_have("-mno-omit-leaf-frame-pointer");
}

#[test]
fn gnu_arm_neon_is_vfpv3_not_vfpv4() {
    for (target, prefix) in [
        ("thumbv7neon-unknown-linux-gnueabihf", "arm-linux-gnueabihf"),
        (
            "thumbv7neon-unknown-linux-musleabihf",
            "arm-linux-musleabihf",
        ),
        ("armv7neon-unknown-linux-gnueabihf", "arm-linux-gnueabihf"),
    ] {
        let test = Test::gnu();
        test.shim(&format!("{prefix}-gcc"))
            .shim(&format!("{prefix}-ar"));
        test.gcc().target(target).file("foo.c").compile("foo");
        test.cmd(0)
            .must_have("-mfpu=neon")
            .must_not_have("-mfpu=neon-vfpv4");
        drop(test);
    }
}

#[test]
fn gnu_warnings_into_errors() {
    let test = Test::gnu();
    test.gcc()
        .warnings_into_errors(true)
        .file("foo.c")
        .compile("foo");

    test.cmd(0).must_have("-Werror");
}

#[test]
fn gnu_warnings() {
    let test = Test::gnu();
    test.gcc()
        .warnings(true)
        .flag("-Wno-missing-field-initializers")
        .file("foo.c")
        .compile("foo");

    test.cmd(0).must_have("-Wall").must_have("-Wextra");
}

#[test]
fn gnu_warnings_disabled() {
    let test = Test::gnu();
    test.gcc().warnings(false).file("foo.c").compile("foo");

    test.cmd(0).must_have("-w").must_not_have("-Wall");
}

#[test]
fn gnu_extra_warnings0() {
    let test = Test::gnu();
    test.gcc()
        .warnings(true)
        .extra_warnings(false)
        .flag("-Wno-missing-field-initializers")
        .file("foo.c")
        .compile("foo");

    test.cmd(0).must_have("-Wall").must_not_have("-Wextra");
}

#[test]
fn gnu_extra_warnings1() {
    let test = Test::gnu();
    test.gcc()
        .warnings(false)
        .extra_warnings(true)
        .flag("-Wno-missing-field-initializers")
        .file("foo.c")
        .compile("foo");

    test.cmd(0)
        .must_have("-w")
        .must_not_have("-Wall")
        .must_have("-Wextra");
}

#[test]
fn gnu_warnings_overridable() {
    let test = Test::gnu();
    test.gcc()
        .warnings(true)
        .flag("-Wno-missing-field-initializers")
        .file("foo.c")
        .compile("foo");

    test.cmd(0)
        .must_have_in_order("-Wall", "-Wno-missing-field-initializers");
}

#[test]
fn gnu_x86_64() {
    for vendor in &["unknown-linux-gnu", "apple-darwin"] {
        let target = format!("x86_64-{}", vendor);
        let test = Test::gnu();
        test.gcc()
            .target(&target)
            .host(&target)
            .file("foo.c")
            .compile("foo");

        test.cmd(0).must_have("-fPIC").must_have("-m64");
    }
}

#[test]
fn gnu_x86_64_no_pic() {
    for vendor in &["unknown-linux-gnu", "apple-darwin"] {
        let target = format!("x86_64-{}", vendor);
        let test = Test::gnu();
        test.gcc()
            .pic(false)
            .target(&target)
            .host(&target)
            .file("foo.c")
            .compile("foo");

        test.cmd(0).must_not_have("-fPIC");
    }
}

#[test]
fn gnu_i686() {
    for vendor in &["unknown-linux-gnu", "apple-darwin"] {
        let target = format!("i686-{}", vendor);
        let test = Test::gnu();
        test.gcc()
            .target(&target)
            .host(&target)
            .file("foo.c")
            .compile("foo");

        test.cmd(0).must_have("-m32");
    }
}

#[test]
fn gnu_i686_pic() {
    for vendor in &["unknown-linux-gnu", "apple-darwin"] {
        let target = format!("i686-{}", vendor);
        let test = Test::gnu();
        test.gcc()
            .pic(true)
            .target(&target)
            .host(&target)
            .file("foo.c")
            .compile("foo");

        test.cmd(0).must_have("-fPIC");
    }
}

#[test]
fn gnu_x86_64_no_plt() {
    let target = "x86_64-unknown-linux-gnu";
    let test = Test::gnu();
    test.gcc()
        .pic(true)
        .use_plt(false)
        .target(target)
        .host(target)
        .file("foo.c")
        .compile("foo");
    test.cmd(0).must_have("-fno-plt");
}

#[test]
fn gnu_x86_64_linux_pins_baseline_cpu() {
    for target in &["x86_64-unknown-linux-gnu", "x86_64-unknown-linux-musl"] {
        let test = Test::gnu();
        test.gcc()
            .target(target)
            .host(target)
            .file("foo.c")
            .compile("foo");

        test.cmd(0).must_have("-march=x86-64");
    }
}

#[test]
fn gnu_x86_64_keeps_compiler_default_outside_linux() {
    for target in &[
        "x86_64-apple-darwin",
        "x86_64-pc-windows-gnu",
        "x86_64-unknown-freebsd",
    ] {
        let test = Test::gnu();
        // On a Windows host cc would run `gcc.exe` for the MinGW target, which
        // is not one of the shims.
        test.gcc()
            .target(target)
            .host(target)
            .compiler(test.td.path().join("cc"))
            .file("foo.c")
            .compile("foo");

        test.cmd(0).must_not_have("-march=x86-64");
    }
}

#[test]
fn gnu_x86_64_linux_pins_baseline_cpu_through_nvcc() {
    // nvcc takes only its own options, so the host compiler's go through `-Xcompiler`.
    let target = "x86_64-unknown-linux-gnu";
    let mut test = Test::gnu();
    test.shim("nvcc");
    test.env.set("NVCC", test.td.path().join("nvcc"));
    let compiler = test
        .gcc()
        .target(target)
        .host(target)
        .cuda(true)
        .try_get_compiler()
        .unwrap();
    let args: Vec<_> = compiler
        .args()
        .iter()
        .map(|arg| arg.to_str().unwrap())
        .collect();
    assert!(
        args.windows(2)
            .any(|pair| pair == ["-Xcompiler", "-march=x86-64"]),
        "{args:?}"
    );
}

#[test]
fn gnu_x86_64_linux_passes_crt_static_through_nvcc() {
    let target = "x86_64-unknown-linux-gnu";
    let mut test = Test::gnu();
    test.shim("nvcc");
    test.env.set("TARGET", target);
    test.env.set("HOST", target);
    test.env.set("NVCC", test.td.path().join("nvcc"));
    test.env.set("CARGO_CFG_TARGET_FEATURE", "crt-static");
    let compiler = test
        .gcc()
        .target(target)
        .host(target)
        .cuda(true)
        .try_get_compiler()
        .unwrap();
    let args: Vec<_> = compiler
        .args()
        .iter()
        .map(|arg| arg.to_str().unwrap())
        .collect();
    assert!(
        args.windows(2)
            .any(|pair| pair == ["-Xcompiler", "-static"]),
        "{args:?}"
    );
    assert!(
        !args
            .iter()
            .enumerate()
            .any(|(i, arg)| *arg == "-static" && (i == 0 || args[i - 1] != "-Xcompiler")),
        "{args:?}"
    );
}

#[test]
fn gnu_x86_64_linux_passes_static_flag_through_nvcc() {
    let target = "x86_64-unknown-linux-gnu";
    let mut test = Test::gnu();
    test.shim("nvcc");
    test.env.set("NVCC", test.td.path().join("nvcc"));
    let compiler = test
        .gcc()
        .target(target)
        .host(target)
        .cuda(true)
        .static_flag(true)
        .try_get_compiler()
        .unwrap();
    let args: Vec<_> = compiler
        .args()
        .iter()
        .map(|arg| arg.to_str().unwrap())
        .collect();
    assert!(
        args.windows(2)
            .any(|pair| pair == ["-Xcompiler", "-static"]),
        "{args:?}"
    );
    assert!(
        !args
            .iter()
            .enumerate()
            .any(|(i, arg)| *arg == "-static" && (i == 0 || args[i - 1] != "-Xcompiler")),
        "{args:?}"
    );
}

/// nvcc gets the family of the host compiler it runs, so cc doesn't detect the
/// family of nvcc itself, which would run nvcc without `-ccbin`.
#[test]
fn cuda_takes_family_from_host_compiler() {
    // The host compiler, and a default flag of its family that nvcc gets
    // through `-Xcompiler`.
    for (target, host, archiver, host_flag) in [
        ("x86_64-unknown-linux-gnu", "c++", "ar", "-fPIC"),
        ("x86_64-pc-windows-msvc", "cl", "lib.exe", "-nologo"),
    ] {
        for ccbin in [true, false] {
            let mut test = Test::gnu();
            test.shim("nvcc").shim("cl").shim("lib.exe");
            test.env.set("NVCC", test.td.path().join("nvcc"));
            test.env.set("CXX", host);
            test.collect_family_detection_probes();
            let mut build = test.gcc();
            build
                .target(target)
                .host(target)
                .cuda(true)
                .cudart("none")
                .ccbin(ccbin)
                .archiver(test.td.path().join(archiver))
                .file("foo.cu");
            build.try_compile("foo").unwrap();

            assert!(test.family_detection_probes_must_run(host) > 0);
            // nvcc runs in the build's environment, which holds `NVCC`.
            let nvcc = build.try_get_compiler().unwrap().to_command();
            assert!(
                nvcc.get_envs().any(|(key, _)| key == "NVCC"),
                "{target}: nvcc doesn't run in the build's environment"
            );
            let compile = test.cmd_for_source("foo.cu");
            assert_eq!(compile.program, test.td.path().join("nvcc"));
            if ccbin {
                compile.must_have(format!("-ccbin={host}"));
            } else {
                assert!(
                    !compile.args.iter().any(|arg| arg.starts_with("-ccbin")),
                    "{:?}",
                    compile.args
                );
            }
            assert!(
                compile
                    .args
                    .windows(2)
                    .any(|pair| pair == ["-Xcompiler", host_flag]),
                "{target}: {:?}",
                compile.args
            );
        }
    }
}

/// Each argument of an nvcc command other than `-Xcompiler`, and whether it
/// comes after `-Xcompiler`, which passes it on to the host compiler. A
/// `-Xcompiler` that passes on another `-Xcompiler` or nothing is listed too.
fn nvcc_args(args: &[String]) -> Vec<(&str, bool)> {
    let mut nvcc_args = Vec::new();
    let mut for_host = false;
    for arg in args {
        if arg == "-Xcompiler" && !for_host {
            for_host = true;
        } else {
            nvcc_args.push((arg.as_str(), for_host));
            for_host = false;
        }
    }
    if for_host {
        nvcc_args.push(("-Xcompiler", false));
    }
    nvcc_args
}

/// A CUDA flag check runs nvcc the way the compile does: with the same
/// `-ccbin`, and with the host compiler's flags after `-Xcompiler`, the flag
/// it checks included.
#[test]
fn cuda_flag_check_runs_nvcc_like_the_compile() {
    for (target, host, archiver, host_default) in [
        (
            "x86_64-unknown-linux-gnu",
            "c++",
            "ar",
            "-ffunction-sections",
        ),
        ("x86_64-pc-windows-msvc", "cl", "lib.exe", "-nologo"),
    ] {
        for ccbin in [true, false] {
            for supported in [true, false] {
                let mut test = Test::gnu();
                test.shim("nvcc").shim("cl").shim("lib.exe");
                test.env.set("NVCC", test.td.path().join("nvcc"));
                test.env.set("CXX", host);
                test.collect_flag_supported_probes();
                let mut build = test.gcc();
                build
                    .target(target)
                    .host(target)
                    .cuda(true)
                    .cudart("none")
                    .ccbin(ccbin)
                    .archiver(test.td.path().join(archiver))
                    // Like nvcc, the shim rejects a host compiler flag given
                    // to it directly.
                    .env("CC_SHIM_FAIL_IF_ARG_WITHOUT_XCOMPILER", "-Wchecked")
                    .flag_if_supported("-Wchecked")
                    .file("foo.cu");
                if !supported {
                    build.env("CC_SHIM_FAIL_IF_ARG", "-Wchecked");
                }
                build.try_compile("foo").unwrap();

                let check = test.get_flag_supported_probes(0);
                check.must_run("nvcc");
                let compile = test.cmd_for_source("foo.cu");
                let ccbin_arg = format!("-ccbin={host}");
                assert_eq!(check.has(ccbin_arg.as_ref()), ccbin, "{:?}", check.args);
                assert_eq!(compile.has(ccbin_arg.as_ref()), ccbin, "{:?}", compile.args);

                let check_args = nvcc_args(&check.args);
                let compile_args = nvcc_args(&compile.args);
                assert!(check_args.contains(&("-Wchecked", true)), "{check_args:?}");
                assert_eq!(compile_args.contains(&("-Wchecked", true)), supported);
                for args in [&check_args, &compile_args] {
                    assert!(args.contains(&(host_default, true)), "{args:?}");
                }
                // Each other flag that both pass goes to nvcc the same way.
                for check_arg in check_args.iter().filter(|(arg, _)| *arg != "-Wchecked") {
                    if let Some(compile_arg) = compile_args.iter().find(|arg| arg.0 == check_arg.0)
                    {
                        assert_eq!(check_arg, compile_arg, "{target}");
                    }
                }
            }
        }
    }
}

/// For a Clang host the check leaves out a `-v` from `CXXFLAGS`, since Clang's
/// verbose output on stderr would fail it. On a CUDA build the `-Xcompiler`
/// before it has to go too, or it would take the next argument.
#[test]
fn cuda_flag_check_drops_verbose_flag_with_its_xcompiler() {
    let target = "x86_64-unknown-linux-gnu";
    let mut test = Test::gnu();
    test.shim("nvcc").shim("clang++");
    test.env.set("NVCC", test.td.path().join("nvcc"));
    test.env.set("CXX", "clang++");
    test.env.set("CXXFLAGS", "-DBEFORE -v -DAFTER -v");
    test.collect_flag_supported_probes();
    let supported = test
        .gcc()
        .target(target)
        .host(target)
        .cuda(true)
        .is_flag_supported("-Wchecked")
        .unwrap();
    assert!(supported);

    let check = test.get_flag_supported_probes(0);
    check.must_run("nvcc").must_not_have("-v");
    // Every `-Xcompiler` still passes on the argument it came with.
    let check_args = nvcc_args(&check.args);
    assert!(
        !check_args.iter().any(|(arg, _)| *arg == "-Xcompiler"),
        "{check_args:?}"
    );
    assert!(
        check_args.windows(5).any(|args| args
            == [
                ("-Wchecked", true),
                ("-DBEFORE", true),
                ("-DAFTER", true),
                ("-Wno-unused-command-line-argument", true),
                ("-o", false),
            ]),
        "{check_args:?}"
    );
}

/// `ccbin` and `prefer_clang_cl_over_msvc` change the host compiler a CUDA
/// flag check runs, so clones that differ in them don't share an answer.
#[test]
fn cuda_flag_check_cache_key_has_host_compiler_options() {
    let target = "x86_64-unknown-linux-gnu";
    let mut test = Test::gnu();
    test.shim("nvcc");
    test.env.set("NVCC", test.td.path().join("nvcc"));
    test.env.set("CXX", "c++");
    let mut with_ccbin = test.gcc();
    with_ccbin
        .target(target)
        .host(target)
        .cuda(true)
        // The check only passes without `-ccbin`.
        .env("CC_SHIM_FAIL_IF_ARG", "-ccbin=c++");
    let mut without_ccbin = with_ccbin.clone();
    without_ccbin.ccbin(false);
    assert!(!with_ccbin.is_flag_supported("-Wchecked").unwrap());
    assert!(without_ccbin.is_flag_supported("-Wchecked").unwrap());
    drop(test);

    // cc finds the host compiler, as `CXX` isn't set. A Windows host finds
    // `cl.exe` in Visual Studio, other hosts the one in `VCINSTALLDIR`, and
    // preferring clang-cl gives another host compiler on both.
    #[cfg(windows)]
    let mut test = Test::msvc_autodetect();
    #[cfg(not(windows))]
    let (mut test, _) = msvc_prefer_clang_cl_env::test_with_cl_exe();
    test.shim("nvcc").shim("c++");
    test.env.set("NVCC", test.td.path().join("nvcc"));
    test.collect_flag_supported_probes();
    let mut cl = test.gcc();
    cl.cuda(true).cargo_warnings(false);
    let mut clang_cl = cl.clone();
    clang_cl.prefer_clang_cl_over_msvc(true);
    assert!(cl.is_flag_supported("-Wchecked").unwrap());
    assert!(clang_cl.is_flag_supported("-Wchecked").unwrap());
    let ccbin = |i| {
        let check = test.get_flag_supported_probes(i);
        let ccbin = check
            .args
            .into_iter()
            .find(|arg| arg.starts_with("-ccbin="));
        ccbin.unwrap()
    };
    assert_ne!(ccbin(0), ccbin(1));
}

/// A CUDA build that finds nvcc checks a flag for the host compiler, and one
/// given the same nvcc with `Build::compiler` checks it for nvcc, so the two
/// don't share an answer, whichever checks first.
#[test]
fn cuda_flag_check_cache_key_has_found_nvcc() {
    let target = "x86_64-unknown-linux-gnu";
    for found_first in [true, false] {
        let mut test = Test::gnu();
        test.shim("nvcc");
        let nvcc = test.td.path().join("nvcc");
        test.env.set("NVCC", &nvcc);
        test.env.set("CXX", "c++");
        let mut found = test.gcc();
        found
            .target(target)
            .host(target)
            .cuda(true)
            .cargo_warnings(false)
            // Like nvcc, the shim rejects a host compiler flag given to it
            // directly.
            .env("CC_SHIM_FAIL_IF_ARG_WITHOUT_XCOMPILER", "-Wchecked");
        let mut given = found.clone();
        given.compiler(&nvcc);
        let supported = |build: &cc::Build| build.is_flag_supported("-Wchecked").unwrap();
        if found_first {
            assert!(supported(&found));
            assert!(!supported(&given));
        } else {
            assert!(!supported(&given));
            assert!(supported(&found));
        }
    }
}

#[test]
fn gnu_aarch64_none_no_pic() {
    for target in &["aarch64-unknown-none-softfloat", "aarch64-unknown-none"] {
        let test = Test::gnu();
        test.gcc()
            .target(target)
            .host(target)
            .file("foo.c")
            .compile("foo");

        test.cmd(0).must_not_have("-fPIC");
    }
}

#[test]
fn gnu_uefi_no_pic() {
    for arch in &["aarch64", "i686", "x86_64"] {
        let target = format!("{}-unknown-uefi", arch);
        let test = Test::gnu();
        test.gcc()
            .target(&target)
            .host(&target)
            .file("foo.c")
            .compile("foo");

        test.cmd(0).must_not_have("-fPIC");
    }
}

#[test]
fn gnu_set_stdlib() {
    let test = Test::gnu();
    test.gcc()
        .cpp_set_stdlib(Some("foo"))
        .file("foo.c")
        .compile("foo");

    test.cmd(0).must_not_have("-stdlib=foo");
}

#[test]
fn gnu_include() {
    let test = Test::gnu();
    test.gcc().include("foo/bar").file("foo.c").compile("foo");

    test.cmd(0).must_have("-I").must_have("foo/bar");
}

#[test]
fn gnu_define() {
    let test = Test::gnu();
    test.gcc()
        .define("FOO", "bar")
        .define("BAR", None)
        .file("foo.c")
        .compile("foo");

    test.cmd(0).must_have("-DFOO=bar").must_have("-DBAR");
}

#[test]
fn gnu_compile_assembly() {
    let test = Test::gnu();
    test.gcc().file("foo.S").compile("foo");
    test.cmd(0).must_have("foo.S");
}

#[test]
fn gnu_shared() {
    let test = Test::gnu();
    test.gcc()
        .file("foo.c")
        .shared_flag(true)
        .static_flag(false)
        .compile("foo");

    test.cmd(0).must_have("-shared").must_not_have("-static");
}

#[test]
fn gnu_flag_if_supported() {
    let test = Test::gnu();
    test.gcc()
        .file("foo.c")
        .flag("-v")
        // The probe runs against the shim on this `PATH`, so tell the shim to
        // reject one flag and stand in for a compiler that does not know it.
        // Before this was hermetic the probe reached whatever compiler the
        // machine happened to have, and the test had to skip Windows.
        .env("CC_SHIM_FAIL_IF_ARG", "-Wflag-does-not-exist")
        .flag_if_supported("-Wall")
        .flag_if_supported("-Wflag-does-not-exist")
        .compile("foo");

    test.cmd(0)
        .must_have("-v")
        .must_have("-Wall")
        .must_not_have("-Wflag-does-not-exist");
}

#[test]
fn several_flags_if_supported_are_each_probed_once_and_keep_their_order() {
    let mut test = Test::gnu();
    test.collect_flag_supported_probes();
    test.gcc()
        .flag_if_supported("-Wfirst")
        .flag_if_supported("-Wsecond")
        .flag_if_supported("-Wfirst")
        .flag_if_supported("-Wthird")
        .file("foo.c")
        .compile("foo");

    let mut probed: Vec<String> = (0..3)
        .flat_map(|i| test.get_flag_supported_probes(i).args)
        .filter(|arg| ["-Wfirst", "-Wsecond", "-Wthird"].contains(&arg.as_str()))
        .collect();
    probed.sort();
    assert_eq!(probed, ["-Wfirst", "-Wsecond", "-Wthird"]);

    let compile = test.cmd(0);
    let passed: Vec<&str> = compile
        .args
        .iter()
        .map(String::as_str)
        .filter(|arg| ["-Wfirst", "-Wsecond", "-Wthird"].contains(arg))
        .collect();
    assert_eq!(passed, ["-Wfirst", "-Wsecond", "-Wfirst", "-Wthird"]);
}

#[test]
fn msvc_flag_probes_serialize_pdb_writes() {
    let mut test = Test::msvc();
    test.collect_flag_supported_probes();
    test.gcc()
        .flag_if_supported("-W4")
        .flag_if_supported("-WX")
        .try_get_compiler()
        .unwrap();

    for i in 0..2 {
        test.get_flag_supported_probes(i).must_have("-FS");
    }
}

#[cfg(feature = "parallel")]
#[test]
fn msvc_flag_that_fails_in_parallel_is_probed_again() {
    let mut test = Test::msvc();
    test.collect_flag_supported_probes();
    test.gcc()
        .env("CC_SHIM_FAIL_IF_ARG", "-Wflag-does-not-exist")
        .flag_if_supported("-W4")
        .flag_if_supported("-Wflag-does-not-exist")
        .try_get_compiler()
        .unwrap();

    test.get_flag_supported_probes(2)
        .must_have("-Wflag-does-not-exist");
}

/// `try_get_compiler` works without the compiler, and compiling names it.
#[test]
fn flags_if_supported_with_a_missing_compiler() {
    let test = Test::gnu();
    for flags in [&["-Wfirst"][..], &["-Wfirst", "-Wsecond"]] {
        let mut build = test.gcc();
        build
            .compiler(test.td.path().join("missing-cc"))
            .file("foo.c");
        for flag in flags {
            build.flag_if_supported(flag);
        }
        build.try_get_compiler().unwrap();
        let err = build.try_compile("foo").unwrap_err().to_string();
        assert!(err.contains("failed to find tool"), "{err}");
        assert!(err.contains("missing-cc"), "{err}");
    }
}

#[test]
fn flags_if_supported_with_a_relative_compiler_path() {
    let test = Test::gnu();
    let compiler = test.td.path().join("cc");
    let Ok(relative) = compiler.strip_prefix(std::env::current_dir().unwrap()) else {
        // The target directory is somewhere else, so there is no such path.
        return;
    };
    let tool = test
        .gcc()
        .compiler(relative)
        .flag_if_supported("-Wfirst")
        .flag_if_supported("-Wsecond")
        .try_get_compiler()
        .unwrap();

    for flag in ["-Wfirst", "-Wsecond"] {
        assert!(
            tool.args().iter().any(|arg| arg == flag),
            "{:?}",
            tool.args()
        );
    }
}

/// `flag` and `flag_if_supported` reach the command line in the order they
/// were called in.
/// <https://github.com/rust-lang/cc-rs/issues/855>
#[test]
fn flag_and_flag_if_supported_keep_order() {
    let test = Test::gnu();
    test.gcc()
        .file("foo.c")
        .env("CC_SHIM_FAIL_IF_ARG", "-Wflag-does-not-exist")
        .flag_if_supported("-xc")
        .flag("-xc++")
        .flag_if_supported("-Wflag-does-not-exist")
        .flag("-std=c++11")
        .flag_if_supported("-Wshadow")
        .compile("foo");

    test.cmd(0)
        .must_have_in_order("-xc", "-xc++")
        .must_have_in_order("-xc++", "-std=c++11")
        .must_have_in_order("-std=c++11", "-Wshadow")
        .must_not_have("-Wflag-does-not-exist");
}

/// `flag_if_supported` must probe even when `OUT_DIR` is unset.
/// <https://github.com/rust-lang/cc-rs/issues/1765>
#[test]
fn flag_if_supported_without_out_dir() {
    let mut test = Test::gnu();
    test.env.remove("OUT_DIR");
    test.collect_flag_supported_probes();

    let compiler = test
        .gcc_without_out_dir()
        .env("CC_SHIM_FAIL_IF_ARG", "-Wflag-does-not-exist")
        .flag_if_supported("-Wall")
        .flag_if_supported("-Wflag-does-not-exist")
        .try_get_compiler()
        .expect("try_get_compiler should succeed without OUT_DIR");

    assert!(
        compiler.args().iter().any(|a| a == "-Wall"),
        "supported flag should be applied without OUT_DIR, args: {:?}",
        compiler.args()
    );
    assert!(
        !compiler.args().iter().any(|a| a == "-Wflag-does-not-exist"),
        "unsupported flag should still be rejected without OUT_DIR, args: {:?}",
        compiler.args()
    );

    test.get_flag_supported_probes(0)
        .must_have("-Wall")
        .must_have("-c");
}

/// Without `OUT_DIR`, the probe's object is a tempfile. `cl.exe` adds `.obj`
/// to an output path without an extension, which would leave the object
/// behind when the tempfile is removed, so the path must have one.
#[test]
fn msvc_flag_if_supported_without_out_dir_object_has_extension() {
    let mut test = Test::msvc();
    test.env.remove("OUT_DIR");
    test.collect_flag_supported_probes();

    test.gcc_without_out_dir()
        .flag_if_supported("-W4")
        .try_get_compiler()
        .unwrap();

    let probe = test.get_flag_supported_probes(0);
    let fo = probe
        .args
        .iter()
        .find(|arg| arg.starts_with("-Fo"))
        .unwrap_or_else(|| panic!("no -Fo in {:?}", probe.args));
    assert!(
        std::path::Path::new(&fo[3..]).extension().is_some(),
        "the probe object needs an extension: {fo:?}"
    );
}

#[test]
fn compiler_family_probes() {
    for (markers, accepts_help, debug, probes) in [
        (r#""gcc""#, false, false, 1),
        (r#""clang" "gcc""#, false, false, 3),
        (r#""clang""#, true, false, 2),
        (r#""clang" "gcc""#, true, false, 3),
        (r#""clang" "gcc""#, true, true, 2),
    ] {
        let mut test = Test::gnu();
        test.collect_family_detection_probes();
        let mut build = test.gcc();
        build
            .compiler("cc")
            .cargo_debug(debug)
            .env("CC_SHIM_STDOUT_FOR_FAMILY_DETECTION", markers);
        if !accepts_help {
            build.env("CC_SHIM_FAIL_IF_ARG", "-?");
        }

        let tool = build.try_get_compiler().unwrap();
        if accepts_help {
            // A successful -? takes precedence even if we also ran --version.
            assert!(tool.is_like_clang_cl());
        } else if markers.contains("clang") {
            assert!(tool.is_like_clang());
        } else {
            assert!(tool.is_like_gnu());
        }
        assert_eq!(test.family_detection_probes_must_run("cc"), probes);
        test.get_family_detection_probes(0).must_have("-E");
        if probes == 3 {
            // Either child may record its arguments first.
            let mut args = test.get_family_detection_probes(1).args;
            args.extend(test.get_family_detection_probes(2).args);
            args.sort();
            assert_eq!(args, ["--version", "-?"]);
        }
    }
}

#[test]
fn compiler_family_probes_pass_compiler_args() {
    let mut test = Test::gnu();
    test.shim("wrapper");
    test.collect_family_detection_probes();
    test.env
        .set("CC", "wrapper clang-sub --target=aarch64-linux-gnu");
    let tool = test
        .gcc()
        .env("CC_SHIM_STDOUT_FOR_FAMILY_DETECTION", r#""clang" "gcc""#)
        .env("CC_SHIM_FAIL_IF_ARG", "-?")
        .try_get_compiler()
        .unwrap();

    assert!(tool.is_like_clang());
    assert_eq!(test.family_detection_probes_must_run("wrapper"), 3);

    let preprocess = test.get_family_detection_probes(0);
    assert_eq!(
        &preprocess.args[..3],
        ["clang-sub", "--target=aarch64-linux-gnu", "-E"]
    );

    let mut followups = [
        test.get_family_detection_probes(1).args,
        test.get_family_detection_probes(2).args,
    ];
    followups.sort();
    assert_eq!(
        followups,
        [
            vec!["clang-sub", "--target=aarch64-linux-gnu", "--version"],
            vec!["clang-sub", "--target=aarch64-linux-gnu", "-?"],
        ]
    );
}

#[test]
fn compiler_family_probes_drop_dependency_output_flags() {
    let mut test = Test::gnu();
    test.collect_family_detection_probes();
    test.env.set(
        "CC",
        "cc -MD -MF dep.d -MT dep.o -Wp,-MD,wp.d --driver-mode=g++",
    );
    let tool = test
        .gcc()
        .env("CC_SHIM_STDOUT_FOR_FAMILY_DETECTION", r#""clang" "gcc""#)
        .env("CC_SHIM_FAIL_IF_ARG", "-?")
        .try_get_compiler()
        .unwrap();

    assert!(tool.is_like_clang());
    assert_eq!(test.family_detection_probes_must_run("cc"), 3);
    for idx in 0..3 {
        let probe = test.get_family_detection_probes(idx);
        probe
            .must_have("--driver-mode=g++")
            .must_not_have("-MD")
            .must_not_have("-MF")
            .must_not_have("dep.d")
            .must_not_have("-MT")
            .must_not_have("dep.o")
            .must_not_have("-Wp,-MD,wp.d");
    }
}

#[test]
fn compiler_family_probes_preserve_msvc_crt_and_driver_mode() {
    {
        let mut test = Test::gnu();
        test.shim("clang");
        test.collect_family_detection_probes();
        test.env.set("CC", "clang -MT --driver-mode=cl");
        let tool = test
            .gcc()
            .env("CC_SHIM_STDOUT_FOR_FAMILY_DETECTION", r#""clang" "gcc""#)
            .try_get_compiler()
            .unwrap();

        assert!(tool.is_like_clang_cl());
        assert_eq!(test.family_detection_probes_must_run("clang"), 2);
        for idx in 0..2 {
            test.get_family_detection_probes(idx)
                .must_have("-MT")
                .must_have("--driver-mode=cl");
        }
    }

    {
        let mut test = Test::gnu();
        test.shim("clang-cl");
        test.collect_family_detection_probes();
        test.env
            .set("CC", "clang-cl -MT --target=x86_64-pc-windows-msvc");
        let tool = test.gcc().try_get_compiler().unwrap();

        assert!(tool.is_like_clang_cl());
        assert_eq!(test.family_detection_probes_must_run("clang-cl"), 1);
        test.get_family_detection_probes(0)
            .must_have("-MT")
            .must_have("--target=x86_64-pc-windows-msvc");
    }
}

/// cc's own probing invocations run in the environment `Build::env` sets up,
/// and record only the class of probe a test asks for by name.
/// <https://github.com/rust-lang/cc-rs/issues/1859>
#[test]
fn probe_env_overrides() {
    let mut test = Test::gnu();
    test.collect_family_detection_probes()
        .collect_flag_supported_probes();
    test.gcc()
        .flag_if_supported("-Wprobed")
        .file("foo.c")
        .compile("foo");

    // Both probes went to the shim this `PATH` resolves `cc` to, rather than to
    // whatever compiler the ambient environment happens to have.
    test.get_family_detection_probes(0).must_have("-E");
    test.get_flag_supported_probes(0)
        .must_have("-Wprobed")
        .must_have("-c");

    // Neither took an `out{i}` slot, so the compile is still the first
    // invocation however many probes cc decided to run.
    test.cmd(0).must_have("foo.c").must_have("-Wprobed");
}

#[cfg(not(windows))]
#[test]
fn gnu_flag_if_supported_cpp() {
    let test = Test::gnu();
    test.gcc()
        .cpp(true)
        .file("foo.cpp")
        .flag_if_supported("-std=c++11")
        .compile("foo");

    test.cmd(0).must_have("-std=c++11");
}

#[test]
fn gnu_static() {
    let test = Test::gnu();
    test.gcc()
        .file("foo.c")
        .shared_flag(false)
        .static_flag(true)
        .compile("foo");

    test.cmd(0).must_have("-static").must_not_have("-shared");
}

#[test]
fn gnu_crt_static_not_applied_when_target_overridden() {
    let mut test = Test::gnu();
    test.shim("x86_64-linux-musl-gcc")
        .shim("x86_64-linux-musl-ar");
    test.env.set("TARGET", "x86_64-unknown-linux-musl");
    test.env.set("CARGO_CFG_TARGET_FEATURE", "crt-static");

    // Case 1: Compiling for Cargo's TARGET -> crt-static triggers -static
    test.gcc()
        .target("x86_64-unknown-linux-musl")
        .file("foo.c")
        .compile("foo");
    test.cmd(0).must_have("-static");

    drop(test);

    let mut test = Test::gnu();
    test.shim("x86_64-linux-gnu-gcc")
        .shim("x86_64-linux-gnu-ar");
    test.env.set("TARGET", "x86_64-unknown-linux-musl");
    test.env.set("CARGO_CFG_TARGET_FEATURE", "crt-static");

    // Case 2: Target is overridden (e.g. for HOST tools) -> crt-static must NOT apply
    test.gcc()
        .target("x86_64-unknown-linux-gnu")
        .file("foo.c")
        .compile("foo");
    test.cmd(0).must_not_have("-static");
}

#[test]
fn gnu_no_dash_dash() {
    let test = Test::gnu();
    test.gcc().file("foo.c").compile("foo");

    test.cmd(0).must_not_have("--");
}

#[test]
fn gnu_std_c() {
    let test = Test::gnu();
    test.gcc().file("foo.c").std("c11").compile("foo");

    test.cmd(0).must_have("-std=c11");
}

#[test]
fn msvc_smoke() {
    let test = Test::msvc();
    test.gcc().file("foo.c").compile("foo");

    test.cmd(0)
        .must_have("-O2")
        .must_have("foo.c")
        .must_not_have("-Z7")
        .must_have("-c")
        .must_have("-MD")
        .must_not_have("-Tp")
        .must_not_have("-TP");
    test.cmd(1).must_have("9bb0a3195b9dd27a-foo.o");
}

#[test]
fn msvc_opt_level_0() {
    let test = Test::msvc();
    test.gcc().opt_level(0).file("foo.c").compile("foo");

    test.cmd(0).must_not_have("-O2");
}

#[test]
fn msvc_debug() {
    let test = Test::msvc();
    test.gcc().debug(true).file("foo.c").compile("foo");
    test.cmd(0).must_have("-Z7");
}

#[test]
fn msvc_include() {
    let test = Test::msvc();
    test.gcc().include("foo/bar").file("foo.c").compile("foo");

    test.cmd(0).must_have("-I").must_have("foo/bar");
}

#[test]
fn msvc_define() {
    let test = Test::msvc();
    test.gcc()
        .define("FOO", "bar")
        .define("BAR", None)
        .file("foo.c")
        .compile("foo");

    test.cmd(0).must_have("-DFOO=bar").must_have("-DBAR");
}

#[test]
fn msvc_link_flag_is_ignored() {
    // Regression test for issue #1331
    // https://github.com/rust-lang/cc-rs/issues/1331
    //
    // cl passes `/link` and everything after it to the linker, so the source
    // file would never reach the compiler. cc only compiles, so drop them.
    let test = Test::msvc();
    test.gcc()
        .flag("/GS-")
        .flag("/link")
        .flag("/NODEFAULTLIB")
        .define("FOO", None)
        .file("foo.c")
        .compile("foo");

    test.cmd(0)
        .must_have("/GS-")
        .must_not_have("/link")
        .must_not_have("/NODEFAULTLIB")
        .must_have("-DFOO")
        .must_have_in_order("-c", "foo.c");
}

#[test]
fn clang_cl_link_flag_is_ignored() {
    let test = Test::msvc();
    test.shim("clang-cl");
    test.gcc()
        .compiler(test.td.path().join("clang-cl"))
        .flag("-link")
        .flag("/NODEFAULTLIB")
        .file("foo.c")
        .compile("foo");

    test.cmd(0)
        .must_not_have("-link")
        .must_not_have("/NODEFAULTLIB")
        .must_have("foo.c");
}

#[test]
fn msvc_link_flag_if_supported_is_ignored() {
    // `flag_if_supported("/link")` must not reach cl either, and the entries
    // after it are dropped without being probed, the same as after `flag`.
    let test = Test::msvc();
    let mut build = test.gcc();
    build
        .flag("/GS-")
        .flag_if_supported("/link")
        .flag_if_supported("/NODEFAULTLIB")
        .file("foo.c");
    assert!(!build.is_flag_supported("/link").unwrap());
    build.compile("foo");

    test.cmd(0)
        .must_have("/GS-")
        .must_not_have("/link")
        .must_not_have("/NODEFAULTLIB")
        .must_have_in_order("-c", "foo.c");
}

#[test]
fn msvc_flag_after_link_flag_if_supported_is_ignored() {
    // What comes after `/link` is meant for the linker whichever method
    // added the `/link`, so a later `flag` is dropped as well.
    let test = Test::msvc();
    test.gcc()
        .flag("/GS-")
        .flag_if_supported("/link")
        .flag("/NODEFAULTLIB")
        .file("foo.c")
        .compile("foo");

    test.cmd(0)
        .must_have("/GS-")
        .must_not_have("/link")
        .must_not_have("/NODEFAULTLIB")
        .must_have_in_order("-c", "foo.c");
}

#[test]
fn gnu_link_flag_is_kept() {
    let test = Test::gnu();
    test.gcc().flag("/link").file("foo.c").compile("foo");

    test.cmd(0).must_have("/link");
}

#[test]
fn msvc_static_crt() {
    let test = Test::msvc();
    test.gcc().static_crt(true).file("foo.c").compile("foo");

    test.cmd(0).must_have("-MT");
}

#[test]
fn msvc_no_static_crt() {
    let test = Test::msvc();
    test.gcc().static_crt(false).file("foo.c").compile("foo");

    test.cmd(0).must_have("-MD");
}

#[test]
fn msvc_crt_static_not_applied_when_target_overridden() {
    let mut test = Test::msvc();
    test.env.set("TARGET", "x86_64-pc-windows-msvc");
    test.env.set("CARGO_CFG_TARGET_FEATURE", "crt-static");

    // Case 1: Compiling for Cargo's TARGET -> crt-static triggers -MT
    test.gcc()
        .target("x86_64-pc-windows-msvc")
        .file("foo.c")
        .compile("foo");
    test.cmd(0).must_have("-MT").must_not_have("-MD");

    drop(test);

    let mut test = Test::msvc();
    test.env.set("TARGET", "x86_64-pc-windows-msvc");
    test.env.set("CARGO_CFG_TARGET_FEATURE", "crt-static");

    // Case 2: Target is overridden -> crt-static does not apply and defaults to -MD
    test.gcc()
        .target("i686-pc-windows-msvc")
        .host("i686-pc-windows-msvc")
        .file("foo.c")
        .compile("foo");
    test.cmd(0).must_have("-MD").must_not_have("-MT");
}

#[test]
fn msvc_no_dash_dash() {
    let test = Test::msvc();
    test.gcc().file("foo.c").compile("foo");

    test.cmd(0).must_not_have("--");
}

#[test]
fn msvc_std_c() {
    let test = Test::msvc();
    test.gcc().file("foo.c").std("c11").compile("foo");

    test.cmd(0).must_have("-std:c11");
}

/// `src` joined to cl.exe's `-Tp`, the way cc passes a `.cc` source.
fn joined_tp(src: &std::path::Path) -> std::ffi::OsString {
    let mut arg = std::ffi::OsString::from("-Tp");
    arg.push(src);
    arg
}

#[test]
fn msvc_cpp_cc_source_not_treated_as_object() {
    // Regression test for issue #1877
    // https://github.com/rust-lang/cc-rs/issues/1877
    //
    // MSVC does not recognize `.cc` as C++ (only `.cpp` / `.cxx`). Without
    // `-Tp` it emits D9024 and treats the file as an object input, so the
    // `-Fo` output (e.g. `*-mimalloc-static.o`) is never generated.
    // libmimalloc-sys 0.1.49 writes `OUT_DIR/mimalloc-static.cc` when
    // `cpp(true)` on MSVC. Use per-file `-Tp` only for `.cc` rather than `/TP`,
    // which would compile every input as C++.

    let test = Test::msvc();
    let src = test.td.path().join("mimalloc-static.cc");
    let intermediates = test
        .gcc()
        .cpp(true)
        .std("c++17")
        .file(&src)
        .compile_intermediates();

    assert_eq!(intermediates.len(), 1);
    assert!(
        intermediates[0]
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with("mimalloc-static.o")),
        "object output should be derived from the `.cc` source, got {:?}",
        intermediates[0]
    );

    // The path is joined to `-Tp`, so wrappers that parse cl's arguments
    // can't read `-Tp` as a flag of its own and the path as another input.
    test.cmd(0)
        .must_have(joined_tp(&src))
        .must_not_have("-Tp")
        .must_not_have(&src)
        .must_not_have("-TP")
        .must_have("-std:c++17")
        .must_have("-c");

    let compile_args = &test.cmd(0).args;
    assert!(
        compile_args
            .iter()
            .any(|arg| arg.starts_with("-Fo") && arg.ends_with("mimalloc-static.o")),
        "object output should be the `-Fo` destination: {compile_args:?}"
    );
    assert!(
        !compile_args
            .iter()
            .any(|arg| arg.ends_with("mimalloc-static.o") && !arg.starts_with("-Fo")),
        "object output path must not appear as a source: {compile_args:?}"
    );
}

#[test]
fn msvc_cpp_expand_cc_source_joins_tp() {
    // `expand` passes the source to cl the same way as a compile.
    let test = Test::msvc();
    let src = test.td.path().join("mimalloc-static.cc");
    // The shim records the command, then declines to preprocess.
    assert!(test
        .gcc()
        .cpp(true)
        .file(&src)
        .cargo_warnings(false)
        .try_expand()
        .is_err());

    test.cmd_for_source(joined_tp(&src))
        .must_have("-E")
        .must_not_have("-Tp")
        .must_not_have(&src);
}

#[test]
fn msvc_cpp_does_not_pass_tp_for_c_or_cpp() {
    // `-Tp` is only required for `.cc`. Passing it (or `/TP`) for `.c` would
    // compile C as C++.
    let test = Test::msvc();
    let c_src = test.td.path().join("foo.c");
    let cpp_src = test.td.path().join("bar.cpp");
    let cc_src = test.td.path().join("baz.cc");
    test.gcc()
        .cpp(true)
        .file(&c_src)
        .file(&cpp_src)
        .file(&cc_src)
        .compile("foo");

    // With `parallel`, this also covers the parallel path.
    test.cmd_for_source(joined_tp(&cc_src))
        .must_not_have("-Tp")
        .must_not_have(&cc_src);
    test.cmd_for_source(&c_src)
        .must_not_have("-Tp")
        .must_not_have("/Tp")
        .must_not_have("-TP");
    test.cmd_for_source(&cpp_src)
        .must_not_have("-Tp")
        .must_not_have("/Tp")
        .must_not_have("-TP");
}

#[test]
fn clang_cl_cpp_cc_does_not_use_tp() {
    // clang-cl recognizes `.cc` and uses `--` as a path delimiter. `-Tp` must
    // not be passed after `--`, and is not needed before it.
    let test = Test::msvc();
    test.shim("clang-cl");
    let src = test.td.path().join("mimalloc-static.cc");
    test.gcc()
        .compiler(test.td.path().join("clang-cl"))
        .cpp(true)
        .file(&src)
        .compile_intermediates();

    test.cmd(0)
        .must_have(&src)
        .must_have("--")
        .must_not_have("-Tp")
        .must_not_have("/Tp")
        .must_not_have("-TP");
}

#[test]
fn msvc_warnings_disabled() {
    let test = Test::msvc();
    test.gcc().warnings(false).file("foo.c").compile("foo");

    test.cmd(0).must_have("-W0").must_not_have("-W4");
}

#[test]
fn asm_flags() {
    let test = Test::gnu();
    test.gcc()
        .file("foo.c")
        .file("x86_64.asm")
        .file("x86_64.S")
        .asm_flag("--abc")
        .compile("foo");
    test.cmd_for_source("foo.c").must_not_have("--abc");
    test.cmd_for_source("x86_64.asm").must_have("--abc");
    test.cmd_for_source("x86_64.S").must_have("--abc");
}

#[test]
fn msvc_masm_env_override() {
    let mut test = Test::msvc();
    test.shim("masm-wrapper");
    test.env.set("CC_MASM_ASM", "masm-wrapper --from-env");
    test.gcc().debug(true).file("foo.asm").compile("foo");

    test.cmd_for_source("foo.asm")
        .must_run("masm-wrapper")
        .must_have_in_order("--from-env", "-nologo")
        .must_have("-Zi")
        .must_not_have("-m64");
}

#[test]
fn msvc_masm_env_override_with_target_prefix() {
    let mut test = Test::msvc();
    test.shim("masm-generic").shim("masm-for-target");
    test.env.set("CC_MASM_ASM", "masm-generic --generic");
    test.env.set(
        "CC_MASM_ASM_x86_64_pc_windows_msvc",
        "masm-for-target --for-target",
    );
    test.gcc().file("foo.asm").compile("foo");

    test.cmd_for_source("foo.asm")
        .must_run("masm-for-target")
        .must_have("--for-target")
        .must_not_have("--generic");
}

#[test]
fn msvc_masm_llvm_ml_gets_target_bitness() {
    for (target, bitness, other) in [
        ("x86_64-pc-windows-msvc", "-m64", "-m32"),
        ("i686-pc-windows-msvc", "-m32", "-m64"),
    ] {
        let mut test = Test::msvc();
        test.shim("llvm-ml");
        test.env.set("CC_MASM_ASM", "llvm-ml");
        test.gcc()
            .target(target)
            .host(target)
            .debug(true)
            .file("foo.asm")
            .compile("foo");

        test.cmd_for_source("foo.asm")
            .must_run("llvm-ml")
            .must_have(bitness)
            .must_not_have(other)
            .must_not_have("-Zi");
    }
}

#[test]
fn msvc_masm_llvm_ml_name_ignores_case() {
    let mut test = Test::msvc();
    test.shim("LLVM-ML.exe");
    test.env.set("CC_MASM_ASM", "LLVM-ML.exe");
    test.gcc().debug(true).file("foo.asm").compile("foo");

    test.cmd_for_source("foo.asm")
        .must_run("LLVM-ML")
        .must_have("-m64")
        .must_not_have("-Zi");
}

#[test]
fn msvc_masm_llvm_ml_user_bitness_wins() {
    let mut test = Test::msvc();
    test.shim("llvm-ml");
    test.env.set("CC_MASM_ASM", "llvm-ml -m32");
    test.gcc().file("foo.asm").compile("foo");

    // llvm-ml takes the last `-m`.
    test.cmd_for_source("foo.asm")
        .must_run("llvm-ml")
        .must_have_in_order("-m64", "-m32");
}

#[test]
fn msvc_armasm_uses_o_output_flag() {
    for (target, asm) in [
        ("aarch64-pc-windows-msvc", "armasm64"),
        ("arm64ec-pc-windows-msvc", "armasm64"),
        ("thumbv7a-pc-windows-msvc", "armasm"),
    ] {
        let mut test = Test::msvc();
        test.shim(asm);
        test.env.set("CC_MASM_ASM", asm);
        test.gcc()
            .target(target)
            .host(target)
            .file("foo.asm")
            .compile("foo");

        let cmd = test.cmd_for_source("foo.asm");
        cmd.must_run(asm).must_have("-o").must_not_have("-c");
        let out_idx = cmd
            .args
            .iter()
            .position(|arg| arg == "-o")
            .expect("missing -o flag");
        assert!(
            cmd.args
                .get(out_idx + 1)
                .map_or(false, |arg| arg.ends_with("foo.o")),
            "expected object output path after -o: {:?}",
            cmd.args
        );
        assert!(
            !cmd.args.iter().any(|arg| arg.starts_with("-Fo")),
            "armasm does not accept -Fo: {:?}",
            cmd.args
        );
    }

    // x86_64 MASM still uses `-Fo` even when the C compiler is clang.
    {
        let mut test = Test::msvc();
        test.shim("clang").shim("ml64");
        test.env.set("CC_MASM_ASM", "ml64");
        test.gcc().compiler("clang").file("foo.asm").compile("foo");
        let ml_cmd = test.cmd_for_source("foo.asm");
        ml_cmd.must_run("ml64").must_have("-c").must_not_have("-o");
        assert!(
            ml_cmd
                .args
                .iter()
                .any(|arg| arg.starts_with("-Fo") && arg.ends_with("foo.o")),
            "ml64 should use -Fo: {:?}",
            ml_cmd.args
        );
    }

    // Compiling C on ARM MSVC still uses `-Fo`.
    {
        let test = Test::msvc();
        test.gcc()
            .target("aarch64-pc-windows-msvc")
            .host("aarch64-pc-windows-msvc")
            .file("foo.c")
            .compile("foo");
        let c_cmd = test.cmd_for_source("foo.c");
        c_cmd.must_have("-c").must_not_have("-o");
        assert!(
            c_cmd
                .args
                .iter()
                .any(|arg| arg.starts_with("-Fo") && arg.ends_with("foo.o")),
            "cl on ARM should use -Fo for C sources: {:?}",
            c_cmd.args
        );
    }
}

// A Windows host with Visual Studio finds `ml64.exe` there, so the fallback to
// llvm-ml can only be tested elsewhere. The shims here also have no `.exe`
// suffix.
#[cfg(not(windows))]
mod msvc_masm_fallback {
    use std::ffi::OsString;
    use std::fs;
    use std::path::PathBuf;

    use super::Test;

    /// Put clang-cl and the LLVM `tool` in a folder that is not on `PATH`, so
    /// the tool can only be found through clang-cl.
    fn clang_cl_with(test: &Test, tool: &str) -> PathBuf {
        let llvm_bin = test.td.path().join("llvm").join("bin");
        fs::create_dir_all(&llvm_bin).unwrap();
        fs::copy(&test.gcc, llvm_bin.join("clang-cl")).unwrap();
        fs::copy(&test.gcc, llvm_bin.join(tool)).unwrap();
        llvm_bin
    }

    #[test]
    fn llvm_ml_on_path() {
        let test = Test::msvc();
        test.shim("llvm-ml");
        test.gcc().debug(true).file("foo.asm").compile("foo");

        test.cmd_for_source("foo.asm")
            .must_run("llvm-ml")
            .must_have("-m64")
            .must_not_have("-Zi");
    }

    #[test]
    fn llvm_ml_next_to_clang_cl() {
        let test = Test::msvc();
        let llvm_bin = clang_cl_with(&test, "llvm-ml");
        test.gcc()
            .compiler(llvm_bin.join("clang-cl"))
            .file("foo.asm")
            .file("bar.asm")
            .compile("foo");

        for src in ["foo.asm", "bar.asm"] {
            let execution = test.cmd_for_source(src);
            execution.must_have("-m64");
            assert_eq!(execution.program, llvm_bin.join("llvm-ml"));
        }
        // One lookup serves both files.
        test.cmd_for_source("--print-search-dirs")
            .must_run("clang-cl");
    }

    #[test]
    fn ml_on_path_is_kept() {
        let test = Test::msvc();
        test.shim("ml64.exe").shim("llvm-ml");
        test.gcc().debug(true).file("foo.asm").compile("foo");

        test.cmd_for_source("foo.asm")
            .must_run("ml64")
            .must_have("-Zi")
            .must_not_have("-m64");
    }

    #[test]
    fn no_llvm_ml_for_arm() {
        let test = Test::msvc();
        test.shim("llvm-ml");
        let result = test
            .gcc()
            .target("aarch64-pc-windows-msvc")
            .host("aarch64-pc-windows-msvc")
            .cargo_warnings(false)
            .file("foo.asm")
            .try_compile("foo");

        assert!(
            !test.td.path().join("out0").exists(),
            "{:?} ran",
            test.cmd(0).program
        );
        let err = result.unwrap_err();
        assert!(err.to_string().contains("armasm64.exe"), "{err}");
    }

    #[test]
    fn clang_cl_archiver_is_llvm_lib_next_to_it() {
        let test = Test::new();
        let llvm_bin = clang_cl_with(&test, "llvm-lib");
        test.gcc()
            .target("x86_64-pc-windows-msvc")
            .host("x86_64-pc-windows-msvc")
            .compiler(llvm_bin.join("clang-cl"))
            .file("foo.c")
            .compile("foo");

        let mut out = OsString::from("-out:");
        out.push(test.td.path().join("libfoo.a"));
        assert_eq!(test.cmd_for_source(out).program, llvm_bin.join("llvm-lib"));
    }

    #[test]
    fn clang_cl_archiver_is_llvm_lib_next_to_it_arm64ec() {
        let test = Test::new();
        let llvm_bin = clang_cl_with(&test, "llvm-lib");
        test.gcc()
            .target("arm64ec-pc-windows-msvc")
            .host("arm64ec-pc-windows-msvc")
            .compiler(llvm_bin.join("clang-cl"))
            .file("foo.c")
            .compile("foo");

        let mut out = OsString::from("-out:");
        out.push(test.td.path().join("libfoo.a"));
        let archive = test.cmd_for_source(out);
        assert_eq!(archive.program, llvm_bin.join("llvm-lib"));
        archive.must_have("/machine:arm64ec");
    }
}

#[test]
fn gnu_apple_sysroot() {
    let targets = ["aarch64-apple-darwin", "x86_64-apple-darwin"];

    for target in targets {
        let test = Test::gnu();
        test.shim("fake-gcc")
            .gcc()
            .compiler("fake-gcc")
            .target(target)
            .host(target)
            .file("foo.c")
            .compile("foo");

        let cmd = test.cmd(0);
        cmd.must_not_have("-isysroot");
    }
}

#[test]
#[cfg(target_os = "macos")] // Invokes xcrun
fn gnu_apple_arch() {
    let cases = [
        ("x86_64-apple-darwin", "x86_64"),
        ("x86_64h-apple-darwin", "x86_64h"),
        ("aarch64-apple-darwin", "arm64"),
        ("arm64e-apple-darwin", "arm64e"),
        ("i686-apple-darwin", "i386"),
        ("aarch64-apple-ios", "arm64"),
        ("armv7s-apple-ios", "armv7s"),
        ("arm64_32-apple-watchos", "arm64_32"),
        ("armv7k-apple-watchos", "armv7k"),
    ];

    for (target, arch) in cases {
        let test = Test::gnu();
        test.shim("fake-gcc")
            .gcc()
            .compiler("fake-gcc")
            .target(target)
            .host("aarch64-apple-darwin")
            .file("foo.c")
            .compile("foo");

        let cmd = test.cmd(0);
        cmd.must_have_in_order("-arch", arch);
    }
}

#[test]
#[cfg(target_os = "macos")] // Invokes xcrun
fn gnu_apple_deployment_target() {
    let cases = [
        ("x86_64-apple-darwin", "-mmacosx-version-min=10.12"),
        ("aarch64-apple-darwin", "-mmacosx-version-min=10.12"),
        ("aarch64-apple-ios", "-miphoneos-version-min=10.0"),
        ("aarch64-apple-ios-sim", "-mios-simulator-version-min=10.0"),
        ("x86_64-apple-ios", "-mios-simulator-version-min=10.0"),
        ("aarch64-apple-ios-macabi", "-mtargetos=ios10.0-macabi"),
        ("aarch64-apple-tvos", "-mappletvos-version-min=10.0"),
        (
            "aarch64-apple-tvos-sim",
            "-mappletvsimulator-version-min=10.0",
        ),
        ("aarch64-apple-watchos", "-mwatchos-version-min=5.0"),
        (
            "aarch64-apple-watchos-sim",
            "-mwatchsimulator-version-min=5.0",
        ),
        ("aarch64-apple-visionos", "-mtargetos=xros1.0"),
        ("aarch64-apple-visionos-sim", "-mtargetos=xros1.0-simulator"),
    ];

    for (target, os_version_flag) in cases {
        let mut test = Test::gnu();

        // Avoid dependency on environment in test.
        test.env.set("MACOSX_DEPLOYMENT_TARGET", "10.12");
        test.env.set("IPHONEOS_DEPLOYMENT_TARGET", "10.0");
        test.env.set("TVOS_DEPLOYMENT_TARGET", "10.0");
        test.env.set("WATCHOS_DEPLOYMENT_TARGET", "5.0");
        test.env.set("XROS_DEPLOYMENT_TARGET", "1.0");

        test.shim("fake-gcc")
            .gcc()
            .compiler("fake-gcc")
            .target(target)
            .host("aarch64-apple-darwin")
            .file("foo.c")
            .compile("foo");

        let cmd = test.cmd(0);
        cmd.must_have(os_version_flag);
    }
}

#[cfg(target_os = "macos")]
#[test]
fn macos_cpp_minimums() {
    let versions = &[
        // Too low
        ("10.7", (10, 9)),
        // Minimum
        ("10.9", (10, 9)),
        // Higher
        ("11.0", (11, 0)),
    ];

    let target = "x86_64-apple-darwin";
    for (deployment_target, set_version) in versions {
        let test = Test::gnu();
        test.gcc()
            .target(target)
            .host(target)
            .cpp(true)
            .env("MACOSX_DEPLOYMENT_TARGET", deployment_target)
            .file("foo.c")
            .compile("foo");

        let exec = test.cmd(0);
        let deployment_arg = exec
            .args
            .iter()
            .find_map(|arg| arg.strip_prefix("-mmacosx-version-min="))
            .expect("no deployment target argument was set");

        let mut deployment_parts = deployment_arg.split('.').map(|v| v.parse::<u32>().unwrap());

        let major = deployment_parts.next().unwrap();
        let minor = deployment_parts.next().unwrap();

        // Check that we are on at least our minimums since this test reads from system
        // SDK state, and that can vary per-system. It should never go lower then the deployment
        // target we pass.
        assert!(major >= set_version.0);

        // If still on 10.x make sure `x` didn't go lower.
        if major == set_version.0 {
            assert!(minor >= set_version.1);
        }
    }

    let test = Test::gnu();
    test.gcc()
        .target(target)
        .host(target)
        .env("MACOSX_DEPLOYMENT_TARGET", "10.7")
        .file("foo.c")
        .compile("foo");

    // No C++ leaves it untouched
    test.cmd(0).must_have("-mmacosx-version-min=10.7");
}

#[cfg(target_os = "macos")]
#[test]
fn clang_apple_tvos() {
    let target = "aarch64-apple-tvos";
    let test = Test::clang();
    test.gcc()
        .env("TVOS_DEPLOYMENT_TARGET", "9.0")
        .target(target)
        .host(target)
        .file("foo.c")
        .compile("foo");

    test.cmd(0).must_have("--target=arm64-apple-tvos");
    test.cmd(0).must_have("-mappletvos-version-min=9.0");
}

#[cfg(target_os = "macos")]
#[test]
fn clang_apple_mac_catalyst() {
    let output = GlobalEnv::output(std::process::Command::new("xcrun").args([
        "--show-sdk-path",
        "--sdk",
        "macosx",
    ]));
    if !output.status.success() {
        return;
    }
    let sdkroot = core::str::from_utf8(&output.stdout).unwrap().trim();

    let test = Test::clang();
    let mut build = test.gcc();
    build
        .target("aarch64-apple-ios-macabi")
        .env("IPHONEOS_DEPLOYMENT_TARGET", "15.0")
        .file("foo.c")
        .compile("foo");
    let execution = test.cmd(0);

    execution.must_have("--target=arm64-apple-ios15.0-macabi");
    // --target and -mtargetos= don't mix
    execution.must_not_have("-mtargetos=");
    execution.must_have_in_order("-isysroot", sdkroot);
    execution.must_have_in_order(
        "-isystem",
        &format!("{sdkroot}/System/iOSSupport/usr/include"),
    );
    execution.must_have_in_order(
        "-iframework",
        &format!("{sdkroot}/System/iOSSupport/System/Library/Frameworks"),
    );
    execution.must_have(format!(
        "-F{sdkroot}/System/iOSSupport/System/Library/Frameworks"
    ));

    // Only for linking. Clang warns about it when it compiles.
    let lib_dir = format!("-L{sdkroot}/System/iOSSupport/usr/lib");
    execution.must_not_have(&lib_dir);
    // The shim cannot preprocess, but it records the command.
    build.try_expand().unwrap_err();
    test.cmd(3).must_have("-E").must_not_have(&lib_dir);
    let compiler = build.get_compiler();
    assert!(compiler.args().iter().any(|arg| *arg == *lib_dir));
}

#[cfg(target_os = "macos")]
#[test]
fn clang_apple_tvsimulator() {
    let target = "x86_64-apple-tvos";

    let test = Test::clang();
    test.gcc()
        .env("TVOS_DEPLOYMENT_TARGET", "9.0")
        .target(target)
        .host(target)
        .file("foo.c")
        .compile("foo");

    test.cmd(0)
        .must_have("--target=x86_64-apple-tvos-simulator");
    test.cmd(0).must_have("-mappletvsimulator-version-min=9.0");
}

#[cfg(target_os = "macos")]
#[test]
fn clang_apple_visionos() {
    // Only run this test if visionOS is available on the host machine
    let output = GlobalEnv::output(std::process::Command::new("xcrun").args([
        "--show-sdk-version",
        "--sdk",
        "xros",
    ]));
    if !output.status.success() {
        return;
    }

    let test = Test::clang();
    test.gcc()
        .env("XROS_DEPLOYMENT_TARGET", "1.0")
        .target("aarch64-apple-visionos")
        .file("foo.c")
        .compile("foo");

    dbg!(test.cmd(0).args);

    test.cmd(0).must_have("--target=arm64-apple-xros1.0");
    // --target and -mtargetos= don't mix.
    test.cmd(0).must_not_have("-mtargetos=");

    // Flags that don't exist.
    test.cmd(0).must_not_have("-mxros-version-min=1.0");
    test.cmd(0).must_not_have("-mxrsimulator-version-min=1.0");
}

#[cfg(target_os = "macos")]
#[test]
fn apple_sdkroot_wrong() {
    for (target, sdk, wrong_platform) in [
        ("aarch64-apple-ios", "iphoneos", "MacOSX.platform"),
        ("aarch64-apple-ios-macabi", "macosx", "iPhoneOS.platform"),
    ] {
        let output = GlobalEnv::output(std::process::Command::new("xcrun").args([
            "--show-sdk-path",
            "--sdk",
            sdk,
        ]));
        if !output.status.success() {
            continue;
        }

        let test = Test::clang();
        // The folder has to exist, cc ignores any other `SDKROOT` anyway.
        let wrong_sdkroot = test.td.path().join(wrong_platform);
        std::fs::create_dir(&wrong_sdkroot).unwrap();
        test.gcc()
            .env("SDKROOT", &wrong_sdkroot)
            .target(target)
            .file("foo.c")
            .compile("foo");

        dbg!(test.cmd(0).args);

        test.cmd(0)
            .must_have(core::str::from_utf8(&output.stdout).unwrap().trim());
        test.cmd(0).must_not_have(&wrong_sdkroot);
    }
}

#[test]
fn compile_intermediates() {
    let test = Test::gnu();
    let intermediates = test
        .gcc()
        .file("foo.c")
        .file("x86_64.asm")
        .file("x86_64.S")
        .asm_flag("--abc")
        .compile_intermediates();

    assert_eq!(intermediates.len(), 3);

    assert!(intermediates[0].display().to_string().contains("foo"));
    assert!(intermediates[1].display().to_string().contains("x86_64"));
    assert!(intermediates[2].display().to_string().contains("x86_64"));
}

/// Clang doesn't know the extensions and the ABI of a RISC-V target without an
/// OS it knows in its triple, so cc passes the ones rustc uses.
#[test]
fn clang_riscv_march_and_mabi() {
    for (target, march, mabi) in [
        ("riscv32e-unknown-none-elf", "rv32e", "ilp32e"),
        ("riscv32emc-unknown-none-elf", "rv32emc", "ilp32e"),
        ("riscv32i-unknown-none-elf", "rv32i", "ilp32"),
        ("riscv32im-risc0-zkvm-elf", "rv32im", "ilp32"),
        ("riscv32imac-esp-espidf", "rv32imac", "ilp32"),
        ("riscv32imac-unknown-xous-elf", "rv32imac", "ilp32"),
        ("riscv32imafc-unknown-none-elf", "rv32imafc", "ilp32f"),
        ("riscv32imfc-unknown-none-elf", "rv32imfc", "ilp32f"),
        ("riscv64im-unknown-none-elf", "rv64im", "lp64"),
        ("riscv64imac-unknown-none-elf", "rv64imac", "lp64"),
        ("riscv64gc-unknown-none-elf", "rv64gc", "lp64d"),
        ("riscv64gc-unknown-nuttx-elf", "rv64gc", "lp64d"),
        // Clang doesn't know the defaults of these OSes.
        ("riscv64gc-unknown-redox", "rv64gc", "lp64d"),
        ("riscv64gc-unknown-managarm-mlibc", "rv64gc", "lp64d"),
        // Not a target of rustc, so cc makes up the triple.
        ("riscv32imc_zba-vendor-none-elf", "rv32imc_zba", "ilp32"),
    ] {
        let test = Test::clang();
        test.gcc()
            .target(target)
            .host("x86_64-unknown-linux-gnu")
            .compiler(test.td.path().join("clang"))
            .archiver(test.td.path().join("ar"))
            // Comes later, so it takes precedence.
            .flag("-march=custom")
            .file("foo.c")
            .compile("foo");
        let march = format!("-march={march}");
        test.cmd(0)
            .must_have(format!("-mabi={mabi}"))
            .must_have_in_order(&march, "-march=custom");
    }

    // Clang takes the defaults of the OS.
    for target in [
        "riscv32gc-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "riscv64gc-unknown-freebsd",
        "riscv64gc-unknown-hermit",
        "riscv64-linux-android",
    ] {
        let test = Test::clang();
        let compiler = test
            .gcc()
            .target(target)
            .host("x86_64-unknown-linux-gnu")
            .compiler(test.td.path().join("clang"))
            .get_compiler();
        assert!(
            !compiler.args().iter().any(|arg| {
                let arg = arg.to_str().unwrap();
                arg.starts_with("-march=") || arg.starts_with("-mabi=")
            }),
            "{target}: {:?}",
            compiler.args()
        );
    }
}

#[test]
fn clang_android() {
    let target = "arm-linux-androideabi";

    // On Windows, we don't use the Android NDK shims for Clang, so verify that
    // we use "clang" and set the target correctly.
    #[cfg(windows)]
    {
        let mut test = Test::new();
        test.shim("clang").shim("llvm-ar");
        test.collect_ar_detection_probes();
        test.gcc()
            .target(target)
            .host("x86_64-pc-windows-msvc")
            .file("foo.c")
            .compile("foo");
        test.cmd(0).must_have("--target=arm-linux-androideabi");

        // The NDK probe runs in the environment `Build::env` set up, so it
        // finds the `llvm-ar` this test put on `PATH` rather than falling
        // back to a target-prefixed name that is not there.
        test.get_ar_detection_probes(0).must_have("--version");
    }

    // On non-Windows, we do use the shims, so make sure that we use the shim
    // and don't set the target.
    #[cfg(not(windows))]
    {
        let test = Test::new();
        test.shim("arm-linux-androideabi-clang")
            .shim("arm-linux-androideabi-ar")
            .shim("llvm-ar");
        test.gcc().target(target).file("foo.c").compile("foo");
        test.cmd(0).must_not_have("--target=arm-linux-androideabi");
    }
}

#[test]
fn clang_android_name_ignores_case() {
    let target = "arm-linux-androideabi";
    let name = "ARM-LINUX-ANDROIDEABI-CLANG";
    let mut test = Test::new();
    test.shim(name);
    test.env.set("CC", test.td.path().join(name));
    let host = if cfg!(windows) {
        "x86_64-pc-windows-msvc"
    } else {
        "x86_64-unknown-linux-gnu"
    };
    let compiler = test.gcc().target(target).host(host).get_compiler();
    assert!(compiler.is_like_clang());
    let target_args = compiler
        .args()
        .iter()
        .map(|arg| arg.to_str().unwrap())
        .filter(|arg| arg.starts_with("--target="))
        .collect::<Vec<_>>();

    if cfg!(windows) {
        // On Windows, cc runs the NDK's clang directly with the script's target.
        assert_eq!(compiler.path(), test.td.path().join("clang.exe"));
        assert_eq!(target_args, ["--target=arm-linux-androideabi"]);
    } else {
        // Elsewhere, cc runs the script, which passes the target itself.
        assert_eq!(compiler.path(), test.td.path().join(name));
        assert!(target_args.is_empty(), "{target_args:?}");
    }
}

// llvm-mingw's wrappers are only recognized on hosts other than Windows.
#[cfg(not(windows))]
#[test]
fn llvm_mingw_wrapper_name_ignores_case() {
    let name = "x86_64-w64-mingw32-Clang";
    let mut test = Test::new();
    test.shim(name);
    test.env.set("CC", test.td.path().join(name));
    let compiler = test
        .gcc()
        .target("x86_64-pc-windows-gnu")
        .host("x86_64-unknown-linux-gnu")
        .get_compiler();

    assert!(compiler.is_like_clang());
    assert!(
        !compiler
            .args()
            .iter()
            .any(|arg| arg.to_str().unwrap().starts_with("--target=")),
        "{:?}",
        compiler.args()
    );
}

/// `Build::compiler` gives the same command as `CC` with the same path.
#[test]
fn explicit_compiler_works_like_cc_env() {
    let linux = "x86_64-unknown-linux-gnu";
    let host = if cfg!(windows) {
        "x86_64-pc-windows-msvc"
    } else {
        linux
    };
    for (name, target) in [
        ("cc", linux),
        ("clang", linux),
        ("clang", "x86_64-pc-windows-gnu"),
        // An llvm-mingw wrapper, which passes `--target` itself.
        ("x86_64-w64-mingw32-clang", "x86_64-pc-windows-gnu"),
        // Android NDK wrappers, which cc replaces with `clang.exe` on Windows.
        ("aarch64-linux-android21-clang", "aarch64-linux-android"),
        ("i686-linux-android21-clang", "i686-linux-android"),
        // cc runs clang-cl in the environment of the `cl.exe` it finds.
        ("cl", "x86_64-pc-windows-msvc"),
        ("clang-cl", "x86_64-pc-windows-msvc"),
        ("cc", "x86_64-pc-windows-msvc"),
        ("clang", "aarch64-unknown-linux-pauthtest"),
    ] {
        for wrapper in [None, Some("sccache")] {
            let mut test = Test::new();
            test.shim(name);
            test.env.set("PAUTHTEST_SYSROOT", "sysroot");
            test.env.set("PAUTHTEST_RESOURCE_DIR", "resource-dir");
            if let Some(wrapper) = wrapper {
                test.env.set("RUSTC_WRAPPER", wrapper);
            }
            let path = test.td.path().join(name);
            let build = |test: &Test| {
                let mut build = test.gcc();
                build.target(target).host(host).cargo_warnings(false);
                build
            };
            let explicit = build(&test).compiler(&path).get_compiler();
            test.env.set("CC", &path);
            let from_env = build(&test).get_compiler();

            let case = format!("{name} for {target} with {wrapper:?}");
            // On Windows, cc adds the extension to a path from `CC` if the file
            // has one.
            assert_eq!(
                explicit.path().with_extension(""),
                from_env.path().with_extension(""),
                "{case}"
            );
            assert_eq!(explicit.args(), from_env.args(), "{case}");
            assert_eq!(explicit.is_like_gnu(), from_env.is_like_gnu(), "{case}");
            assert_eq!(explicit.is_like_clang(), from_env.is_like_clang(), "{case}");
            assert_eq!(explicit.is_like_msvc(), from_env.is_like_msvc(), "{case}");
            assert_eq!(explicit.env(), from_env.env(), "{case}");
            let explicit = explicit.to_command();
            assert_eq!(
                explicit.get_program() == "sccache",
                wrapper.is_some(),
                "{case}"
            );
            assert_eq!(
                explicit.get_args().count(),
                from_env.to_command().get_args().count(),
                "{case}"
            );
        }
    }
}

/// A clang-cl set with `Build::compiler` gets the environment of the `cl.exe`
/// that cc finds, so it works outside a developer prompt.
#[cfg(windows)]
#[cfg(not(disable_clang_cl_tests))]
#[test]
fn explicit_clang_cl_gets_msvc_env() {
    if env::var_os("VCINSTALLDIR").is_some() {
        // Visual Studio's environment is set already.
        return;
    }
    let test = Test::msvc_autodetect();
    let compiler = test
        .gcc()
        .compiler(test.td.path().join("clang-cl.exe"))
        .get_compiler();
    assert!(compiler.is_like_clang_cl());
    for var in ["INCLUDE", "LIB", "PATH"] {
        assert!(compiler.env().iter().any(|(key, _)| key == var), "{var}");
    }
}

/// The `pauthtest` target needs Clang, also from `Build::compiler`.
#[test]
fn explicit_compiler_for_pauthtest_must_be_clang() {
    let mut test = Test::gnu();
    test.env.set("PAUTHTEST_SYSROOT", "sysroot");
    test.env.set("PAUTHTEST_RESOURCE_DIR", "resource-dir");
    let err = test
        .gcc()
        .target("aarch64-unknown-linux-pauthtest")
        .host("x86_64-unknown-linux-gnu")
        .compiler(test.td.path().join("cc"))
        .try_get_compiler()
        .unwrap_err();
    assert!(
        err.to_string().contains("requires a Clang-based toolchain"),
        "{err}"
    );
}

/// On a CUDA build `Build::compiler` sets nvcc, not its host compiler. It runs
/// through the compiler cache too.
#[test]
fn explicit_nvcc_is_not_a_host_compiler() {
    let mut test = Test::gnu();
    test.shim("nvcc");
    test.env.set("RUSTC_WRAPPER", "sccache");
    let nvcc = test.td.path().join("nvcc");
    let compiler = test
        .gcc()
        .target("x86_64-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu")
        .cuda(true)
        .compiler(&nvcc)
        .get_compiler();
    assert_eq!(compiler.path(), nvcc);
    assert!(
        !compiler
            .args()
            .iter()
            .any(|arg| arg.to_str().unwrap().starts_with("-ccbin")),
        "{:?}",
        compiler.args()
    );
    assert_eq!(compiler.to_command().get_program(), "sccache");
}

/// A flag check runs an llvm-mingw wrapper without `--target`, which the
/// wrapper fails on, and without the compiler cache.
#[cfg(not(windows))]
#[test]
fn llvm_mingw_wrapper_flag_check() {
    for explicit in [true, false] {
        let name = "x86_64-w64-mingw32-clang";
        let mut test = Test::new();
        test.shim(name);
        test.env.set("RUSTC_WRAPPER", "sccache");
        let path = test.td.path().join(name);
        if !explicit {
            test.env.set("CC", &path);
        }
        test.collect_flag_supported_probes();
        let mut build = test.gcc();
        build
            .target("x86_64-pc-windows-gnu")
            .host("x86_64-unknown-linux-gnu")
            .env("CC_SHIM_FAIL_IF_ARG", "--target=x86_64-pc-windows-gnu");
        if explicit {
            build.compiler(&path);
        }
        assert!(build.is_flag_supported("-Wchecked").unwrap());
        test.get_flag_supported_probes(0).must_run(name);
    }
}

#[test]
fn compiler_family_from_name_ignores_case() {
    // The shim can't preprocess, so cc falls back to the compiler's name.
    for (name, clang, msvc, clang_cl) in [
        ("CLANG", true, false, false),
        ("ZIG", true, false, false),
        ("Clang-CL", false, true, true),
        ("CL", false, true, false),
        ("CL.exe", false, true, false),
    ] {
        let test = Test::new();
        test.shim(name);
        let compiler = test
            .gcc()
            .target("x86_64-pc-windows-msvc")
            .host("x86_64-pc-windows-msvc")
            .compiler(test.td.path().join(name))
            .get_compiler();

        assert_eq!(
            (
                compiler.is_like_clang(),
                compiler.is_like_msvc(),
                compiler.is_like_clang_cl()
            ),
            (clang, msvc, clang_cl),
            "{name}"
        );
    }
}

#[test]
fn parent_dir_file_path() {
    // Regression test for issue #172
    // https://github.com/rust-lang/cc-rs/issues/172
    // Ensures that files referenced with parent directory components (..)
    // have their object files placed within OUT_DIR, not in parent directories

    let test = Test::gnu();

    let intermediates = test
        .gcc()
        .file("../external_lib/test.c")
        .compile_intermediates();

    // Verify we got an object file back
    assert_eq!(
        intermediates.len(),
        1,
        "Expected exactly one intermediate object file"
    );

    let obj_path = &intermediates[0];
    let out_dir = test.td.path();

    // Verify the object file is actually within OUT_DIR
    assert!(
        obj_path.starts_with(out_dir),
        "Object file {:?} is not within OUT_DIR {:?}. This indicates the file path \
         with parent directory components (..) caused the object file to escape OUT_DIR.",
        obj_path,
        out_dir
    );
}

#[test]
fn multiple_parent_dir_references() {
    // Test deeply nested parent directory references
    // e.g., ../../deep/path/../file.c

    let test = Test::gnu();

    let intermediates = test
        .gcc()
        .file("a/b/c/../../b/c/deep.c")
        .compile_intermediates();

    assert_eq!(intermediates.len(), 1);
    let obj_path = &intermediates[0];
    let out_dir = test.td.path();

    // Must be within OUT_DIR
    assert!(
        obj_path.starts_with(out_dir),
        "Object file with multiple parent refs {:?} escaped OUT_DIR {:?}",
        obj_path,
        out_dir
    );
}

#[test]
fn parent_dir_with_multiple_files() {
    // Test that multiple files with parent directory references
    // all get properly contained in OUT_DIR

    let test = Test::gnu();

    let intermediates = test
        .gcc()
        .file("src1/../src1/file1.c")
        .file("src2/../src2/file2.c")
        .compile_intermediates();

    assert_eq!(intermediates.len(), 2, "Expected two object files");

    let out_dir = test.td.path();
    for obj_path in &intermediates {
        assert!(
            obj_path.starts_with(out_dir),
            "Object file {:?} is not within OUT_DIR {:?}",
            obj_path,
            out_dir
        );
    }
}

#[test]
fn out_dir_source_object_name_does_not_depend_on_build_path() {
    // Regression test for issue #1901
    // https://github.com/rust-lang/cc-rs/issues/1901
    // The object file name for a source under OUT_DIR must not change when
    // OUT_DIR moves, or the build path ends up in the output.

    fn object_name(mut test: Test) -> std::ffi::OsString {
        let out_dir = test.td.path().to_path_buf();
        test.env.set("OUT_DIR", &out_dir);
        let intermediates = test
            .gcc()
            .file(out_dir.join("gen.c"))
            .compile_intermediates();
        assert_eq!(intermediates.len(), 1);
        intermediates[0].file_name().unwrap().to_os_string()
    }

    // Each Test gets its own tempdir, so the two OUT_DIRs differ.
    let first = object_name(Test::gnu());
    let second = object_name(Test::gnu());
    assert_eq!(first, second, "object name depends on OUT_DIR location");
}

#[cfg(target_os = "linux")]
#[test]
fn non_utf8_compiler_path() {
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::PermissionsExt;

    let mut test = Test::gnu();
    let dir = test
        .td
        .path()
        .join(std::ffi::OsStr::from_bytes(b"tools \xff"));
    std::fs::create_dir(&dir).unwrap();
    let cc = dir.join("gcc");
    // Run the shim with a UTF-8 argv[0].
    std::fs::write(&cc, "#!/bin/sh\nexec \"$CC_TEST_SHIM\" \"$@\"\n").unwrap();
    std::fs::set_permissions(&cc, std::fs::Permissions::from_mode(0o755)).unwrap();
    test.env.set("CC", &cc);

    let mut build = test.gcc();
    build.env("CC_TEST_SHIM", &test.gcc);
    assert_eq!(build.get_compiler().path(), cc);
    build.file("foo.c").try_compile("foo").unwrap();
}

#[test]
fn cc_env_vars_not_overridable() {
    let test = Test::gnu();
    test.gcc()
        .env("CC_FORCE_DISABLE", "1")
        .file("foo.c")
        .compile("foo");

    // Compilation shouldn't fail here.
}

#[cfg(windows)]
#[cfg(not(disable_clang_cl_tests))]
mod msvc_clang_cl_tests {
    use super::Test;

    #[test]
    fn msvc_prefer_clang_cl_over_msvc_disabled_by_default() {
        let test = Test::msvc_autodetect();

        // When prefer_clang_cl_over_msvc is not called (default false), should use MSVC
        let compiler = test
            .gcc()
            .try_get_compiler()
            .expect("Failed to get compiler");

        // By default, should be using MSVC (cl.exe) and NOT clang-cl
        assert!(compiler.is_like_msvc(), "Should use MSVC by default");
        assert!(
            !compiler.is_like_clang_cl(),
            "Should not use clang-cl by default"
        );
    }

    #[test]
    fn msvc_prefer_clang_cl_over_msvc_enabled() {
        let test = Test::msvc_autodetect();

        let compiler = test
            .gcc()
            // When prefer_clang_cl_over_msvc is true, should use clang-cl.exe
            .prefer_clang_cl_over_msvc(true)
            .try_get_compiler()
            .expect("Failed to get compiler");

        assert!(
            compiler.is_like_clang_cl(),
            "clang-cl.exe should be identified as clang-cl-like, got {:?}",
            compiler
        );
        assert!(
            compiler.is_like_msvc(),
            "clang-cl should still be MSVC-like"
        );
    }

    #[test]
    fn msvc_prefer_clang_cl_over_msvc_respects_explicit_cc_env() {
        let mut test = Test::msvc_autodetect();

        test.env.set("CC", "cl.exe");
        let compiler = test
            .gcc()
            .prefer_clang_cl_over_msvc(true)
            .try_get_compiler()
            .expect("Failed to get compiler");

        // The preference should not override explicit compiler setting
        assert!(compiler.is_like_msvc(), "Should still be MSVC-like");
        assert!(
            !compiler.is_like_clang_cl(),
            "Should NOT use clang-cl when CC is explicitly set to cl.exe, got {:?}",
            compiler
        );
    }

    #[test]
    fn msvc_prefer_clang_cl_over_msvc_cpp_mode() {
        let test = Test::msvc_autodetect();
        let compiler = test
            .gcc()
            .cpp(true)
            .prefer_clang_cl_over_msvc(true)
            .try_get_compiler()
            .expect("Failed to get compiler");

        // Verify clang-cl.exe works correctly in C++ mode
        assert!(
            compiler.is_like_clang_cl(),
            "clang-cl.exe should be identified as clang-cl-like in C++ mode"
        );
        assert!(
            compiler.is_like_msvc(),
            "clang-cl should still be MSVC-like in C++ mode"
        );
    }

    #[test]
    fn msvc_prefer_clang_cl_over_msvc_enabled_by_env() {
        let mut test = Test::msvc_autodetect();
        test.env.set("CC_PREFER_CLANG_CL_OVER_MSVC", "1");

        let compiler = test
            .gcc()
            .try_get_compiler()
            .expect("Failed to get compiler");

        assert!(
            compiler.is_like_clang_cl(),
            "clang-cl.exe should be identified as clang-cl-like, got {:?}",
            compiler
        );
        assert!(
            compiler.is_like_msvc(),
            "clang-cl should still be MSVC-like"
        );
    }

    #[test]
    fn msvc_prefer_clang_cl_over_msvc_disabled_by_env() {
        let mut test = Test::msvc_autodetect();
        test.env.set("CC_PREFER_CLANG_CL_OVER_MSVC", "0");

        let compiler = test
            .gcc()
            .try_get_compiler()
            .expect("Failed to get compiler");

        assert!(compiler.is_like_msvc(), "Should still be MSVC-like");
        assert!(!compiler.is_like_clang_cl(), "Should not use clang-cl");
    }

    #[test]
    fn msvc_prefer_clang_cl_over_msvc_disabled_by_env_precedence() {
        let mut test = Test::msvc_autodetect();
        test.env.set("CC_PREFER_CLANG_CL_OVER_MSVC", "0");

        let compiler = test
            .gcc()
            .prefer_clang_cl_over_msvc(true)
            .try_get_compiler()
            .expect("Failed to get compiler");

        assert!(compiler.is_like_msvc(), "Should still be MSVC-like");
        assert!(!compiler.is_like_clang_cl(), "Should not use clang-cl");
    }

    #[test]
    fn msvc_prefer_clang_cl_over_msvc_enabled_by_env_precedence() {
        let mut test = Test::msvc_autodetect();
        test.env.set("CC_PREFER_CLANG_CL_OVER_MSVC", "1");

        let compiler = test
            .gcc()
            .prefer_clang_cl_over_msvc(false)
            .try_get_compiler()
            .expect("Failed to get compiler");

        assert!(
            compiler.is_like_clang_cl(),
            "clang-cl.exe should be identified as clang-cl-like, got {:?}",
            compiler
        );
        assert!(
            compiler.is_like_msvc(),
            "clang-cl should still be MSVC-like"
        );
    }
}

// A Windows host finds `cl.exe` and `clang-cl.exe` in Visual Studio. Elsewhere
// cc never finds `clang-cl.exe`, and finds `cl.exe` only when `VCINSTALLDIR`
// and `VSINSTALLDIR` are both set, in one of those folders or on `PATH`. So
// preferring clang-cl shows as not using that `cl.exe`.
#[cfg(not(windows))]
mod msvc_prefer_clang_cl_env {
    use std::fs;
    use std::path::PathBuf;

    use super::Test;

    /// A test with a `cl.exe` that cc finds through `VCINSTALLDIR`, and the
    /// path of that `cl.exe`.
    pub(super) fn test_with_cl_exe() -> (Test, PathBuf) {
        let mut test = Test::msvc_autodetect();
        test.shim("cc");
        let vc = test.td.path().join("VC");
        fs::create_dir_all(&vc).unwrap();
        let cl_exe = vc.join("cl.exe");
        fs::copy(&test.gcc, &cl_exe).unwrap();
        test.env.set("VCINSTALLDIR", &vc);
        test.env.set("VSINSTALLDIR", &vc);
        (test, cl_exe)
    }

    /// Whether cc picks that `cl.exe`, with `CC_PREFER_CLANG_CL_OVER_MSVC` set
    /// to `env` and `prefer_clang_cl_over_msvc(builder)`.
    fn uses_cl_exe(env: Option<&str>, builder: bool) -> bool {
        let (mut test, cl_exe) = test_with_cl_exe();
        if let Some(value) = env {
            test.env.set("CC_PREFER_CLANG_CL_OVER_MSVC", value);
        }

        let compiler = test
            .gcc()
            .prefer_clang_cl_over_msvc(builder)
            .cargo_warnings(false)
            .try_get_compiler()
            .unwrap();
        compiler.path() == cl_exe
    }

    #[test]
    fn env_takes_precedence_over_builder() {
        // Unset or empty, the builder option decides.
        assert!(uses_cl_exe(None, false));
        assert!(!uses_cl_exe(None, true));
        assert!(uses_cl_exe(Some(""), false));
        assert!(!uses_cl_exe(Some(""), true));
        // Set, it overrides the builder option both ways.
        assert!(!uses_cl_exe(Some("1"), false));
        assert!(uses_cl_exe(Some("0"), true));
    }

    #[test]
    fn env_is_true_unless_0_no_or_false() {
        for value in ["true", "TRUE", "on", "yes", "2"] {
            assert!(!uses_cl_exe(Some(value), false), "{value:?}");
        }
        for value in ["0", "no", "false"] {
            assert!(uses_cl_exe(Some(value), true), "{value:?}");
        }
    }

    #[test]
    fn env_is_not_overridable() {
        // `Build::env` applies to child processes, not to cc itself.
        let (test, cl_exe) = test_with_cl_exe();
        let compiler = test
            .gcc()
            .env("CC_PREFER_CLANG_CL_OVER_MSVC", "1")
            .prefer_clang_cl_over_msvc(false)
            .cargo_warnings(false)
            .try_get_compiler()
            .unwrap();
        assert_eq!(compiler.path(), cl_exe);
    }
}

/// cc runs the `cl.exe` it finds itself through a compiler cache from
/// `RUSTC_WRAPPER`, as it does a compiler from `CC`, and changes nothing else
/// about it.
#[test]
fn msvc_rustc_wrapper_applies_to_found_cl_exe() {
    // A Windows host finds the `cl.exe` of Visual Studio, other hosts the one
    // in `VCINSTALLDIR`.
    #[cfg(windows)]
    let mut test = Test::msvc_autodetect();
    #[cfg(not(windows))]
    let (mut test, _) = msvc_prefer_clang_cl_env::test_with_cl_exe();

    let found = test.gcc().cargo_warnings(false).get_compiler();
    // A `cl.exe` that cc didn't find is a bare name, which gets the wrapper
    // anyway.
    assert!(found.path().is_absolute(), "{:?}", found.path());
    assert!(found.is_like_msvc() && !found.is_like_clang_cl());
    let found_cmd = found.to_command();
    assert_eq!(found_cmd.get_program(), found.path());
    // Outside a developer prompt, the variables Visual Studio's `cl.exe`
    // needs come with it.
    if cfg!(windows) && env::var_os("VCINSTALLDIR").is_none() {
        for var in ["INCLUDE", "LIB"] {
            assert!(found.get_envs().any(|(key, _)| key == var), "{var}");
        }
    }

    // Only wrappers known to cache C compilers are used.
    for wrapper in ["", "cargo-miri"] {
        test.env.set("RUSTC_WRAPPER", wrapper);
        let compiler = test.gcc().cargo_warnings(false).get_compiler();
        assert_eq!(compiler.to_command().get_program(), found.path());
    }

    test.env.set("RUSTC_WRAPPER", "sccache");
    let compiler = test.gcc().cargo_warnings(false).get_compiler();
    assert_eq!(compiler.path(), found.path());
    assert!(compiler.is_like_msvc() && !compiler.is_like_clang_cl());
    assert!(compiler.get_envs().eq(found.get_envs()));
    let cmd = compiler.to_command();
    assert_eq!(cmd.get_program(), "sccache");
    assert_eq!(
        cmd.get_args().collect::<Vec<_>>(),
        std::iter::once(found.path().as_os_str())
            .chain(found_cmd.get_args())
            .collect::<Vec<_>>()
    );

    // C++ uses the same `cl.exe`, through the wrapper too.
    let cpp = test.gcc().cpp(true).cargo_warnings(false).get_compiler();
    assert_eq!(cpp.path(), found.path());
    assert_eq!(cpp.to_command().get_program(), "sccache");
}

/// cc tells Cargo to rerun the build script when `CC_PREFER_CLANG_CL_OVER_MSVC`
/// changes, on MSVC targets only.
#[test]
fn msvc_prefer_clang_cl_over_msvc_env_rerun() {
    // When invoked as subprocess, get the compiler and return.
    if let Some(target) = env::var_os("__CC_TEST_PREFER_CLANG_CL_TARGET") {
        let test = Test::msvc_autodetect();
        test.shim("cc");
        let target = target.to_str().unwrap();
        test.gcc()
            .target(target)
            .host(target)
            .cargo_warnings(false)
            .try_get_compiler()
            .unwrap();
        return;
    }

    let rerun_lines = |target: &str| {
        let output = GlobalEnv::output(
            Command::new(env::current_exe().unwrap())
                .env("__CC_TEST_PREFER_CLANG_CL_TARGET", target)
                .args([
                    "--exact",
                    "msvc_prefer_clang_cl_over_msvc_env_rerun",
                    "--nocapture",
                ]),
        );
        assert!(output.status.success(), "subprocess failed: {:?}", output);
        String::from_utf8_lossy(&output.stdout)
            .matches("cargo:rerun-if-env-changed=CC_PREFER_CLANG_CL_OVER_MSVC\n")
            .count()
    };
    assert_eq!(rerun_lines("x86_64-pc-windows-msvc"), 1);
    assert_eq!(rerun_lines("x86_64-unknown-linux-gnu"), 0);
}

// The variables that compilers read by themselves, grouped by who reads them.
/// GCC and Clang, clang-cl included.
const GCC_AND_CLANG_ENV: &[&str] = &[
    "CPATH",
    "C_INCLUDE_PATH",
    "CPLUS_INCLUDE_PATH",
    "OBJC_INCLUDE_PATH",
    "OBJCPLUS_INCLUDE_PATH",
    "COMPILER_PATH",
    "SOURCE_DATE_EPOCH",
];
const GCC_ENV: &[&str] = &["GCC_EXEC_PREFIX"];
/// Clang in every driver mode.
const CLANG_ENV: &[&str] = &["CCC_OVERRIDE_OPTIONS", "CLANG_NO_DEFAULT_CONFIG"];
const ZIG_ENV: &[&str] = &["ZIG_LIB_DIR", "ZIG_LIBC"];
/// cl.exe, and Clang on MSVC targets.
const MSVC_INCLUDE_ENV: &[&str] = &["INCLUDE", "EXTERNAL_INCLUDE"];
/// Clang on MSVC targets.
const CLANG_MSVC_ENV: &[&str] = &["VCToolsInstallDir", "VCINSTALLDIR"];
/// cl.exe and clang-cl.
const CL_ENV: &[&str] = &["CL", "_CL_"];
const CL_EXE_ENV: &[&str] = &["LIBPATH"];
/// ml.exe and ml64.exe.
const MASM_ENV: &[&str] = &["ML"];
const NVCC_ENV: &[&str] = &["NVCC_PREPEND_FLAGS", "NVCC_APPEND_FLAGS", "NVCC_CCBIN"];
/// nvcc on MSVC targets.
const NVCC_MSVC_ENV: &[&str] = &["VSCMD_VER"];
const EMCC_ENV: &[&str] = &[
    "EMCC_CFLAGS",
    "EMCC_LOCAL_PORTS",
    "EM_CONFIG",
    "EM_CACHE",
    "EM_PORTS",
    "EM_LLVM_ROOT",
    "EM_CLANG_ADD_VERSION",
    "EM_COMPILER_WRAPPER",
];
/// Apple targets and macOS hosts.
const XCRUN_ENV: &[&str] = &["DEVELOPER_DIR", "TOOLCHAINS", "SDKROOT"];
/// Apple targets.
const APPLE_CLANG_ENV: &[&str] = &["RC_DEBUG_OPTIONS", "RC_DEBUG_PREFIX_MAP"];
const DEPLOYMENT_TARGET_ENV: &[&str] = &[
    "MACOSX_DEPLOYMENT_TARGET",
    "IPHONEOS_DEPLOYMENT_TARGET",
    "TVOS_DEPLOYMENT_TARGET",
    "WATCHOS_DEPLOYMENT_TARGET",
    "XROS_DEPLOYMENT_TARGET",
];
const COMPILER_ENV: &[&[&str]] = &[
    GCC_AND_CLANG_ENV,
    GCC_ENV,
    CLANG_ENV,
    ZIG_ENV,
    MSVC_INCLUDE_ENV,
    CLANG_MSVC_ENV,
    CL_ENV,
    CL_EXE_ENV,
    MASM_ENV,
    NVCC_ENV,
    NVCC_MSVC_ENV,
    EMCC_ENV,
    XCRUN_ENV,
    APPLE_CLANG_ENV,
    DEPLOYMENT_TARGET_ENV,
];
/// Names the build that a `compiler_env_*` test runs in its subprocess.
const COMPILER_ENV_CASE: &str = "__CC_TEST_COMPILER_ENV_CASE";

/// Runs the build `case` of a `compiler_env_*` test. These run in a
/// subprocess, since cc prints its `cargo:` lines to stdout.
fn compiler_env_build(case: &str) {
    const LINUX: &str = "x86_64-unknown-linux-gnu";
    const MSVC: &str = "x86_64-pc-windows-msvc";
    let mut test = Test::gnu();
    for shim in [
        "clang", "clang-cl", "cl", "lib.exe", "zigcc", "nvcc", "ml64", "llvm-ml", "armasm64",
    ] {
        test.shim(shim);
    }
    // On Apple targets cc takes the SDK and the deployment target from these
    // instead of asking `xcrun`.
    let sdk_root = test.td.path().to_owned();
    test.env.set("SDKROOT", sdk_root);
    test.env.set("IPHONEOS_DEPLOYMENT_TARGET", "17.0");
    test.env.set("MACOSX_DEPLOYMENT_TARGET", "11.0");
    let (target, host, compiler, archiver) = match case {
        "clang" => (LINUX, LINUX, "clang", "ar"),
        "zig" => (LINUX, LINUX, "zigcc", "ar"),
        "msvc" | "masm-ml" | "masm-llvm-ml" => (MSVC, LINUX, "cl", "lib.exe"),
        "masm-arm" => ("aarch64-pc-windows-msvc", LINUX, "cl", "lib.exe"),
        "clang-cl" => (MSVC, LINUX, "clang-cl", "lib.exe"),
        "clang-msvc" => (MSVC, LINUX, "clang", "lib.exe"),
        "cuda" => (LINUX, LINUX, "nvcc", "ar"),
        "cuda-msvc" => (MSVC, LINUX, "nvcc", "lib.exe"),
        "emscripten" => ("wasm32-unknown-emscripten", LINUX, "clang", "ar"),
        "macos-host" => (LINUX, "aarch64-apple-darwin", "cc", "ar"),
        "ios" | "ios-no-defaults" => ("aarch64-apple-ios", LINUX, "clang", "ar"),
        "macos" => ("x86_64-apple-darwin", LINUX, "clang", "ar"),
        "tvos" => ("aarch64-apple-tvos", LINUX, "clang", "ar"),
        "watchos" => ("aarch64-apple-watchos", LINUX, "clang", "ar"),
        "visionos" => ("aarch64-apple-visionos", LINUX, "clang", "ar"),
        _ => (LINUX, LINUX, "cc", "ar"),
    };
    match case {
        "masm-ml" => test.env.set("CC_MASM_ASM", "ml64"),
        "masm-llvm-ml" => test.env.set("CC_MASM_ASM", "llvm-ml"),
        "masm-arm" => test.env.set("CC_MASM_ASM", "armasm64"),
        _ => {}
    }
    let mut build = test.gcc();
    build
        .target(target)
        .host(host)
        .compiler(test.td.path().join(compiler))
        .archiver(test.td.path().join(archiver))
        .cargo_warnings(false);
    match case {
        // Two files, compiled twice.
        "gnu" | "clang" | "zig" | "msvc" | "clang-cl" | "clang-msvc" | "emscripten"
        | "macos-host" | "ios" | "macos" => {
            build.file("foo.c").file("bar.c");
            build.try_compile("foo").unwrap();
            build.try_compile("foo").unwrap();
        }
        "masm-ml" | "masm-llvm-ml" | "masm-arm" => {
            build.file("foo.asm").file("bar.asm");
            build.try_compile("foo").unwrap();
            build.try_compile("foo").unwrap();
        }
        "cuda" | "cuda-msvc" => {
            build.cuda(true).cudart("none").file("foo.cu");
            build.try_compile("foo").unwrap();
            build.try_compile("foo").unwrap();
        }
        "ios-no-defaults" | "tvos" | "watchos" | "visionos" => {
            build
                .file("foo.c")
                .no_default_flags(true)
                .try_compile("foo")
                .unwrap();
        }
        "expand" => {
            // The shim can't preprocess, but the compiler is worked out first.
            assert!(build.file("foo.c").try_expand().is_err());
        }
        "flag-check" => {
            assert!(build.is_flag_supported("-Wall").unwrap());
        }
        "off" => {
            build
                .file("foo.c")
                .flag_if_supported("-Wall")
                .emit_rerun_if_env_changed(false)
                .try_compile("foo")
                .unwrap();
        }
        // Clones that print nothing don't keep the original from printing.
        "off-clones" => {
            build.file("foo.c");
            build
                .clone()
                .emit_rerun_if_env_changed(false)
                .try_compile("foo")
                .unwrap();
            build
                .clone()
                .cargo_metadata(false)
                .try_compile("foo")
                .unwrap();
            build.try_compile("foo").unwrap();
        }
        case => panic!("unknown case {case}"),
    }
}

/// The variables that the build `case` of the test `name` printed
/// `cargo:rerun-if-env-changed` for, in order.
fn compiler_env_rerun_lines(name: &str, case: &str) -> Vec<String> {
    const PREFIX: &str = "cargo:rerun-if-env-changed=";
    let output = GlobalEnv::output(
        Command::new(env::current_exe().unwrap())
            .env(COMPILER_ENV_CASE, case)
            .env_remove("CC_ENABLE_DEBUG_OUTPUT")
            .args(["--exact", name, "--nocapture"]),
    );
    assert!(output.status.success(), "subprocess failed: {:?}", output);
    String::from_utf8_lossy(&output.stdout)
        .lines()
        // libtest prints the test name on the line of the first output.
        .filter_map(|line| Some(line[line.find(PREFIX)? + PREFIX.len()..].to_owned()))
        .collect()
}

/// Checks that the build `case` of the test `name` printed
/// `cargo:rerun-if-env-changed` once for each variable in `expected`, and not
/// for the other variables compilers read.
#[track_caller]
fn assert_compiler_env(name: &str, case: &str, expected: &[&[&str]]) {
    let lines = compiler_env_rerun_lines(name, case);
    for var in COMPILER_ENV.iter().flat_map(|vars| vars.iter()) {
        let want = usize::from(expected.iter().any(|vars| vars.contains(var)));
        let got = lines.iter().filter(|line| line.as_str() == *var).count();
        assert_eq!(got, want, "{var} in case {case}: {lines:?}");
    }
}

/// cc tells Cargo to rerun the build script when a variable that GCC, Clang
/// or `zig cc` reads by itself changes, once per `Build`, whether it compiles,
/// expands or checks a flag, and for `xcrun` on macOS hosts.
#[test]
fn compiler_env_rerun_gnu() {
    if let Some(case) = env::var_os(COMPILER_ENV_CASE) {
        compiler_env_build(case.to_str().unwrap());
        return;
    }
    let name = "compiler_env_rerun_gnu";
    for case in ["gnu", "expand", "flag-check"] {
        assert_compiler_env(name, case, &[GCC_AND_CLANG_ENV, GCC_ENV]);
    }
    assert_compiler_env(name, "clang", &[GCC_AND_CLANG_ENV, CLANG_ENV]);
    assert_compiler_env(name, "zig", &[GCC_AND_CLANG_ENV, CLANG_ENV, ZIG_ENV]);
    assert_compiler_env(name, "macos-host", &[GCC_AND_CLANG_ENV, GCC_ENV, XCRUN_ENV]);
}

/// The same on MSVC targets, for cl.exe, clang-cl and Clang, and for the
/// assemblers of `.asm` files.
#[test]
fn compiler_env_rerun_msvc() {
    if let Some(case) = env::var_os(COMPILER_ENV_CASE) {
        compiler_env_build(case.to_str().unwrap());
        return;
    }
    let name = "compiler_env_rerun_msvc";
    let cl_exe = [MSVC_INCLUDE_ENV, CL_ENV, CL_EXE_ENV];
    assert_compiler_env(name, "msvc", &cl_exe);
    assert_compiler_env(
        name,
        "clang-cl",
        &[
            GCC_AND_CLANG_ENV,
            CLANG_ENV,
            MSVC_INCLUDE_ENV,
            CLANG_MSVC_ENV,
            CL_ENV,
        ],
    );
    assert_compiler_env(
        name,
        "clang-msvc",
        &[
            GCC_AND_CLANG_ENV,
            CLANG_ENV,
            MSVC_INCLUDE_ENV,
            CLANG_MSVC_ENV,
        ],
    );
    assert_compiler_env(
        name,
        "masm-ml",
        &[MSVC_INCLUDE_ENV, CL_ENV, CL_EXE_ENV, MASM_ENV],
    );
    // llvm-ml, armasm and armasm64 don't read `ML`.
    assert_compiler_env(name, "masm-llvm-ml", &cl_exe);
    assert_compiler_env(name, "masm-arm", &cl_exe);
}

/// The same for nvcc, besides the variables of the host compiler.
#[test]
fn compiler_env_rerun_cuda() {
    if let Some(case) = env::var_os(COMPILER_ENV_CASE) {
        compiler_env_build(case.to_str().unwrap());
        return;
    }
    let name = "compiler_env_rerun_cuda";
    assert_compiler_env(name, "cuda", &[GCC_AND_CLANG_ENV, GCC_ENV, NVCC_ENV]);
    assert_compiler_env(
        name,
        "cuda-msvc",
        &[GCC_AND_CLANG_ENV, GCC_ENV, NVCC_ENV, NVCC_MSVC_ENV],
    );
}

/// The same for emcc on Emscripten targets, besides the variables of Clang.
#[test]
fn compiler_env_rerun_emscripten() {
    if let Some(case) = env::var_os(COMPILER_ENV_CASE) {
        compiler_env_build(case.to_str().unwrap());
        return;
    }
    assert_compiler_env(
        "compiler_env_rerun_emscripten",
        "emscripten",
        &[GCC_AND_CLANG_ENV, CLANG_ENV, EMCC_ENV],
    );
}

/// On Apple targets, also for `xcrun`, Clang's Apple variables and the
/// target's deployment target, whether cc reads `SDKROOT` and the deployment
/// target itself or not, and only once when it does.
#[test]
fn compiler_env_rerun_apple() {
    if let Some(case) = env::var_os(COMPILER_ENV_CASE) {
        compiler_env_build(case.to_str().unwrap());
        return;
    }
    for (case, deployment_target) in [
        // cc reads both itself.
        ("ios", "IPHONEOS_DEPLOYMENT_TARGET"),
        // cc reads neither.
        ("ios-no-defaults", "IPHONEOS_DEPLOYMENT_TARGET"),
        ("tvos", "TVOS_DEPLOYMENT_TARGET"),
        ("watchos", "WATCHOS_DEPLOYMENT_TARGET"),
        ("visionos", "XROS_DEPLOYMENT_TARGET"),
        // cc reads only the deployment target.
        ("macos", "MACOSX_DEPLOYMENT_TARGET"),
    ] {
        assert_compiler_env(
            "compiler_env_rerun_apple",
            case,
            &[
                GCC_AND_CLANG_ENV,
                CLANG_ENV,
                XCRUN_ENV,
                APPLE_CLANG_ENV,
                &[deployment_target],
            ],
        );
    }
}

/// None of them with `emit_rerun_if_env_changed(false)`, and such a clone, or
/// one without `cargo_metadata`, doesn't keep the original from printing them.
#[test]
fn compiler_env_rerun_off() {
    if let Some(case) = env::var_os(COMPILER_ENV_CASE) {
        compiler_env_build(case.to_str().unwrap());
        return;
    }
    let name = "compiler_env_rerun_off";
    // Not a single line, or Cargo stops watching the package's files (#765).
    assert_eq!(compiler_env_rerun_lines(name, "off"), [""; 0]);
    assert_compiler_env(name, "off-clones", &[GCC_AND_CLANG_ENV, GCC_ENV]);
    let lines = compiler_env_rerun_lines(name, "off-clones");
    assert!(
        lines.iter().any(|line| line == "CC_ENABLE_DEBUG_OUTPUT"),
        "{lines:?}"
    );
}

/// Each `cargo:rerun-if-env-changed` line is printed once per `Build`, even
/// when cc reads the variable again for another file or another compile.
#[test]
fn rerun_if_env_changed_once_per_build() {
    if let Some(case) = env::var_os(COMPILER_ENV_CASE) {
        compiler_env_build(case.to_str().unwrap());
        return;
    }
    for case in ["gnu", "msvc", "masm-ml", "cuda", "emscripten", "ios"] {
        let lines = compiler_env_rerun_lines("rerun_if_env_changed_once_per_build", case);
        for line in &lines {
            let count = lines.iter().filter(|other| *other == line).count();
            assert_eq!(count, 1, "{line} in case {case}: {lines:?}");
        }
    }
}

#[test]
fn gnu_ar_deterministic_flag() {
    let test = Test::gnu();
    test.gcc().file("foo.c").compile("foo");

    test.cmd(1).must_have("cqD");
    test.cmd(2).must_have("sD");
}

/// `ar` gets 4000 bytes of object paths per call on Windows hosts, and
/// longer batches elsewhere, where command lines may be far longer and GNU ar
/// writes the whole archive again for each call.
#[test]
fn gnu_ar_batch_length_follows_the_host() {
    let test = Test::gnu();
    // With `foo.o`, about 6100 bytes of paths: two batches at 4000 bytes,
    // one outside Windows.
    let objects: Vec<_> = (0..2)
        .map(|i| test.td.path().join(format!("{i:0>3000}.o")))
        .collect();
    test.gcc()
        .file("foo.c")
        .object(&objects[0])
        .object(&objects[1])
        .compile("foo");

    if cfg!(windows) {
        test.cmd(1)
            .must_have("cqD")
            .must_have(&objects[0])
            .must_not_have(&objects[1]);
        test.cmd(2).must_have("cqD").must_have(&objects[1]);
        test.cmd(3).must_have("sD");
    } else {
        test.cmd(1)
            .must_have("cqD")
            .must_have(&objects[0])
            .must_have(&objects[1]);
        test.cmd(2).must_have("sD");
    }
}

#[test]
#[cfg(windows)]
fn gnu_ar_uses_one_response_file_for_large_mingw_archives() {
    const TARGET: &str = "x86_64-pc-windows-gnu";
    let objects = ["a".repeat(2300), "b".repeat(2300)];
    let mut test = Test::gnu();
    test.collect_ar_detection_probes();
    let mut build = test.gcc();
    build.target(TARGET).host(TARGET);
    build.env(
        "CC_SHIM_STDOUT_FOR_AR_DETECTION",
        "GNU ar (GNU Binutils) 2.43",
    );
    build.try_create_archive("foo", &objects).unwrap();

    if test.td.path().to_string_lossy().is_ascii() {
        let probe = test.get_ar_detection_probes(0);
        let path = probe.args[0].strip_prefix('@').unwrap();
        test.cmd(0).must_have("cqD").must_have(&probe.args[0]);
        test.cmd(1).must_have("sD");
        assert!(!std::path::Path::new(path).exists());
    } else {
        test.cmd(0).must_have(&objects[0]);
        test.cmd(1).must_have(&objects[1]);
    }
}

#[test]
#[cfg(all(windows, target_env = "gnu", target_arch = "x86_64"))]
fn native_gnu_ar_preserves_member_names_with_spaces() {
    let _env = GlobalEnv::lock();
    let temp = tempfile::tempdir().unwrap();
    let mut build = cc::Build::new();
    build
        .host("x86_64-pc-windows-gnu")
        .target("x86_64-pc-windows-gnu")
        .out_dir(temp.path())
        .cargo_metadata(false);

    // Exceed one batch even when the temporary directory has a short name.
    let names: Vec<_> = (0..80)
        .map(|i| format!("item {i:03} {}.o", "x".repeat(50)))
        .collect();
    let objects: Vec<_> = names
        .iter()
        .map(|name| {
            let path = temp.path().join(name);
            std::fs::write(&path, name).unwrap();
            path
        })
        .collect();
    let archive = build.try_create_archive("foo", &objects).unwrap();
    let output = build.get_archiver().arg("t").arg(archive).output().unwrap();
    assert!(output.status.success());
    let listing = String::from_utf8(output.stdout).unwrap();
    assert_eq!(listing.lines().collect::<Vec<_>>(), names);
}

#[test]
#[cfg(windows)]
fn gnu_ar_batches_unknown_or_explicit_archivers() {
    const TARGET: &str = "x86_64-pc-windows-gnu";
    let objects = ["a".repeat(2300), "b".repeat(2300)];
    for explicit in [false, true] {
        let test = Test::gnu();
        let mut build = test.gcc();
        build.target(TARGET).host(TARGET);
        if explicit {
            build.archiver("ar");
            build.env(
                "CC_SHIM_STDOUT_FOR_AR_DETECTION",
                "GNU ar (GNU Binutils) 2.43",
            );
        }
        build.try_create_archive("foo", &objects).unwrap();
        test.cmd(0).must_have("cqD").must_have(&objects[0]);
        test.cmd(1).must_have("cqD").must_have(&objects[1]);
        test.cmd(2).must_have("sD");
    }
}

#[test]
fn gnu_ar_deterministic_flag_fallback() {
    let test = Test::gnu();
    test.gcc()
        .env("CC_SHIM_FAIL_IF_ARG", "cqD")
        .file("foo.c")
        .compile("foo");

    test.cmd(0).must_have("foo.c");
    test.cmd(1).must_have("cqD");
    // fallback to `ar cq` without D
    test.cmd(2).must_have("cq").must_not_have("cqD");
    test.cmd(3).must_have("s").must_not_have("sD");
}

/// The lines of the `-filelist` file a libtool invocation was given.
fn libtool_filelist(ar: &support::Execution) -> Vec<String> {
    let i = ar.args.iter().position(|arg| arg == "-filelist").unwrap();
    let arg = &ar.args[i + 1];
    let path = arg
        .strip_suffix(',')
        .expect("-filelist has a trailing comma");
    std::fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(String::from)
        .collect()
}

#[test]
fn libtool_archiver() {
    let test = Test::gnu();
    test.shim("libtool");
    test.gcc()
        .archiver(test.td.path().join("libtool"))
        .file("foo.c")
        .compile("foo");

    let dst = test.td.path().join("libfoo.a");
    let list = test.td.path().join("libfoo.a.filelist");
    let ar = test.cmd(1);
    ar.must_run("libtool")
        .must_have("-static")
        .must_have("-D")
        .must_have_in_order("-o", dst.to_str().unwrap())
        .must_have_in_order("-filelist", &format!("{},", list.to_str().unwrap()))
        .must_not_have("cq")
        .must_not_have("cqD");
    // The objects are in the list, not on the command line.
    let compile = test.cmd(0);
    let obj = &compile.args[compile.args.iter().position(|a| a == "-o").unwrap() + 1];
    ar.must_not_have(obj);
    assert_eq!(libtool_filelist(&ar), std::slice::from_ref(obj));
    // `libtool -static` writes the symbol table itself, so there is no
    // separate `s` step like there is for `ar`.
    assert!(!test.td.path().join("out2").exists());
}

#[test]
fn libtool_archiver_name_variants() {
    for name in [
        "llvm-libtool-darwin",
        "x86_64-apple-darwin-libtool",
        "LIBTOOL",
    ] {
        let test = Test::gnu();
        test.shim(name);
        test.gcc()
            .archiver(test.td.path().join(name))
            .file("foo.c")
            .compile("foo");

        test.cmd(1)
            .must_run(name)
            .must_have("-static")
            .must_have("-filelist")
            .must_not_have("cqD");
        assert!(!test.td.path().join("out2").exists(), "{name}");
    }
}

#[test]
fn libtool_archiver_keeps_arflags() {
    let test = Test::gnu();
    test.shim("libtool");
    test.gcc()
        .archiver(test.td.path().join("libtool"))
        .ar_flag("-no_warning_for_no_symbols")
        .file("foo.c")
        .compile("foo");

    test.cmd(1)
        .must_have_in_order("-no_warning_for_no_symbols", "-static");
}

#[test]
fn libtool_archiver_takes_all_objects_in_one_call() {
    let test = Test::gnu();
    test.shim("libtool");
    // `ar` takes about 4000 bytes of paths at a time, so it would get these
    // in two batches. libtool can't add to an existing library, so it gets
    // them all at once, in order, through the list.
    let objects: Vec<_> = (0..2)
        .map(|i| test.td.path().join(format!("{i:0>3000}.o")))
        .collect();
    test.gcc()
        .archiver(test.td.path().join("libtool"))
        .file("foo.c")
        .object(&objects[0])
        .object(&objects[1])
        .object("relative.o")
        .compile("foo");

    let ar = test.cmd(1);
    ar.must_not_have(&objects[0]).must_not_have(&objects[1]);
    let list = libtool_filelist(&ar);
    assert_eq!(list.len(), 4, "{list:?}");
    assert!(list[0].ends_with("foo.o"), "{list:?}");
    assert_eq!(
        list[1..3],
        [objects[0].to_str().unwrap(), objects[1].to_str().unwrap()]
    );
    // Relative paths stay relative to the directory libtool runs in, as they
    // would on its command line.
    assert_eq!(list[3], "relative.o");
    assert_eq!(ar.cwd, env::current_dir().unwrap());
    assert!(!test.td.path().join("out2").exists());
}

/// Stderr from a failed `ar D` probe
/// should not be forwarded as `cargo:warning=`.
///
/// This test runs the build in a subprocess so we
/// can capture and assert on the actual stdout output.
#[test]
fn gnu_ar_probe_failure_no_warning() {
    // When invoked as subprocess, perform the build and return.
    if env::var_os("__CC_TEST_AR_PROBE_STDERR").is_some() {
        let test = Test::gnu();
        test.gcc()
            .env("CC_SHIM_FAIL_IF_ARG", "cqD")
            .file("foo.c")
            .compile("foo");
        return;
    }

    let output = GlobalEnv::output(
        Command::new(env::current_exe().unwrap())
            .env("__CC_TEST_AR_PROBE_STDERR", "1")
            .args(["--exact", "gnu_ar_probe_failure_no_warning", "--nocapture"]),
    );
    assert!(output.status.success(), "subprocess failed: {:?}", output);

    let stdout = String::from_utf8_lossy(&output.stdout);
    // The shim writes "simulated failure for arg 'cqD'" to stderr on probe failure.
    assert!(
        !stdout.contains("simulated failure"),
        "probe stderr should not appear as cargo:warning=, got:\n{}",
        stdout
    );
}

/// Each line a compiler writes to stderr becomes exactly one warning, also
/// when a failed compile's error is reported between them.
///
/// This test runs the builds in a subprocess so we
/// can capture and assert on the emitted cargo metadata.
#[test]
fn compiler_stderr_forwarded_once_per_line() {
    // When invoked as subprocess, perform the build and return.
    if let Some(case) = env::var_os("__CC_TEST_STDERR_LINES") {
        let test = Test::gnu();
        let mut build = test.gcc();
        build
            .target("x86_64-unknown-linux-gnu")
            .host("x86_64-unknown-linux-gnu")
            .file("foo.c")
            .file("bar.c")
            .env("CC_SHIM_STDERR", "note: from the compiler");
        if case == "compile-error" {
            build.env("CC_SHIM_FAIL_IF_ARG", "-c");
            build.try_compile("foo").unwrap_err();
        } else {
            build.compile("foo");
        }
        return;
    }

    let run = |case: &str| -> Vec<String> {
        let output = GlobalEnv::output(
            Command::new(env::current_exe().unwrap())
                .env("__CC_TEST_STDERR_LINES", case)
                .env_remove("CC_ENABLE_DEBUG_OUTPUT")
                .args([
                    "--exact",
                    "compiler_stderr_forwarded_once_per_line",
                    "--nocapture",
                    // With one test thread, libtest would prefix the first cargo: line
                    // with "test <name> ... " and make it look like a joined line.
                    "--quiet",
                ]),
        );
        assert!(output.status.success(), "subprocess failed: {:?}", output);
        let stdout: Vec<String> = String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::to_owned)
            .collect();
        for line in &stdout {
            assert!(!line.contains('\0'), "{stdout:#?}");
            assert!(
                !line.get(1..).unwrap_or("").contains("cargo:"),
                "{stdout:#?}"
            );
        }
        stdout
    };
    let count = |lines: &[String], line: &str| lines.iter().filter(|l| *l == line).count();

    let stdout = run("success");
    assert_eq!(
        count(&stdout, "cargo:warning=cc: note: from the compiler"),
        2,
        "{stdout:#?}"
    );

    let stdout = run("compile-error");
    assert!(
        count(&stdout, "cargo:warning=cc: simulated failure for arg '-c'") >= 1,
        "{stdout:#?}"
    );
}

/// A logger set with `message_logger` gets cc's warnings, each stderr line,
/// failed commands and compile commands, while every other `cargo:` line stays
/// on stdout.
///
/// This test runs the builds in a subprocess so we
/// can capture and assert on the emitted cargo metadata.
#[test]
fn message_logger() {
    use std::{
        any::Any,
        io::Write,
        panic::{RefUnwindSafe, UnwindSafe},
        path::Path,
        sync::{Arc, Mutex},
    };

    use cc::{BuildMessage, BuildMessageKind, BuildMessageLogger};

    fn assert_auto_traits<T: Clone + Send + Sync + Unpin + UnwindSafe + RefUnwindSafe>() {}
    assert_auto_traits::<cc::Build>();

    /// Writes each message as `kind`, `extra` and the text, split by tabs.
    struct FileLogger(Mutex<std::fs::File>);

    impl BuildMessageLogger for FileLogger {
        fn log(&self, kind: BuildMessageKind, msg: BuildMessage<'_>, extra: &dyn Any) {
            let kind = match kind {
                BuildMessageKind::CommandFailed {
                    is_detection_cmd,
                    exit_status,
                    ..
                } => {
                    assert!(!exit_status.success());
                    format!(
                        "CommandFailed({:?}, {is_detection_cmd})",
                        exit_status.code()
                    )
                }
                kind => format!("{kind:?}"),
            };
            let extra = if let Some(cmd) = extra.downcast_ref::<Command>() {
                let program = Path::new(cmd.get_program()).file_stem().unwrap();
                program.to_str().unwrap().to_owned()
            } else if let Some(cmd) = extra.downcast_ref::<cc::CompileCommand>() {
                let program = Path::new(cmd.arguments().next().unwrap())
                    .file_stem()
                    .unwrap();
                program.to_str().unwrap().to_owned()
            } else if extra.is::<()>() {
                "()".to_owned()
            } else {
                panic!("unexpected extra for {kind}")
            };
            writeln!(self.0.lock().unwrap(), "{kind}\t{extra}\t{msg}").unwrap();
        }
    }

    // When invoked as subprocess, perform the builds and return.
    if let Some(case) = env::var_os("__CC_TEST_MESSAGE_LOGGER") {
        let log =
            std::fs::File::create(env::var_os("__CC_TEST_MESSAGE_LOGGER_FILE").unwrap()).unwrap();
        let logger = Arc::new(FileLogger(Mutex::new(log)));
        let test = if case == "msvc" {
            Test::msvc()
        } else {
            Test::gnu()
        };
        let mut build = test.gcc();
        if case != "msvc" {
            build
                .target("x86_64-unknown-linux-gnu")
                .host("x86_64-unknown-linux-gnu");
        }
        build
            .file("foo.c")
            .file("bar.c")
            // A line ending in `\r\n`, as compilers on Windows write them.
            .env("CC_SHIM_STDERR", "note: from the compiler\r")
            .message_logger(Some(logger.clone()));
        match case.to_str().unwrap() {
            "gnu" => {
                // The flag check runs in a `Build` of its own.
                build.flag_if_supported("-Wall").compile("foo");
            }
            "gnu-redirect" => {
                // The flag check's warnings stay off stdout too.
                build
                    .flag_if_supported("-Wall")
                    .cargo_warnings(false)
                    .compile("foo");
            }
            "msvc" => {
                // cc warns that `cl` can't set the C++ stdlib.
                build.cpp(true).cpp_set_stdlib("c++").compile("foo");
            }
            "compile-error" => {
                build.env("CC_SHIM_FAIL_IF_ARG", "-c");
                assert!(build.try_compile("foo").is_err());
            }
            "clone-and-remove" => {
                build.clone().compile("foo");
                build.message_logger(None).compile("bar");
            }
            #[cfg(feature = "compile-commands")]
            "compile-commands" => {
                // The collector passes every message on to the logger, also
                // when nothing reads its commands.
                let log = logger.0.lock().unwrap().try_clone().unwrap();
                let (collector, _) = cc::compile_commands::CompileCommandCollector::new();
                let collector = collector.forward_to(Box::new(FileLogger(Mutex::new(log))));
                build
                    .message_logger(Some(Arc::new(collector)))
                    .compile("foo");
            }
            "expand" => {
                // `expand` collects the compiler's output instead of streaming it.
                let mut build = test.gcc();
                build
                    .target("x86_64-unknown-linux-gnu")
                    .host("x86_64-unknown-linux-gnu")
                    .file("foo.c")
                    .message_logger(Some(logger));
                assert!(build.try_expand().is_err());
            }
            "search-dirs" => {
                // cc asks clang for its search dirs to find `llvm-ar`, and
                // falls back to `ar` when that fails.
                test.shim("clang");
                let mut build = test.gcc();
                build
                    .target("wasm32-unknown-unknown")
                    .host("x86_64-unknown-linux-gnu")
                    .env("CC_SHIM_FAIL_IF_ARG", "--print-search-dirs")
                    .message_logger(Some(logger));
                assert!(build.try_get_archiver().is_ok());
            }
            "family-detection-debug" => {
                // The shim fails the `-E` that family detection runs.
                let mut build = test.gcc();
                build
                    .target("x86_64-unknown-linux-gnu")
                    .host("x86_64-unknown-linux-gnu")
                    .cargo_debug(true)
                    .message_logger(Some(logger));
                assert!(build.try_get_compiler().is_ok());
            }
            "xcrun" => {
                // For iOS cc asks `xcrun` for the SDK version, which it can
                // do without, and for the SDK path, which it can't.
                test.shim("clang").shim("xcrun");
                for arg in ["--show-sdk-version", "--show-sdk-path"] {
                    let mut build = test.gcc();
                    build
                        .target("aarch64-apple-ios")
                        .host("x86_64-unknown-linux-gnu")
                        .env("CC_SHIM_FAIL_IF_ARG", arg)
                        .message_logger(Some(logger.clone()));
                    assert_eq!(
                        build.try_get_compiler().is_ok(),
                        arg == "--show-sdk-version"
                    );
                }
            }
            case => panic!("unknown case {case}"),
        }
        return;
    }

    let run = |case: &str| -> (Vec<String>, Vec<[String; 3]>) {
        let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
        let log = dir.path().join("cc.log");
        let mut cmd = Command::new(env::current_exe().unwrap());
        cmd.env("__CC_TEST_MESSAGE_LOGGER", case)
            .env_remove("CC_ENABLE_DEBUG_OUTPUT")
            .env("__CC_TEST_MESSAGE_LOGGER_FILE", &log)
            .args(["--exact", "message_logger", "--nocapture"]);
        // The `wasm32` and iOS cases rely on cc's default compiler and
        // archiver, and the iOS case on asking `xcrun`.
        for target in ["wasm32-unknown-unknown", "aarch64-apple-ios"] {
            for var in ["CC", "AR"] {
                cmd.env_remove(format!("{var}_{target}"))
                    .env_remove(format!("{var}_{}", target.replace('-', "_")));
            }
        }
        cmd.env_remove("TARGET_CC")
            .env_remove("TARGET_AR")
            .env_remove("SDKROOT")
            .env_remove("IPHONEOS_DEPLOYMENT_TARGET");
        let output = GlobalEnv::output(&mut cmd);
        assert!(output.status.success(), "subprocess failed: {:?}", output);
        let stdout = String::from_utf8_lossy(&output.stdout)
            .lines()
            .map(str::to_owned)
            .collect();
        let messages = std::fs::read_to_string(&log).unwrap();
        assert!(!messages.contains('\r'), "{messages:?}");
        let messages = messages
            .lines()
            .map(|line| {
                let mut parts = line.splitn(3, '\t').map(str::to_owned);
                [(); 3].map(|()| parts.next().unwrap())
            })
            .collect();
        (stdout, messages)
    };
    let warnings = |stdout: &[String]| -> Vec<String> {
        stdout
            .iter()
            .filter_map(|line| line.strip_prefix("cargo:warning="))
            .map(str::to_owned)
            .collect()
    };
    // Compile commands aren't printed, so they have no warning to match.
    let texts = |messages: &[[String; 3]]| -> Vec<String> {
        messages
            .iter()
            .filter(|[kind, _, _]| kind != "CompileCommand")
            .map(|[_, _, text]| text.clone())
            .collect()
    };
    let compile_commands = |messages: &[[String; 3]]| -> Vec<String> {
        messages
            .iter()
            .filter(|[kind, extra, _]| kind == "CompileCommand" && extra == "cc")
            .map(|[_, _, text]| text.clone())
            .collect()
    };
    let count = |messages: &[[String; 3]], kind: &str, extra: &str, text: &str| {
        messages
            .iter()
            .filter(|m| m[0] == kind && m[1] == extra && m[2] == text)
            .count()
    };
    let assert_link_lines = |stdout: &[String]| {
        assert!(
            stdout
                .iter()
                .any(|l| l == "cargo:rustc-link-lib=static=foo"),
            "{stdout:#?}"
        );
        assert!(
            stdout
                .iter()
                .any(|l| l.starts_with("cargo:rustc-link-search=native=")),
            "{stdout:#?}"
        );
    };
    let stderr_line = "StderrForwarding";
    let note = "cc: note: from the compiler";

    // By default the logger mirrors the warnings.
    let (stdout, messages) = run("gnu");
    assert_eq!(warnings(&stdout), texts(&messages));
    assert_eq!(
        count(&messages, stderr_line, "cc", note),
        2,
        "{messages:#?}"
    );
    assert!(
        count(&messages, stderr_line, "ar", "ar: note: from the compiler") >= 1,
        "{messages:#?}"
    );
    assert!(
        messages.iter().all(|m| m[0] == stderr_line
            || (m[0] == "GeneralWarning" && m[1] == "()")
            || (m[0] == "CompileCommand" && m[1] == "cc")),
        "{messages:#?}"
    );
    // One compile command per object, with the command line as the text.
    let commands = compile_commands(&messages);
    assert_eq!(commands.len(), 2, "{messages:#?}");
    for src in ["\"foo.c\"", "\"bar.c\""] {
        assert_eq!(
            commands.iter().filter(|text| text.ends_with(src)).count(),
            1,
            "{messages:#?}"
        );
    }
    assert_link_lines(&stdout);

    // With cargo warnings off, the messages only go to the logger.
    let (stdout, messages) = run("gnu-redirect");
    assert_eq!(warnings(&stdout), Vec::<String>::new());
    assert_eq!(
        count(&messages, stderr_line, "cc", note),
        2,
        "{messages:#?}"
    );
    assert_link_lines(&stdout);

    // cc's own warnings are general warnings.
    let (stdout, messages) = run("msvc");
    assert_eq!(warnings(&stdout), texts(&messages));
    assert!(
        messages
            .iter()
            .any(|[kind, extra, text]| kind == "GeneralWarning"
                && extra == "()"
                && text.contains("cpp_set_stdlib is specified")),
        "{messages:#?}"
    );
    assert_link_lines(&stdout);

    // A failed compile's diagnostics come before the failed command.
    let (_, messages) = run("compile-error");
    let failed = messages
        .iter()
        .position(|[kind, extra, text]| {
            kind == "CommandFailed(Some(1), false)"
                && extra == "cc"
                && text.starts_with("command did not execute successfully")
        })
        .unwrap_or_else(|| panic!("{messages:#?}"));
    assert!(
        count(
            &messages[..failed],
            stderr_line,
            "cc",
            "cc: simulated failure for arg '-c'"
        ) >= 1,
        "{messages:#?}"
    );
    // With `parallel`, the error isn't passed a second time as a warning.
    assert!(
        messages
            .iter()
            .all(|m| m[0] != "GeneralWarning" || !m[2].contains(&messages[failed][2])),
        "{messages:#?}"
    );

    // Output that cc collects reaches the logger too.
    let (_, messages) = run("expand");
    let failed = messages
        .iter()
        .position(|[kind, extra, _]| kind == "CommandFailed(Some(1), false)" && extra == "cc")
        .unwrap_or_else(|| panic!("{messages:#?}"));
    assert_eq!(
        count(
            &messages[..failed],
            stderr_line,
            "cc",
            "cc: the shim cannot preprocess"
        ),
        1,
        "{messages:#?}"
    );
    // Preprocessing isn't a compile command.
    assert!(
        messages.iter().all(|m| m[0] != "CompileCommand"),
        "{messages:#?}"
    );

    // A failed detection command is still reported, flagged as one.
    let (_, messages) = run("search-dirs");
    let failed: Vec<_> = messages
        .iter()
        .filter(|[kind, _, _]| kind.starts_with("CommandFailed"))
        .collect();
    assert_eq!(failed.len(), 1, "{messages:#?}");
    let [kind, extra, text] = failed[0];
    assert_eq!(
        [kind.as_str(), extra.as_str()],
        ["CommandFailed(Some(1), true)", "clang"],
        "{messages:#?}"
    );
    assert!(text.contains("--print-search-dirs"), "{messages:#?}");
    assert_eq!(
        count(
            &messages,
            stderr_line,
            "clang",
            "clang: simulated failure for arg '--print-search-dirs'"
        ),
        1,
        "{messages:#?}"
    );

    // Family detection reports its failures only with `cargo_debug`, and the
    // shim makes its `-E` fail.
    let (_, messages) = run("family-detection-debug");
    let failed: Vec<_> = messages
        .iter()
        .filter(|[kind, _, _]| kind.starts_with("CommandFailed"))
        .collect();
    assert_eq!(failed.len(), 1, "{messages:#?}");
    let [kind, extra, text] = failed[0];
    assert_eq!(
        [kind.as_str(), extra.as_str()],
        ["CommandFailed(Some(1), true)", "cc"],
        "{messages:#?}"
    );
    assert!(text.contains("\"-E\""), "{messages:#?}");

    // cc goes on without the SDK version, but not without the SDK path.
    let (_, messages) = run("xcrun");
    let failed: Vec<_> = messages
        .iter()
        .filter(|[kind, _, _]| kind.starts_with("CommandFailed"))
        .map(|[kind, extra, text]| {
            let arg = ["--show-sdk-version", "--show-sdk-path"]
                .into_iter()
                .find(|arg| text.contains(arg));
            (kind.as_str(), extra.as_str(), arg)
        })
        .collect();
    assert_eq!(
        failed,
        [
            (
                "CommandFailed(Some(1), true)",
                "xcrun",
                Some("--show-sdk-version")
            ),
            (
                "CommandFailed(Some(1), false)",
                "xcrun",
                Some("--show-sdk-path")
            ),
        ],
        "{messages:#?}"
    );

    // Clones share the logger, and `None` removes it.
    let (stdout, messages) = run("clone-and-remove");
    assert_eq!(
        count(&messages, stderr_line, "cc", note),
        2,
        "{messages:#?}"
    );
    assert_eq!(
        warnings(&stdout).iter().filter(|w| *w == note).count(),
        4,
        "{stdout:#?}"
    );

    // A compile command collector keeps the warnings on stdout and passes
    // every message on.
    #[cfg(feature = "compile-commands")]
    {
        let (stdout, messages) = run("compile-commands");
        assert_eq!(warnings(&stdout), texts(&messages));
        assert_eq!(
            count(&messages, stderr_line, "cc", note),
            2,
            "{messages:#?}"
        );
        assert_eq!(compile_commands(&messages).len(), 2, "{messages:#?}");
        assert_link_lines(&stdout);
    }
}

/// With `cpp_link_stdlib_static`, the C++ stdlib is emitted with `-bundle` once
/// per `Build`, `wasm32`, `pauthtest` and Apple keep a plain `static=`, and a
/// stdlib value that already names a link kind is emitted unchanged.
///
/// This test runs the builds in a subprocess so we
/// can capture and assert on the emitted cargo metadata.
#[test]
fn cpp_link_stdlib_static_metadata() {
    // When invoked as subprocess, perform the builds and return.
    if let Some(case) = env::var_os("__CC_TEST_CPP_LINK_STDLIB_STATIC") {
        let test = Test::gnu();
        test.shim("clang++");
        let mut build = test.gcc();
        build
            .target("x86_64-unknown-linux-gnu")
            .host("x86_64-unknown-linux-gnu")
            .cpp(true)
            .cpp_link_stdlib_static(true)
            .file("foo.cpp")
            .archiver(test.td.path().join("ar"));
        match case.to_str().unwrap() {
            "one-build" => {
                build.compile("foo");
                build.compile("bar");
                build.clone().compile("baz");
            }
            "two-builds" => {
                build.clone().compile("foo");
                let mut other = test.gcc();
                other
                    .target("x86_64-unknown-linux-gnu")
                    .host("x86_64-unknown-linux-gnu")
                    .cpp(true)
                    .cpp_link_stdlib_static(true)
                    .file("foo.cpp")
                    .archiver(test.td.path().join("ar"))
                    .compile("bar");
            }
            "metadata-off-first" => {
                build.cargo_metadata(false).compile("foo");
                build.cargo_metadata(true).compile("bar");
            }
            target @ ("wasm32-unknown-unknown" | "aarch64-unknown-linux-pauthtest") => {
                build
                    .target(target)
                    .compiler(test.td.path().join("clang++"));
                build.compile("foo");
                build.compile("bar");
            }
            "x86_64-apple-darwin" => {
                build.target("x86_64-apple-darwin");
                build.compile("foo");
                build.compile("bar");
            }
            case => panic!("unknown case {case}"),
        }
        return;
    }

    let link_lib_lines = |case: &str, envs: &[(&str, &str)]| -> Vec<String> {
        let output = GlobalEnv::output(
            Command::new(env::current_exe().unwrap())
                .env("__CC_TEST_CPP_LINK_STDLIB_STATIC", case)
                .env_remove("CXXSTDLIB")
                .envs(envs.iter().copied())
                .args(["--exact", "cpp_link_stdlib_static_metadata", "--nocapture"]),
        );
        assert!(output.status.success(), "subprocess failed: {:?}", output);
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| line.strip_prefix("cargo:rustc-link-lib="))
            .map(str::to_owned)
            .collect()
    };

    // Several compiles on one `Build` and its clones emit the stdlib once.
    assert_eq!(
        link_lib_lines("one-build", &[]),
        [
            "static=foo",
            "static:-bundle=stdc++",
            "static=bar",
            "static=baz"
        ]
    );
    // The state is per `Build`, not global.
    assert_eq!(
        link_lib_lines("two-builds", &[]),
        [
            "static=foo",
            "static:-bundle=stdc++",
            "static=bar",
            "static:-bundle=stdc++"
        ]
    );
    // A compile that emits no metadata doesn't use up the one emission.
    assert_eq!(
        link_lib_lines("metadata-off-first", &[]),
        ["static=bar", "static:-bundle=stdc++"]
    );
    // `wasm32` and `pauthtest` may also link the C++ stdlib through
    // `rustc-flags`, so they keep `static=`.
    assert_eq!(
        link_lib_lines("wasm32-unknown-unknown", &[]),
        ["static=foo", "static=stdc++", "static=bar", "static=stdc++"]
    );
    assert_eq!(
        link_lib_lines(
            "aarch64-unknown-linux-pauthtest",
            &[
                ("PAUTHTEST_SYSROOT", "sysroot"),
                ("PAUTHTEST_RESOURCE_DIR", "resource-dir")
            ]
        ),
        ["static=foo", "static=c++", "static=bar", "static=c++"]
    );
    // On Apple targets rustc passes no static hint and ld64 prefers the dylib,
    // so the stdlib keeps `static=` there too.
    assert_eq!(
        link_lib_lines("x86_64-apple-darwin", &[]),
        ["static=foo", "static=c++", "static=bar", "static=c++"]
    );
    // A value that already names a link kind is emitted unchanged, once per `Build`.
    assert_eq!(
        link_lib_lines("one-build", &[("CXXSTDLIB", "static:-bundle=c++")]),
        [
            "static=foo",
            "static:-bundle=c++",
            "static=bar",
            "static=baz"
        ]
    );
    assert_eq!(
        link_lib_lines("one-build", &[("CXXSTDLIB", "dylib=stdc++")]),
        ["static=foo", "dylib=stdc++", "static=bar", "static=baz"]
    );
}

/// The `CXXSTDLIB_STATIC` environment variable links the C++ stdlib statically
/// for a `Build` that doesn't call `cpp_link_stdlib_static`, keeping its stdlib
/// name.
///
/// This test runs the builds in a subprocess so we
/// can capture and assert on the emitted cargo metadata.
#[test]
fn cxxstdlib_static_env_metadata() {
    // When invoked as subprocess, perform the builds and return.
    if let Some(case) = env::var_os("__CC_TEST_CXXSTDLIB_STATIC") {
        let test = Test::gnu();
        let mut build = test.gcc();
        build
            .target("x86_64-unknown-linux-gnu")
            .host("x86_64-unknown-linux-gnu")
            .cpp(true)
            .cpp_link_stdlib("stdc++")
            .file("foo.cpp")
            .archiver(test.td.path().join("ar"));
        match case.to_str().unwrap() {
            "stdlib" => {}
            "no-stdlib" => {
                build.cpp_link_stdlib(None);
            }
            "static-false" => {
                build.cpp_link_stdlib_static(false);
            }
            "x86_64-apple-darwin" => {
                build.target("x86_64-apple-darwin").cpp_link_stdlib("c++");
            }
            case => panic!("unknown case {case}"),
        }
        build.compile("foo");
        build.compile("bar");
        return;
    }

    let metadata_lines = |case: &str, envs: &[(&str, &str)]| -> Vec<String> {
        let output = GlobalEnv::output(
            Command::new(env::current_exe().unwrap())
                .env("__CC_TEST_CXXSTDLIB_STATIC", case)
                .env_remove("CXXSTDLIB")
                .env_remove("CXXSTDLIB_STATIC")
                .env_remove("HOST_CXXSTDLIB_STATIC")
                .env_remove("TARGET_CXXSTDLIB_STATIC")
                .env_remove("CXXSTDLIB_STATIC_x86_64-unknown-linux-gnu")
                .env_remove("CXXSTDLIB_STATIC_x86_64_unknown_linux_gnu")
                .env_remove("CXXSTDLIB_STATIC_x86_64-apple-darwin")
                .env_remove("CXXSTDLIB_STATIC_x86_64_apple_darwin")
                .envs(envs.iter().copied())
                .args(["--exact", "cxxstdlib_static_env_metadata", "--nocapture"]),
        );
        assert!(output.status.success(), "subprocess failed: {:?}", output);
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter(|line| {
                line.starts_with("cargo:rustc-link-lib=")
                    || (line.starts_with("cargo:rerun-if-env-changed=")
                        && line.contains("CXXSTDLIB_STATIC"))
            })
            .map(str::to_owned)
            .collect()
    };
    let link_lib_lines = |case: &str, envs: &[(&str, &str)]| -> Vec<String> {
        metadata_lines(case, envs)
            .iter()
            .filter_map(|line| line.strip_prefix("cargo:rustc-link-lib="))
            .map(str::to_owned)
            .collect()
    };

    // Unset or false, nothing changes.
    let dynamic = ["static=foo", "stdc++", "static=bar", "stdc++"];
    assert_eq!(link_lib_lines("stdlib", &[]), dynamic);
    for value in ["", "0", "no", "false"] {
        assert_eq!(
            link_lib_lines("stdlib", &[("CXXSTDLIB_STATIC", value)]),
            dynamic
        );
    }
    // Set, the crate's stdlib is linked statically, once per `Build`.
    let static_once = ["static=foo", "static:-bundle=stdc++", "static=bar"];
    for (key, value) in [
        ("CXXSTDLIB_STATIC", "1"),
        ("CXXSTDLIB_STATIC", "true"),
        ("HOST_CXXSTDLIB_STATIC", "1"),
        ("CXXSTDLIB_STATIC_x86_64-unknown-linux-gnu", "1"),
        ("CXXSTDLIB_STATIC_x86_64_unknown_linux_gnu", "1"),
    ] {
        assert_eq!(link_lib_lines("stdlib", &[(key, value)]), static_once);
    }
    // It also overrides an explicit `cpp_link_stdlib_static(false)`.
    assert_eq!(
        link_lib_lines("static-false", &[("CXXSTDLIB_STATIC", "1")]),
        static_once
    );
    // A target specific value takes precedence over the plain one.
    assert_eq!(
        link_lib_lines(
            "stdlib",
            &[
                ("CXXSTDLIB_STATIC", "1"),
                ("CXXSTDLIB_STATIC_x86_64_unknown_linux_gnu", "0")
            ]
        ),
        dynamic
    );
    // No stdlib stays no stdlib.
    assert_eq!(
        link_lib_lines("no-stdlib", &[("CXXSTDLIB_STATIC", "1")]),
        ["static=foo", "static=bar"]
    );
    // Apple keeps `static=`, as with `cpp_link_stdlib_static(true)`.
    assert_eq!(
        link_lib_lines("x86_64-apple-darwin", &[("CXXSTDLIB_STATIC", "1")]),
        ["static=foo", "static=c++", "static=bar", "static=c++"]
    );
    // Cross compiling, the `TARGET_` prefixed form is read.
    assert_eq!(
        link_lib_lines("x86_64-apple-darwin", &[("TARGET_CXXSTDLIB_STATIC", "1")]),
        ["static=foo", "static=c++", "static=bar", "static=c++"]
    );
    // Cargo reruns the build script when the variable changes.
    let lines = metadata_lines("stdlib", &[]);
    for key in [
        "CXXSTDLIB_STATIC_x86_64-unknown-linux-gnu",
        "CXXSTDLIB_STATIC_x86_64_unknown_linux_gnu",
        "HOST_CXXSTDLIB_STATIC",
        "CXXSTDLIB_STATIC",
    ] {
        assert!(
            lines.contains(&format!("cargo:rerun-if-env-changed={key}")),
            "missing rerun-if-env-changed for {key}: {lines:?}"
        );
    }
}

/// What the C++ stdlib probe of a Clang that uses libc++ prints.
const LIBCXX_PROBE_STDOUT: &str = "# 1 \"detect_cpp_stdlib.cpp\"\n#pragma message(\"libcxx\")\n";

/// A `Build` for a C++ library with Clang, on a target that links libstdc++ by
/// default, whose C++ stdlib probe prints `probe_stdout`, or fails without it.
fn clang_cpp_build(test: &Test, probe_stdout: Option<&str>) -> cc::Build {
    let mut build = test.gcc();
    build
        .target("x86_64-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu")
        .cpp(true)
        .file("foo.cpp")
        .compiler(test.td.path().join("clang++"))
        .archiver(test.td.path().join("ar"));
    if let Some(stdout) = probe_stdout {
        build.env("CC_SHIM_STDOUT_FOR_CPP_STDLIB_DETECTION", stdout);
    }
    build
}

/// Like [`clang_cpp_build`], with a probe that finds libc++.
fn libcxx_clang_build(test: &Test) -> cc::Build {
    clang_cpp_build(test, Some(LIBCXX_PROBE_STDOUT))
}

/// On a target that links libstdc++ by default, a Clang that uses libc++ gets
/// `c++` linked instead, and anything else keeps `stdc++`.
///
/// This test runs the builds in a subprocess so we
/// can capture and assert on the emitted cargo metadata.
#[test]
fn cpp_stdlib_detection_metadata() {
    // When invoked as subprocess, perform the builds and return.
    if let Some(case) = env::var_os("__CC_TEST_CPP_STDLIB_DETECTION") {
        let mut test = Test::clang();
        test.shim("c++").shim("nvcc");
        let library = test.td.path().join("libfoo.a");
        let mut build = libcxx_clang_build(&test);
        match case.to_str().unwrap() {
            "libcxx" => {}
            "libstdcxx" => {
                // Only the message counts, not a path that mentions libcxx.
                let probe_stdout = "# 1 \"/build/libcxx-sys/out/detect_cpp_stdlib.cpp\"\n";
                build = clang_cpp_build(&test, Some(probe_stdout));
            }
            "probe-fails" => {
                build = clang_cpp_build(&test, None);
            }
            "gcc" => {
                build.compiler(test.td.path().join("c++"));
            }
            "cpp-link-stdlib" => {
                build.cpp_link_stdlib("stdc++");
            }
            "nostdinc++" => {
                build
                    .flag("-nostdinc++")
                    .flag("-isystemvendor/libc++/include");
            }
            "wasm32" => {
                build.target("wasm32-unknown-unknown");
            }
            "windows-gnu" => {
                // A Windows compiler ends its lines with `\r\n`.
                let probe_stdout = LIBCXX_PROBE_STDOUT.replace('\n', "\r\n");
                build = clang_cpp_build(&test, Some(&probe_stdout));
                build
                    .target("x86_64-pc-windows-gnu")
                    .host("x86_64-pc-windows-gnu");
                cc::emit_link_directives(&build, &library);
                cc::emit_link_directives(&build, &library);
                return;
            }
            "cuda" => {
                test.env.set("CXX", test.td.path().join("clang++"));
                test.env.set("NVCC", test.td.path().join("nvcc"));
                let mut build = test.gcc();
                build
                    .target("x86_64-unknown-linux-gnu")
                    .host("x86_64-unknown-linux-gnu")
                    .cuda(true)
                    .cudart("none")
                    .env(
                        "CC_SHIM_STDOUT_FOR_CPP_STDLIB_DETECTION",
                        LIBCXX_PROBE_STDOUT,
                    );
                cc::emit_link_directives(&build, &library);
                cc::emit_link_directives(&build, &library);
                return;
            }
            "no-out-dir" => {
                let mut build = test.gcc_without_out_dir();
                build
                    .target("x86_64-unknown-linux-gnu")
                    .host("x86_64-unknown-linux-gnu")
                    .cpp(true)
                    .compiler(test.td.path().join("clang++"))
                    .env(
                        "CC_SHIM_STDOUT_FOR_CPP_STDLIB_DETECTION",
                        LIBCXX_PROBE_STDOUT,
                    );
                cc::emit_link_directives(&build, &library);
                cc::emit_link_directives(&build.clone(), &library);
                return;
            }
            "out-dir-fails-once" => {
                // A probe that fails for a reason outside the compiler is not
                // remembered, so the next one can still find libc++.
                let blocker = test.td.path().join("blocker");
                std::fs::write(&blocker, "").unwrap();
                build.out_dir(blocker.join("out"));
                cc::emit_link_directives(&build, &library);
                std::fs::remove_file(&blocker).unwrap();
                cc::emit_link_directives(&build, &library);
                return;
            }
            "force-disable" => {
                cc::emit_link_directives(&build, &library);
                return;
            }
            case => panic!("unknown case {case}"),
        }
        build.compile("foo");
        build.compile("bar");
        return;
    }

    let cargo_lines = |case: &str, envs: &[(&str, &str)]| -> Vec<String> {
        let output = GlobalEnv::output(
            Command::new(env::current_exe().unwrap())
                .env("__CC_TEST_CPP_STDLIB_DETECTION", case)
                .env_remove("CXXSTDLIB")
                .env_remove("CXXSTDLIB_STATIC")
                .env_remove("CC_FORCE_DISABLE")
                .env_remove("CC_ENABLE_DEBUG_OUTPUT")
                .env_remove("OUT_DIR")
                .envs(envs.iter().copied())
                .args(["--exact", "cpp_stdlib_detection_metadata", "--nocapture"]),
        );
        assert!(output.status.success(), "subprocess failed: {:?}", output);
        String::from_utf8_lossy(&output.stdout)
            .lines()
            .filter_map(|line| line.find("cargo:").map(|i| line[i..].to_owned()))
            .collect()
    };
    let link_lib_lines = |case: &str, envs: &[(&str, &str)]| -> Vec<String> {
        cargo_lines(case, envs)
            .iter()
            .filter_map(|line| line.strip_prefix("cargo:rustc-link-lib="))
            .map(str::to_owned)
            .collect()
    };
    // The probe prints nothing itself, and works out the compiler again
    // without repeating the lines and warnings the build already printed.
    let other_lines = |case: &str| -> Vec<String> {
        cargo_lines(case, &[])
            .into_iter()
            .filter(|line| {
                !line.starts_with("cargo:rustc-link-")
                    && !(line.starts_with("cargo:rerun-if-env-changed=")
                        && line.contains("CXXSTDLIB"))
            })
            // Leave out the paths, which differ between runs.
            .map(|line| line.split('"').next().unwrap().to_owned())
            .collect()
    };
    let without_probe = other_lines("cpp-link-stdlib");
    assert!(
        without_probe
            .iter()
            .any(|line| line.starts_with("cargo:warning=")),
        "{without_probe:?}"
    );
    assert_eq!(other_lines("libcxx"), without_probe);
    assert_eq!(other_lines("probe-fails"), without_probe);

    let libcxx = ["static=foo", "c++", "static=bar", "c++"];
    let libstdcxx = ["static=foo", "stdc++", "static=bar", "stdc++"];
    assert_eq!(link_lib_lines("libcxx", &[]), libcxx);
    // The static stdlib follows the detected one.
    assert_eq!(
        link_lib_lines("libcxx", &[("CXXSTDLIB_STATIC", "1")]),
        ["static=foo", "static:-bundle=c++", "static=bar"]
    );
    assert_eq!(
        link_lib_lines("windows-gnu", &[]),
        ["static=foo", "c++", "static=foo", "c++"]
    );
    assert_eq!(
        link_lib_lines("no-out-dir", &[]),
        ["static=foo", "c++", "static=foo", "c++"]
    );
    assert_eq!(
        link_lib_lines("out-dir-fails-once", &[]),
        ["static=foo", "stdc++", "static=foo", "c++"]
    );

    // Everything else keeps `stdc++`.
    assert_eq!(link_lib_lines("libstdcxx", &[]), libstdcxx);
    assert_eq!(link_lib_lines("probe-fails", &[]), libstdcxx);
    assert_eq!(link_lib_lines("gcc", &[]), libstdcxx);
    assert_eq!(link_lib_lines("cpp-link-stdlib", &[]), libstdcxx);
    // A build that compiles against C++ headers of its own, such as a vendored
    // libc++ it links in some other way, keeps `stdc++` too.
    assert_eq!(link_lib_lines("nostdinc++", &[]), libstdcxx);
    assert_eq!(
        link_lib_lines("libcxx", &[("CXXSTDLIB", "stdc++")]),
        libstdcxx
    );
    assert_eq!(
        link_lib_lines("wasm32", &[]),
        ["static=foo", "stdc++", "static=bar", "stdc++"]
    );
    assert_eq!(
        link_lib_lines("cuda", &[]),
        ["static=foo", "stdc++", "static=foo", "stdc++"]
    );
    assert_eq!(
        link_lib_lines("force-disable", &[("CC_FORCE_DISABLE", "1")]),
        ["static=foo", "stdc++"]
    );
}

/// The C++ stdlib probe runs the compiler with the flags the build compiles
/// with, but without the ones that write a dependency file, so it can't write
/// one next to the build's own or overwrite it.
#[test]
fn cpp_stdlib_probe_drops_dependency_output_flags() {
    let mut test = Test::clang();
    test.collect_cpp_stdlib_probes();
    test.env.set("CXXFLAGS", "-DFROM_ENV -MP -MFenv.d");
    let mut build = libcxx_clang_build(&test);
    for flag in [
        "-stdlib=libc++",
        "-MD",
        "-MF",
        "deps.d",
        "-MMD",
        "-MTtarget",
        "-MQ",
        "quoted",
        "-MJ",
        "db.json",
        "-Wp,-MD,wp.d",
    ] {
        build.flag(flag);
    }
    build.compile("foo");

    let probe = test
        .get_cpp_stdlib_probes(0)
        .expect("no C++ stdlib probe ran");
    probe
        .must_have("-E")
        .must_have("-stdlib=libc++")
        .must_have("-DFROM_ENV");
    for arg in [
        "-MD",
        "-MF",
        "deps.d",
        "-MMD",
        "-MTtarget",
        "-MQ",
        "quoted",
        "-MJ",
        "db.json",
        "-Wp,-MD,wp.d",
        "-MP",
        "-MFenv.d",
    ] {
        probe.must_not_have(arg);
    }
    // The compile itself keeps them.
    test.cmd_for_source("foo.cpp")
        .must_have("-MD")
        .must_have("deps.d")
        .must_have("-MFenv.d");
}

/// The C++ stdlib probe runs once per command, shared by clones, and again for
/// a command or environment it hasn't seen.
#[test]
fn cpp_stdlib_probe_is_cached_per_command() {
    let mut test = Test::clang();
    test.collect_cpp_stdlib_probes();
    let build = libcxx_clang_build(&test);
    build.compile("foo");
    build.compile("bar");
    build.clone().compile("baz");
    assert!(test.get_cpp_stdlib_probes(0).is_some(), "no probe ran");
    assert!(test.get_cpp_stdlib_probes(1).is_none(), "probed again");

    build.clone().flag("-DOTHER").compile("foo");
    test.get_cpp_stdlib_probes(1)
        .expect("a new flag did not probe again")
        .must_have("-DOTHER");

    build.clone().env("CC_TEST_OTHER_ENV", "1").compile("foo");
    assert!(
        test.get_cpp_stdlib_probes(2).is_some(),
        "a new environment did not probe again"
    );
    assert!(test.get_cpp_stdlib_probes(3).is_none());
}

/// Guard test: the C++ stdlib probe doesn't run where its answer isn't used.
#[test]
fn cpp_stdlib_probe_skipped() {
    let library = |test: &Test| test.td.path().join("libfoo.a");
    let check = |configure: &dyn Fn(&Test, &mut cc::Build)| {
        let mut test = Test::clang();
        test.collect_cpp_stdlib_probes().shim("c++");
        let mut build = libcxx_clang_build(&test);
        configure(&test, &mut build);
        cc::emit_link_directives(&build, library(&test));
        assert!(test.get_cpp_stdlib_probes(0).is_none(), "the probe ran");
    };

    // The stdlib is set explicitly.
    check(&|_, build| {
        build.cpp_link_stdlib("stdc++");
    });
    check(&|_, build| {
        build.cpp_link_stdlib(None);
    });
    check(&|_, build| {
        build.cpp_set_stdlib("c++");
    });
    // Nothing is linked without metadata.
    check(&|_, build| {
        build.cargo_metadata(false);
    });
    // Only Clang is probed.
    check(&|test, build| {
        build.compiler(test.td.path().join("c++"));
    });
    // The build picks its own C++ headers.
    check(&|_, build| {
        build.flag("-nostdinc++");
    });
    check(&|_, build| {
        build.flag("-nostdinc");
    });
    // Targets that don't link libstdc++ by default.
    check(&|_, build| {
        build.target("aarch64-linux-android");
    });
    check(&|_, build| {
        build.target("x86_64-unknown-freebsd");
    });
    check(&|_, build| {
        build.target("wasm32-unknown-unknown");
    });

    let mut test = Test::clang();
    test.collect_cpp_stdlib_probes();
    test.env.set("CXXSTDLIB", "stdc++");
    cc::emit_link_directives(&libcxx_clang_build(&test), library(&test));
    assert!(test.get_cpp_stdlib_probes(0).is_none(), "the probe ran");
    drop(test);

    let mut test = Test::clang();
    test.collect_cpp_stdlib_probes();
    test.env.set("CC_FORCE_DISABLE", "1");
    cc::emit_link_directives(&libcxx_clang_build(&test), library(&test));
    assert!(test.get_cpp_stdlib_probes(0).is_none(), "the probe ran");
}

/// Guard test: like family detection, the C++ stdlib probe only sends its
/// stderr and its failure to the build's logger with debug output.
#[test]
fn cpp_stdlib_probe_logs_nothing() {
    use cc::{BuildMessage, BuildMessageKind, BuildMessageLogger};
    use std::{
        any::Any,
        sync::{Arc, Mutex},
    };

    struct Messages(Mutex<Vec<String>>);

    impl BuildMessageLogger for Messages {
        fn log(&self, _: BuildMessageKind, msg: BuildMessage<'_>, _: &dyn Any) {
            self.0.lock().unwrap().push(msg.to_string());
        }
    }

    let mut test = Test::clang();
    test.collect_cpp_stdlib_probes();
    let messages = Arc::new(Messages(Mutex::new(Vec::new())));
    let mut build = clang_cpp_build(&test, None);
    build
        .cargo_debug(false)
        .cargo_warnings(false)
        .message_logger(Some(messages.clone()));
    cc::emit_link_directives(&build, test.td.path().join("libfoo.a"));
    assert!(test.get_cpp_stdlib_probes(0).is_some(), "no probe ran");
    let messages = messages.0.lock().unwrap();
    assert!(
        messages
            .iter()
            .all(|msg| !msg.contains("detect_cpp_stdlib") && !msg.contains("cannot preprocess")),
        "{messages:?}"
    );
}

/// A clone shares the flag support cache with the `Build` it was cloned from,
/// so an answer may only be reused for a probe that would run the same way.
#[test]
fn flag_support_cache_is_per_build_env() {
    let test = Test::gnu();
    let build = test.gcc();
    // Without the override the shim accepts the flag.
    assert!(build.is_flag_supported("-Wprobed").unwrap());

    let mut rejecting = build.clone();
    rejecting.env("CC_SHIM_FAIL_IF_ARG", "-Wprobed");
    // A fresh `Build` with the same environment rejects it.
    assert!(!test
        .gcc()
        .env("CC_SHIM_FAIL_IF_ARG", "-Wprobed")
        .is_flag_supported("-Wprobed")
        .unwrap());
    assert!(
        !rejecting.is_flag_supported("-Wprobed").unwrap(),
        "the clone reused the answer probed with a different `Build::env`"
    );
}

#[test]
fn flag_support_cache_is_per_target() {
    let test = Test::gnu();
    let mut build = test.gcc();
    // One compiler for both targets, like `CC=clang`, that rejects the flag
    // only when it compiles for x86.
    build
        .compiler(test.td.path().join("cc"))
        .target("x86_64-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu")
        .env("CC_SHIM_FAIL_IF_ARG", "-m32");
    assert!(build.is_flag_supported("-Wprobed").unwrap());

    let mut x86 = build.clone();
    x86.target("i686-unknown-linux-gnu");
    // A fresh `Build` for x86 rejects it.
    let mut fresh = test.gcc();
    fresh
        .compiler(test.td.path().join("cc"))
        .target("i686-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu")
        .env("CC_SHIM_FAIL_IF_ARG", "-m32");
    assert!(!fresh.is_flag_supported("-Wprobed").unwrap());
    assert!(
        !x86.is_flag_supported("-Wprobed").unwrap(),
        "the clone reused the answer probed for another target"
    );
}

#[test]
fn flag_support_cache_is_per_language() {
    let mut test = Test::gnu();
    // Only a C++ probe reads `CXXFLAGS`.
    test.env.set("CXXFLAGS", "-Dprobed_as_cpp");
    let mut build = test.gcc();
    build
        .compiler(test.td.path().join("cc"))
        .env("CC_SHIM_FAIL_IF_ARG", "-Dprobed_as_cpp");
    assert!(build.is_flag_supported("-Wprobed").unwrap());

    let mut cpp = build.clone();
    cpp.cpp(true);
    assert!(
        !cpp.is_flag_supported("-Wprobed").unwrap(),
        "the clone reused the answer probed for C"
    );
}

/// The probe also depends on the inherited environment, which a clone made
/// before the first read takes on its own.
#[test]
fn flag_support_cache_is_per_process_env() {
    let mut test = Test::gnu();
    test.process_env.remove("CC_SHIM_FAIL_IF_ARG");
    let mut build = test.gcc_with_process_env();
    build.compiler(test.td.path().join("cc"));
    let later = build.clone();
    assert!(build.is_flag_supported("-Wprobed").unwrap());
    test.process_env.set("CC_SHIM_FAIL_IF_ARG", "-Wprobed");
    assert!(
        !later.is_flag_supported("-Wprobed").unwrap(),
        "the answer was reused for a clone that inherited another environment"
    );
}

/// A `Build` reads the process environment on first use, not when it is made.
#[test]
fn env_snapshot_is_taken_on_first_read() {
    let mut test = Test::gnu();
    let mut build = test.gcc_with_process_env();
    test.process_env.set("CFLAGS", "-Dset_after_new");
    build.file("foo.c").compile("foo");
    test.cmd(0).must_have("-Dset_after_new");
}

/// Changes after the first read reach neither cc's own lookups nor the child
/// processes, so both agree with the flag support cache key.
#[test]
fn env_snapshot_ignores_later_changes() {
    let mut test = Test::gnu();
    test.process_env.remove("CC_SHIM_FAIL_IF_ARG");
    let mut build = test.gcc_with_process_env();
    build.file("foo.c").flag_if_supported("-Wprobed");
    build.try_get_compiler().unwrap();
    // Read by cc.
    test.process_env.set("CFLAGS", "-Dset_after_first_read");
    // Read by the compiler: the shim fails on this argument.
    test.process_env.set("CC_SHIM_FAIL_IF_ARG", "-Wprobed");
    build.try_compile("foo").unwrap();
    test.cmd(0)
        .must_have("-Wprobed")
        .must_not_have("-Dset_after_first_read");
}

/// A child process gets the snapshot's value of a variable changed later.
#[test]
fn env_snapshot_restores_changed_variables() {
    let mut test = Test::gnu();
    test.process_env.set("CC_SHIM_FAIL_IF_ARG", "-Dnot_passed");
    let mut build = test.gcc_with_process_env();
    build.file("foo.c");
    build.try_get_compiler().unwrap();
    test.process_env.set("CC_SHIM_FAIL_IF_ARG", "foo.c");
    build.try_compile("foo").unwrap();
}

/// `Build::env` wins over the snapshot, also when set after the first read.
#[test]
fn env_snapshot_is_overridden_by_build_env() {
    let mut test = Test::gnu();
    test.process_env.set("CC_SHIM_FAIL_IF_ARG", "foo.c");
    let mut build = test.gcc_with_process_env();
    build.file("foo.c");
    build.try_get_compiler().unwrap();
    build.env("CC_SHIM_FAIL_IF_ARG", "-Dnot_passed");
    build.try_compile("foo").unwrap();
}

/// A clone made before the first read takes its own snapshot, one made after
/// keeps the snapshot of the original.
#[test]
fn env_snapshot_of_clones() {
    let mut test = Test::gnu();
    let mut build = test.gcc_with_process_env();
    build.file("foo.c");
    let before = build.clone();
    build.try_get_compiler().unwrap();
    test.process_env.set("CFLAGS", "-Dset_after_first_read");
    let after = build.clone();

    after.compile_intermediates();
    test.cmd(0).must_not_have("-Dset_after_first_read");
    before.compile_intermediates();
    test.cmd(1).must_have("-Dset_after_first_read");
}

/// The `PATH` that MSVC's tool environment puts its folders in front of wins
/// over the snapshot's.
#[cfg(windows)]
#[test]
fn env_snapshot_keeps_msvc_tool_env() {
    use std::ffi::OsStr;

    let mut test = Test::new();
    test.clear_process_env();
    let mut build = cc::Build::new();
    build
        .target("x86_64-pc-windows-msvc")
        .host("x86_64-pc-windows-msvc")
        .opt_level(0)
        .debug(false)
        .out_dir(test.td.path());
    let path_of = |envs: Vec<(&OsStr, Option<&OsStr>)>| {
        envs.into_iter()
            .filter(|(key, _)| key.eq_ignore_ascii_case("PATH"))
            .map(|(_, value)| value.map(OsStr::to_owned))
            .collect::<Vec<_>>()
    };
    let tool = build.get_compiler();
    let tool_path = path_of(tool.get_envs().map(|(k, v)| (k, Some(v))).collect());
    if tool_path.is_empty() {
        // No Visual Studio found.
        return;
    }
    test.process_env.set("PATH", test.td.path());
    let cmd = build.get_compiler().to_command();
    assert_eq!(path_of(cmd.get_envs().collect()), tool_path);
}

/// The archiver also runs in the snapshot.
#[test]
fn env_snapshot_reaches_archiver() {
    let mut test = Test::gnu();
    let mut build = test.gcc_with_process_env();
    build.file("foo.c").ar_flag("--marker");
    build.try_get_compiler().unwrap();
    test.process_env.set("CC_SHIM_FAIL_IF_ARG", "--marker");
    build.try_compile("foo").unwrap();
}

/// The flag support probe reads the snapshot of the `Build` it probes for, and
/// runs in it.
#[test]
fn env_snapshot_reaches_flag_support_probe() {
    let mut test = Test::gnu();
    test.process_env.remove("CC_SHIM_FAIL_IF_ARG");
    test.collect_flag_supported_probes();
    let build = test.gcc_with_process_env();
    build.try_get_compiler().unwrap();
    test.process_env.set("CFLAGS", "-Dset_after_first_read");
    test.process_env.set("CC_SHIM_FAIL_IF_ARG", "-Wprobed");
    assert!(build.is_flag_supported("-Wprobed").unwrap());
    test.get_flag_supported_probes(0)
        .must_have("-Wprobed")
        .must_not_have("-Dset_after_first_read");
}

#[test]
fn riscv_espidf_gnu_toolchain() {
    let mut test = Test::gnu();
    test.env.remove("CROSS_COMPILE");
    test.env.remove("RUSTC_LINKER");
    test.shim("riscv32-esp-elf-gcc");
    test.env.set("PATH", test.td.path());

    for (target, abi) in [
        ("riscv32imc-esp-espidf", "-mabi=ilp32"),
        ("riscv32imac-esp-espidf", "-mabi=ilp32"),
        ("riscv32imafc-esp-espidf", "-mabi=ilp32f"),
    ] {
        let mut build = test.gcc();
        build.target(target).host("x86_64-unknown-linux-gnu");
        let compiler = build.try_get_compiler().unwrap();
        assert_eq!(
            compiler.path(),
            std::path::Path::new("riscv32-esp-elf-gcc"),
            "{target}"
        );
        assert!(compiler.args().iter().any(|a| a == abi), "{target}");
    }
}

#[test]
fn riscv_bare_metal_gnu_prefixes() {
    let mut test = Test::gnu();
    test.env.remove("CROSS_COMPILE");
    test.env.remove("RUSTC_LINKER");
    let gcc32 = "riscv32-unknown-elf-gcc";
    let gcc64 = "riscv64-unknown-elf-gcc";
    test.shim(gcc32).shim(gcc64);
    test.env.set("PATH", test.td.path());

    for (target, compiler, abi) in [
        ("riscv32e-unknown-none-elf", gcc32, "-mabi=ilp32e"),
        ("riscv32em-unknown-none-elf", gcc32, "-mabi=ilp32e"),
        ("riscv32emc-unknown-none-elf", gcc32, "-mabi=ilp32e"),
        ("riscv32ima-unknown-none-elf", gcc32, "-mabi=ilp32"),
        ("riscv64im-unknown-none-elf", gcc64, "-mabi=lp64"),
    ] {
        let mut build = test.gcc();
        build.target(target).host("x86_64-unknown-linux-gnu");
        let tool = build.try_get_compiler().unwrap();
        assert_eq!(tool.path(), std::path::Path::new(compiler), "{target}");
        assert!(tool.args().iter().any(|a| a == abi), "{target}");
    }
}

#[test]
fn riscv64_bsd_float_abi() {
    let test = Test::gnu();
    for target in [
        "riscv64gc-unknown-freebsd",
        "riscv64gc-unknown-netbsd",
        "riscv64gc-unknown-openbsd",
    ] {
        let tool = test.gcc().target(target).try_get_compiler().unwrap();
        assert!(tool.args().iter().any(|a| a == "-mabi=lp64d"), "{target}");
    }
}

#[test]
fn riscv_bare_metal_float_abi() {
    let test = Test::gnu();
    for (target, abi) in [
        ("riscv32imac-unknown-none-elf", "-mabi=ilp32"),
        ("riscv32imac-unknown-nuttx-elf", "-mabi=ilp32"),
        ("riscv32imafc-unknown-none-elf", "-mabi=ilp32f"),
        ("riscv32imafc-unknown-nuttx-elf", "-mabi=ilp32f"),
        ("riscv32imfc-unknown-none-elf", "-mabi=ilp32f"),
        ("riscv64imac-unknown-none-elf", "-mabi=lp64"),
        ("riscv64imac-unknown-nuttx-elf", "-mabi=lp64"),
        ("riscv64gc-unknown-hermit", "-mabi=lp64d"),
        ("riscv64gc-unknown-none-elf", "-mabi=lp64d"),
        ("riscv64gc-unknown-nuttx-elf", "-mabi=lp64d"),
    ] {
        let tool = test.gcc().target(target).try_get_compiler().unwrap();
        assert!(tool.args().iter().any(|a| a == abi), "{target}");
    }
}

#[test]
fn gnu_riscv_march_and_mabi() {
    let test = Test::gnu();
    for (target, march, mabi) in [
        ("riscv32gc-unknown-linux-gnu", "rv32gc", "ilp32d"),
        ("riscv32gc-unknown-linux-musl", "rv32gc", "ilp32d"),
        ("riscv64gc-unknown-linux-gnu", "rv64gc", "lp64d"),
        ("riscv64gc-unknown-linux-musl", "rv64gc", "lp64d"),
        ("riscv64gc-unknown-freebsd", "rv64gc", "lp64d"),
        ("riscv64gc-unknown-netbsd", "rv64gc", "lp64d"),
        ("riscv64gc-unknown-openbsd", "rv64gc", "lp64d"),
        ("riscv64gc-unknown-redox", "rv64gc", "lp64d"),
        ("riscv64gc-unknown-managarm-mlibc", "rv64gc", "lp64d"),
        // The name decides, not the OS.
        ("riscv64imac-unknown-linux-musl", "rv64imac", "lp64"),
        ("riscv32imac-unknown-linux-musl", "rv32imac", "ilp32"),
        // These names don't list their extensions.
        ("riscv64a23-unknown-linux-gnu", "rv64gc", "lp64d"),
        ("riscv64-oe-linux-gnu", "rv64gc", "lp64d"),
        ("riscv64-unknown-freebsd", "rv64gc", "lp64d"),
        ("riscv64-wrs-vxworks", "rv64gc", "lp64d"),
        ("riscv32-wrs-vxworks", "rv32gc", "ilp32d"),
    ] {
        let tool = test.gcc().target(target).try_get_compiler().unwrap();
        let flags: Vec<_> = tool
            .args()
            .iter()
            .filter_map(|arg| arg.to_str())
            .filter(|arg| arg.starts_with("-march=") || arg.starts_with("-mabi="))
            .collect();
        assert_eq!(
            flags,
            [format!("-march={march}"), format!("-mabi={mabi}")],
            "{target}"
        );
    }
}

/// The name of a custom target may say nothing about its extensions, so leave
/// them to the compiler and the user.
#[test]
fn gnu_riscv_custom_bare_metal_target() {
    let test = Test::gnu();
    for (target, arch, expected) in [
        ("riscv-kernel", "riscv32", &["-march=rv32imac"][..]),
        (
            "riscv32-kernel",
            "riscv32",
            &["-mabi=ilp32", "-march=rv32imac"],
        ),
        (
            "riscv64-kernel",
            "riscv64",
            &["-mabi=lp64", "-march=rv64imac"],
        ),
    ] {
        let march = *expected.last().unwrap();
        let tool = cargo_build(&test)
            .set_envs_snapshot([
                ("TARGET", target),
                ("HOST", "x86_64-unknown-linux-gnu"),
                ("OPT_LEVEL", "2"),
                ("DEBUG", "false"),
                ("CFLAGS", march),
                ("CARGO_CFG_TARGET_ARCH", arch),
                ("CARGO_CFG_TARGET_VENDOR", "unknown"),
                ("CARGO_CFG_TARGET_OS", "none"),
                ("CARGO_CFG_TARGET_ENV", ""),
            ])
            .try_get_compiler()
            .unwrap();
        let flags: Vec<_> = tool
            .args()
            .iter()
            .filter_map(|arg| arg.to_str())
            .filter(|arg| arg.starts_with("-march=") || arg.starts_with("-mabi="))
            .collect();
        assert_eq!(flags, expected, "{target}");
    }
}

/// rustc uses the medium code model for these, as their code is often linked
/// at 0x80000000.
#[test]
fn riscv64_bare_metal_code_model() {
    for (new_test, compiler) in [(Test::gnu as fn() -> Test, "gcc"), (Test::clang, "clang")] {
        let test = new_test();
        for (target, medany) in [
            ("riscv64gc-unknown-none-elf", true),
            ("riscv64im-unknown-none-elf", true),
            ("riscv64imac-unknown-nuttx-elf", true),
            ("riscv32imac-unknown-none-elf", false),
            ("riscv64gc-unknown-linux-gnu", false),
        ] {
            let tool = test
                .gcc()
                .target(target)
                .host("x86_64-unknown-linux-gnu")
                .compiler(test.td.path().join(compiler))
                // Comes later, so it takes precedence.
                .flag("-mcmodel=custom")
                .try_get_compiler()
                .unwrap();
            let models: Vec<_> = tool
                .args()
                .iter()
                .filter_map(|arg| arg.to_str()?.strip_prefix("-mcmodel="))
                .collect();
            let expected: &[_] = if medany {
                &["medany", "custom"]
            } else {
                &["custom"]
            };
            assert_eq!(models, expected, "{target} with {compiler}");
        }
    }
}

#[test]
fn nuttx_arm_gnu_toolchain() {
    let mut test = Test::gnu();
    test.env.remove("CROSS_COMPILE");
    test.env.remove("RUSTC_LINKER");
    test.shim("arm-none-eabi-gcc");
    test.env.set("PATH", test.td.path());

    for target in [
        "armv7a-nuttx-eabi",
        "armv7a-nuttx-eabihf",
        "thumbv6m-nuttx-eabi",
        "thumbv7a-nuttx-eabi",
        "thumbv7a-nuttx-eabihf",
        "thumbv7em-nuttx-eabi",
        "thumbv7em-nuttx-eabihf",
        "thumbv7m-nuttx-eabi",
        "thumbv8m.base-nuttx-eabi",
        "thumbv8m.main-nuttx-eabi",
        "thumbv8m.main-nuttx-eabihf",
    ] {
        let mut build = test.gcc();
        build.target(target).host("x86_64-unknown-linux-gnu");
        let compiler = build.try_get_compiler().unwrap();
        assert_eq!(
            compiler.path(),
            std::path::Path::new("arm-none-eabi-gcc"),
            "{target}"
        );
        assert_eq!(
            compiler.args().iter().any(|a| a == "-mfloat-abi=hard"),
            target.ends_with("eabihf"),
            "{target}"
        );
    }
}

/// A linker path supplied by Cargo can include the executable extension.
/// Keep its directory and prefix for both the compiler and the archiver.
#[cfg(windows)]
#[test]
fn rustc_linker_with_exe_suffix() {
    let mut test = Test::gnu();
    test.env.remove("CROSS_COMPILE");
    test.env.set("TARGET", "aarch64-unknown-linux-gnu");
    test.shim("custom-gcc").shim("custom-ar");
    let bin = test.td.path();
    for linker in ["custom-gcc.exe", "custom-GCC.EXE", "custom-gcc"] {
        test.env.set("RUSTC_LINKER", bin.join(linker));
        let mut build = test.gcc();
        build
            .target("aarch64-unknown-linux-gnu")
            .host("x86_64-pc-windows-gnu");
        let compiler = build.try_get_compiler().unwrap();
        assert_eq!(compiler.path(), bin.join("custom-gcc"), "{linker}");
        let archiver = build.try_get_archiver().unwrap();
        assert_eq!(archiver.get_program(), bin.join("custom-ar"), "{linker}");
    }
}

/// An empty `CROSS_COMPILE` is no prefix: the `RUSTC_LINKER` fallback still
/// applies, and the compiler isn't `-gcc`.
#[test]
fn empty_cross_compile_falls_back_to_rustc_linker() {
    let mut test = Test::gnu();
    test.env.set("CROSS_COMPILE", "");
    test.env.set("TARGET", "aarch64-unknown-linux-gnu");
    test.env.set("RUSTC_LINKER", "aarch64-linux-gnu-gcc");
    let mut build = test.gcc();
    build
        .target("aarch64-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu");
    let compiler = build.try_get_compiler().unwrap();
    assert_eq!(
        compiler.path(),
        std::path::Path::new("aarch64-linux-gnu-gcc")
    );

    test.env.remove("RUSTC_LINKER");
    let mut build = test.gcc();
    build
        .target("aarch64-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu");
    let compiler = build.try_get_compiler().unwrap();
    assert_ne!(compiler.path(), std::path::Path::new("-gcc"));
}

/// `RUSTC_LINKER` is the linker for Cargo's `TARGET`, so its prefix isn't used
/// for another target set with `Build::target`. `CROSS_COMPILE` still is.
#[test]
fn rustc_linker_prefix_is_for_cargo_target() {
    let mut test = Test::gnu();
    // The prefix is only used for the archiver if it runs.
    test.shim("custom-ar");
    test.env.set("PATH", test.td.path());
    test.env.set("TARGET", "aarch64-unknown-linux-gnu");
    test.env.set("RUSTC_LINKER", "custom-gcc");
    let tools = |test: &Test, target: &str| {
        let mut build = test.gcc();
        build.target(target).host("x86_64-unknown-linux-gnu");
        let compiler = build.get_compiler().path().to_owned();
        let archiver = std::path::PathBuf::from(build.get_archiver().get_program());
        (compiler, archiver)
    };
    let custom = ("custom-gcc".into(), "custom-ar".into());

    assert_eq!(tools(&test, "aarch64-unknown-linux-gnu"), custom);
    let (compiler, archiver) = tools(&test, "thumbv7em-none-eabihf");
    assert_eq!(compiler, std::path::Path::new("arm-none-eabi-gcc"));
    assert_ne!(archiver, custom.1);

    test.env.set("CROSS_COMPILE", "custom-");
    assert_eq!(tools(&test, "thumbv7em-none-eabihf"), custom);
}

/// For a cross target, cc runs `<prefix>-ar --version` to pick the archiver,
/// in the snapshot too.
#[test]
fn env_snapshot_reaches_cross_archiver_probe() {
    let mut test = Test::gnu();
    test.shim("aarch64-linux-gnu-ar");
    for var in [
        "CROSS_COMPILE",
        "RUSTC_LINKER",
        "AR_aarch64-unknown-linux-gnu",
        "AR_aarch64_unknown_linux_gnu",
        "TARGET_AR",
        "CC_SHIM_FAIL_IF_ARG",
    ] {
        test.process_env.remove(var);
    }
    let mut build = test.gcc_with_process_env();
    build
        .target("aarch64-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu");
    build.try_get_compiler().unwrap();
    test.process_env.set("CC_SHIM_FAIL_IF_ARG", "--version");
    let archiver = build.try_get_archiver().unwrap();
    assert_eq!(archiver.get_program(), "aarch64-linux-gnu-ar");
}

/// For Android, cc runs `llvm-ar --version` to pick the archiver, in the
/// snapshot too.
#[test]
fn env_snapshot_reaches_android_archiver_probe() {
    let mut test = Test::gnu();
    test.shim("llvm-ar");
    for var in [
        "AR_aarch64-linux-android",
        "AR_aarch64_linux_android",
        "TARGET_AR",
        "CC_SHIM_FAIL_IF_ARG",
    ] {
        test.process_env.remove(var);
    }
    let mut build = test.gcc_with_process_env();
    build
        .target("aarch64-linux-android")
        .host("x86_64-unknown-linux-gnu")
        .compiler(test.td.path().join("cc"));
    build.try_get_compiler().unwrap();
    test.process_env.set("CC_SHIM_FAIL_IF_ARG", "--version");
    let archiver = build.try_get_archiver().unwrap();
    assert_eq!(archiver.get_program(), "llvm-ar");
}

/// For Android, cc looks for the compiler by running each candidate name, in
/// the snapshot too.
#[test]
fn env_snapshot_reaches_android_compiler_probe() {
    let mut test = Test::gnu();
    test.shim("aarch64-linux-android-gcc");
    for var in [
        "CC_aarch64-linux-android",
        "CC_aarch64_linux_android",
        "TARGET_CC",
    ] {
        test.process_env.remove(var);
    }
    // The probe doesn't get `Build::env`, so the shim has to be on the
    // inherited `PATH`.
    test.process_env.set("PATH", test.td.path());
    let mut build = test.gcc_with_process_env();
    build
        .target("aarch64-linux-android")
        .host("x86_64-unknown-linux-gnu");
    build.try_get_compiler().unwrap();
    test.process_env.set("PATH", test.td.path().join("empty"));
    let compiler = build.try_get_compiler().unwrap();
    // Not found, cc would fall back to `aarch64-linux-android-clang`. On
    // Windows it also turns either name into `gcc.exe` or `clang.exe`.
    let name = compiler.path().file_stem().unwrap().to_str().unwrap();
    assert!(name.ends_with("gcc"), "{name}");
}

#[test]
fn cross_compile_archiver_and_ranlib_probe_uses_build_env() {
    let mut test = Test::gnu();
    for var in [
        "TARGET",
        "CROSS_COMPILE",
        "RUSTC_LINKER",
        "AR_aarch64-unknown-linux-gnu",
        "AR_aarch64_unknown_linux_gnu",
        "TARGET_AR",
        "RANLIB",
        "RANLIB_aarch64-unknown-linux-gnu",
        "RANLIB_aarch64_unknown_linux_gnu",
        "TARGET_RANLIB",
    ] {
        test.env.remove(var);
    }
    let empty_path = test.td.path().join("empty");
    std::fs::create_dir(&empty_path).unwrap();
    test.env.set("PATH", &empty_path);
    test.shim("aarch64-linux-gnu-ar")
        .shim("aarch64-linux-gnu-ranlib");
    test.collect_ar_detection_probes();

    let mut build = test.gcc();
    build
        .target("aarch64-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu")
        .env("PATH", test.td.path());

    let archiver = build.get_archiver();
    assert_eq!(archiver.get_program(), "aarch64-linux-gnu-ar");
    let ranlib = build.get_ranlib();
    assert_eq!(ranlib.get_program(), "aarch64-linux-gnu-ranlib");

    test.get_ar_detection_probes(0)
        .must_run("aarch64-linux-gnu-ar")
        .must_have("--version");
    test.get_ar_detection_probes(1)
        .must_run("aarch64-linux-gnu-ranlib")
        .must_have("--version");
}

#[test]
fn cross_compile_gcc_ar_fallback_probe_uses_build_env() {
    let mut test = Test::gnu();
    for var in [
        "TARGET",
        "CROSS_COMPILE",
        "RUSTC_LINKER",
        "AR_aarch64-unknown-linux-gnu",
        "AR_aarch64_unknown_linux_gnu",
        "TARGET_AR",
    ] {
        test.env.remove(var);
    }
    let empty_path = test.td.path().join("empty");
    std::fs::create_dir(&empty_path).unwrap();
    test.env.set("PATH", &empty_path);
    test.shim("aarch64-linux-gnu-gcc")
        .shim("aarch64-linux-gnu-gcc-ar");
    test.collect_ar_detection_probes();

    test.gcc()
        .target("aarch64-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu")
        .env("PATH", test.td.path())
        .file("foo.c")
        .compile("foo");

    test.get_ar_detection_probes(0)
        .must_run("aarch64-linux-gnu-gcc-ar")
        .must_have("--version");
    test.cmd(0).must_run("aarch64-linux-gnu-gcc");
    test.cmd(1).must_run("aarch64-linux-gnu-gcc-ar");
}

#[test]
fn find_working_gnu_prefix_uses_build_env_path() {
    let mut test = Test::gnu();
    for var in [
        "TARGET",
        "CROSS_COMPILE",
        "RUSTC_LINKER",
        "CC_riscv64imac-unknown-none-elf",
        "CC_riscv64imac_unknown_none_elf",
        "TARGET_CC",
        "AR_riscv64imac-unknown-none-elf",
        "AR_riscv64imac_unknown_none_elf",
        "TARGET_AR",
    ] {
        test.env.remove(var);
    }
    let empty_path = test.td.path().join("empty");
    std::fs::create_dir(&empty_path).unwrap();
    test.env.set("PATH", &empty_path);
    test.shim("riscv-none-embed-gcc")
        .shim("riscv-none-embed-ar");
    test.collect_ar_detection_probes();

    let mut build = test.gcc();
    build
        .target("riscv64imac-unknown-none-elf")
        .host("x86_64-unknown-linux-gnu")
        .env("PATH", test.td.path());

    let compiler = build.get_compiler();
    assert_eq!(
        compiler.path(),
        std::path::Path::new("riscv-none-embed-gcc")
    );
    let archiver = build.get_archiver();
    assert_eq!(archiver.get_program(), "riscv-none-embed-ar");
    test.get_ar_detection_probes(0)
        .must_run("riscv-none-embed-ar")
        .must_have("--version");
}

#[test]
fn which_uses_build_env_path_for_preferred_clang() {
    let mut test = Test::clang();
    for var in [
        "CC",
        "TARGET_CC",
        "HOST_CC",
        "CC_x86_64-unknown-linux-gnu",
        "CC_x86_64_unknown_linux_gnu",
        "CROSS_COMPILE",
        "RUSTC_LINKER",
        "RUSTFLAGS",
    ] {
        test.env.remove(var);
    }
    let empty_path = test.td.path().join("empty");
    std::fs::create_dir(&empty_path).unwrap();
    test.env.set("PATH", &empty_path);
    test.env.set("TARGET", "x86_64-unknown-linux-gnu");
    test.env.set("HOST", "x86_64-unknown-linux-gnu");
    test.env
        .set("CARGO_ENCODED_RUSTFLAGS", "-Clinker-plugin-lto");

    // A directory with the compiler's name must not hide a later executable.
    let first = test.td.path().join("first");
    std::fs::create_dir_all(first.join("clang")).unwrap();
    #[cfg(windows)]
    std::fs::create_dir(first.join("clang.exe")).unwrap();
    let path = std::env::join_paths([first.as_path(), test.td.path()]).unwrap();

    let mut build = test.gcc();
    build
        .target("x86_64-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu")
        .env("PATH", path);

    let expected = test
        .td
        .path()
        .join(format!("clang{}", std::env::consts::EXE_SUFFIX));
    assert_eq!(build.get_compiler().path(), expected.as_path());
}

#[test]
fn which_uses_build_env_path_for_clang_cl_llvm_lib() {
    let mut test = Test::gnu();
    for var in [
        "AR",
        "TARGET_AR",
        "HOST_AR",
        "AR_x86_64-pc-windows-msvc",
        "AR_x86_64_pc_windows_msvc",
        "CC",
        "TARGET_CC",
        "CC_x86_64-pc-windows-msvc",
        "CC_x86_64_pc_windows_msvc",
    ] {
        test.env.remove(var);
    }
    let empty_path = test.td.path().join("empty");
    std::fs::create_dir(&empty_path).unwrap();
    test.env.set("PATH", &empty_path);
    test.shim("clang-cl").shim("llvm-lib");

    let mut build = test.gcc();
    build
        .target("x86_64-pc-windows-msvc")
        .host("x86_64-unknown-linux-gnu")
        .compiler("clang-cl")
        .env("PATH", test.td.path());

    let expected = test
        .td
        .path()
        .join(format!("llvm-lib{}", std::env::consts::EXE_SUFFIX));
    assert_eq!(build.get_archiver().get_program(), expected.as_os_str());
}

/// Compiler family detection runs the compiler in the snapshot too.
#[test]
fn env_snapshot_reaches_family_detection() {
    let mut test = Test::gnu();
    // The probe resolves `cc` through the inherited `PATH`, so this `Build`
    // doesn't set one with `Build::env`.
    test.process_env.set("PATH", test.td.path());
    let probe_record = test.td.path().join("family-detection");
    let mut build = cc::Build::new();
    build
        .target("x86_64-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu")
        .opt_level(2)
        .out_dir(test.td.path())
        .compiler("cc")
        .env("CC_SHIM_OUT_FILES_FOR_FAMILY_DETECTION", &probe_record);
    // Takes the snapshot while `PATH` has the shim, whether `CFLAGS` is set or
    // not.
    let _ = build.try_flags_from_environment("CFLAGS");
    test.process_env.set("PATH", test.td.path().join("empty"));
    build.try_get_compiler().unwrap();
    assert!(probe_record.exists());
}

/// Error messages show the command, not the environment cc sets on it.
#[test]
fn env_snapshot_stays_out_of_error_messages() {
    let mut test = Test::gnu();
    test.env.set("CC_TEST_SECRET", "env_snapshot_secret_value");
    test.env.set("CC_SHIM_FAIL_IF_ARG", "foo.c");
    let error = test
        .gcc()
        .file("foo.c")
        // Forwarded stderr is written to stdout directly, past the test
        // harness's capture.
        .cargo_warnings(false)
        .try_compile("foo")
        .unwrap_err();
    let message = error.to_string();
    assert!(
        message.contains("command did not execute successfully"),
        "{message}"
    );
    assert!(!message.contains("env_snapshot_secret_value"), "{message}");
}

/// The host decides whether the probe reads `HOST_CFLAGS` or `TARGET_CFLAGS`.
#[test]
fn flag_support_cache_is_per_host() {
    let mut test = Test::gnu();
    for var in [
        "CC_SHIM_FAIL_IF_ARG",
        "CFLAGS_x86_64-unknown-linux-gnu",
        "CFLAGS_x86_64_unknown_linux_gnu",
        "HOST_CFLAGS",
    ] {
        test.env.remove(var);
    }
    test.env.set("TARGET_CFLAGS", "-m32");
    let mut build = test.gcc();
    build
        .compiler(test.td.path().join("cc"))
        .target("x86_64-unknown-linux-gnu")
        .host("x86_64-unknown-linux-gnu");
    build.env("CC_SHIM_FAIL_IF_ARG", "-m32");
    assert!(build.is_flag_supported("-Wprobed").unwrap());
    let mut cross = build.clone();
    cross.host("aarch64-unknown-linux-gnu");
    assert!(
        !cross.is_flag_supported("-Wprobed").unwrap(),
        "the clone reused the answer probed for another host"
    );
}

/// cc looks up its own variables in the snapshot it is given, and the tools it
/// runs don't get the process environment either.
#[test]
fn set_envs_snapshot_replaces_process_env() {
    let mut test = Test::gnu();
    let mut build = test.gcc_with_process_env();
    test.process_env.set("CFLAGS", "-Dfrom_process_env");
    // The shim fails if it gets this.
    test.process_env.set("CC_SHIM_FAIL_IF_ARG", "foo.c");
    build
        .set_envs_snapshot([("CFLAGS", "-Dfrom_snapshot")])
        .file("foo.c")
        .try_compile("foo")
        .unwrap();
    test.cmd(0)
        .must_have("-Dfrom_snapshot")
        .must_not_have("-Dfrom_process_env");
}

/// The tools cc runs, here the compiler and then the archiver, get the
/// snapshot, with `Build::env` on top.
#[test]
fn set_envs_snapshot_reaches_tools_under_build_env() {
    let mut test = Test::gnu();
    for fail_on in ["foo.c", "--marker"] {
        let mut build = test.gcc_with_process_env();
        build
            .set_envs_snapshot([("CC_SHIM_FAIL_IF_ARG", fail_on)])
            .file("foo.c")
            .ar_flag("--marker")
            // Forwarded stderr is written to stdout directly, past the test
            // harness's capture.
            .cargo_warnings(false);
        let error = build.try_compile("foo").unwrap_err().to_string();
        assert!(
            error.contains("command did not execute successfully") && error.contains(fail_on),
            "{error}"
        );
        build.env("CC_SHIM_FAIL_IF_ARG", "-Dnot_passed");
        build.try_compile("foo").unwrap();
    }
}

/// A second call replaces the snapshot rather than adding to it.
#[test]
fn set_envs_snapshot_replaces_earlier_call() {
    let mut test = Test::gnu();
    test.gcc_with_process_env()
        .set_envs_snapshot([("CFLAGS", "-Dfirst")])
        .set_envs_snapshot([("HOST_CFLAGS", "-Dsecond")])
        .file("foo.c")
        .try_compile("foo")
        .unwrap();
    test.cmd(0).must_have("-Dsecond").must_not_have("-Dfirst");
}

/// A call after the `Build` has copied the process environment replaces that
/// copy.
#[test]
fn set_envs_snapshot_after_first_read() {
    let mut test = Test::gnu();
    let mut build = test.gcc_with_process_env();
    test.process_env.set("CFLAGS", "-Dfrom_process_env");
    build.file("foo.c");
    build.try_get_compiler().unwrap();
    build.set_envs_snapshot([("CFLAGS", "-Dfrom_snapshot")]);
    build.try_compile("foo").unwrap();
    test.cmd(0)
        .must_have("-Dfrom_snapshot")
        .must_not_have("-Dfrom_process_env");
}

/// The flag support cache is keyed on the snapshot, so a clone given another
/// one probes again, and the original keeps its own answer.
#[test]
fn set_envs_snapshot_is_part_of_flag_support_cache_key() {
    let test = Test::gnu();
    let mut build = test.gcc();
    build.compiler(test.td.path().join("cc"));
    assert!(build.is_flag_supported("-Wprobed").unwrap());

    let mut rejecting = build.clone();
    rejecting.set_envs_snapshot([("CC_SHIM_FAIL_IF_ARG", "-Wprobed")]);
    assert!(
        !rejecting.is_flag_supported("-Wprobed").unwrap(),
        "the answer probed with another snapshot was reused"
    );
    assert!(
        build.is_flag_supported("-Wprobed").unwrap(),
        "the clone's snapshot reached the original"
    );
}

/// A variable given twice takes its last value, for cc as for the tools it
/// runs.
#[test]
fn set_envs_snapshot_last_value_wins() {
    let mut test = Test::gnu();
    test.gcc_with_process_env()
        .set_envs_snapshot([
            ("CFLAGS", "-Dfirst"),
            ("CC_SHIM_FAIL_IF_ARG", "foo.c"),
            ("CFLAGS", "-Dlast"),
            ("CC_SHIM_FAIL_IF_ARG", "-Dnot_passed"),
        ])
        .file("foo.c")
        .try_compile("foo")
        .unwrap();
    test.cmd(0).must_have("-Dlast").must_not_have("-Dfirst");
}

/// The variables Cargo sets are read from the snapshot too.
#[test]
fn set_envs_snapshot_supplies_cargo_variables() {
    let mut test = Test::gnu();
    test.process_env
        .set("OUT_DIR", test.td.path().join("from_process_env"));
    let from_snapshot = test.td.path().join("from_snapshot");
    let objects = test
        .gcc_without_out_dir()
        .set_envs_snapshot([("OUT_DIR", &from_snapshot)])
        .file("foo.c")
        .try_compile_intermediates()
        .unwrap();
    assert_eq!(objects.len(), 1);
    assert!(objects[0].starts_with(&from_snapshot), "{objects:?}");
}

/// A `Build` that isn't told its target, host, opt level and debug setting
/// reads Cargo's variables for them from its snapshot, not from the process
/// environment.
#[test]
fn cargo_variables_come_from_the_snapshot() {
    let mut test = Test::gnu();
    for (key, value) in [
        ("TARGET", "x86_64-unknown-linux-gnu"),
        ("HOST", "x86_64-unknown-linux-gnu"),
        ("OPT_LEVEL", "2"),
        ("DEBUG", "true"),
    ] {
        test.process_env.set(key, value);
    }
    test.process_env.remove("CARGO_CFG_TARGET_FEATURE");
    let mut build = cargo_build(&test);
    build.set_envs_snapshot([
        ("TARGET", "i686-unknown-linux-gnu"),
        ("HOST", "i686-unknown-linux-gnu"),
        ("OPT_LEVEL", "1"),
        ("DEBUG", "false"),
        ("CARGO_CFG_TARGET_FEATURE", "crt-static"),
        // Read only when `HOST` equals `TARGET`. With the process `HOST`, cc
        // would see a cross build and read `TARGET_CFLAGS` instead.
        ("HOST_CFLAGS", "-Dsame_host"),
    ]);
    build.file("foo.c").try_compile_intermediates().unwrap();
    test.cmd(0)
        .must_have("-m32")
        .must_not_have("-m64")
        .must_have("-Dsame_host")
        .must_have("-O1")
        .must_not_have("-O2")
        .must_not_have("-g")
        .must_have("-static");
}

/// A target set with [`cc::Build::target`] that equals the snapshot's
/// `TARGET` takes its details from the snapshot's `CARGO_CFG_TARGET_*`, as
/// when no target is set. Any other target is worked out from its name.
#[test]
fn explicit_cargo_target_uses_cargo_cfg() {
    let test = Test::gnu();
    // `CARGO_CFG_TARGET_ARCH` disagrees with the name on purpose, so the
    // flags show which of the two cc used.
    let vars = [
        ("TARGET", "x86_64-unknown-linux-gnu"),
        ("HOST", "x86_64-unknown-linux-gnu"),
        ("OPT_LEVEL", "0"),
        ("DEBUG", "false"),
        ("CARGO_CFG_TARGET_ARCH", "x86"),
        ("CARGO_CFG_TARGET_VENDOR", "unknown"),
        ("CARGO_CFG_TARGET_OS", "linux"),
        ("CARGO_CFG_TARGET_ENV", "gnu"),
    ];
    for target in ["x86_64-unknown-linux-gnu", "x86_64-unknown-linux-musl"] {
        cargo_build(&test)
            .set_envs_snapshot(vars)
            .target(target)
            .file("foo.c")
            .try_compile_intermediates()
            .unwrap();
    }
    test.cmd(0).must_have("-m32").must_not_have("-m64");
    test.cmd(1).must_have("-m64").must_not_have("-m32");
}

/// Cargo's variables are read once, with the rest of the environment, so a
/// change to the process environment after the first use doesn't reach the
/// `Build`, while one made before it does.
#[test]
fn cargo_variables_are_read_once() {
    let mut test = Test::gnu();
    test.clear_process_env();
    for (key, value) in [
        ("TARGET", "x86_64-unknown-linux-gnu"),
        ("HOST", "x86_64-unknown-linux-gnu"),
        ("OPT_LEVEL", "0"),
        ("DEBUG", "false"),
    ] {
        test.process_env.set(key, value);
    }
    test.process_env.remove("CARGO_CFG_TARGET_FEATURE");
    let mut build = cargo_build(&test);
    build.file("foo.c");
    test.process_env
        .set("CARGO_CFG_TARGET_FEATURE", "crt-static");
    build.try_compile_intermediates().unwrap();
    test.process_env.remove("CARGO_CFG_TARGET_FEATURE");
    build.try_compile_intermediates().unwrap();
    test.cmd(0).must_have("-static");
    test.cmd(1).must_have("-static");
}

/// A `set_envs_snapshot` after the `Build` was used with the target from the
/// process environment switches it to the target in `vars`, both where cc
/// reads `TARGET` itself (`CFLAGS_<target>`) and where it uses the target
/// worked out from it (`-m32`).
#[test]
fn set_envs_snapshot_replaces_cargo_target() {
    const TARGET_FLAGS: [(&str, &str); 2] = [
        ("CFLAGS_x86_64_unknown_linux_gnu", "-Dfor_x86_64"),
        ("CFLAGS_i686_unknown_linux_gnu", "-Dfor_i686"),
    ];
    let mut test = Test::gnu();
    test.clear_process_env();
    for (key, value) in [
        ("TARGET", "x86_64-unknown-linux-gnu"),
        ("HOST", "x86_64-unknown-linux-gnu"),
        ("OPT_LEVEL", "0"),
        ("DEBUG", "false"),
    ]
    .into_iter()
    .chain(TARGET_FLAGS)
    {
        test.process_env.set(key, value);
    }
    test.process_env.remove("CARGO_CFG_TARGET_FEATURE");
    let mut build = cargo_build(&test);
    build.file("foo.c");
    build.try_compile_intermediates().unwrap();

    build.set_envs_snapshot(
        [
            ("TARGET", "i686-unknown-linux-gnu"),
            ("HOST", "i686-unknown-linux-gnu"),
            ("OPT_LEVEL", "0"),
            ("DEBUG", "false"),
        ]
        .into_iter()
        .chain(TARGET_FLAGS),
    );
    build.try_compile_intermediates().unwrap();

    test.cmd(0)
        .must_have("-m64")
        .must_not_have("-m32")
        .must_have("-Dfor_x86_64")
        .must_not_have("-Dfor_i686");
    test.cmd(1)
        .must_have("-m32")
        .must_not_have("-m64")
        .must_have("-Dfor_i686")
        .must_not_have("-Dfor_x86_64");
}

/// A `set_envs_snapshot` after the `Build` was used switches it to the
/// `CARGO_ENCODED_RUSTFLAGS` in `vars`.
#[test]
fn set_envs_snapshot_replaces_rustflags() {
    let test = Test::gnu();
    let snapshot = |rustflags| {
        [
            ("TARGET", "x86_64-unknown-linux-gnu"),
            ("HOST", "x86_64-unknown-linux-gnu"),
            ("OPT_LEVEL", "0"),
            ("DEBUG", "false"),
            ("CARGO_ENCODED_RUSTFLAGS", rustflags),
        ]
    };
    let mut build = cargo_build(&test);
    build
        .set_envs_snapshot(snapshot("-Ccode-model=small"))
        .file("foo.c");
    build.try_compile_intermediates().unwrap();
    build.set_envs_snapshot(snapshot("-Ccode-model=large"));
    build.try_compile_intermediates().unwrap();

    test.cmd(0)
        .must_have("-mcmodel=small")
        .must_not_have("-mcmodel=large");
    test.cmd(1)
        .must_have("-mcmodel=large")
        .must_not_have("-mcmodel=small");
}

/// `CARGO_ENCODED_RUSTFLAGS` that don't parse fail every compile of the
/// `Build`, not only the first.
#[test]
fn invalid_rustflags_fail_every_compile() {
    let test = Test::gnu();
    let mut build = cargo_build(&test);
    build
        .set_envs_snapshot([
            ("TARGET", "x86_64-unknown-linux-gnu"),
            ("HOST", "x86_64-unknown-linux-gnu"),
            ("OPT_LEVEL", "0"),
            ("DEBUG", "false"),
            ("CARGO_ENCODED_RUSTFLAGS", "-Ccode-model"),
        ])
        .file("foo.c");
    for _ in 0..2 {
        let err = build.try_compile_intermediates().unwrap_err();
        assert_eq!(
            err.to_string(),
            "InvalidFlag: -Ccode-model must have a value"
        );
    }
}

/// [`cc::Build::env`] reaches the tools cc runs, but not the variables Cargo
/// sets that cc reads itself.
#[test]
fn build_env_does_not_set_cargo_variables() {
    let test = Test::gnu();
    cargo_build(&test)
        .set_envs_snapshot([
            ("TARGET", "x86_64-unknown-linux-gnu"),
            ("HOST", "x86_64-unknown-linux-gnu"),
            ("OPT_LEVEL", "0"),
            ("DEBUG", "false"),
        ])
        .env("TARGET", "i686-unknown-linux-gnu")
        .env("OPT_LEVEL", "3")
        .env("CARGO_CFG_TARGET_FEATURE", "crt-static")
        .file("foo.c")
        .try_compile_intermediates()
        .unwrap();
    test.cmd(0)
        .must_have("-m64")
        .must_not_have("-m32")
        .must_have("-O0")
        .must_not_have("-O3")
        .must_not_have("-static");
}

/// Cargo doesn't need to be told about the variables it sets, so cc prints no
/// `rerun-if-env-changed` line for them.
///
/// This test runs the build in a subprocess so we can read the metadata it
/// prints.
#[test]
fn cargo_variables_print_no_rerun_lines() {
    const CARGO_VARS: [(&str, &str); 6] = [
        ("TARGET", "x86_64-unknown-linux-gnu"),
        ("HOST", "x86_64-unknown-linux-gnu"),
        ("OPT_LEVEL", "0"),
        ("DEBUG", "false"),
        ("CARGO_CFG_TARGET_FEATURE", "crt-static"),
        ("CARGO_ENCODED_RUSTFLAGS", "-Cforce-frame-pointers=true"),
    ];
    if env::var_os("__CC_TEST_CARGO_VARIABLES_RERUN").is_some() {
        let test = Test::gnu();
        cargo_build(&test)
            .set_envs_snapshot(CARGO_VARS)
            .file("foo.c")
            .try_compile_intermediates()
            .unwrap();
        test.cmd(0).must_have("-static");
        return;
    }

    let output = GlobalEnv::output(
        Command::new(env::current_exe().unwrap())
            .env("__CC_TEST_CARGO_VARIABLES_RERUN", "1")
            .args([
                "--exact",
                "cargo_variables_print_no_rerun_lines",
                "--nocapture",
            ]),
    );
    assert!(output.status.success(), "subprocess failed: {:?}", output);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let rerun_lines: Vec<&str> = stdout
        .lines()
        .filter_map(|line| line.split("cargo:rerun-if-env-changed=").nth(1))
        .collect();
    // cc's own variables still get one.
    assert!(rerun_lines.contains(&"CFLAGS"), "{stdout}");
    assert!(rerun_lines.contains(&"CPPFLAGS"), "{stdout}");
    for (key, _) in CARGO_VARS {
        assert!(!rerun_lines.contains(&key), "{key}: {stdout}");
    }
}

/// A `Build` for the shim compiler that leaves its target, host, opt level,
/// debug setting and environment to Cargo's variables, as in a build script.
fn cargo_build(test: &Test) -> cc::Build {
    let mut build = cc::Build::new();
    build
        .compiler(test.td.path().join("cc"))
        .out_dir(test.td.path())
        .env("CC_SHIM_OUT_DIR", test.td.path());
    build
}

#[test]
fn gnu_create_archive() {
    let test = Test::gnu();
    let extra = test.td.path().join("extra.o");
    let mut build = test.gcc();
    build.file("foo.c").object(&extra);
    let objects = build.compile_intermediates();
    let library = build.try_create_archive("foo", &objects).unwrap();

    assert_eq!(library, test.td.path().join("libfoo.a"));
    // The objects passed in come first, then those added with `object`.
    test.cmd(1)
        .must_have("cqD")
        .must_have(&library)
        .must_have_in_order(objects[0].to_str().unwrap(), extra.to_str().unwrap());
    test.cmd(2).must_have("sD").must_have(&library);

    // The deprecated `lib<name>.a` form names the same file.
    let library = build.try_create_archive("libfoo.a", &objects).unwrap();
    assert_eq!(library, test.td.path().join("libfoo.a"));
}

#[test]
fn msvc_create_archive() {
    let test = Test::msvc();
    let mut build = test.gcc();
    build.file("foo.c");
    let objects = build.compile_intermediates();
    let library = build.try_create_archive("foo", &objects).unwrap();

    assert_eq!(library, test.td.path().join("libfoo.a"));
    let mut out = std::ffi::OsString::from("-out:");
    out.push(&library);
    test.cmd(1)
        .must_have(out)
        .must_have(objects[0].file_name().unwrap());
    // As with `compile`, the library is also available as `foo.lib`.
    assert!(test.td.path().join("foo.lib").is_file());
}

#[test]
fn msvc_archive_members_are_relative_to_out_dir() {
    let test = Test::msvc();
    let elsewhere = test.td.path().parent().unwrap().join("elsewhere.o");
    // Tests run in the package folder, so `Cargo.toml` exists from the current
    // directory. The shim doesn't read objects.
    test.gcc()
        .file("foo.c")
        .object(&elsewhere)
        .object("Cargo.toml")
        .compile("foo");

    // lib.exe names each member by the path it is given, so the objects in
    // OUT_DIR are passed relative to it and the archive doesn't change with
    // the location of the build. Objects from elsewhere stay absolute.
    let ar = test.cmd(1);
    assert_eq!(
        ar.cwd.canonicalize().unwrap(),
        test.td.path().canonicalize().unwrap()
    );
    let mut out = std::ffi::OsString::from("-out:");
    out.push(test.td.path().join("libfoo.a"));
    ar.must_have(out)
        .must_have("9bb0a3195b9dd27a-foo.o")
        .must_have(&elsewhere)
        .must_have(env::current_dir().unwrap().join("Cargo.toml"));
}

#[test]
fn msvc_archive_passes_unknown_names_as_given() {
    let test = Test::msvc();
    test.gcc()
        .file("foo.c")
        .object("Ole32.lib")
        .object("missing/foo.obj")
        .compile("foo");

    // Names that aren't found from the current directory are passed as given,
    // and lib.exe looks for them in OUT_DIR and then along `LIB`.
    let ar = test.cmd(1);
    assert_eq!(
        ar.cwd.canonicalize().unwrap(),
        test.td.path().canonicalize().unwrap()
    );
    let current_dir = env::current_dir().unwrap();
    ar.must_have("Ole32.lib")
        .must_not_have(current_dir.join("Ole32.lib"))
        .must_have("missing/foo.obj")
        .must_not_have(current_dir.join("missing/foo.obj"));
}

#[test]
fn msvc_archive_with_ar_flags_keeps_the_current_directory() {
    let test = Test::msvc();
    test.gcc()
        .file("foo.c")
        .ar_flag("-def:foo.def")
        .compile("foo");

    // The flags may name files relative to the current directory.
    let ar = test.cmd(1);
    assert_eq!(ar.cwd, env::current_dir().unwrap());
    ar.must_have(test.td.path().join("9bb0a3195b9dd27a-foo.o"));
}

#[test]
fn msvc_archive_with_args_in_ar_keeps_the_current_directory() {
    for (var, ar, args) in [
        ("AR", "lib.exe", false),
        ("AR", "lib.exe -def:foo.def", true),
        ("AR_x86_64-pc-windows-msvc", "lib.exe -def:foo.def", true),
    ] {
        // `Test::msvc` sets the archiver itself, so it would ignore `AR`.
        let mut test = Test::msvc_autodetect();
        test.env.set(var, ar);
        test.gcc()
            .compiler(test.td.path().join("cl"))
            .file("foo.c")
            .compile("foo");

        // Like `ARFLAGS`, the arguments in `AR` may name files relative to the
        // current directory.
        let ar = test.cmd(1);
        let object = test.td.path().join("9bb0a3195b9dd27a-foo.o");
        if args {
            assert_eq!(ar.cwd, env::current_dir().unwrap(), "{var}");
            ar.must_have("-def:foo.def").must_have(object);
        } else {
            assert_eq!(
                ar.cwd.canonicalize().unwrap(),
                test.td.path().canonicalize().unwrap()
            );
            ar.must_have(object.file_name().unwrap());
        }
    }
}

#[test]
fn msvc_archive_arm64ec_members_are_relative_to_out_dir() {
    // `Test::msvc` sets the archiver itself, so cc wouldn't add `/machine:`.
    let mut test = Test::msvc_autodetect();
    // cc looks `lib.exe` up itself here. Where the ARM64 MSVC tools are
    // installed that finds the real one, so describe a developer prompt for
    // this target whose `PATH` has only the shim. A tool found this way runs
    // in the snapshot without `Build::env`, so the shim's variable goes there.
    test.env.set("VCINSTALLDIR", test.td.path());
    test.env.set("VSCMD_ARG_TGT_ARCH", "arm64");
    test.env.set("PATH", test.td.path());
    test.env.set("CC_SHIM_OUT_DIR", test.td.path());
    test.gcc()
        .target("arm64ec-pc-windows-msvc")
        .compiler(test.td.path().join("cl"))
        .file("foo.c")
        .compile("foo");

    // cc adds `/machine:arm64ec` itself; only arguments from the user keep the
    // current directory.
    let ar = test.cmd(1);
    assert_eq!(
        ar.cwd.canonicalize().unwrap(),
        test.td.path().canonicalize().unwrap()
    );
    ar.must_have("/machine:arm64ec")
        .must_have("9bb0a3195b9dd27a-foo.o");
}

#[test]
fn msvc_archive_batches_are_relative_to_out_dir() {
    let test = Test::msvc();
    // Unknown wrappers retain batching rather than assuming @file support.
    test.shim("custom-lib");
    // The archiver takes about 4000 bytes of paths at a time, so these go in
    // two batches: `foo.o` and the first, then the second and `Cargo.toml`,
    // which exists from the current directory.
    let objects: Vec<_> = (0..2)
        .map(|i| test.td.path().join(format!("{i:0>3000}.o")))
        .collect();
    test.gcc()
        .archiver(test.td.path().join("custom-lib"))
        .file("foo.c")
        .object(&objects[0])
        .object(&objects[1])
        .object("Cargo.toml")
        .compile("foo");

    // Every batch runs in OUT_DIR, and a relative object from elsewhere is
    // still passed absolute.
    for i in 1..=2 {
        let ar = test.cmd(i);
        assert_eq!(
            ar.cwd.canonicalize().unwrap(),
            test.td.path().canonicalize().unwrap()
        );
    }
    test.cmd(1)
        .must_have("9bb0a3195b9dd27a-foo.o")
        .must_have(objects[0].file_name().unwrap());
    test.cmd(2)
        .must_have(objects[1].file_name().unwrap())
        .must_have(env::current_dir().unwrap().join("Cargo.toml"));
}

#[test]
fn msvc_archive_batches_use_relative_path_lengths() {
    let test = Test::msvc();
    test.shim("custom-lib");

    // Two relative object names fit within the 4000-byte batch limit,
    // but their absolute paths do not. Batching must use the paths
    // actually passed to the archiver.
    let names: Vec<_> = (0..3).map(|i| format!("{i:0>1997}.o")).collect();
    let objects: Vec<_> = names.iter().map(|name| test.td.path().join(name)).collect();

    test.gcc()
        .archiver(test.td.path().join("custom-lib"))
        .try_create_archive("foo", &objects)
        .unwrap();

    test.cmd(0)
        .must_have_in_order(&names[0], &names[1])
        .must_not_have(&names[2]);
    test.cmd(1)
        .must_have(&names[2])
        .must_not_have(&names[0])
        .must_not_have(&names[1]);
}

#[test]
fn msvc_llvm_ar_name_ignores_case() {
    let test = Test::msvc();
    test.shim("LLVM-AR");
    test.gcc()
        .archiver(test.td.path().join("LLVM-AR"))
        .file("foo.c")
        .compile("foo");

    // llvm-ar takes `ar` style arguments, not `lib.exe` style ones.
    test.cmd(1)
        .must_run("LLVM-AR")
        .must_have("cqD")
        .must_not_have("-nologo");
}

#[test]
fn msvc_llvm_ar_check_ignores_folder_name() {
    let test = Test::msvc();
    let llvm_bin = test.td.path().join("llvm-arm64").join("bin");
    std::fs::create_dir_all(&llvm_bin).unwrap();
    let llvm_lib = format!("llvm-lib{}", env::consts::EXE_SUFFIX);
    std::fs::copy(&test.gcc, llvm_bin.join(llvm_lib)).unwrap();
    test.gcc()
        .archiver(llvm_bin.join("llvm-lib"))
        .file("foo.c")
        .compile("foo");

    // Only the file name tells whether the archiver is llvm-ar.
    test.cmd(1)
        .must_run("llvm-lib")
        .must_have("-nologo")
        .must_not_have("cqD");
}

#[test]
fn create_archive_checks_its_arguments() {
    let test = Test::gnu();
    let build = test.gcc();
    for output in ["", "a/b", "..", "/foo"] {
        let err = build
            .try_create_archive(output, ["foo.o"])
            .unwrap_err()
            .to_string();
        assert!(
            err.starts_with("InvalidArgument: argument of `create_archive`"),
            "{output:?}: {err}"
        );
    }
}

#[test]
fn create_archive_respects_cc_force_disable() {
    let mut test = Test::gnu();
    test.env.set("CC_FORCE_DISABLE", "1");
    let err = test
        .gcc()
        .try_create_archive("foo", ["foo.o"])
        .unwrap_err()
        .to_string();
    assert!(err.starts_with("Disabled: "), "{err}");
    assert!(!test.td.path().join("out0").exists(), "the archiver ran");
}

#[test]
fn cuda_link_steps_return_compiler_errors() {
    let test = Test::gnu();
    let mut build = cargo_build(&test);
    // Leave OPT_LEVEL unset so compiler selection fails before running nvcc.
    let target = "x86_64-unknown-linux-gnu";
    build
        .set_envs_snapshot([("HOST", target), ("TARGET", target)])
        .archiver(test.td.path().join("ar"))
        .cuda(true)
        .file("foo.cu");

    let err = cc::try_emit_link_directives(&build, "out/libfoo.a").unwrap_err();
    assert!(err.to_string().contains("OPT_LEVEL"), "{err}");

    // With no objects to archive, the first command would be the device link.
    let err = build
        .try_create_archive("foo", std::iter::empty::<&str>())
        .unwrap_err();
    assert!(err.to_string().contains("OPT_LEVEL"), "{err}");
}

#[test]
fn emit_link_directives_checks_its_arguments() {
    {
        let test = Test::gnu();
        let mut build = test.gcc();
        build.cargo_metadata(false);
        for library in [
            "out/foo.a",
            "out/lib.a",
            "out/libfoo.so",
            "libfoo.a",
            "out/foo.lib",
        ] {
            let err = cc::try_emit_link_directives(&build, library)
                .unwrap_err()
                .to_string();
            assert!(
                err.starts_with("InvalidArgument: `emit_link_directives` expects"),
                "{library:?}: {err}"
            );
        }
        cc::try_emit_link_directives(&build, "out/libfoo.a").unwrap();
    }

    // `<name>.lib` is only a static library name on MSVC targets.
    let test = Test::msvc();
    let mut build = test.gcc();
    build.cargo_metadata(false).cargo_warnings(false);
    cc::try_emit_link_directives(&build, "out/foo.lib").unwrap();
    cc::try_emit_link_directives(&build, "out/libfoo.a").unwrap();
}

#[test]
fn cpp_sysroot_search_paths_with_spaces() {
    if env::var_os("__CC_TEST_CPP_SYSROOT").is_some() {
        for target in [
            "wasm32-wasip1",
            "wasm32-wali-linux-musl",
            "aarch64-unknown-linux-pauthtest",
        ] {
            let mut build = cc::Build::new();
            build.target(target).cpp(true);
            cc::try_emit_link_directives(&build, "out/libfoo.a").unwrap();
        }
        return;
    }

    let output = GlobalEnv::output(
        Command::new(env::current_exe().unwrap())
            .env("__CC_TEST_CPP_SYSROOT", "1")
            .env("WASI_SYSROOT", "wasi sdk")
            .env("WASM_MUSL_SYSROOT", "musl sdk")
            .env("PAUTHTEST_SYSROOT", "pauth sdk")
            .args([
                "--exact",
                "cpp_sysroot_search_paths_with_spaces",
                "--nocapture",
            ]),
    );
    assert!(output.status.success(), "subprocess failed: {output:?}");
    let stdout = String::from_utf8(output.stdout).unwrap();
    for path in [
        "wasi sdk/lib/wasm32-wasip1",
        "musl sdk/lib",
        "pauth sdk/lib",
    ] {
        let expected = format!("cargo:rustc-link-search={path}");
        assert!(stdout.lines().any(|line| line == expected), "{stdout}");
    }
}

/// `compile_intermediates`, `create_archive` and `emit_link_directives` run
/// the same archiver commands and emit the same link lines as `compile`.
///
/// This test runs the builds in a subprocess so we
/// can capture and assert on the emitted cargo metadata.
#[test]
fn create_archive_and_emit_link_directives_match_compile() {
    // When invoked as subprocess, perform the builds and return.
    if let Some(case) = env::var_os("__CC_TEST_SPLIT_COMPILE") {
        let case = case.into_string().unwrap();
        let (case, how) = case.split_once(' ').unwrap();
        // `cuda` builds a CUDA file, which also device-links the archive.
        let cuda = case == "cuda";
        let target = if cuda || case == "cuda-disabled" {
            "x86_64-unknown-linux-gnu"
        } else {
            case
        };
        let msvc = target.ends_with("-msvc");
        let test = if msvc { Test::msvc() } else { Test::gnu() };
        test.shim("clang++").shim("nvcc");
        let mut build = test.gcc();
        build
            .target(target)
            .host(target)
            .cpp(true)
            .cpp_link_stdlib_static(true)
            .link_lib_modifier("+whole-archive");
        if !msvc {
            build.archiver(test.td.path().join("ar"));
        }
        if cuda {
            build
                .cuda(true)
                .compiler(test.td.path().join("nvcc"))
                .file("foo.cu");
        } else {
            if case == "cuda-disabled" {
                build.cuda(true).cuda(false);
            }
            build.file("foo.cpp");
            if target != "x86_64-unknown-linux-gnu" && !msvc {
                build.compiler(test.td.path().join("clang++"));
            }
        }
        // The test shim always creates `libfoo.a`, which MSVC needs to copy.
        let names: &[&str] = if msvc { &["foo"] } else { &["foo", "bar"] };
        for name in names {
            if how == "compile" {
                build.compile(name);
            } else {
                let objects = build.compile_intermediates();
                let library = build.create_archive(name, &objects);
                if how == "split-lib" {
                    cc::emit_link_directives(&build, library.with_file_name(format!("{name}.lib")));
                } else {
                    cc::emit_link_directives(&build, &library);
                }
            }
        }
        for i in 0.. {
            let Ok(args) = std::fs::read_to_string(test.td.path().join(format!("out{i}"))) else {
                break;
            };
            println!("ran: {}", args.lines().collect::<Vec<_>>().join(" "));
        }
        println!("out-dir: {}", test.td.path().display());
        return;
    }

    let run = |target: &str, how: &str| -> Vec<String> {
        let output = GlobalEnv::output(
            Command::new(env::current_exe().unwrap())
                .env("__CC_TEST_SPLIT_COMPILE", format!("{target} {how}"))
                .env("PAUTHTEST_SYSROOT", "sysroot")
                .env("PAUTHTEST_RESOURCE_DIR", "resource-dir")
                .env_remove("CXXSTDLIB")
                .env_remove("CXXSTDLIB_STATIC")
                .env_remove("CC_ENABLE_DEBUG_OUTPUT")
                .args([
                    "--exact",
                    "create_archive_and_emit_link_directives_match_compile",
                    "--nocapture",
                ]),
        );
        assert!(output.status.success(), "subprocess failed: {:?}", output);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let out_dir = stdout
            .lines()
            .find_map(|line| line.strip_prefix("out-dir: "))
            .unwrap();
        let stdout = stdout.replace(out_dir, "<out-dir>");
        // On Windows, the shim's current directory uses backslashes even if
        // Cargo's target directory was specified with forward slashes.
        #[cfg(windows)]
        let stdout = stdout.replace(&out_dir.replace('/', "\\"), "<out-dir>");
        stdout
            .lines()
            .filter(|line| {
                line.starts_with("cargo:rustc-")
                    || line.starts_with("cargo:rerun-if-env-changed=")
                    // The shim can't answer family detection, and the failed
                    // probe's file name is random.
                    || (line.starts_with("cargo:warning=")
                        && !line.contains("detect_compiler_family"))
                    || line.starts_with("ran: ")
            })
            .map(str::to_owned)
            .collect()
    };

    let link_lib_lines = |lines: &[String]| -> Vec<String> {
        lines
            .iter()
            .filter_map(|line| line.strip_prefix("cargo:rustc-link-lib="))
            .map(str::to_owned)
            .collect()
    };

    for (target, link_libs) in [
        (
            "x86_64-unknown-linux-gnu",
            &[
                "static:+whole-archive=foo",
                "static:-bundle=stdc++",
                "static:+whole-archive=bar",
            ][..],
        ),
        (
            "aarch64-unknown-linux-pauthtest",
            &[
                "static:+whole-archive=foo",
                "static=c++",
                "static:+whole-archive=bar",
                "static=c++",
            ][..],
        ),
        (
            "cuda",
            &[
                "static:+whole-archive=foo",
                "static:-bundle=stdc++",
                "cudart_static",
                "static:+whole-archive=bar",
                "cudart_static",
            ][..],
        ),
        ("x86_64-pc-windows-msvc", &["static:+whole-archive=foo"][..]),
    ] {
        let compile = run(target, "compile");
        assert_eq!(link_lib_lines(&compile), link_libs, "{target}");
        if target == "x86_64-unknown-linux-gnu" {
            // Turning CUDA off must not leave a dependency on its runtime.
            assert_eq!(link_lib_lines(&run("cuda-disabled", "compile")), link_libs);
        }
        if target == "cuda" {
            assert!(
                compile.iter().any(|line| line.contains("--device-link")),
                "{compile:#?}"
            );
        }
        let mut hows = vec!["split"];
        if target.ends_with("-msvc") {
            hows.push("split-lib");
        }
        for how in hows {
            assert_eq!(run(target, how), compile, "{target} {how}");
        }
    }
}

#[test]
fn reproducible_codeview_plain_clang() {
    for (target, explicit_codeview, expected) in [
        ("aarch64-pc-windows-msvc", false, true),
        ("x86_64-pc-windows-gnu", false, false),
        ("x86_64-pc-windows-gnullvm", false, false),
        ("x86_64-pc-windows-gnu", true, false),
    ] {
        let test = Test::clang();
        let mut build = test.gcc();
        if explicit_codeview {
            build.flag("-gcodeview");
        }
        build
            .target(target)
            .compiler(test.td.path().join("clang"))
            .reproducible_codeview(true)
            .file("foo.c")
            .try_compile_intermediates()
            .unwrap();

        let cmd = test.cmd(0);
        if expected {
            assert!(cmd
                .args
                .windows(2)
                .any(|pair| pair == ["-Xclang", "-gno-codeview-command-line"]));
        } else {
            cmd.must_not_have("-gno-codeview-command-line")
                .must_not_have("-fdebug-compilation-dir=.");
        }
    }
}

#[test]
fn reproducible_codeview_clang_cl() {
    let test = Test::msvc();
    test.shim("clang-cl.exe");

    test.gcc()
        .compiler(test.td.path().join("clang-cl.exe"))
        .reproducible_codeview(true)
        .file("foo.c")
        .compile("foo");

    let cmd = test.cmd(0);

    cmd.must_have("-gno-codeview-command-line")
        .must_have("-fdebug-compilation-dir=.")
        .must_have("-Xclang");

    let object_names: Vec<_> = cmd
        .args
        .iter()
        .filter(|arg| arg.starts_with("-object-file-name="))
        .collect();

    assert_eq!(
        object_names.len(),
        1,
        "expected exactly one CodeView object name"
    );

    let object_name = object_names[0].strip_prefix("-object-file-name=").unwrap();
    println!("CodeView object name: {object_name:?}");

    assert!(
        object_name.ends_with(".o") || object_name.ends_with(".obj"),
        "unexpected CodeView object name: {object_name:?}"
    );
    assert!(!object_name.contains('\\'));
    assert!(!object_name.contains('/'));

    // Ensure clang-cl receives -Xclang and its value consecutively.
    let has_object_name_pair = cmd
        .args
        .windows(2)
        .any(|pair| pair[0] == "-Xclang" && pair[1].starts_with("-object-file-name="));

    assert!(
        has_object_name_pair,
        "expected -Xclang immediately before object-name flag"
    );
}

#[test]
fn reproducible_codeview_env() {
    for (value, explicit, expected) in [
        ("1", None, true),
        ("0", None, false),
        ("1", Some(false), false),
        ("0", Some(true), true),
    ] {
        let mut test = Test::msvc();
        test.shim("clang-cl.exe");
        test.env.set("CC_REPRODUCIBLE_CODEVIEW", value);

        let mut build = test.gcc();
        if let Some(enabled) = explicit {
            build.reproducible_codeview(enabled);
        }
        build
            .compiler(test.td.path().join("clang-cl.exe"))
            .file("foo.c")
            .compile("foo");

        assert_eq!(
            test.cmd(0)
                .args
                .iter()
                .any(|arg| arg.starts_with("-object-file-name=")),
            expected,
            "CC_REPRODUCIBLE_CODEVIEW={value}, explicit={explicit:?}",
        );
    }
}

#[test]
fn reproducible_codeview_native_msvc_is_unchanged() {
    let test = Test::msvc();

    test.gcc()
        .reproducible_codeview(true)
        .file("foo.c")
        .compile("foo");

    let cmd = test.cmd(0);
    cmd.must_not_have("-gno-codeview-command-line")
        .must_not_have("-fdebug-compilation-dir=.")
        .must_not_have("-Xclang");

    assert!(!cmd
        .args
        .iter()
        .any(|arg| arg.starts_with("-object-file-name=")));
}

#[test]
fn reproducible_codeview_disabled_by_default() {
    let test = Test::msvc();
    test.shim("clang-cl.exe");

    test.gcc()
        .compiler(test.td.path().join("clang-cl.exe"))
        .file("foo.c")
        .compile("foo");

    let cmd = test.cmd(0);
    cmd.must_not_have("-gno-codeview-command-line")
        .must_not_have("-fdebug-compilation-dir=.")
        .must_not_have("-Xclang");

    assert!(!cmd
        .args
        .iter()
        .any(|arg| arg.starts_with("-object-file-name=")));
}
#[test]
fn clang_msvc_object_has_no_timestamp() {
    for (target, expected) in [
        ("x86_64-pc-windows-msvc", true),
        ("aarch64-pc-windows-msvc", true),
        ("x86_64-pc-windows-gnu", false),
        ("x86_64-pc-windows-gnullvm", false),
        ("x86_64-unknown-linux-gnu", false),
    ] {
        let test = Test::clang();
        test.gcc()
            .compiler(test.td.path().join("clang"))
            .target(target)
            .host(target)
            .file("foo.c")
            .try_compile_intermediates()
            .unwrap();

        let cmd = test.cmd(0);
        cmd.must_not_have("-Brepro");
        assert_eq!(
            cmd.args
                .iter()
                .any(|arg| arg == "-mno-incremental-linker-compatible"),
            expected,
            "{target}",
        );
    }

    let test = Test::msvc();
    test.shim("clang-cl.exe");
    for compiler in ["cl", "clang-cl.exe"] {
        test.gcc()
            .compiler(test.td.path().join(compiler))
            .file("foo.c")
            .compile("foo");
    }
    for i in [0, 2] {
        test.cmd(i)
            .must_have("-Brepro")
            .must_not_have("-mno-incremental-linker-compatible");
    }
}

#[test]
fn explicit_source_remap_clang_cl() {
    let mut test = Test::msvc();
    test.shim("clang-cl.exe");
    test.collect_flag_supported_probes();

    test.gcc()
        .compiler(test.td.path().join("clang-cl.exe"))
        .remap_source_path("C:/fixture/src", ".")
        .remap_source_path("C:/fixture/other", "other")
        .file("foo.c")
        .compile("foo");

    let cmd = test.cmd(0);

    cmd.must_have("/clang:-fmacro-prefix-map=C:/fixture/src=.")
        .must_have("/clang:-fdebug-prefix-map=C:/fixture/src=.")
        .must_have("/clang:-fmacro-prefix-map=C:/fixture/other=other")
        .must_have("/clang:-fdebug-prefix-map=C:/fixture/other=other");

    // Check that the first mapping comes before the second.
    cmd.must_have_in_order(
        "/clang:-fmacro-prefix-map=C:/fixture/src=.",
        "/clang:-fmacro-prefix-map=C:/fixture/other=other",
    );
}

#[test]
fn explicit_source_remap_clang() {
    let mut test = Test::clang();
    test.collect_flag_supported_probes();

    test.gcc()
        .compiler(test.td.path().join("clang"))
        .remap_source_path("/fixture/src", ".")
        .file("foo.c")
        .compile("foo");

    let cmd = test.cmd(0);

    cmd.must_have("-fmacro-prefix-map=/fixture/src=.")
        .must_have("-fdebug-prefix-map=/fixture/src=.")
        .must_not_have("/clang:-fmacro-prefix-map=/fixture/src=.")
        .must_not_have("/clang:-fdebug-prefix-map=/fixture/src=.");
}

#[test]
fn explicit_source_remap_native_msvc_is_unchanged() {
    let test = Test::msvc();

    test.gcc()
        .remap_source_path("C:/fixture/src", ".")
        .file("foo.c")
        .compile("foo");

    let cmd = test.cmd(0);

    cmd.must_not_have("/clang:-fmacro-prefix-map=C:/fixture/src=.")
        .must_not_have("/clang:-fdebug-prefix-map=C:/fixture/src=.")
        .must_not_have("-fmacro-prefix-map=C:/fixture/src=.")
        .must_not_have("-fdebug-prefix-map=C:/fixture/src=.");
}

/// A variable given to `Build::env` twice takes its last value, in what cc
/// reads as well as in what the compiler gets.
#[test]
fn build_env_last_value_wins() {
    let mut test = Test::gnu();
    test.env.set("MACOSX_DEPLOYMENT_TARGET", "10.12");
    test.shim("fake-gcc")
        .gcc()
        .compiler("fake-gcc")
        .target("aarch64-apple-darwin")
        .host("aarch64-apple-darwin")
        .env("MACOSX_DEPLOYMENT_TARGET", "11.0")
        .env("MACOSX_DEPLOYMENT_TARGET", "12.0")
        .file("foo.c")
        .compile("foo");

    test.cmd(0).must_have("-mmacosx-version-min=12.0");
}

/// Clones share what `xcrun` said, but each `Build` works out its own
/// deployment target from its environment, target and language.
#[test]
fn apple_deployment_target_is_per_build() {
    #[track_caller]
    fn must_pass(build: &cc::Build, flag: &str) {
        let tool = build.get_compiler();
        assert!(
            tool.args().iter().any(|arg| arg == flag),
            "no {flag:?} in {:?}",
            tool.args()
        );
    }

    let mut test = Test::clang();
    test.env.set("SDKROOT", test.td.path());
    test.env.set("IPHONEOS_DEPLOYMENT_TARGET", "14.0");
    test.env.set("MACOSX_DEPLOYMENT_TARGET", "11.0");
    let mut ios = test.gcc();
    ios.compiler("clang")
        .target("aarch64-apple-ios")
        .host("aarch64-apple-darwin");

    must_pass(&ios, "-miphoneos-version-min=14.0");
    let mut newer = ios.clone();
    newer.env("IPHONEOS_DEPLOYMENT_TARGET", "15.0");
    must_pass(&newer, "-miphoneos-version-min=15.0");
    must_pass(&ios, "-miphoneos-version-min=14.0");

    // Mac Catalyst uses the macOS SDK with the deployment target of iOS.
    let mut macos = ios.clone();
    macos.target("aarch64-apple-darwin");
    must_pass(&macos, "-mmacosx-version-min=11.0");
    let mut catalyst = macos.clone();
    catalyst.target("aarch64-apple-ios-macabi");
    must_pass(&catalyst, "--target=arm64-apple-ios14.0-macabi");
    must_pass(&macos, "-mmacosx-version-min=11.0");
}

#[test]
fn apple_sdkroot_is_per_build() {
    #[track_caller]
    fn must_use(build: &cc::Build, sdk: &std::path::Path) {
        let tool = build.get_compiler();
        assert!(
            tool.args()
                .windows(2)
                .any(|args| args[0] == "-isysroot" && args[1] == sdk),
            "no {sdk:?} in {:?}",
            tool.args()
        );
    }

    let test = Test::clang();
    let sdks = ["first", "second"].map(|name| {
        let sdk = test.td.path().join(name);
        std::fs::create_dir(&sdk).unwrap();
        sdk
    });
    let mut first = test.gcc();
    first
        .compiler("clang")
        .target("aarch64-apple-ios")
        .host("aarch64-apple-darwin")
        .env("IPHONEOS_DEPLOYMENT_TARGET", "14.0")
        .env("SDKROOT", &sdks[0]);
    must_use(&first, &sdks[0]);

    let mut second = first.clone();
    second.env("SDKROOT", &sdks[1]);
    must_use(&second, &sdks[1]);
    must_use(&first, &sdks[0]);
}

/// `xcrun` runs once for each environment, also if it fails, and the warning
/// about a deployment target too low for C++ is printed once.
#[cfg(unix)]
#[test]
fn xcrun_is_asked_once_per_environment() {
    use std::os::unix::fs::PermissionsExt;

    let mut test = Test::clang();
    test.env.remove("SDKROOT");
    test.env.remove("DEVELOPER_DIR");
    let xcrun = test.td.path().join("xcrun");
    let log = test.td.path().join("xcrun.log");
    std::fs::write(
        &xcrun,
        "#!/bin/sh\n\
        echo \"$1\" >> \"$CC_TEST_XCRUN_LOG\"\n\
        test \"$DEVELOPER_DIR\" != broken || test \"$1\" != --show-sdk-version || exit 1\n\
        case \"$1\" in\n\
        --show-sdk-version) echo \"${DEVELOPER_DIR:-13.0}\" ;;\n\
        --show-sdk-path) echo \"/sdk/${DEVELOPER_DIR:-13.0}\" ;;\n\
        esac\n",
    )
    .unwrap();
    std::fs::set_permissions(&xcrun, std::fs::Permissions::from_mode(0o755)).unwrap();
    let calls = |arg: &str| {
        let log = std::fs::read_to_string(&log).unwrap();
        log.lines().filter(|line| *line == arg).count()
    };

    let messages = std::sync::Arc::new(CrossCompileLog::default());
    let mut c = test.gcc();
    c.compiler("clang")
        .target("x86_64-apple-ios-macabi")
        .host("aarch64-apple-darwin")
        .message_logger(Some(messages.clone()))
        .env("CC_TEST_XCRUN_LOG", &log)
        .env("IPHONEOS_DEPLOYMENT_TARGET", "6.0");
    let target = |build: &cc::Build| {
        let tool = build.get_compiler();
        let mut args = tool.args().iter().map(|arg| arg.to_str().unwrap());
        let target = args.find(|arg| arg.starts_with("--target=")).unwrap();
        let sdk = args.skip_while(|arg| *arg != "-isysroot").nth(1).unwrap();
        (target.to_owned(), sdk.to_owned())
    };
    let expected = |version: &str, sdk: &str| {
        (
            format!("--target=x86_64-apple-ios{version}-macabi"),
            format!("/sdk/{sdk}"),
        )
    };

    // Only C++ needs a newer deployment target, taken from the SDK.
    assert_eq!(target(&c), expected("6.0", "13.0"));
    let mut cpp = c.clone();
    cpp.cpp(true).compiler("clang++");
    for _ in 0..2 {
        assert_eq!(target(&cpp), expected("13.0", "13.0"));
    }
    assert!(cpp.is_flag_supported("-Wprobed").unwrap());
    assert_eq!(calls("--show-sdk-version"), 1);
    assert_eq!(calls("--show-sdk-path"), 1);
    let warnings = {
        let messages = messages.0.lock().unwrap();
        let too_low = |m: &&(bool, String)| m.1.contains("too low");
        messages.iter().filter(too_low).count()
    };
    assert_eq!(warnings, 1);

    let mut other = cpp.clone();
    other.env("DEVELOPER_DIR", "14.0");
    assert_eq!(target(&other), expected("14.0", "14.0"));
    assert_eq!(calls("--show-sdk-version"), 2);

    let mut broken = cpp.clone();
    broken.env("DEVELOPER_DIR", "broken");
    for _ in 0..2 {
        assert_eq!(target(&broken), expected("7.0", "broken"));
    }
    assert_eq!(calls("--show-sdk-version"), 3);
}

#[derive(Default)]
struct CrossCompileLog(std::sync::Mutex<Vec<(bool, String)>>);

impl cc::BuildMessageLogger for CrossCompileLog {
    fn log(
        &self,
        kind: cc::BuildMessageKind,
        message: cc::BuildMessage<'_>,
        _: &dyn std::any::Any,
    ) {
        self.0.lock().unwrap().push((
            matches!(kind, cc::BuildMessageKind::GeneralWarning),
            message.to_string(),
        ));
    }
}

/// Cross-compilation advice follows a failed standard-header include,
/// without blaming ordinary source errors or leaking between child commands.
#[test]
fn cross_compile_missing_header_hint() {
    check_missing_header_hint("clang", "'stdio.h' file not found");
    check_missing_header_hint("cc", "stdio.h: No such file or directory");
}

fn check_missing_header_hint(driver: &str, message: &str) {
    use std::sync::Arc;
    let diagnostic = format!(
        "{}:1:10: fatal error: {message}\r\n",
        "long-path/".repeat(30)
    );
    for mode in [
        "bits-header",
        "gnu-header",
        "sys-header",
        "asm-header",
        "arm",
        "prefix-only",
        "near-prefix",
        "absolute-header",
        "parent-relative-header",
        "prefix-traversal",
        "failure",
        "unterminated",
        "success",
        "native",
        "project-header",
        "syntax",
        "source-excerpt",
        "other-compiler",
        "warnings-disabled",
        "probe",
        "archive",
        "mixed",
    ] {
        let driver = match (mode, driver) {
            ("other-compiler", "clang") => "cc",
            ("other-compiler", _) => "clang",
            _ => driver,
        };
        let test = if driver == "cc" {
            Test::gnu()
        } else {
            Test::clang()
        };
        let target = match mode {
            "native" => "x86_64-unknown-linux-gnu",
            "arm" => "armv7-unknown-linux-gnueabihf",
            _ => "aarch64-unknown-linux-gnu",
        };
        let messages = Arc::new(CrossCompileLog::default());
        let mut build = test.gcc();
        build
            .compiler(test.td.path().join(driver))
            .archiver(test.td.path().join("ar"))
            .host("x86_64-unknown-linux-gnu")
            .target(target)
            .file("bad.c")
            .cargo_metadata(false)
            .cargo_warnings(mode != "warnings-disabled")
            .message_logger(Some(messages.clone()));
        let header = match mode {
            "bits-header" => "bits/libc-header-start.h",
            "gnu-header" => "gnu/stubs.h",
            "sys-header" => "sys/types.h",
            "asm-header" => "asm/types.h",
            "prefix-only" => "bits/",
            "near-prefix" => "bits-extra/project.h",
            "absolute-header" => "/project/sys/types.h",
            "parent-relative-header" => "../sys/types.h",
            "prefix-traversal" => "bits/../project.h",
            _ => "stdio.h",
        };
        let diagnostic = diagnostic.replace("stdio.h", header);
        let text = match mode {
            "project-header" => diagnostic.replace("stdio.h", "project.h"),
            "syntax" => "bad.c:1:10: error: expected expression\n".to_owned(),
            "source-excerpt" => format!("    1 | // {diagnostic}"),
            "unterminated" => diagnostic.trim_end().to_owned(),
            _ => diagnostic.clone(),
        };
        build.env("CC_SHIM_FAILURE_STDERR", &text);
        match mode {
            "success" => {
                build.env("CC_SHIM_STDERR", &text);
            }
            "probe" => {
                build.env("CC_SHIM_FAIL_IF_ARG", "-unsupported");
            }
            "archive" => {
                build
                    .ar_flag("-testflag")
                    .env("CC_SHIM_FAIL_IF_ARG", "-testflag");
            }
            "mixed" => {
                // A successful command can print the same text. It must not
                // cause advice for an unrelated failing command's syntax error.
                build
                    .file("good.c")
                    .env("CC_SHIM_STDERR", &diagnostic)
                    .env(
                        "CC_SHIM_FAILURE_STDERR",
                        "bad.c:1:10: error: expected expression\n",
                    )
                    .env("CC_SHIM_FAIL_IF_ARG", "bad.c");
            }
            _ => {
                build.env("CC_SHIM_FAIL_IF_ARG", "bad.c");
            }
        }
        if mode == "probe" {
            assert!(!build.is_flag_supported("-unsupported").unwrap());
        } else if mode == "archive" {
            assert!(build.try_compile("foo").is_err());
        } else {
            // With the parallel feature, exercise its distinct completion path.
            if mode != "mixed" {
                build.file("second.c");
            }
            let result = build.try_compile_intermediates();
            assert_eq!(result.is_ok(), mode == "success", "{mode}: {result:?}");
            if let Err(error) = result {
                assert!(error
                    .to_string()
                    .contains("command did not execute successfully"));
            }
        }
        let log = messages.0.lock().unwrap();
        let hints: Vec<_> = log
            .iter()
            .filter(|(general, text)| *general && text.starts_with("when cross-compiling for "))
            .collect();
        let expected = matches!(
            mode,
            "failure"
                | "unterminated"
                | "warnings-disabled"
                | "bits-header"
                | "gnu-header"
                | "sys-header"
                | "asm-header"
                | "arm"
        );
        assert_eq!(hints.len(), usize::from(expected), "{mode}: {log:?}");
        if expected {
            assert!(hints[0].1.contains(target));
            assert!(hints[0].1.contains("target C library headers"));
            assert!(hints[0].1.contains("sysroot may not provide this header"));
            assert!(
                log.iter()
                    .any(|(general, text)| !general && text.contains(diagnostic.trim_end())),
                "{mode}: original diagnostic lost"
            );
        }
    }
}

#[test]
fn cross_compile_gnu_arm_hint() {
    use std::sync::Arc;

    let host = "x86_64-unknown-linux-gnu";
    let arm = "armv7-unknown-linux-gnueabihf";
    let hard = "cc.exe: error: unrecognized command-line option '-mfloat-abi=hard'";
    let thumb = "gcc: error: unrecognized command-line option '-mthumb'";
    let both = format!("{thumb}\r\n{hard}\r\n");
    for (mode, target, diagnostic, expected) in [
        ("unterminated", arm, hard, true),
        ("thumb", "thumbv7m-none-eabi", thumb, true),
        ("multiple", "thumbv7em-none-eabihf", &both, true),
        ("native", arm, hard, false),
        ("other-target", "aarch64-unknown-linux-gnu", hard, false),
        ("clang", arm, hard, false),
        ("absent-flag", arm, thumb, false),
        ("probe", arm, hard, false),
        ("success", arm, hard, false),
    ] {
        let (test, driver) = if mode == "clang" {
            (Test::clang(), "clang")
        } else {
            (Test::gnu(), "cc")
        };
        let messages = Arc::new(CrossCompileLog::default());
        let mut build = test.gcc();
        build
            .compiler(test.td.path().join(driver))
            .host(if mode == "native" { arm } else { host })
            .target(target)
            .cargo_metadata(false)
            .cargo_warnings(false)
            .message_logger(Some(messages.clone()))
            .file("bad.c")
            .file("other.c")
            .env("CC_SHIM_FAILURE_STDERR", diagnostic);
        if mode == "other-target" || mode == "clang" {
            build.flag("-mfloat-abi=hard");
        }
        if mode == "probe" {
            build.env("CC_SHIM_FAIL_IF_ARG", "-mfloat-abi=hard");
            assert!(!build.is_flag_supported("-mfloat-abi=hard").unwrap());
        } else if mode == "success" {
            build.env(
                "CC_SHIM_STDERR",
                "error: unrecognized command-line option '-mfloat-abi=hard'",
            );
            build.try_compile_intermediates().unwrap();
        } else {
            build.env("CC_SHIM_FAIL_IF_ARG", "bad.c");
            assert!(build.try_compile_intermediates().is_err());
        }
        let log = messages.0.lock().unwrap();
        let hints: Vec<_> = log
            .iter()
            .filter(|(general, text)| *general && text.starts_with("when cross-compiling for "))
            .collect();
        assert_eq!(hints.len(), usize::from(expected), "{mode}: {log:?}");
        if expected {
            assert!(hints[0].1.contains(target));
            assert!(hints[0].1.contains("32-bit Arm"));
            for line in diagnostic.lines() {
                assert!(
                    log.iter().any(|(general, text)| !general && text == line),
                    "{mode}: lost diagnostic {line}"
                );
            }
        }
    }
}
