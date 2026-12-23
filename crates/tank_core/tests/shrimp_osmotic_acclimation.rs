use tank_core::{
    Engine, PlayerAction, SimError, SimSeed, SimulationEngine, SourceWaterProfile, TankState,
    WaterState,
};

fn hard_shrimp_profile() -> SourceWaterProfile {
    SourceWaterProfile {
        temperature_c: 23.0,
        ammonia_mg_n_per_l: 0.0,
        nitrite_mg_n_per_l: 0.0,
        nitrate_mg_n_per_l: 8.0,
        phosphate_mg_p_per_l: 0.15,
        dic_mg_c_per_l: 36.0,
        doc_mg_c_per_l: 0.0,
        don_mg_n_per_l: 0.0,
        alkalinity_meq_per_l: 2.857,
        calcium_mg_per_l: 42.0,
        magnesium_mg_per_l: 15.0,
        sodium_mg_per_l: 16.0,
        potassium_mg_per_l: 4.0,
        bicarbonate_mg_per_l: 174.3,
        chloride_mg_per_l: 20.0,
        sulfate_mg_per_l: 14.1,
    }
}

fn ro_like_profile() -> SourceWaterProfile {
    SourceWaterProfile {
        temperature_c: 23.0,
        ammonia_mg_n_per_l: 0.0,
        nitrite_mg_n_per_l: 0.0,
        nitrate_mg_n_per_l: 0.0,
        phosphate_mg_p_per_l: 0.0,
        dic_mg_c_per_l: 1.0,
        doc_mg_c_per_l: 0.0,
        don_mg_n_per_l: 0.0,
        alkalinity_meq_per_l: 0.036,
        calcium_mg_per_l: 20.0,
        magnesium_mg_per_l: 5.0,
        sodium_mg_per_l: 2.0,
        potassium_mg_per_l: 1.0,
        bicarbonate_mg_per_l: 2.2,
        chloride_mg_per_l: 4.0,
        sulfate_mg_per_l: 8.0,
    }
}

fn soft_acidic_profile() -> SourceWaterProfile {
    SourceWaterProfile {
        temperature_c: 23.0,
        ammonia_mg_n_per_l: 0.0,
        nitrite_mg_n_per_l: 0.0,
        nitrate_mg_n_per_l: 0.0,
        phosphate_mg_p_per_l: 0.0,
        dic_mg_c_per_l: 15.0,
        doc_mg_c_per_l: 0.0,
        don_mg_n_per_l: 0.0,
        alkalinity_meq_per_l: 0.893,
        calcium_mg_per_l: 12.0,
        magnesium_mg_per_l: 6.0,
        sodium_mg_per_l: 8.0,
        potassium_mg_per_l: 2.0,
        bicarbonate_mg_per_l: 54.5,
        chloride_mg_per_l: 12.0,
        sulfate_mg_per_l: 10.4,
    }
}

fn stocked_shrimp_tank(seed: SimSeed, initial: &SourceWaterProfile) -> TankState {
    let mut state = TankState::new(seed);
    state.water =
        WaterState::from_source_profile(initial, &state.geometry, state.substrate_depth_cm());
    state.environment.ambient_temp_c = initial.temperature_c;
    state.hardware.heater.enabled = true;
    state.hardware.heater.setpoint_c = initial.temperature_c;
    state.hardware.aeration.enabled = true;
    state.hardware.aeration.intensity = 0.8;
    state.hardware.light.enabled = true;
    state.hardware.light.intensity_index = 0.6;
    state.hardware.light.photoperiod_hours = 8.0;

    state.algae.set_periphyton_total(2.0);
    state.microbe.set_decomposer_total(0.1);
    state.microbe.ammonia_oxidizer_biomass_g = 0.5;
    state.microbe.nitrite_oxidizer_biomass_g = 0.5;
    state.filter_state.biofilter_maturity_index = 1.0;

    state.animal.adult.count = 20;
    state.animal.set_population_condition_index(0.85);
    state.animal.adult.reserve = tank_core::OrganicMass::from_grams(10.0, 0.16)
        .with_shrimp_reserve_phosphorus(&state.shrimp_params);
    state.animal.molt_stress_index = 0.0;
    state.animal.reproductive_readiness_index = 0.8;

    state
        .source_water_catalog
        .insert("hard_shrimp".to_string(), hard_shrimp_profile());
    state
        .source_water_catalog
        .insert("ro_like".to_string(), ro_like_profile());
    state
        .source_water_catalog
        .insert("soft_acidic".to_string(), soft_acidic_profile());

    state.reseed_stability_tracker();
    state
}

