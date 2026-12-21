use tank_core::{
    systems::{light::is_light_on, temperature::do_sat_mg_l},
    Engine, ProcessParams, SimSeed, SimTracer, SimulationEngine, TankState, Verbosity,
};

fn oxygen_test_state(seed: SimSeed) -> TankState {
    let mut state = TankState::new(seed);
    state.hardware.light.photoperiod_hours = 8.0;
    state.hardware.light.intensity_index = 1.0;
    state.hardware.aeration.enabled = false;
    state.hardware.aeration.intensity = 0.0;
    state.animal.adult.count = 30;
    state.algae.set_periphyton_total(3.0);
    state.plant_guilds[0].biomass_g = 18.0;
    state.plant_guilds[1].biomass_g = 10.0;
    state.process_params = ProcessParams {
        reaeration_kla_base: 0.08,
        aeration_kla_boost: 1.2,
        background_bod_mg_o2_per_g_biomass_per_hour: 0.24,
        plant_photosynthesis_o2_mg_per_g_per_hour: 0.65,
        respiration_dic_rate_mg_c_per_g_per_hour: 0.10,
        photosynthesis_dic_rate_mg_c_per_g_per_hour: 0.18,
        ..ProcessParams::default()
    };
    state
}

#[test]
fn dissolved_oxygen_dips_at_night_relative_to_lit_hours() -> Result<(), tank_core::SimError> {
    let mut engine = Engine::from_parts(oxygen_test_state(SimSeed(3000)), vec![]);
    let photoperiod = engine.full_state().hardware.light.photoperiod_hours;

    let mut night_values = Vec::new();
    let mut lit_values = Vec::new();

    for _ in 0..48 {
        let hour = engine.full_state().environment.hour_of_day;
        engine.step_hours(1)?;
        let do_mg_l = engine.snapshot().do_mg_l;
        if is_light_on(hour, photoperiod) {
            lit_values.push(do_mg_l);
        } else {
            night_values.push(do_mg_l);
        }
    }

    let lit_mean = lit_values.iter().sum::<f64>() / lit_values.len() as f64;
    let night_mean = night_values.iter().sum::<f64>() / night_values.len() as f64;

    assert!(
        night_mean < lit_mean,
        "night DO should be lower than lit DO: night={night_mean:.2}, lit={lit_mean:.2}"
    );

    Ok(())
}

#[test]
fn aeration_recovers_do_faster_than_passive_exchange() -> Result<(), tank_core::SimError> {
    let mut base_state = oxygen_test_state(SimSeed(3100));
    base_state.water.dissolved_oxygen_mg_total = 2.0 * base_state.water_volume_l();
    base_state
        .process_params
        .background_bod_mg_o2_per_g_biomass_per_hour = 0.0;
    base_state
        .process_params
        .plant_photosynthesis_o2_mg_per_g_per_hour = 0.0;
    base_state.algae.set_periphyton_total(0.0);
    for plant in &mut base_state.plant_guilds {
        plant.biomass_g = 0.0;
    }
    base_state.animal.adult.count = 0;

    let mut no_aeration = base_state.clone();
    no_aeration.hardware.aeration.enabled = false;

    let mut high_aeration = base_state;
    high_aeration.hardware.aeration.enabled = true;
    high_aeration.hardware.aeration.intensity = 1.0;

    let mut passive_engine = Engine::from_parts(no_aeration, vec![]);
    let mut aerated_engine = Engine::from_parts(high_aeration, vec![]);

    passive_engine.step_hours(6)?;
    aerated_engine.step_hours(6)?;

    assert!(
        aerated_engine.snapshot().do_mg_l > passive_engine.snapshot().do_mg_l,
        "aeration should accelerate recovery: passive={:.2}, aerated={:.2}",
        passive_engine.snapshot().do_mg_l,
        aerated_engine.snapshot().do_mg_l
    );

    Ok(())
}

#[test]
fn reaeration_converges_toward_saturation() -> Result<(), tank_core::SimError> {
    let mut state = oxygen_test_state(SimSeed(3200));
    state.water.dissolved_oxygen_mg_total = 0.0;
    state
        .process_params
        .background_bod_mg_o2_per_g_biomass_per_hour = 0.0;
    state
        .process_params
        .plant_photosynthesis_o2_mg_per_g_per_hour = 0.0;
    state.process_params.reaeration_kla_base = 0.5;
    state.algae.set_periphyton_total(0.0);
    for plant in &mut state.plant_guilds {
        plant.biomass_g = 0.0;
    }
    state.animal.adult.count = 0;

    let mut engine = Engine::from_parts(state, vec![]);
    engine.step_hours(24)?;

    let do_sat = do_sat_mg_l(engine.full_state().water.temperature_c);
    let do_now = engine.snapshot().do_mg_l;
    assert!(do_now > 0.0, "reaeration should raise DO above zero");
    assert!(
        (do_sat - do_now).abs() < 0.25,
        "DO should converge toward saturation: do={do_now:.2}, sat={do_sat:.2}"
    );

    Ok(())
}

