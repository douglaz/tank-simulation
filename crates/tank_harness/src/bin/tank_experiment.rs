use std::error::Error;
use std::num::NonZeroUsize;
use std::path::Path;
use std::process::ExitCode;

use tank_harness::experiment::{run_experiment, Manifest};

const USAGE: &str = "Usage: tank_experiment run FILE --out DIR [--threads N]";

fn main() -> ExitCode {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() == 1 && (args[0] == "--help" || args[0] == "-h") {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    match run(&args) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => {
            eprintln!("tank_experiment: see results.json for failed runs or expectations");
            ExitCode::FAILURE
        }
        Err(error) => {
            eprintln!("tank_experiment: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[std::ffi::OsString]) -> Result<bool, Box<dyn Error>> {
    let [command, manifest, flag, output, rest @ ..] = args else {
        return Err(USAGE.into());
    };
    if command != "run" || flag != "--out" {
        return Err(USAGE.into());
    }
    let threads = match rest {
        [] => None,
        [flag, threads] if flag == "--threads" => Some(
            threads
                .to_str()
                .ok_or("threads must be a positive integer")?
                .parse::<NonZeroUsize>()?,
        ),
        _ => return Err(USAGE.into()),
    };
    run_experiment(
        Manifest::read(Path::new(manifest))?,
        Path::new(output),
        threads,
    )
}
