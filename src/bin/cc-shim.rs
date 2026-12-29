//! This bin target is only used for this crate's tests.
//! It is not intended for users and is not published with the library code to crates.io.

#![cfg_attr(test, allow(dead_code))]
#![allow(clippy::disallowed_methods)]

use std::env;
use std::fs::{File, OpenOptions};
use std::io::{self, prelude::*};
use std::path::PathBuf;
use std::process::ExitCode;

/// Test-only environment variable naming a directory to record invocations in.
///
/// The program and its arguments are written to the first `out{i}` in it that
/// does not exist yet, so a test reads the `i`-th invocation back with
/// `Test::cmd(i)`. `Test::gcc()` sets this through `Build::env`, and the
/// compile and archive commands that a build actually runs inherit it.
const OUT_DIR: &str = "CC_SHIM_OUT_DIR";

/// Test-only environment variable naming an explicit `PATH`-separated list of
/// files to record invocations in, the first that does not exist yet winning.
///
/// cc sets this on its own probing invocations by renaming the dedicated
/// `CC_SHIM_OUT_FILES_FOR_*` variable for the class of probe it is about to
/// spawn, and clears [`OUT_DIR`] for them at the same time. Which probes run at
/// all depends on the compiler, the target and cc's internal caching, so a test
/// opts one class in by name; every probe it did not ask about records nothing
/// and cannot shift the `out{i}` numbering of the invocations it is asserting
/// on. See `set_probe_env` in `src/command_helpers.rs`.
const OUT_FILES: &str = "CC_SHIM_OUT_FILES";

/// Test-only environment variable holding what to print for a probe.
///
/// cc sets this on one class of its probing invocations, renamed from the
/// dedicated `CC_SHIM_STDOUT_FOR_*` variable the same way as [`OUT_FILES`], so a
/// test can answer that probe without changing what the others see.
const STDOUT: &str = "CC_SHIM_STDOUT";

/// Create the file this invocation should record its arguments in, if any.
///
/// With the `parallel` feature several compile commands start at once and look
/// for a free file at the same time. Each candidate is created with
/// `create_new`, so when two invocations pick the same one, only one gets it
/// and the other moves on to the next instead of overwriting its record.
fn create_out_file(program: &str) -> Option<(PathBuf, File)> {
    let files = env::var_os(OUT_FILES);
    let candidates: Box<dyn Iterator<Item = PathBuf>> = if let Some(files) = &files {
        Box::new(env::split_paths(files).filter(|file| !file.as_os_str().is_empty()))
    } else {
        let out_dir = PathBuf::from(env::var_os(OUT_DIR)?);
        Box::new((0..).map(move |i| out_dir.join(format!("out{i}"))))
    };

    for candidate in candidates {
        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&candidate)
        {
            Ok(f) => return Some((candidate, f)),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => panic!(
                "{}: can't create candidate: {}, error: {}",
                program,
                candidate.display(),
                e
            ),
        }
    }

    panic!(
        "{}: every file named by {} has already been written to: {:?}",
        program, OUT_FILES, files
    )
}

/// Record the program the shim runs as, the directory it runs in, then the args
/// passed to it, if this invocation records at all.
fn record(program: &str, args: &[String]) {
    let Some((candidate, f)) = create_out_file(program) else {
        return;
    };
    let mut f = io::BufWriter::new(f);

    (|| {
        writeln!(f, "{program}")?;
        writeln!(f, "{}", env::current_dir()?.display())?;
        for arg in args {
            writeln!(f, "{arg}")?;
        }

        f.flush()?;

        let mut f = f.into_inner()?;
        f.flush()?;
        f.sync_all()
    })()
    .unwrap_or_else(|e| {
        panic!(
            "{}: can't write to candidate: {}, error: {}",
            program,
            candidate.display(),
            e
        )
    });
}