#[test]
fn dissolved_oxygen_budget_preserves_gross_in_and_out_terms() {
    let mut state = oxygen_test_state(SimSeed(3_250));
    state.environment.hour_of_day = 12;
    state.hardware.aeration.enabled = true;
    state.hardware.aeration.intensity = 1.0;
    state.water.dissolved_oxygen_mg_total = 4.0 * state.water_volume_l();

    let oxygen_before = state.water.dissolved_oxygen_mg_total;
    let delta =
        tank_core::systems::dissolved_oxygen::step_dissolved_oxygen_with_budget(&mut state, true);

    assert!(
        delta.oxygen.in_mg > 0.0 && delta.oxygen.out_mg > 0.0,
        "dissolved_oxygen budget should keep gross O2 in/out terms when reaeration/photosynthesis and respiration coincide: {:?}",
        delta.oxygen
    );
    assert!(
        ((state.water.dissolved_oxygen_mg_total - oxygen_before) - delta.oxygen.net_mg()).abs()
            <= 1e-6,
        "recorded gross O2 budget should reconcile to the observed inventory delta"
    );
}

/// Retrofitted test: uses tracing output to verify that the dissolved_oxygen
/// system produces positive DO deltas during reaeration from zero.
#[test]
fn tracing_shows_do_system_positive_deltas_during_reaeration() -> Result<(), tank_core::SimError> {
    let mut state = oxygen_test_state(SimSeed(3300));
    state.water.dissolved_oxygen_mg_total = 0.0;
    state
        .process_params
        .background_bod_mg_o2_per_g_biomass_per_hour = 0.0;
    state
        .process_params
        .plant_photosynthesis_o2_mg_per_g_per_hour = 0.0;
    state.process_params.reaeration_kla_base = 0.5;
    state.algae.set_periphyton_total(0.0);
    for plant in &mut state.plant_guilds {
        plant.biomass_g = 0.0;
    }
    state.animal.adult.count = 0;

    let mut engine = Engine::from_parts(state, vec![]);
    engine.enable_tracing(SimTracer::new(Verbosity::Detail));
    engine.step_hours(6)?;

    let tracer = engine.tracer().unwrap();
    assert_eq!(tracer.tick_count(), 6);

    // Every tick's dissolved_oxygen system should show a positive water.do_mg delta
    // because we started at zero and reaeration drives DO upward.
    for (i, tick) in tracer.ticks().iter().enumerate() {
        let do_system = tick
            .system("system:dissolved_oxygen")
            .unwrap_or_else(|| panic!("tick {i}: dissolved_oxygen system missing from trace"));
        let do_delta = do_system.delta_for("water.do_mg");
        assert!(
            do_delta > 0.0,
            "tick {i}: dissolved_oxygen system should increase water.do_mg during reaeration, got delta={do_delta}"
        );
    }

    Ok(())
}

#[test]
fn isolated_exchange_retains_the_exponential_saturation_gap() {
    use tank_core::systems::dissolved_oxygen::{compute_o2_kla, step_dissolved_oxygen_with_budget};

    for start in [2.0, 11.0] {
        let mut state = oxygen_test_state(SimSeed(3201));
        let volume = state.water_volume_l();
        state.water.dissolved_oxygen_mg_total = start * volume;
        state.hardware.aeration.enabled = true;
        state.hardware.aeration.intensity = 1.0;
        state
            .process_params
            .background_bod_mg_o2_per_g_biomass_per_hour = 0.0;
        let rate = compute_o2_kla(&state);
        assert!(rate > 1.0);
        let sat = do_sat_mg_l(state.water.temperature_c);
        let expected = sat + (start - sat) * (-rate).exp();
        let flux = step_dissolved_oxygen_with_budget(&mut state, false);
        assert!((state.do_mg_per_l() - expected).abs() < 1e-12);
        let exchange_mg = (expected - start) * volume;
        assert!((flux.oxygen.in_mg - exchange_mg.max(0.0)).abs() < 1e-10);
        assert!((flux.oxygen.out_mg - (-exchange_mg).max(0.0)).abs() < 1e-10);
    }
}
