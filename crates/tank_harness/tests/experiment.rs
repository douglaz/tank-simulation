use std::fs;
use std::process::Command;

use tank_core::systems::chemistry::solve_carbonate_equilibrium;
use tank_core::TankState;
use tank_harness::experiment::{run_experiment, Manifest};

#[path = "../src/directory_check.rs"]
mod directory_check;
#[path = "../src/test_support.rs"]
mod test_support;

#[test]
fn tiny_manifest_replays_and_refuses_invalid_parameter() {
    let directory = test_support::fixture_dir_in(env!("CARGO_TARGET_TMPDIR"));
    let root = directory.path();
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
}

#[test]
fn csv_and_metrics_pair_ph_with_molecular_co2() {
    let directory = test_support::fixture_dir_in(env!("CARGO_TARGET_TMPDIR"));
    let root = directory.path();
    let manifest = root.join("co2.toml");
    let quantities = ["ph", "co2_mg_c_per_l"];
    let mut text = String::from(
        "version = 1\nscenario = \"nano_cycle\"\nseeds = [3]\nduration_days = 1\n\
         sample_every_hours = 1\n[[studies]]\nname = \"baseline\"\nkind = \"grid\"\n",
    );
    for quantity in quantities {
        for statistic in ["min", "max", "final"] {
            text += &format!("[[metrics]]\nmetric = \"{statistic}_{quantity}\"\n");
        }
    }
    fs::write(&manifest, text).unwrap();
    let out = root.join("runs");
    assert!(run_experiment(Manifest::read(&manifest).unwrap(), &out, None).unwrap());

    let csv = fs::read_to_string(out.join("timeseries/0000-seed-3.csv")).unwrap();
    let header: Vec<_> = csv.lines().next().unwrap().split(',').collect();
    let column = |name: &str| -> Vec<f64> {
        let index = header.iter().position(|field| *field == name).unwrap();
        csv.lines()
            .skip(1)
            .map(|line| line.split(',').nth(index).unwrap().parse().unwrap())
            .collect()
    };
    let read_json = |name| -> serde_json::Value {
        serde_json::from_slice(&fs::read(out.join(name)).unwrap()).unwrap()
    };

    let resolved = read_json("manifest.resolved.json");
    let initial = &resolved["resolved"]["inputs"]["configurations"][0]["initial_state"];
    let initial: TankState = serde_json::from_value(initial.clone()).unwrap();
    let expected = solve_carbonate_equilibrium(
        initial.water.dissolved_inorganic_carbon_mg_c_total,
        initial.water.alkalinity_meq_total,
        initial.water.temperature_c,
        initial.water_volume_l(),
    );
    assert_eq!(column("ph")[0], expected.ph);
    assert_eq!(
        column("co2_mg_c_per_l")[0],
        expected.co2_aq_mmol_per_l * 12.0
    );

    let results = read_json("results.json");
    for quantity in quantities {
        let values = column(quantity);
        assert_eq!(values.len(), 25);
        for (statistic, expected) in [
            ("min", values.iter().copied().fold(f64::INFINITY, f64::min)),
            (
                "max",
                values.iter().copied().fold(f64::NEG_INFINITY, f64::max),
            ),
            ("final", values[24]),
        ] {
            let metric = format!("{statistic}_{quantity}");
            let actual = &results[0]["metrics"][&metric]["value"];
            assert_eq!(actual.as_f64(), Some(expected), "{metric}");
        }
    }
}

#[test]
fn sensitivity_uses_exact_fill_ratio_at_stocking_boundary() {
    let directory = test_support::fixture_dir_in(env!("CARGO_TARGET_TMPDIR"));
    let root = directory.path();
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
}

/// The reading beside the shipped reports names what leads each table today.
#[test]
fn the_sensitivity_reading_names_the_first_two_of_each_table() {
    let docs = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/experiments/");
    let [report, reading] = ["sensitivity.md", "README.md"]
        .map(|name| std::fs::read_to_string(format!("{docs}{name}")).unwrap());
    let tables: Vec<_> = report.split("### Sensitivity of ").skip(1).collect();
    assert_eq!(tables.len(), 3);
    for table in tables {
        let metric = table.lines().next().unwrap();
        let rows = table.lines().filter(|line| line.starts_with("| `"));
        let mut leaders: Vec<_> = rows.map(|row| row.split(" | ").next().unwrap()).collect();
        leaders.dedup();
        let expected = format!("| {metric} {} {} |", leaders[0], leaders[1]);
        assert!(reading.contains(&expected), "missing: {expected}");
    }
}
