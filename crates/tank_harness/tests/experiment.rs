use std::fs;
use std::path::PathBuf;
use std::process::Command;

use tank_harness::experiment::{run_experiment, Manifest};

fn experiment_directory() -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "experiment-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&root).unwrap();
    root
}

#[test]
fn tiny_manifest_replays_and_refuses_invalid_parameter() {
    let root = experiment_directory();
    let manifest = root.join("tiny.toml");
    let out = root.join("valid");
    let tiny = format!(
        "nitrogen_substeps = 8\n{}",
        include_str!("fixtures/experiments/tiny.toml")
    );
    fs::write(&manifest, &tiny).unwrap();

    let run = |manifest: &std::path::Path, out: &std::path::Path, threads: &str| {
        Command::new(env!("CARGO_BIN_EXE_tank_experiment"))
            .arg("run")
            .arg(manifest)
            .arg("--out")
            .arg(out)
            .args(["--threads", threads])
            .output()
            .unwrap()
    };
    let output = run(&manifest, &out, "1");
    assert!(output.status.success(), "{:?}", output);
    assert_eq!(fs::read_dir(out.join("timeseries")).unwrap().count(), 4);
    let csv = fs::read_to_string(out.join("timeseries/0000-seed-3.csv")).unwrap();
    assert_eq!(csv.lines().count(), 6);
    assert!(csv.lines().last().unwrap().starts_with("24,"));

    let results: serde_json::Value =
        serde_json::from_slice(&fs::read(out.join("results.json")).unwrap()).unwrap();
    for row in results.as_array().unwrap() {
        assert_eq!(row["diagnostics"]["replay_checkpoints_passed"], 3);
    }

    let json = root.join("tiny.json");
    let toml: toml::Value = toml::from_str(&tiny).unwrap();
    fs::write(&json, serde_json::to_vec(&toml).unwrap()).unwrap();
    let resolved: serde_json::Value =
        serde_json::from_slice(&fs::read(out.join("manifest.resolved.json")).unwrap()).unwrap();
    assert_eq!(resolved["resolved"]["inputs"]["nitrogen_substeps"], 8);
    let parallel = root.join("parallel");
    let output = run(&json, &parallel, "2");
    assert!(output.status.success(), "{output:?}");
    let mut files = vec![
        "manifest.resolved.json".into(),
        "results.json".into(),
        "report.md".into(),
    ];
    files.extend(fs::read_dir(out.join("timeseries")).unwrap().map(|entry| {
        entry
            .unwrap()
            .path()
            .strip_prefix(&out)
            .unwrap()
            .to_path_buf()
    }));
    for file in files {
        assert_eq!(
            fs::read(out.join(&file)).unwrap(),
            fs::read(parallel.join(&file)).unwrap(),
            "{file:?}"
        );
    }

    fs::write(
        &manifest,
        tiny.replace(
            "RemoveShrimp = { count = 3 }",
            "RemoveShrimp = { count = 4 }",
        ),
    )
    .unwrap();
    let failed = root.join("failed");
    assert!(!run(&manifest, &failed, "2").status.success());
    let results: serde_json::Value =
        serde_json::from_slice(&fs::read(failed.join("results.json")).unwrap()).unwrap();
    assert_eq!(results.as_array().unwrap().len(), 4);
    for row in results.as_array().unwrap() {
        assert_eq!(row["passed"], false);
        assert_eq!(row["failure"]["step"], "queue action");
        assert_eq!(row["failure"]["hour"], 11);
    }

    fs::write(&manifest, tiny.replace("2200.0", "-1.0")).unwrap();
    let invalid = root.join("invalid");
    let output = run(&manifest, &invalid, "2");
    assert!(!output.status.success());
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("filter_media_area_cm2"));
    assert!(!invalid.exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn sensitivity_uses_exact_fill_ratio_at_stocking_boundary() {
    let root = experiment_directory();
    let manifest = root.join("stocking.toml");
    fs::write(
        &manifest,
        r#"
version = 1
scenario = "nano_cycle"
seeds = [3]
duration_days = 1
sample_every_hours = 24

[parameters]
auto_stock_shrimp = true
size_scale = 1.363929566919781

[[studies]]
name = "stocking"
kind = "sensitivity"
parameters = ["fill_ratio"]
percent = [-10.00000000000001, -10]

[[metrics]]
metric = "final_adult_shrimp_count"
"#,
    )
    .unwrap();
    let out = root.join("runs");
    assert!(run_experiment(Manifest::read(&manifest).unwrap(), &out, None).unwrap());

    let read_json = |name| -> serde_json::Value {
        serde_json::from_slice(&fs::read(out.join(name)).unwrap()).unwrap()
    };
    let resolved = read_json("manifest.resolved.json");
    let variant = &resolved["resolved"]["inputs"]["configurations"][1];
    assert_eq!(variant["initial_state"]["animal"]["adult"]["count"], 3);
    let exact = 1.0 - 10.00000000000001 / 100.0;
    let results = read_json("results.json");
    for value in [
        &variant["sensitivity"]["value"],
        &variant["varied"]["fill_ratio"],
        &variant["parameters"]["fill_ratio"],
        &results[1]["parameters"]["fill_ratio"],
    ] {
        assert_eq!(value.as_f64(), Some(exact));
    }
    // Both variants would shorten to 0.9, so each keeps its exact value.
    let report = fs::read_to_string(out.join("report.md")).unwrap();
    assert!(
        report.contains(&format!("`fill_ratio={exact}`")),
        "{report}"
    );
    assert!(report.contains("`fill_ratio=0.9`"), "{report}");
    fs::remove_dir_all(root).unwrap();
}
