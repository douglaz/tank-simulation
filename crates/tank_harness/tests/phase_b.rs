//! Compare the current calibration and the preserved Phase A save fixture.
use serde_json::Value;
use tank_core::{
    budget_helpers::{step_and_inspect, Element},
    phosphorus_budget_components, Engine, PlayerAction, SaveFile, SimError, SimSeed,
    SimulationEngine,
};

fn close(a: f64, b: f64, path: &str) {
    // In the field's own unit, 1e-12 bounds rounding near zero where a
    // relative error alone would require an exact zero.
    let limit = (1e-9 * a.abs().max(b.abs())).max(1e-12);
    assert!((a - b).abs() <= limit, "{path}: {a} vs {b} (limit {limit})");
}

#[test]
fn phosphate_series_closes_after_feed() -> Result<(), SimError> {
    let mut state = tank_scenarios::seeded_state(SimSeed(7315), "medium_planted").unwrap();
    state.process_params.feed_n_to_c_ratio = 0.37;
    let mut engine = Engine::from_parts(state, vec![PlayerAction::Feed { grams: 0.25 }]);
    let initial_p = tank_core::total_phosphorus_mg(engine.full_state());
    let mut elapsed = 0;
    for hour in [1, 12, 24, 48, 72] {
        let budget = step_and_inspect(&mut engine, hour - elapsed)?.budget;
        elapsed = hour;
        let inventory = phosphorus_budget_components(engine.full_state());
        let total: f64 = inventory.iter().map(|part| part.amount_mg).sum();
        close(total, initial_p + 3.45, "whole-tank P inventory");
        assert!(budget.gross_flow(Element::Phosphorus).in_mg > 0.0);
        assert!(budget.gross_flow(Element::Phosphorus).out_mg > 0.0);
        eprintln!(
            "{hour} h: water={} mg P, bed={} mg P",
            inventory[0].amount_mg, inventory[1].amount_mg
        );
    }
    Ok(())
}

#[test]
fn calibration_matches_phase_b_with_recorded_updates() {
    let mut expected: Value = serde_json::from_str(include_str!(
        "../../../docs/traces/v0.7_phase_b/W6b/calibration_report.json"
    ))
    .unwrap();
    // Keep Phase B's bounds and unaffected observations. Record the results
    // of intentional model and fixture changes in a separate overlay.
    let updates: std::collections::BTreeMap<String, Value> =
        serde_json::from_str(include_str!("fixtures/calibration_observations.json")).unwrap();
    for (path, value) in updates {
        assert!(!path.ends_with("envelope_min") && !path.ends_with("envelope_max"));
        *expected.pointer_mut(&path).unwrap() = value;
    }
    normalize_report_metadata(&mut expected);
    let report = tank_harness::validation_suite::run_calibration_suite("default").unwrap();
    let mut actual = serde_json::to_value(report).unwrap();
    normalize_report_metadata(&mut actual);
    let scenarios = actual["scenarios"].as_array_mut().unwrap();
    assert_eq!(scenarios.len(), 8);
    for (i, s) in scenarios.iter_mut().enumerate() {
        for (j, c) in s["checkpoints"]
            .as_array_mut()
            .unwrap()
            .iter_mut()
            .enumerate()
        {
            for (k, f) in c["fields"].as_array_mut().unwrap().iter_mut().enumerate() {
                let field = f["field"].as_str().unwrap();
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

fn normalize_report_metadata(value: &mut Value) {
    match value {
        Value::Object(object) => {
            for key in [
                "generated_at",
                "observed_summary",
                "artifact_path",
                "artifacts",
                "detail",
            ] {
                object.remove(key);
            }
            for child in object.values_mut() {
                normalize_report_metadata(child);
            }
        }
        Value::Array(items) => items.iter_mut().for_each(normalize_report_metadata),
        _ => {}
    }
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
    let mut expected: Value =
        serde_json::from_str(include_str!("fixtures/phase_a/loaded.json")).unwrap();
    let without_nitrifiers = |state: &mut Value| {
        for guild in [
            "ammonia_oxidizer_biomass_g",
            "nitrite_oxidizer_biomass_g",
            "comammox_biomass_g",
        ] {
            state["microbe"][guild] = 0.0.into();
        }
    };
    without_nitrifiers(&mut expected);
    for from_schema in [14, 15] {
        let mut original: Value = serde_json::from_str(input).unwrap();
        if from_schema == 15 {
            original["schema_version"] = 15.into();
            original["state"] = expected.clone();
        }
        without_nitrifiers(&mut original["state"]);
        let mut engine = SaveFile::from_value(original)
            .unwrap()
            .into_engine()
            .unwrap();
        let mut actual = serde_json::to_value(engine.full_state()).unwrap();
        assert_eq!(actual["animal"]["hourly_cold_stress_accum"], 0.0);
        actual["animal"]
            .as_object_mut()
            .unwrap()
            .remove("hourly_cold_stress_accum");
        actual["process_params"]
            .as_object_mut()
            .unwrap()
            .remove("feed_phosphorus_mg_per_g");
        actual["shrimp_params"]
            .as_object_mut()
            .unwrap()
            .remove("body_phosphorus_mg_per_g_wet_mass");
        actual["detritus"]["particulate_organics"]["p_mg"] = 0.0.into();
        for stage in ["adult", "sub_adult", "juvenile"] {
            actual["animal"][stage]["reserve"]["p_mg"] = 0.0.into();
        }
        actual["water"]["ph"] = expected["water"]["ph"].clone();
        actual["water"]["bicarbonate_mg_total"] = expected["water"]["bicarbonate_mg_total"].clone();
        compare_state(&expected, &actual, "state");
        engine.enable_budget_tracking();
        engine.step_hours(1).unwrap();
        assert_eq!(engine.budget_ledger().unwrap().ticks.len(), 1);
    }
    let mut original: Value = serde_json::from_str(input).unwrap();
    without_nitrifiers(&mut original["state"]);
    let engine = SaveFile::from_value(original.clone())
        .unwrap()
        .into_engine()
        .unwrap();
    assert_eq!(
        serde_json::to_value(engine.queued_actions()).unwrap(),
        original["queued_actions"]
    );
}
