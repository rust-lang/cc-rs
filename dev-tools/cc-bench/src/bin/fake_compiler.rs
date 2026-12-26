//! A fake compiler used only by the benchmarks of this crate.
//! Its sleep time and stderr size are tunable through environment variables.

#![allow(clippy::disallowed_methods)]

use std::env;
use std::io::{self, Write};
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

const LINE_WIDTH: usize = 80;

fn main() -> ExitCode {
    let argv = env::args().collect::<Vec<_>>();
    let (_program, args) = argv.split_first().expect("Unexpected empty args");

    if args.iter().any(|a| a.as_str() == "-E") {
        println!("#pragma message \"gcc\"");
        return ExitCode::SUCCESS;
    }

    if !args.iter().any(|a| a.as_str() == "-c") {
        return ExitCode::SUCCESS;
    }

    if let Ok(value) = env::var("FAKE_SLEEP_MS") {
        let ms = value
            .parse::<u64>()
            .expect("FAKE_SLEEP_MS must be a non-negative integer");
        thread::sleep(Duration::from_millis(ms));
    }

    if let Ok(value) = env::var("FAKE_STDERR_BYTES") {
        let size = value
            .parse::<usize>()
            .expect("FAKE_STDERR_BYTES must be a non-negative integer");
        let noise = (0..size)
            .map(|i| {
                if i % LINE_WIDTH == LINE_WIDTH - 1 {
                    b'\n'
                } else {
                    b'x'
                }
            })
            .collect::<Vec<u8>>();
        io::stderr()
            .write_all(&noise)
            .expect("failed to write to stderr");
    }

    ExitCode::SUCCESS
}
