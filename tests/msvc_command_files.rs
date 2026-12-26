#![allow(missing_docs)]
#![allow(clippy::disallowed_methods)]

#[cfg(windows)]
mod support;

#[cfg(windows)]
mod windows {
    use super::support;
    use std::path::Path;

    fn response_text(path: &Path) -> String {
        let bytes = std::fs::read(path).unwrap();
        assert_eq!(&bytes[..2], &[0xff, 0xfe]);
        assert_eq!(bytes.len() % 2, 0);
        let wide: Vec<_> = bytes[2..]
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        String::from_utf16(&wide).unwrap()
    }

    #[test]
    fn small_msvc_object_lists_stay_on_the_command_line() {
        let test = support::Test::msvc();
        test.gcc()
            .try_create_archive("foo", ["one.obj", "two.obj"])
            .unwrap();
        test.cmd(0).must_have_in_order("one.obj", "two.obj");
        assert!(!test.td.path().join("libfoo.a.rsp").exists());
        assert!(!test.td.path().join("out1").exists());
    }

    fn boundary_out_dir(root: &Path, archive_length: usize) -> std::path::PathBuf {
        use std::os::windows::ffi::OsStrExt;

        // Include a surrogate pair so the guard must count UTF-16 units rather
        // than UTF-8 bytes or Unicode scalar values. "libfoo.a" adds nine units
        // including the separator.
        let padding = archive_length - 9 - root.as_os_str().encode_wide().count() - 1 - 4;
        let out = root.join(format!("测试😀{}", "x".repeat(padding)));
        std::fs::create_dir(&out).unwrap();
        assert_eq!(
            out.join("libfoo.a").as_os_str().encode_wide().count(),
            archive_length
        );
        out
    }

