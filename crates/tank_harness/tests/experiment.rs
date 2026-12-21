use std::fs;
use std::path::PathBuf;
use std::process::Command;

#[test]
fn tiny_manifest_replays_and_refuses_invalid_parameter() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!(
        "experiment-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(&root).unwrap();
    let manifest = root.join("tiny.toml");
    let out = root.join("valid");
    let tiny = include_str!("fixtures/experiments/tiny.toml");
    fs::write(&manifest, tiny).unwrap();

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
    let toml: toml::Value = toml::from_str(tiny).unwrap();
    fs::write(&json, serde_json::to_vec(&toml).unwrap()).unwrap();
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
