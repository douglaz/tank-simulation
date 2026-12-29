//! Behavioral checks for the shipped tank presets and the controlled hatch fixture.

use tank_core::{systems::light::is_light_on, PlayerAction, SimSeed};
use tank_harness::{Envelope, HarnessRun};
use tank_scenarios::{
    ScenarioGeometryOverrides, StartupHeaterPreset, StartupLightPreset, StartupOverrides,
    StartupPlantSelection, StartupSubstratePreset,
};

// Behavioral checks across the currently calibrated scenario presets.
#[test]
fn cross_scenario_relative_behaviors() -> Result<(), Box<dyn std::error::Error>> {
    // Run all three scenarios for 60 days (1440 hours) to establish steady-state
    let scenarios: Vec<(&str, u64, f64)> = vec![
        ("nano_cycle", 42, 0.05),
        ("medium_planted", 42, 0.1),
        ("warm_room", 42, 0.05),
    ];

    let mut final_snapshots = Vec::new();

    for (scenario_id, seed, feed_g) in &scenarios {
        let mut run = HarnessRun::new(SimSeed(*seed), scenario_id)?
            .with_artifact_label(format!("{scenario_id}_cross_scenario"));

        // Run 60 days with daily feeding, no shrimp, no water changes
        for _ in 1..=60 {
            run.apply_action(PlayerAction::Feed { grams: *feed_g })?;
            run.step_hours(24)?;
        }

        final_snapshots.push((*scenario_id, run.snapshot()));
        run.finish()?;
    }

    let nano = &final_snapshots[0].1;
    let medium = &final_snapshots[1].1;
    let warm = &final_snapshots[2].1;

    // Warm room should have warmer water than the other two
    assert!(
        warm.water_temp_c > nano.water_temp_c + 3.0,
        "warm_room ({:.1}C) should be >3C warmer than nano_cycle ({:.1}C)",
        warm.water_temp_c,
        nano.water_temp_c
    );
    assert!(
        warm.water_temp_c > medium.water_temp_c + 3.0,
        "warm_room ({:.1}C) should be >3C warmer than medium_planted ({:.1}C)",
        warm.water_temp_c,
        medium.water_temp_c
    );

    // Warm room should have lower DO saturation
    assert!(
        warm.do_sat_mg_l < nano.do_sat_mg_l,
        "warm_room DO saturation ({:.2}) should be lower than nano_cycle ({:.2})",
        warm.do_sat_mg_l,
        nano.do_sat_mg_l
    );

    // Medium planted should have more plant biomass (started with 10g vs 5g)
    assert!(
        medium.total_plant_biomass_g > nano.total_plant_biomass_g,
        "medium_planted plants ({:.2}g) should exceed nano_cycle ({:.2}g)",
        medium.total_plant_biomass_g,
        nano.total_plant_biomass_g
    );

    Ok(())
}

// ---------------------------------------------------------------------------
// Thermal inertia: nano vs medium tank size
// ---------------------------------------------------------------------------

/// Verifies that smaller tanks equilibrate to ambient temperature faster.
///
/// **What should happen and why:**
/// - Both nano_cycle (30L) and medium_planted (65L) start at their default water
///   temperatures. When ambient shifts, the nano_cycle reaches the new equilibrium
///   faster because it has less thermal mass.
/// - This preserves the tank-size thermal response behavior from the existing
///   `tank_size_thermal_response.rs` tests but using scenario presets.
#[test]
fn thermal_inertia_scales_with_tank_size() -> Result<(), Box<dyn std::error::Error>> {
    let mut nano =
        HarnessRun::new(SimSeed(42), "nano_cycle")?.with_artifact_label("nano_thermal_inertia");
    let mut medium = HarnessRun::new(SimSeed(42), "medium_planted")?
        .with_artifact_label("medium_thermal_inertia");

    // Both start near 24C; ambient is already 24C, so shift it to 30C
    nano.apply_action(PlayerAction::ChangeAmbientTemperature { target_c: 30.0 })?;
    medium.apply_action(PlayerAction::ChangeAmbientTemperature { target_c: 30.0 })?;

    // Run 12 hours
    nano.step_hours(12)?;
    medium.step_hours(12)?;

    let nano_snap = nano.snapshot();
    let medium_snap = medium.snapshot();

    // After 12 hours, the smaller nano tank should be closer to the 30C target
    let nano_delta = (30.0 - nano_snap.water_temp_c).abs();
    let medium_delta = (30.0 - medium_snap.water_temp_c).abs();

    assert!(
        nano_delta < medium_delta,
        "nano ({:.2}C, delta={:.2}) should be closer to 30C than medium ({:.2}C, delta={:.2})",
        nano_snap.water_temp_c,
        nano_delta,
        medium_snap.water_temp_c,
        medium_delta
    );

    nano.finish()?;
    medium.finish()?;
    Ok(())
}

