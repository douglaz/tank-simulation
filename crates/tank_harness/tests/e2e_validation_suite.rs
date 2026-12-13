//! Literature-backed validation suite (tanksim-6e5.7.3).
//!
//! Run all probes:   `cargo test --test e2e_validation_suite`
//! Verbose traces:   `TANK_E2E_VERBOSE=1 cargo test --test e2e_validation_suite -- --nocapture`
//! Summary only:     `cargo test --test e2e_validation_suite validation_suite_summary -- --nocapture`

#[test]
fn vs01_cycling_timeline() -> Result<(), Box<dyn std::error::Error>> {
    tank_harness::validation_suite::vs01_cycling_timeline()
}

#[test]
fn vs02_aeration_effects() -> Result<(), Box<dyn std::error::Error>> {
    tank_harness::validation_suite::vs02_aeration_effects()
}

#[test]
fn vs03_day_night_ph_swing() -> Result<(), Box<dyn std::error::Error>> {
    tank_harness::validation_suite::vs03_day_night_ph_swing()
}

#[test]
fn vs04_source_water_differentiation() -> Result<(), Box<dyn std::error::Error>> {
    tank_harness::validation_suite::vs04_source_water_differentiation()
}

#[test]
fn vs05_shrimp_breeding_thermal_window() -> Result<(), Box<dyn std::error::Error>> {
    tank_harness::validation_suite::vs05_shrimp_breeding_thermal_window()
}

#[test]
fn vs06_algae_plant_competition() -> Result<(), Box<dyn std::error::Error>> {
    tank_harness::validation_suite::vs06_algae_plant_competition()
}

#[test]
fn vs07_nitrate_removal_denitrification() -> Result<(), Box<dyn std::error::Error>> {
    tank_harness::validation_suite::vs07_nitrate_removal_denitrification()
}

#[test]
fn vs08_stocking_density_crash() -> Result<(), Box<dyn std::error::Error>> {
    tank_harness::validation_suite::vs08_stocking_density_crash()
}

#[test]
fn validation_suite_summary() {
    tank_harness::validation_suite::validation_suite_summary();
}

/// Default calibration observations and bounds captured at 52f3d4b. Compare
/// every field while excluding timestamps and run-local artifact paths.
#[test]
fn w0_behavior_neutral() -> Result<(), Box<dyn std::error::Error>> {
    use tank_harness::calibration::CheckStatus;
    let baseline: Vec<serde_json::Value> = serde_json::from_str(include_str!("w0_baseline.json"))?;
    let report = tank_harness::validation_suite::run_calibration_suite("default")?;
    assert_eq!(report.scenarios.len(), 8);
    let mut expected = baseline.iter();
    for scenario in report.scenarios {
        for checkpoint in scenario.checkpoints {
            for field in checkpoint.fields {
                let row = expected.next().expect("unexpected calibration field");
                let actual = field.observed.expect("finite observation");
                let reference = row[8].as_f64().unwrap();
                assert_eq!(
                    &serde_json::json!([
                        scenario.scenario_id,
                        scenario.status,
                        checkpoint.label,
                        checkpoint.status,
                        field.field,
                        field.status,
                        field.envelope_min,
                        field.envelope_max,
                        reference
                    ]),
                    row
                );
                assert_ne!(field.status, CheckStatus::Fail);
                assert!(field.envelope_min.is_none_or(|min| actual >= min));
                assert!(field.envelope_max.is_none_or(|max| actual <= max));
                assert!(
                    (actual - reference).abs() <= (1e-9 * reference.abs()).max(1e-12),
                    "observed {actual} for {row}"
                );
            }
        }
    }
    assert!(expected.next().is_none(), "missing calibration fields");
    Ok(())
}
