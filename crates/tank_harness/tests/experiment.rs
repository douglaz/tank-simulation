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

    let run = |out: &std::path::Path| {
        Command::new(env!("CARGO_BIN_EXE_tank_experiment"))
            .arg("run")
            .arg(&manifest)
            .arg("--out")
            .arg(out)
            .output()
            .unwrap()
    };
    let output = run(&out);
    assert!(output.status.success(), "{:?}", output);
    assert_eq!(fs::read_dir(out.join("timeseries")).unwrap().count(), 4);
    let csv = fs::read_to_string(out.join("timeseries/0000-seed-3.csv")).unwrap();
    assert_eq!(csv.lines().count(), 6);
    assert!(csv.lines().last().unwrap().starts_with("24,"));

    fs::write(&manifest, tiny.replace("2200.0", "-1.0")).unwrap();
    let invalid = root.join("invalid");
    let output = run(&invalid);
    assert!(!output.status.success());
    assert!(String::from_utf8(output.stderr)
        .unwrap()
        .contains("filter_media_area_cm2"));
    assert!(!invalid.exists());
    fs::remove_dir_all(root).unwrap();
}