#[test]
fn matched_water_change_produces_zero_osmotic_shock() -> Result<(), SimError> {
    let state = stocked_shrimp_tank(SimSeed(9101), &hard_shrimp_profile());
    let mut engine = Engine::from_parts(state, vec![]);

    engine.apply_action(PlayerAction::WaterChangePercent {
        percent: 50.0,
        source_profile_id: "hard_shrimp".to_string(),
    })?;
    engine.step_hours(1)?;

    let snap = engine.snapshot();
    assert!(
        snap.shrimp_osmotic_stress_index < 1e-6,
        "matched water change should not cause osmotic shock, got {}",
        snap.shrimp_osmotic_stress_index
    );
    assert!(
        engine.full_state().animal.hourly_osmotic_stress_accum < 1e-6,
        "matched water change should accumulate zero osmotic stress"
    );
    Ok(())
}

#[test]
fn sudden_ro_dump_triggers_acute_shock_and_relaxes_exponentially() -> Result<(), SimError> {
    let mut shock_engine = Engine::from_parts(
        stocked_shrimp_tank(SimSeed(9102), &hard_shrimp_profile()),
        vec![],
    );
    let mut matched_engine = Engine::from_parts(
        stocked_shrimp_tank(SimSeed(9102), &hard_shrimp_profile()),
        vec![],
    );

    shock_engine.apply_action(PlayerAction::WaterChangePercent {
        percent: 50.0,
        source_profile_id: "ro_like".to_string(),
    })?;
    matched_engine.apply_action(PlayerAction::WaterChangePercent {
        percent: 50.0,
        source_profile_id: "hard_shrimp".to_string(),
    })?;

    shock_engine.step_hours(1)?;
    matched_engine.step_hours(1)?;

    let shock_1h = shock_engine.snapshot().shrimp_osmotic_stress_index;
    assert!(
        shock_1h > 0.75,
        "50% RO dump into hard_shrimp must cause strong acute osmotic shock, got {shock_1h:.3}"
    );
    assert!(
        matched_engine.snapshot().shrimp_osmotic_stress_index < 1e-6,
        "matched control must stay near zero"
    );

    let initial_gh_gap =
        (shock_engine.full_state().gh_d() - shock_engine.full_state().animal.acclimated_gh_d).abs();
    let initial_kh_gap =
        (shock_engine.full_state().kh_d() - shock_engine.full_state().animal.acclimated_kh_d).abs();

    // Advance 4 days (= default tau_days = 4.0) with no further disturbance.
    shock_engine.step_hours(24 * 4)?;
    matched_engine.step_hours(24 * 4)?;

    let after_tau_gh_gap =
        (shock_engine.full_state().gh_d() - shock_engine.full_state().animal.acclimated_gh_d).abs();
    let after_tau_kh_gap =
        (shock_engine.full_state().kh_d() - shock_engine.full_state().animal.acclimated_kh_d).abs();
    let expected_gh_ratio = (-1.0_f64).exp();
    let actual_gh_ratio = after_tau_gh_gap / initial_gh_gap;
    assert!(
        (actual_gh_ratio - expected_gh_ratio).abs() < 0.05,
        "acclimated GH must follow exp(-1) relaxation over tau: actual_ratio={actual_gh_ratio:.3}, expected={expected_gh_ratio:.3}"
    );
    assert!(
        after_tau_kh_gap < initial_kh_gap * 0.55,
        "acclimated KH must relax toward new water: initial_gap={initial_kh_gap:.3}, after_tau={after_tau_kh_gap:.3}"
    );
    assert!(
        shock_engine.snapshot().shrimp_osmotic_stress_index < shock_1h * 0.75,
        "osmotic stress index must decay as shrimp acclimate: 1h={shock_1h:.3}, after_tau={:.3}",
        shock_engine.snapshot().shrimp_osmotic_stress_index
    );
    assert!(
        shock_engine.snapshot().shrimp_molt_stress_index
            > matched_engine.snapshot().shrimp_molt_stress_index + 0.05,
        "acute osmotic shock must elevate molt stress relative to matched control: shock={:.3}, matched={:.3}",
        shock_engine.snapshot().shrimp_molt_stress_index,
        matched_engine.snapshot().shrimp_molt_stress_index
    );

    // After 16 more days (20 days total = 5 * tau), conservative GH acclimation is
    // complete and osmotic stress has decayed well below the acute peak.
    shock_engine.step_hours(24 * 16)?;
    let final_gh_gap =
        (shock_engine.full_state().gh_d() - shock_engine.full_state().animal.acclimated_gh_d).abs();
    assert!(
        final_gh_gap < 0.05,
        "conservative GH acclimation must converge after ~5 tau, got gap={final_gh_gap:.4}"
    );
    assert!(
        shock_engine.snapshot().shrimp_osmotic_stress_index < 0.35,
        "osmotic stress must relax well below acute peak after ~5 tau, got {:.4}",
        shock_engine.snapshot().shrimp_osmotic_stress_index
    );
    Ok(())
}