fn main() -> ExitCode {
    let argv = env::args().collect::<Vec<_>>();
    let (program, args) = argv.split_first().expect("Unexpected empty args");

    record(program, args);

    // Answer an ar version probe only if it can read the command file.
    if let [arg] = args {
        if let (Some(path), Some(stdout)) = (arg.strip_prefix('@'), env::var_os(STDOUT)) {
            assert_eq!(std::fs::read(path).unwrap(), b"\\--version\n");
            print!("{}", stdout.to_string_lossy());
            return ExitCode::SUCCESS;
        }
    }

    // Compiler family detection preprocesses a probe file with `-E` and reads
    // the family out of the expansion. The shim is not a preprocessor and
    // cannot answer that, so it declines and cc falls back to deducing the
    // family from the compiler's name, which is what every test here expects.
    //
    // This used to happen by accident: detection ran with a fresh environment,
    // so the shim panicked on the missing `CC_SHIM_OUT_DIR` instead. It is
    // spelled out now that detection runs in the environment the compile
    // commands run in and reaches the shim on purpose. A test can still answer
    // one class of probe with `CC_SHIM_STDOUT`.
    if args.iter().any(|a| a.as_str() == "-E") {
        if let Some(stdout) = env::var_os(STDOUT) {
            print!("{}", stdout.to_string_lossy());
            return ExitCode::SUCCESS;
        }
        eprintln!("{program}: the shim cannot preprocess");
        return ExitCode::FAILURE;
    }

    if program.starts_with("clang") {
        // Validate that we got no `-?` without a preceding `--driver-mode=cl`. Compiler family
        // detection depends on this.
        if let Some(cl_like_help_option_idx) = args.iter().position(|a| a.as_str() == "-?") {
            let has_cl_clang_driver_before_cl_like_help_option = args
                .iter()
                .take(cl_like_help_option_idx)
                .rev()
                .find_map(|a| a.strip_prefix("--driver-mode="))
                == Some("cl");
            if has_cl_clang_driver_before_cl_like_help_option {
                return ExitCode::SUCCESS;
            } else {
                eprintln!(
                    "Found `-?` argument, but it was not preceded by a `--driver-mode=cl` argument."
                );
                return ExitCode::FAILURE;
            }
        }
    }

    // Allow tests to make the shim fail when a specific arg is present.
    if let Ok(fail_arg) = env::var("CC_SHIM_FAIL_IF_ARG") {
        if args.iter().any(|a| a.as_str() == fail_arg) {
            if let Ok(message) = env::var("CC_SHIM_FAILURE_STDERR") {
                eprint!("{message}");
            } else {
                eprintln!("{program}: simulated failure for arg '{fail_arg}'");
            }
            return ExitCode::FAILURE;
        }
    }

    // Allow tests to make the shim reject a host compiler flag that is not
    // passed after `-Xcompiler`, as nvcc rejects options it doesn't know.
    if let Ok(host_arg) = env::var("CC_SHIM_FAIL_IF_ARG_WITHOUT_XCOMPILER") {
        if args
            .iter()
            .enumerate()
            .any(|(i, a)| *a == host_arg && (i == 0 || args[i - 1] != "-Xcompiler"))
        {
            eprintln!("{program}: simulated failure for arg '{host_arg}' without -Xcompiler");
            return ExitCode::FAILURE;
        }
    }

    // Allow tests to make the shim print a diagnostic and still succeed.
    if let Ok(message) = env::var("CC_SHIM_STDERR") {
        eprintln!("{program}: {message}");
    }

    // Create a file used by some tests. Only the invocations a build actually
    // performs are asked to do this; probes are not archiving anything.
    if let Some(out_dir) = env::var_os(OUT_DIR) {
        let path = &PathBuf::from(out_dir).join("libfoo.a");
        File::create(path).unwrap_or_else(|e| {
            panic!(
                "{}: can't create libfoo.a: {}, error: {}",
                program,
                path.display(),
                e
            )
        });
    }

    ExitCode::SUCCESS
}
