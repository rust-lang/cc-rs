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
