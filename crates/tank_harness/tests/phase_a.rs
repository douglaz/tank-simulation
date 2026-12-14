//! Regression inputs and expected results from 24ecd5b. Keep the historical
//! W0 comparison independent of this milestone's full report comparison.
use serde_json::Value;
use tank_core::{SaveFile, SimulationEngine};

fn close(a: f64, b: f64, path: &str) {
    // In the field's own unit, 1e-12 bounds rounding near zero where a
    // relative error alone would require an exact zero.
    let limit = (1e-9 * a.abs().max(b.abs())).max(1e-12);
    assert!((a - b).abs() <= limit, "{path}: {a} vs {b} (limit {limit})");
}

#[test]
fn calibration_matches_phase_a_base() {
    let expected: Value =
        serde_json::from_str(include_str!("fixtures/phase_a/calibration_report.json")).unwrap();
    let report = tank_harness::validation_suite::run_calibration_suite("default").unwrap();
    let mut actual = serde_json::to_value(report).unwrap();
    actual.as_object_mut().unwrap().remove("generated_at");
    let scenarios = actual["scenarios"].as_array_mut().unwrap();
    assert_eq!(scenarios.len(), 8);
    for (i, s) in scenarios.iter_mut().enumerate() {
        let row = s.as_object_mut().unwrap();
        row.remove("observed_summary");
        row.remove("artifact_path");
        if let Some(Value::Array(artifacts)) = row.get_mut("artifacts") {
            for artifact in artifacts {
                artifact.as_object_mut().unwrap().remove("path");
            }
        }
        for (j, c) in s["checkpoints"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .enumerate()
        {
            c.as_object_mut().unwrap().remove("artifact_path");
            for (k, f) in c["fields"].as_array_mut().unwrap().iter_mut().enumerate() {
                f.as_object_mut().unwrap().remove("detail");
                let field = f["field"].as_str().unwrap();
                // The report stores integer observations as f64 too.
                if field.ends_with("_count")
                    || field.ends_with("_population")
                    || matches!(field, "cool_complete_cycles" | "cool_minus_warm_offspring")
                {
                    continue;
                }
                let reference =
                    &expected["scenarios"][i]["checkpoints"][j]["fields"][k]["observed"];
                close(
                    reference.as_f64().unwrap(),
                    f["observed"].as_f64().unwrap(),
                    field,
                );
                f["observed"] = reference.clone();
            }
        }
    }
    // Everything else is exact, including bounds, counts, statuses and metadata.
    assert_eq!(actual, expected);
}

fn compare_state(base: &Value, actual: &Value, path: &str) {
    match (base, actual) {
        (Value::Object(a), Value::Object(b)) => {
            assert_eq!(a.len(), b.len(), "{path}");
            for (key, v) in a {
                compare_state(v, &b[key], &format!("{path}/{key}"));
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "{path}");
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                compare_state(x, y, &format!("{path}/{i}"));
            }
        }
        (Value::Number(a), Value::Number(b)) if a.is_f64() && b.is_f64() => {
            close(a.as_f64().unwrap(), b.as_f64().unwrap(), path)
        }
        _ => assert_eq!(base, actual, "{path}"),
    }
}

#[test]
fn legacy_state_matches_phase_a_base() {
    // Seed 7315, medium_planted after 72 h, six scalar pools and saved N:C 0.37.
    let input = include_str!("fixtures/phase_a/legacy.json");
    let expected = serde_json::from_str(include_str!("fixtures/phase_a/loaded.json")).unwrap();
    let engine = SaveFile::from_json(input).unwrap().into_engine().unwrap();
    compare_state(
        &expected,
        &serde_json::to_value(engine.full_state()).unwrap(),
        "state",
    );
    let original: Value = serde_json::from_str(input).unwrap();
    assert_eq!(
        serde_json::to_value(engine.queued_actions()).unwrap(),
        original["queued_actions"]
    );
}