#[test]
fn sudden_remineralization_into_optimal_gh_still_causes_acute_osmotic_shock() -> Result<(), SimError>
{
    // Shrimp acclimated to soft_acidic (GH ~3.1) receive a 50% hard_shrimp change.
    // Resulting GH (~6.2) is strictly inside Neocaridina's optimal 5..10 dGH band,
    // yet the abrupt ionic jump must trigger acute osmotic shock and molt stress.
    let mut engine = Engine::from_parts(
        stocked_shrimp_tank(SimSeed(9103), &soft_acidic_profile()),
        vec![],
    );
    engine.apply_action(PlayerAction::WaterChangePercent {
        percent: 50.0,
        source_profile_id: "hard_shrimp".to_string(),
    })?;
    engine.step_hours(1)?;

    let snap = engine.snapshot();
    assert!(
        (5.0..=10.0).contains(&snap.gh_d),
        "post-change GH should lie inside optimal Neocaridina band, got {:.2}",
        snap.gh_d
    );
    assert!(
        snap.shrimp_osmotic_stress_index > 0.85,
        "abrupt upward ionic shift into optimal GH must still trigger acute osmotic shock, got {:.3}",
        snap.shrimp_osmotic_stress_index
    );

    engine.step_hours(23)?;
    assert!(
        engine.snapshot().shrimp_molt_stress_index > 0.15,
        "upward osmotic shock must feed into daily molt stress, got {:.3}",
        engine.snapshot().shrimp_molt_stress_index
    );
    Ok(())
}

#[test]
fn staged_small_changes_reduce_osmotic_shock_compared_to_single_large_dump() -> Result<(), SimError>
{
    let mut dump_engine = Engine::from_parts(
        stocked_shrimp_tank(SimSeed(9104), &hard_shrimp_profile()),
        vec![],
    );
    let mut staged_engine = Engine::from_parts(
        stocked_shrimp_tank(SimSeed(9104), &hard_shrimp_profile()),
        vec![],
    );

    let mut dump_peak_osmotic: f64 = 0.0;
    let mut staged_peak_osmotic: f64 = 0.0;
    let mut dump_peak_molt: f64 = 0.0;
    let mut staged_peak_molt: f64 = 0.0;

    let staged_days = [1, 5, 9, 13, 17];
    let staged_percent = 100.0 * (1.0 - 0.5_f64.powf(1.0 / staged_days.len() as f64));
    for day in 1..=24 {
        if day == 1 {
            dump_engine.apply_action(PlayerAction::WaterChangePercent {
                percent: 50.0,
                source_profile_id: "ro_like".to_string(),
            })?;
        }
        if staged_days.contains(&day) {
            staged_engine.apply_action(PlayerAction::WaterChangePercent {
                percent: staged_percent,
                source_profile_id: "ro_like".to_string(),
            })?;
        }
        for _ in 0..24 {
            dump_engine.step_hours(1)?;
            staged_engine.step_hours(1)?;
            let ds = dump_engine.snapshot();
            let ss = staged_engine.snapshot();
            dump_peak_osmotic = dump_peak_osmotic.max(ds.shrimp_osmotic_stress_index);
            staged_peak_osmotic = staged_peak_osmotic.max(ss.shrimp_osmotic_stress_index);
            dump_peak_molt = dump_peak_molt.max(ds.shrimp_molt_stress_index);
            staged_peak_molt = staged_peak_molt.max(ss.shrimp_molt_stress_index);
        }
    }

    // Calcium and magnesium are conservative here, so GH also verifies the
    // compounded replacement through the real water-change action path.
    let initial_gh = stocked_shrimp_tank(SimSeed(9104), &hard_shrimp_profile()).gh_d();
    let source_gh = stocked_shrimp_tank(SimSeed(9104), &ro_like_profile()).gh_d();
    let expected_gh = (initial_gh + source_gh) / 2.0;
    assert!((dump_engine.snapshot().gh_d - expected_gh).abs() < 1e-12);
    assert!((staged_engine.snapshot().gh_d - expected_gh).abs() < 1e-12);

    assert!(
        staged_peak_osmotic < dump_peak_osmotic * 0.55,
        "staged small changes must produce much lower peak osmotic shock: staged={staged_peak_osmotic:.3}, dump={dump_peak_osmotic:.3}"
    );
    assert!(
        staged_peak_molt < dump_peak_molt,
        "staged small changes must produce lower peak molt stress: staged={staged_peak_molt:.3}, dump={dump_peak_molt:.3}"
    );
    Ok(())
}