    #[test]
    fn long_command_file_paths_fall_back_to_batches() {
        for archive_length in 255..=259 {
            for (relative, user_flags) in [(false, false), (false, true), (true, false)] {
                let test = support::Test::msvc();
                let current = std::env::current_dir().unwrap();
                // CARGO_TARGET_TMPDIR may be outside the working directory,
                // or on another drive. Keep the relative-output fixture here.
                let output_root = tempfile::tempdir_in(&current).unwrap();
                let out = boundary_out_dir(output_root.path(), archive_length);
                let dir = if relative {
                    out.strip_prefix(&current).unwrap()
                } else {
                    &out
                };
                let names = ["x".repeat(3000), "y".repeat(3000)];
                let mut build = test.gcc();
                // Keep invocation logs outside the deliberately long output path.
                let logs =
                    std::env::join_paths((0..4).map(|i| test.td.path().join(format!("out{i}"))))
                        .unwrap();
                build
                    .out_dir(dir)
                    .env("CC_SHIM_OUT_DIR", &out)
                    .env("CC_SHIM_OUT_FILES", logs);
                if user_flags {
                    build.ar_flag("-nologo");
                }
                build.try_create_archive("foo", &names).unwrap();
                if archive_length == 255 {
                    test.cmd(0)
                        .must_have(format!("@{}", dir.join("libfoo.a.rsp").display()));
                    assert!(out.join("libfoo.a.rsp").exists());
                    assert!(!test.td.path().join("out1").exists());
                } else {
                    test.cmd(0).must_have(&names[0]).must_not_have(&names[1]);
                    test.cmd(1).must_have(&names[1]);
                    assert!(!out.join("libfoo.a.rsp").exists());
                }
            }
        }
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn native_msvc_long_archive_paths() {
        let _env = support::GlobalEnv::lock();
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("item.c");
        std::fs::write(&source, "int item(void) { return 1; }\n").unwrap();
        let mut build = cc::Build::new();
        build
            .host("x86_64-pc-windows-msvc")
            .target("x86_64-pc-windows-msvc")
            .out_dir(temp.path())
            .opt_level(0)
            .debug(false)
            .inherit_rustflags(false)
            .cargo_metadata(false)
            .file(source);
        let compiler = build.get_compiler();
        if !compiler.is_like_msvc() || compiler.is_like_clang_cl() {
            return;
        }
        build
            .archiver(compiler.path().with_file_name("lib.exe"))
            .ar_flag("-nologo")
            .ar_flag("/ignore:4006");
        let object = build.try_compile_intermediates().unwrap().remove(0);
        let objects: Vec<_> = (0..80)
            .map(|i| {
                let path = temp
                    .path()
                    .join(format!("item-{i:03}-{}.obj", "x".repeat(50)));
                std::fs::copy(&object, &path).unwrap();
                path
            })
            .collect();
        for archive_length in 255..=259 {
            let out = boundary_out_dir(temp.path(), archive_length);
            let library = build
                .clone()
                .out_dir(&out)
                .try_create_archive("foo", &objects)
                .unwrap();
            assert_eq!(out.join("libfoo.a.rsp").exists(), archive_length == 255);
            let listing = build
                .get_archiver()
                .arg("/list")
                .arg(library)
                .output()
                .unwrap();
            assert!(
                listing.status.success(),
                "{}",
                String::from_utf8_lossy(&listing.stderr)
            );
            assert_eq!(
                listing
                    .stdout
                    .split(|&b| b == b'\n')
                    .filter(|line| !line.is_empty())
                    .count(),
                80
            );
        }
        // A long library name can cross the same boundary with a short
        // output directory and short compiler-generated object names.
        use std::os::windows::ffi::OsStrExt;
        let name = "z".repeat(257 - temp.path().as_os_str().encode_wide().count() - 6);
        build.objects(&objects).try_compile(&name).unwrap();
        let archive = temp.path().join(format!("lib{name}.a"));
        assert_eq!(archive.as_os_str().encode_wide().count(), 257);
        assert!(archive.is_file());
        assert!(!temp.path().join(format!("lib{name}.a.rsp")).exists());
    }

    #[test]
    fn large_msvc_object_lists_use_one_command_file() {
        for program in ["lib", "LLVM-LIB"] {
            let test = support::Test::msvc();
            if program != "lib" {
                test.shim(program);
            }
            let names: Vec<_> = (0..3)
                .map(|i| format!("{i}-space ; 测试-{}.obj", "x".repeat(1500)))
                .collect();
            let objects: Vec<_> = names.iter().map(|name| test.td.path().join(name)).collect();
            test.gcc()
                .archiver(test.td.path().join(format!("{program}.exe")))
                .object("Cargo.toml")
                .object("Ole32.lib")
                .try_create_archive("foo", &objects)
                .unwrap();

            let response = test.td.path().join("libfoo.a.rsp");
            let command = test.cmd(0);
            assert_eq!(
                command.cwd.canonicalize().unwrap(),
                test.td.path().canonicalize().unwrap()
            );
            command.must_have(format!("@{}", response.display()));
            assert_eq!(
                response_text(&response),
                names
                    .iter()
                    .map(|name| format!("\"{name}\"\r\n"))
                    .collect::<String>()
                    + &format!(
                        "\"{}\"\r\n\"Ole32.lib\"\r\n",
                        std::env::current_dir()
                            .unwrap()
                            .join("Cargo.toml")
                            .display()
                    )
            );
            assert!(!test.td.path().join("out1").exists());
            assert!(test.td.path().join("foo.lib").is_file());
        }
    }

    #[test]
    fn command_files_preserve_windows_path_code_units() {
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStringExt;

        let test = support::Test::msvc();
        let mut path = vec![b'x' as u16; 4100];
        path.push(0xd800); // An unpaired surrogate cannot pass through a Rust String.
        path.extend(".obj".encode_utf16());
        let name = OsString::from_wide(&path);
        test.gcc().try_create_archive("foo", [name]).unwrap();
        let bytes = std::fs::read(test.td.path().join("libfoo.a.rsp")).unwrap();
        let wide: Vec<_> = bytes
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        let expected: Vec<_> = [0xfeff, b'"' as u16]
            .into_iter()
            .chain(path)
            .chain([b'"' as u16, b'\r' as u16, b'\n' as u16])
            .collect();
        assert_eq!(wide, expected);
    }

    #[test]
    fn command_files_preserve_user_flags_and_working_directory() {
        let test = support::Test::msvc();
        let objects: Vec<_> = (0..3)
            .map(|i| test.td.path().join(format!("{i}{}.obj", "x".repeat(1500))))
            .collect();
        test.gcc()
            .ar_flag("/ignore:4006")
            .try_create_archive("foo", &objects)
            .unwrap();
        let response = test.td.path().join("libfoo.a.rsp");
        let command = test.cmd(0);
        assert_eq!(command.cwd, std::env::current_dir().unwrap());
        command.must_have("/ignore:4006").must_not_have("-nologo");
        assert_eq!(
            response_text(&response),
            objects
                .iter()
                .map(|path| format!("\"{}\"\r\n", path.display()))
                .collect::<String>()
        );
    }

    #[test]
    fn explicit_command_files_are_not_nested() {
        let test = support::Test::msvc();
        let names = [
            format!("{}.obj", "x".repeat(3000)),
            "@provided.rsp".into(),
            format!("{}.obj", "y".repeat(3000)),
        ];
        test.gcc().try_create_archive("foo", &names).unwrap();
        test.cmd(0).must_have("@provided.rsp");
        test.cmd(1).must_have(&names[2]);
        assert!(!test.td.path().join("libfoo.a.rsp").exists());
    }

    #[test]
    fn command_file_write_errors_are_reported() {
        let test = support::Test::msvc();
        std::fs::create_dir(test.td.path().join("libfoo.a.rsp")).unwrap();
        let names = ["x".repeat(2500), "y".repeat(2500)];
        assert!(test.gcc().try_create_archive("foo", &names).is_err());
        assert!(!test.td.path().join("out0").exists());
    }

    #[test]
    fn cuda_device_link_is_appended_after_a_command_file_archive() {
        let mut test = support::Test::msvc();
        test.shim("nvcc");
        test.env.set("NVCC", test.td.path().join("nvcc"));
        let names = ["x".repeat(2500), "y".repeat(2500)];
        test.gcc()
            .cuda(true)
            .file("foo.cu")
            .objects(&names)
            .try_compile("foo")
            .unwrap();
        test.cmd(1).must_have(format!(
            "@{}",
            test.td.path().join("libfoo.a.rsp").display()
        ));
        test.cmd(2).must_have("--device-link");
        // The final LIB call keeps the archive and adds only the device-link object.
        test.cmd(3)
            .must_have(test.td.path().join("libfoo.a"))
            .must_have("foo_dlink.o");
    }

    #[cfg(target_arch = "x86_64")]
    #[test]
    fn native_msvc_large_archive_links_all_members() {
        let _env = support::GlobalEnv::lock();
        let temp = tempfile::tempdir().unwrap();
        let dir = temp.path().join("space ; 测试");
        std::fs::create_dir(&dir).unwrap();
        let mut build = cc::Build::new();
        build
            .host("x86_64-pc-windows-msvc")
            .target("x86_64-pc-windows-msvc")
            .out_dir(&dir)
            .opt_level(0)
            .debug(false)
            .inherit_rustflags(false)
            .cargo_metadata(false);
        let compiler = build.get_compiler();
        if !compiler.is_like_msvc() || compiler.is_like_clang_cl() {
            return;
        }
        // Match the compiler's toolset even if the user's AR selects another tool.
        build.archiver(compiler.path().with_file_name("lib.exe"));
        // Enough real, distinct members to exceed Windows' command-line limit.
        for i in 0..200 {
            let source = dir.join(format!("member-{i:03}-{}.c", "x".repeat(150)));
            std::fs::write(&source, format!("int member_{i}(void) {{ return {i}; }}\n")).unwrap();
            build.file(source);
        }
        let objects = build.try_compile_intermediates().unwrap();
        assert!(
            objects
                .iter()
                .map(|p| p.file_name().unwrap().len())
                .sum::<usize>()
                > 32767
        );
        let library = build.try_create_archive("members", &objects).unwrap();
        assert!(dir.join("libmembers.a.rsp").is_file());
        let archiver = build.get_archiver();
        let listing = std::process::Command::new(archiver.get_program())
            .args(["/nologo", "/list"])
            .arg(&library)
            .output()
            .unwrap();
        assert!(listing.status.success());
        assert_eq!(
            listing
                .stdout
                .split(|&b| b == b'\n')
                .filter(|line| !line.is_empty())
                .count(),
            200
        );

        let mut source = String::new();
        for i in 0..200 {
            source.push_str(&format!("int member_{i}(void);\n"));
        }
        source.push_str("int main(void) { return (");
        for i in 0..200 {
            if i > 0 {
                source.push('+');
            }
            source.push_str(&format!("member_{i}()"));
        }
        source.push_str(" == 19900) ? 0 : 1; }\n");
        let main = dir.join("main.c");
        std::fs::write(&main, source).unwrap();
        let main_obj = dir.join("main.obj");
        assert!(compiler
            .to_command()
            .arg("/c")
            .arg("/GS-")
            .arg(&main)
            .arg(format!("/Fo{}", main_obj.display()))
            .status()
            .unwrap()
            .success());
        let link = Path::new(archiver.get_program()).with_file_name("link.exe");
        let exe = dir.join("check.exe");
        assert!(std::process::Command::new(link)
            .args([
                "/nologo",
                "/nodefaultlib",
                "/entry:main",
                "/subsystem:console"
            ])
            .arg(format!("/out:{}", exe.display()))
            .arg(main_obj)
            .arg(library)
            .status()
            .unwrap()
            .success());
        assert!(std::process::Command::new(exe).status().unwrap().success());
    }
}
