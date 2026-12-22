use std::{error::Error, io, path::Path};

#[path = "tank_observations/evaluation.rs"]
mod evaluation;

fn main() {
    if let Err(err) = run() {
        eprintln!("tank_observations: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let output = match args.as_slice() {
        [command, path] if command == "check" => {
            let data = tank_harness::observations::Observations::load(Path::new(path))?;
            format!("{} samples\n", data.samples().len())
        }
        [command, directory, revision] if command == "predict" || command == "startup-predict" => {
            let revision = revision.to_str().ok_or("engine revision must be UTF-8")?;
            let predictions = evaluation::predict(Path::new(directory), revision, command == "startup-predict")?;
            serde_json::to_string_pretty(&predictions)? + "\n"
        }
        [command, directory, historical] if command == "report" => {
            let historical = serde_json::from_reader(std::fs::File::open(historical)?)?;
            evaluation::report(Path::new(directory), &historical)?
        }
        [command, directory, historical] if command == "startup-report" => {
            let historical = serde_json::from_reader(std::fs::File::open(historical)?)?;
            evaluation::startup_report(Path::new(directory), &historical)?
        }
        _ => return Err(
            "usage: tank_observations check FILE | predict OBS_DIR ENGINE_REVISION | report OBS_DIR PRE_M5_JSON | startup-predict OBS_DIR ENGINE_REVISION | startup-report OBS_DIR M6_JSON"
                .into(),
        ),
    };
    use io::Write;
    io::stdout().lock().write_all(output.as_bytes())?;
    Ok(())
}
