use std::path::{Path, PathBuf};
use std::{error::Error, fs, io};

#[cfg(unix)]
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};

use tank_harness::calibration::CalibrationReport;
use tank_harness::{validation_suite::run_calibration_suite, ARTIFACT_ROOT_ENV};

struct Args {
    output_dir: PathBuf,
    parameter_set: String,
    compare_to: Option<PathBuf>,
}

fn main() {
    if let Err(err) = run() {
        eprintln!("calibration_report: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn Error>> {
    let args = parse_args()?;
    let previous = args
        .compare_to
        .map(|path| -> Result<CalibrationReport, Box<dyn Error>> {
            Ok(serde_json::from_str(&std::fs::read_to_string(path)?)?)
        })
        .transpose()?;
    private_directory()
        .recursive(true)
        .create(&args.output_dir)?;
    let output_dir = args.output_dir.canonicalize()?;
    // Set the artifact root before any scenario starts. These files belong
    // to the bundle and their links should survive moving that directory.
    let traces = output_dir.join("traces");
    let traces = match private_directory().create(&traces) {
        Ok(()) => traces,
        // Older reports still refer to their original diagnostic files.
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
            let mut builder = tempfile::Builder::new();
            builder.prefix("traces-");
            #[cfg(unix)]
            builder.permissions(fs::Permissions::from_mode(0o700));
            builder.tempdir_in(&output_dir)?.keep()
        }
        Err(error) => return Err(error.into()),
    };
    std::env::set_var(ARTIFACT_ROOT_ENV, traces);
    let mut report = run_calibration_suite(&args.parameter_set)?;
    make_artifact_paths_relative(&mut report, &output_dir);
    let artifacts = report.write_bundle(&args.output_dir)?;

    println!("{}", report.render_text_summary());
    println!("JSON report: {}", artifacts.report_json.display());
    println!("Text summary: {}", artifacts.summary_txt.display());

    if let Some(before) = previous {
        let comparison = before.compare(&report);
        let comparison_artifacts = comparison.write_bundle(&args.output_dir)?;
        println!("{}", comparison.render_text_summary());
        println!(
            "Comparison JSON: {}",
            comparison_artifacts.comparison_json.display()
        );
        println!(
            "Comparison text: {}",
            comparison_artifacts.comparison_txt.display()
        );
    }

    Ok(())
}

fn private_directory() -> fs::DirBuilder {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    builder.mode(0o700);
    builder
}

fn make_artifact_paths_relative(report: &mut CalibrationReport, output_dir: &Path) {
    for scenario in &mut report.scenarios {
        let paths = scenario
            .artifact_path
            .iter_mut()
            .chain(
                scenario
                    .artifacts
                    .iter_mut()
                    .map(|artifact| &mut artifact.path),
            )
            .chain(
                scenario
                    .checkpoints
                    .iter_mut()
                    .filter_map(|point| point.artifact_path.as_mut()),
            );
        for path in paths {
            if let Ok(relative) = Path::new(path).strip_prefix(output_dir) {
                *path = relative.display().to_string();
            }
        }
    }
}

fn parse_args() -> Result<Args, Box<dyn Error>> {
    let mut output_dir = PathBuf::from("artifacts/calibration/latest");
    let mut parameter_set = String::from("default");
    let mut compare_to = None;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--output-dir" => {
                output_dir = PathBuf::from(
                    args.next()
                        .ok_or_else(|| usage_error("--output-dir requires a path"))?,
                );
            }
            "--parameter-set" => {
                parameter_set = args
                    .next()
                    .ok_or_else(|| usage_error("--parameter-set requires a value"))?;
            }
            "--compare-to" => {
                compare_to =
                    Some(PathBuf::from(args.next().ok_or_else(|| {
                        usage_error("--compare-to requires a path")
                    })?));
            }
            "--help" | "-h" => {
                print_usage();
                std::process::exit(0);
            }
            unknown => {
                return Err(usage_error(&format!("unknown argument '{unknown}'")).into());
            }
        }
    }

    Ok(Args {
        output_dir,
        parameter_set,
        compare_to,
    })
}

fn usage_error(message: &str) -> String {
    format!("{message}\n\n{}", usage_text())
}

fn print_usage() {
    println!("{}", usage_text());
}

fn usage_text() -> &'static str {
    "Usage: cargo run -p tank_harness --bin calibration_report -- [--output-dir PATH] [--parameter-set NAME] [--compare-to REPORT_JSON]"
}
