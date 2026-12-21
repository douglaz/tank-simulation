use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

use tank_harness::experiment::{run_experiment, Manifest};

const USAGE: &str = "Usage: tank_experiment run FILE --out DIR";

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
    match args {
        [command, manifest, flag, output] if command == "run" && flag == "--out" => {
            run_experiment(Manifest::read(Path::new(manifest))?, Path::new(output))
        }
        _ => Err(USAGE.into()),
    }
}