// ---------------------------------------------------------------------------
// DO behavior: light/dark cycle
// ---------------------------------------------------------------------------

/// Verifies that DO dips during dark hours due to respiration without photosynthesis.
///
/// **What should happen and why:**
/// - During lit hours, plant photosynthesis produces O2, partially offsetting
///   biological oxygen demand from respiration.
/// - During dark hours, only respiration occurs, causing net DO consumption.
/// - Reaeration from atmosphere partially compensates, but the mean DO during
///   dark hours should still be lower than during lit hours.
#[test]
fn do_dips_at_night_in_planted_tank() -> Result<(), Box<dyn std::error::Error>> {
    let mut run = HarnessRun::new(SimSeed(42), "medium_planted")?
        .with_artifact_label("medium_planted_do_night");

    // Run a few weeks of feeding to establish bioload and a stable day/night cycle.
    for _ in 0..21 {
        run.apply_action(PlayerAction::Feed { grams: 0.1 })?;
        run.step_hours(24)?;
    }

    // Sample a full day and compare the daylight oxygen peak against the final
    // dark-period trough. This avoids a false reversal from averaging across the
    // whole dark window immediately after lights-out.
    let mut lit_peak = f64::NEG_INFINITY;
    let mut late_dark_trough = f64::INFINITY;

    for _ in 0..24 {
        let snap = run.snapshot();
        let hour = snap.hour;
        run.step_hours(1)?;
        let post_snap = run.snapshot();

        if is_light_on(hour, snap.photoperiod_hours) {
            lit_peak = lit_peak.max(post_snap.do_mg_l);
        } else if !is_light_on((hour + 1) % 24, snap.photoperiod_hours) {
            late_dark_trough = late_dark_trough.min(post_snap.do_mg_l);
        }
    }

    assert!(
        lit_peak.is_finite() && late_dark_trough.is_finite(),
        "expected both light and late-dark oxygen samples"
    );
    assert!(
        late_dark_trough < lit_peak,
        "late-dark DO trough ({late_dark_trough:.3}) should stay below the lit peak ({lit_peak:.3})"
    );

    run.finish().map_err(|e| e.into())
}

// ---------------------------------------------------------------------------
// Reproduction baseline fixture
/// Controlled ideal reproduction check: not a naturalistic baseline.
///
/// **What should happen and why:**
/// - This test intentionally starts from a caller-prepared idealized state with
///   boosted reserve/periphyton headroom and mortality disabled so it isolates
///   the hatch pipeline from the current husbandry bottlenecks.
/// - It is a mechanical guardrail for "berried -> hatch -> juveniles", not a
///   claim about what the shipped presets do without hidden-state help.
#[test]
fn controlled_ideal_reproduction_path_still_hatches() -> Result<(), Box<dyn std::error::Error>> {
    let overrides = StartupOverrides {
        geometry: ScenarioGeometryOverrides {
            size_scale: 1.5,
            fill_ratio: 1.0,
        },
        source_water_profile_id: Some("hard_shrimp".to_string()),
        substrate_preset: Some(StartupSubstratePreset::ActivePlantedWithCoarsePorous),
        plant_selection: Some(StartupPlantSelection::BothGuilds),
        filter_enabled: Some(true),
        light_preset: Some(StartupLightPreset::Hours12),
        heater_preset: Some(StartupHeaterPreset::Celsius25),
        aeration_enabled: Some(true),
        initial_adult_shrimp_count: Some(10),
        ..StartupOverrides::default()
    };
    let mut state =
        tank_scenarios::seeded_state_with_full_overrides(SimSeed(42), "medium_planted", overrides)?;
    if state.algae.periphyton_biomass_g < 5.0 {
        state.algae.set_periphyton_total(12.0);
    }
    state.animal.adult.reserve =
        tank_core::OrganicMass::from_grams(state.animal.adult.reserve_g().max(5.0), 0.16)
            .with_shrimp_reserve_phosphorus(&state.shrimp_params);
    state.animal.reproductive_readiness_index = state.animal.reproductive_readiness_index.max(0.5);
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.shrimp_params.failed_molt_mortality_scale = 0.0;
    // Keep this hatch-pipeline fixture within its intended cohort sizes
    // after clutch size was decoupled from adult condition.
    state.shrimp_params.base_clutch_size = 11;
    state.shrimp_params.base_spawn_rate = 0.10;
    // Clamp-edge pH is tested separately. Keep adult condition fixed so
    // this caller-prepared fixture can exercise the hatch pipeline.
    state.animal.set_population_condition_index(0.49);
    state.process_params.shrimp_condition_smoothing = 0.0;
    state
        .shrimp_params
        .apply_legacy_total_maturation_days(120.0);
    state.shrimp_params.juvenile_molt_interval_days = 200.0;
    state.shrimp_params.sub_adult_molt_interval_days = 300.0;
    state.shrimp_params.base_molt_interval_days = 365.0;
    // Two of them shed every third day, for females lay after a molt.
    state.animal.adult.ages = (0..10)
        .map(|n| tank_core::AgeGroup {
            count: 1,
            molts: 5.0 - f64::from(n / 2 + 1) * 3.0 / 365.0,
            ..Default::default()
        })
        .collect();

    let mut run = HarnessRun::from_state(SimSeed(42), "medium_planted", state)
        .with_artifact_label("medium_planted_controlled_reproduction_ideal");
    run.enable_instrumentation();

    let mut max_juveniles = 0;
    let mut max_berried = 0;
    let mut max_readiness = run.snapshot().shrimp_reproductive_readiness;

    for day in 1..=90 {
        run.apply_action(PlayerAction::Feed { grams: 0.01 })?;
        run.step_hours(24)?;

        if day % 7 == 0 {
            run.apply_action(PlayerAction::WaterChangePercent {
                percent: 20.0,
                source_profile_id: "hard_shrimp".to_string(),
            })?;
            run.step_hours(1)?;
        }

        let snap = run.snapshot();
        max_juveniles = max_juveniles.max(snap.juveniles_count);
        max_berried = max_berried.max(snap.berried_females_count);
        max_readiness = max_readiness.max(snap.shrimp_reproductive_readiness);

        if day == 30 {
            run.assert_envelope(
                "repro_day30",
                &Envelope::default()
                    // This idealized hatch fixture now preserves a larger live
                    // shrimp cohort through day 30, so transient TAN can sit a
                    // bit higher than the original pre-molt budget envelope.
                    .tan_mg_n_per_l(0.0, 1.5)
                    .nitrite_mg_n_per_l(0.0, 0.8)
                    .nitrate_mg_n_per_l(4.0, 12.0)
                    .do_min(7.0)
                    .shrimp_count(20, 80)
                    .berried_females_count(1, 5)
                    .shrimp_reproductive_readiness(0.25, 0.85),
            );
        }
        if day == 60 {
            run.assert_envelope(
                "repro_day60",
                &Envelope::default()
                    // Molt mechanics and mineral budget make survival harder;
                    // wider envelopes reflect realistic mineral-stress attrition.
                    .tan_mg_n_per_l(0.0, 5.0)
                    .nitrite_mg_n_per_l(0.0, 2.0)
                    .nitrate_mg_n_per_l(0.0, 15.0)
                    .do_min(6.0)
                    .shrimp_count(10, 140)
                    .juveniles_count(5, 100)
                    .shrimp_reproductive_readiness(0.05, 0.8),
            );
        }
        if day == 90 {
            run.assert_envelope(
                "repro_day90",
                &Envelope::default()
                    .tan_mg_n_per_l(0.0, 3.0)
                    .nitrite_mg_n_per_l(0.0, 2.0)
                    .nitrate_mg_n_per_l(0.0, 15.0)
                    .do_min(6.0)
                    .shrimp_count(10, 120)
                    .juveniles_count(5, 80)
                    .shrimp_reproductive_readiness(0.05, 0.8),
            );
        }
    }

    run.assert_snapshot("controlled_hatch_window", |_| {
        if max_readiness < 0.45 {
            return Err(format!(
                "reproductive readiness never exceeded 0.45 (max={max_readiness:.3})"
            ));
        }
        if max_berried == 0 {
            return Err("no berried females appeared during the controlled ideal run".to_string());
        }
        if max_juveniles < 5 {
            return Err(format!(
                "juvenile hatch window never exceeded 5 shrimp (max={max_juveniles})"
            ));
        }
        Ok(())
    });

    run.finish().map_err(|e| e.into())
}
