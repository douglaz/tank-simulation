use tank_core::systems::{
    chemistry::resolve_carbonate_state, substrate::step_substrate_cec_exchange,
};
use tank_core::{
    Engine, PlayerAction, SaveFile, SimError, SimSeed, SimTracer, SimulationEngine,
    SourceWaterProfile, SubstrateKind, SubstrateLayerState, SystemTraceEntry, TankState, Verbosity,
    MG_N_PER_MEQ_AMMONIA,
};

fn charge_balance_meq(state: &TankState) -> f64 {
    state.water.alkalinity_meq_total
        + (state.water.nitrate_mg_n_total + state.water.nitrite_mg_n_total
            - state.water.ammonia_total_mg_n_total)
            / MG_N_PER_MEQ_AMMONIA
}

#[test]
fn desorption_respects_projected_bicarbonate_storage_ceiling() -> Result<(), SimError> {
    let ceiling_mg = 1.0e15;
    let mut state = abiotic_substrate_tank(SimSeed(9201), SubstrateKind::ActivePlanted, 0.9, 1.0e8);
    let volume_l = state.water_volume_l();
    // Use the solver's high-buffer branch and zero gas exchange to isolate CEC.
    state.hardware.filter.enabled = false;
    state.water.dissolved_inorganic_carbon_mg_c_total = 0.0;
    state.water.alkalinity_meq_total = 1.0e13;
    resolve_carbonate_state(&mut state.water, volume_l);
    state.water.alkalinity_meq_total *= (ceiling_mg - 1.0e5) / state.water.bicarbonate_mg_total;
    resolve_carbonate_state(&mut state.water, volume_l);

    let mut engine = SaveFile::new(state, vec![]).into_engine()?;
    let initial_n = engine.full_state().total_nitrogen();
    let initial_charge = charge_balance_meq(engine.full_state());
    let initial_bicarbonate = engine.full_state().water.bicarbonate_mg_total;
    assert!(initial_bicarbonate < ceiling_mg);

    engine.step_hours(1)?;
    let after = engine.full_state();
    assert_eq!(after.environment.hour_of_day, 1);
    assert!(after.water.ammonia_total_mg_n_total > 0.0);
    assert!(after.water.bicarbonate_mg_total > ceiling_mg - 1.0);
    assert!(after.water.bicarbonate_mg_total <= ceiling_mg);
    assert_eq!(after.total_nitrogen(), initial_n);
    assert_eq!(charge_balance_meq(after), initial_charge);
    Ok(())
}

#[test]
fn desorption_stops_before_the_bicarbonate_peak_for_both_requests() {
    let mut initial =
        abiotic_substrate_tank(SimSeed(9206), SubstrateKind::ActivePlanted, 1.0, 1.4e14);
    initial.water.temperature_c = 25.0;
    initial.water.dissolved_inorganic_carbon_mg_c_total = 2.026e14;
    initial.process_params.substrate_cec_nh4_partition_l_per_l = 0.0;
    let volume = initial.water_volume_l();
    let exchange = |alk, request: f64| {
        let mut state = initial.clone();
        state.water.alkalinity_meq_total = alk;
        resolve_carbonate_state(&mut state.water, volume);
        assert!(state.water.bicarbonate_mg_total < 1e15);
        state.process_params.substrate_cec_exchange_rate_per_hour = -(-request / 1.4e14).ln_1p();
        let output = step_substrate_cec_exchange(&mut state);
        resolve_carbonate_state(&mut state.water, volume);
        assert!(state.water.bicarbonate_mg_total <= 1e15);
        assert_eq!(state.total_nitrogen(), initial.total_nitrogen());
        output.net_desorbed_mg_n
    };
    let small = exchange(1.52e13, 3.642e13);
    let large = exchange(1.52e13, 4.202e13);
    assert!(small <= large, "{small} > {large}");
    assert_eq!(small, large);
    assert!((1.85e13..1.87e13).contains(&small));
    // Starting closer to the peak must still stop on the rising limb.
    assert!((1.57e13..1.59e13).contains(&exchange(1.54e13, 4.202e13)));
}

fn tank_54_l(exchangeable: f64) -> TankState {
    let mut initial = abiotic_substrate_tank(
        SimSeed(9211),
        SubstrateKind::ActivePlanted,
        1.0,
        exchangeable,
    );
    initial.geometry.length_cm = 60.0;
    initial.geometry.width_cm = 30.0;
    initial.geometry.height_cm = 35.0;
    initial.geometry.fill_height_cm = 35.0;
    assert_eq!(initial.water_volume_l(), 54.0);
    initial
}

#[test]
fn near_tangent_exchange_has_bounded_work() {
    for (temperature, dic) in [(4.0, 201_662_268_650_108.38), (30.0, 200_640_739_676_395.0)] {
        let mut state = tank_54_l(1e14);
        state.water.temperature_c = temperature;
        state.water.dissolved_inorganic_carbon_mg_c_total = dic;
        state.water.alkalinity_meq_total = dic / 12.0 - 3e11;
        state.process_params.substrate_cec_nh4_partition_l_per_l = 0.0;
        state.process_params.substrate_cec_exchange_rate_per_hour = -(-0.08_f64).ln_1p();
        resolve_carbonate_state(&mut state.water, 54.0);
        let start = std::time::Instant::now();
        let flux = step_substrate_cec_exchange(&mut state).net_desorbed_mg_n;
        let elapsed = start.elapsed();
        assert!(
            elapsed.as_millis() < 100,
            "{temperature} °C took {elapsed:?}"
        );
        assert!((4.2e12..4.2021e12).contains(&flux));
        assert!(state.water.alkalinity_meq_total < dic / 12.0);
        resolve_carbonate_state(&mut state.water, 54.0);
        assert!(state.water.bicarbonate_mg_total <= 1e15 - 1000.0);
    }
}

#[test]
fn adsorption_on_ph_nine_branch_uses_full_request() {
    let mut state = tank_54_l(0.0);
    state.water.temperature_c = 25.0;
    state.water.dissolved_inorganic_carbon_mg_c_total = 2.026e14;
    state.water.alkalinity_meq_total = 17_927_000_463_236.5;
    state.water.ammonia_total_mg_n_total = 50_000.0;
    state.process_params.substrate_cec_nh4_partition_l_per_l = 6.0;
    state.process_params.substrate_cec_max_mg_n_per_l = 5000.0;
    state.process_params.substrate_cec_exchange_rate_per_hour = -(-0.16_f64).ln_1p();
    resolve_carbonate_state(&mut state.water, 54.0);
    let before = state.water.bicarbonate_mg_total;
    assert!((1e15 - 1000.0..=1e15).contains(&before));
    assert_eq!(
        step_substrate_cec_exchange(&mut state).net_desorbed_mg_n,
        -4000.0
    );
    resolve_carbonate_state(&mut state.water, 54.0);
    assert_eq!(state.water.ph, 9.0);
    assert!(state.water.bicarbonate_mg_total < before);
}

#[test]
fn desorption_stops_before_a_rounded_bicarbonate_peak() {
    let mut initial = tank_54_l(1e14);
    let volume = initial.water_volume_l();
    initial.process_params.substrate_cec_nh4_partition_l_per_l = 0.0;
    initial.water.temperature_c = 30.0;
    initial.water.dissolved_inorganic_carbon_mg_c_total = 200_640_739_676_395.5;
    let center = initial.water.dissolved_inorganic_carbon_mg_c_total / 12.0;
    initial.water.alkalinity_meq_total = center;
    resolve_carbonate_state(&mut initial.water, volume);
    assert_eq!(initial.water.bicarbonate_mg_total, 1e15);
    initial.water.alkalinity_meq_total -= 12.0;
    resolve_carbonate_state(&mut initial.water, volume);
    assert_eq!(initial.water.bicarbonate_mg_total, 1e15 + 0.5);

    initial.water.alkalinity_meq_total = 16_420_061_639_699.625;
    resolve_carbonate_state(&mut initial.water, volume);
    assert!(initial.water.bicarbonate_mg_total < 1e15);
    let mut previous = 0.0;
    for request in [1e12_f64, 4e12, 8e12, 1e13] {
        let mut state = initial.clone();
        state.process_params.substrate_cec_exchange_rate_per_hour = -(-request / 1e14).ln_1p();
        let flux = step_substrate_cec_exchange(&mut state).net_desorbed_mg_n;
        assert!(flux >= previous && flux <= request);
        assert!(flux < 8e12, "transferred {flux} mg N");
        // The first violating float in a sweep of the rounded peak lies
        // well before the original witness at center - 12 meq.
        assert!(state.water.alkalinity_meq_total < 16_720_061_580_438.418);
        resolve_carbonate_state(&mut state.water, volume);
        assert!(state.water.bicarbonate_mg_total <= 1e15);
        previous = flux;
    }
    assert!((4.2e12..4.2021e12).contains(&previous));
}

fn large_desorption_tank() -> TankState {
    let mut state = abiotic_substrate_tank(SimSeed(9212), SubstrateKind::ActivePlanted, 1.0, 1e15);
    state.water.ammonia_total_mg_n_total = 0.07;
    state.water.alkalinity_meq_total = 0.0;
    state.process_params.substrate_cec_nh4_partition_l_per_l = 0.0;
    state.process_params.substrate_cec_exchange_rate_per_hour = -(-0.1_f64).ln_1p();
    state
}

#[test]
fn large_desorption_commits_a_budget_tracked_hour() -> Result<(), SimError> {
    let mut engine = Engine::from_parts(large_desorption_tank(), vec![]);
    engine.enable_budget_tracking();
    engine.step_hours(1)?;
    let tick = &engine.budget_ledger().unwrap().ticks[0];
    assert_eq!(engine.full_state().environment.hour_of_day, 1);
    assert_eq!(
        engine.full_state().substrate_layers[0].exchangeable_ammonia_mg_n_total,
        9e14
    );
    assert_eq!(
        (tick.after.nitrogen_mg - tick.before.nitrogen_mg).abs(),
        0.125
    );
    let mut leaking = tick.clone();
    leaking.net_delta.nitrogen.out_mg += 1e14;
    assert!(tank_core::engine::enforce_tracked_tick_budget_guard(&leaking).is_err());
    Ok(())
}

#[test]
fn desorption_credits_water_without_recovering_a_rounded_sum() {
    let mut state = large_desorption_tank();
    let output = step_substrate_cec_exchange(&mut state);
    let debit = 1e15 - state.substrate_layers[0].exchangeable_ammonia_mg_n_total;
    let water = state.water.ammonia_total_mg_n_total;
    assert_eq!(debit, 1e14);
    assert_eq!(output.net_desorbed_mg_n, debit);
    assert_eq!(output.alkalinity_delta_meq, debit / MG_N_PER_MEQ_AMMONIA);
    assert_eq!(
        state.water.alkalinity_meq_total,
        output.alkalinity_delta_meq
    );
    // Subtract the large debit first so the small residual survives rounding.
    let residual = (water - debit) - 0.07;
    assert!(
        residual.abs() <= 0.5 * (water.next_up() - water),
        "{residual}"
    );
    assert_eq!(water - debit, 0.0625);
}

#[test]
fn adsorption_toward_the_bicarbonate_peak_commits_the_hour() -> Result<(), SimError> {
    let mut state = abiotic_substrate_tank(SimSeed(9207), SubstrateKind::ActivePlanted, 1.0, 0.0);
    state.hardware.filter.enabled = false;
    state.water.temperature_c = 25.0;
    state.environment.ambient_temp_c = 25.0;
    state.water.dissolved_inorganic_carbon_mg_c_total = 2.026e14;
    state.water.alkalinity_meq_total = 17_239_905_121_392.69;
    state.water.ammonia_total_mg_n_total = 1e5;
    state.process_params.substrate_cec_max_mg_n_per_l = 5000.0;
    state.process_params.substrate_cec_exchange_rate_per_hour = -(-0.16_f64).ln_1p();
    let volume = state.water_volume_l();
    resolve_carbonate_state(&mut state.water, volume);
    assert!((1e15 - 4500.0..1e15 - 4300.0).contains(&state.water.bicarbonate_mg_total));
    let nitrogen = state.total_nitrogen();
    let charge = charge_balance_meq(&state);
    let mut engine = SaveFile::new(state, vec![]).into_engine()?;
    engine.step_hours(1)?;
    let after = engine.full_state();
    assert_eq!(after.environment.hour_of_day, 1);
    assert!((1e15 - 1.0..=1e15).contains(&after.water.bicarbonate_mg_total));
    assert!(after.substrate_layers[0].exchangeable_ammonia_mg_n_total > 0.0);
    assert_eq!(after.total_nitrogen(), nitrogen);
    assert_eq!(charge_balance_meq(after), charge);
    Ok(())
}

#[test]
fn rounded_away_exchange_never_accumulates_phantom_tan() {
    let mut state = abiotic_substrate_tank(SimSeed(9208), SubstrateKind::ActivePlanted, 1.0, 1e15);
    state.water.dissolved_inorganic_carbon_mg_c_total = 0.0;
    state.water.alkalinity_meq_total = 17_927_000_463_236.715;
    let volume = state.water_volume_l();
    resolve_carbonate_state(&mut state.water, volume);
    assert_eq!(state.water.bicarbonate_mg_total, 1e15);
    let before = state.clone();
    for _ in 0..100 {
        assert_eq!(step_substrate_cec_exchange(&mut state), Default::default());
        assert_eq!(state, before);
    }
}

#[test]
fn adsorption_debits_only_representable_water_tan() {
    let mut state = abiotic_substrate_tank(SimSeed(9209), SubstrateKind::ActivePlanted, 0.01, 0.0);
    state.water.ammonia_total_mg_n_total = 1e15;
    let before = state.clone();
    assert_eq!(step_substrate_cec_exchange(&mut state), Default::default());
    assert_eq!(state, before);

    // A request between one and two ULPs can move exactly one.
    state.substrate_layers[0].cation_exchange_capacity_index = 0.04;
    let output = step_substrate_cec_exchange(&mut state);
    assert_eq!(output.net_desorbed_mg_n, -0.125);
    assert_eq!(state.water.ammonia_total_mg_n_total, 1e15 - 0.125);
    assert_eq!(
        state.substrate_layers[0].exchangeable_ammonia_mg_n_total,
        0.125
    );
    assert_eq!(state.total_nitrogen(), before.total_nitrogen());
}

#[test]
fn an_unrepresentable_charge_change_freezes_both_nitrogen_pools() {
    let mut state = abiotic_substrate_tank(SimSeed(9210), SubstrateKind::ActivePlanted, 1.0, 5.0);
    state.water.dissolved_inorganic_carbon_mg_c_total = 0.0;
    state.water.alkalinity_meq_total = 1.78e13;
    let volume = state.water_volume_l();
    resolve_carbonate_state(&mut state.water, volume);
    assert!(state.water.bicarbonate_mg_total < 1e15);
    let before = state.clone();
    assert_eq!(step_substrate_cec_exchange(&mut state), Default::default());
    assert_eq!(state, before);
}

fn abiotic_substrate_tank(
    seed: SimSeed,
    kind: SubstrateKind,
    cec: f64,
    exchangeable_nh4_mg_n: f64,
) -> TankState {
    let mut state = TankState::new(seed);
    let footprint = state.geometry.footprint_area_cm2();
    state.substrate_layers = vec![SubstrateLayerState {
        kind,
        depth_cm: 5.0,
        nutrient_store_mg_n_total: 0.0,
        nutrient_store_mg_p_total: 0.0,
        exchangeable_ammonia_mg_n_total: exchangeable_nh4_mg_n,
        acidity: Default::default(),
        cation_exchange_capacity_index: cec,
        colonizable_area_factor: kind.default_colonizable_area_factor(),
        colonizable_area_cm2: footprint * 5.0 * kind.default_colonizable_area_factor(),
        porosity: kind.default_porosity(),
        o2_penetration_depth_cm: 5.0,
        ..SubstrateLayerState::default()
    }];
    state.water.ammonia_total_mg_n_total = 0.0;
    state.water.nitrite_mg_n_total = 0.0;
    state.water.nitrate_mg_n_total = 0.0;
    state.water.dissolved_organic_nitrogen_mg_n_total = 0.0;
    state.water.dissolved_organic_carbon_mg_c_total = 0.0;
    state.detritus.particulate_organics = Default::default();
    state.detritus.fine_detritus = Default::default();
    state.detritus.dissolved_feed_residue_g_total = 0.0;

    // Zero biology to isolate substrate CEC physics and verify exact N + charge conservation.
    state.plant_guilds.clear();
    state.algae.suspended_biomass_g = 0.0;
    state.algae.set_periphyton_total(0.0);
    state.microbe.set_decomposer_total(0.0);
    state.microbe.ammonia_oxidizer_biomass_g = 0.0;
    state.microbe.nitrite_oxidizer_biomass_g = 0.0;
    state.microbe.comammox_biomass_g = 0.0;
    state.animal.adult.count = 0;
    state.animal.sub_adult.count = 0;
    state.animal.juvenile.count = 0;
    state.hardware.light.enabled = false;
    state.hardware.aeration.enabled = false;
    state.process_params.reaeration_kla_base = 0.0;
    state.process_params.aeration_kla_boost = 0.0;
    state.reseed_stability_tracker();
    state.refresh_habitat_registry();
    state
}

#[test]
fn fresh_active_planted_leaches_finite_ammonia_with_exact_mass_and_charge_conservation(
) -> Result<(), SimError> {
    let active_state =
        abiotic_substrate_tank(SimSeed(9201), SubstrateKind::ActivePlanted, 0.9, 30.0);
    let inert_state = abiotic_substrate_tank(SimSeed(9201), SubstrateKind::InertSand, 0.1, 0.0);

    let initial_n = active_state.total_nitrogen();
    let initial_charge = charge_balance_meq(&active_state);

    let mut active = Engine::from_parts(active_state, vec![]);
    let mut inert = Engine::from_parts(inert_state, vec![]);
    active.enable_budget_tracking();

    active.step_hours(24 * 14)?;
    inert.step_hours(24 * 14)?;

    let active_14d = active.full_state();
    let inert_14d = inert.full_state();
    assert!(
        active_14d.tan_mg_n_per_l() > 0.35,
        "fresh aquasoil should leach substantial TAN in 14 days, got {:.4} mg N/L",
        active_14d.tan_mg_n_per_l()
    );
    assert!(
        inert_14d.tan_mg_n_per_l() < 1e-9,
        "inert sand must leach zero TAN, got {:.6}",
        inert_14d.tan_mg_n_per_l()
    );
    assert!(
        active_14d.substrate_layers[0].exchangeable_ammonia_mg_n_total < 20.0,
        "finite exchangeable NH4+ pool must deplete as it leaches"
    );
    assert!(
        (active_14d.total_nitrogen() - initial_n).abs() < 1e-9,
        "total nitrogen must be conserved exactly during leaching"
    );
    assert!(
        (charge_balance_meq(active_14d) - initial_charge).abs() < 1e-9,
        "closed-system alkalinity charge balance must be conserved exactly during leaching"
    );

    // Run another 30 days: leaching rate must taper toward two-pool equilibrium.
    let tan_14d = active_14d.water.ammonia_total_mg_n_total;
    active.step_hours(24 * 30)?;
    let tan_44d = active.full_state().water.ammonia_total_mg_n_total;
    let first_14d_gain = tan_14d;
    let next_30d_gain = tan_44d - tan_14d;
    assert!(
        next_30d_gain < first_14d_gain,
        "finite aquasoil leaching must taper over time: first_14d={first_14d_gain:.3}, next_30d={next_30d_gain:.3}"
    );
    assert!(
        (active.full_state().total_nitrogen() - initial_n).abs() < 1e-9,
        "total nitrogen must stay conserved at day 44"
    );
    assert!(
        (charge_balance_meq(active.full_state()) - initial_charge).abs() < 1e-9,
        "charge balance must stay conserved at day 44"
    );
    Ok(())
}

#[test]
fn cec_trace_pairs_water_and_substrate_ammonium_deltas() -> Result<(), SimError> {
    const POOL: &str = "substrate.exchangeable_ammonium_mg_n";
    assert!(SystemTraceEntry::tracks_pool(POOL));
    // Fresh aquasoil leaches. A loaded water column fills nearly bare sites.
    for (lower_mg_n, upper_mg_n, water_mg_n, leaches) in
        [(30.0, 10.0, 0.0, true), (0.5, 0.25, 40.0, false)]
    {
        let mut state =
            abiotic_substrate_tank(SimSeed(9212), SubstrateKind::ActivePlanted, 0.9, lower_mg_n);
        let mut upper = state.substrate_layers[0].clone();
        upper.exchangeable_ammonia_mg_n_total = upper_mg_n;
        state.substrate_layers.push(upper);
        state.water.ammonia_total_mg_n_total = water_mg_n;

        let mut engine = Engine::from_parts(state, vec![]);
        engine.enable_tracing(SimTracer::new(Verbosity::Detail));
        engine.step_hours(1)?;

        let tick = &engine.tracer().expect("tracer enabled").ticks()[0];
        let stage = tick
            .system("system:substrate_cec_exchange")
            .expect("CEC stage recorded");
        let substrate = stage.pool_delta(POOL).expect("substrate pool changed");
        let water = stage
            .pool_delta("water.ammonia_mg_n")
            .expect("water TAN changed");
        assert_eq!(substrate.before, lower_mg_n + upper_mg_n);
        let after: f64 = engine
            .full_state()
            .substrate_layers
            .iter()
            .map(|layer| layer.exchangeable_ammonia_mg_n_total)
            .sum();
        assert_eq!(substrate.after, after);
        assert_eq!(water.delta > 0.0, leaches, "{water:?}");
        assert_eq!(substrate.delta < 0.0, leaches, "{substrate:?}");
        assert!(water.delta.abs() > 1e-3, "{water:?}");
        assert!(
            (water.delta + substrate.delta).abs() < 1e-12,
            "{water:?} {substrate:?}"
        );
    }
    Ok(())
}

#[test]
fn active_substrate_cec_buffers_ammonia_spike_and_desorbs_after_water_change(
) -> Result<(), SimError> {
    let mut active_state =
        abiotic_substrate_tank(SimSeed(9202), SubstrateKind::ActivePlanted, 0.9, 0.0);
    let mut inert_state = abiotic_substrate_tank(SimSeed(9202), SubstrateKind::InertSand, 0.1, 0.0);

    let vol = active_state.water_volume_l();
    active_state.water.ammonia_total_mg_n_total = 5.0 * vol;
    inert_state.water.ammonia_total_mg_n_total = 5.0 * vol;

    let mut clean = SourceWaterProfile::zero();
    clean.temperature_c = 24.0;
    clean.alkalinity_meq_per_l = 1.5;
    clean.dic_mg_c_per_l = 20.0;
    active_state
        .source_water_catalog
        .insert("clean".into(), clean.clone());
    inert_state
        .source_water_catalog
        .insert("clean".into(), clean);

    let initial_n = active_state.total_nitrogen();
    let initial_charge = charge_balance_meq(&active_state);

    let mut active = Engine::from_parts(active_state, vec![]);
    let mut inert = Engine::from_parts(inert_state, vec![]);

    active.step_hours(24 * 10)?;
    inert.step_hours(24 * 10)?;

    let active_sorbed = active.full_state().substrate_layers[0].exchangeable_ammonia_mg_n_total;
    let inert_sorbed = inert.full_state().substrate_layers[0].exchangeable_ammonia_mg_n_total;
    assert!(
        active_sorbed > inert_sorbed * 4.0,
        "high-CEC active substrate must adsorb far more NH4+ than inert sand: active={active_sorbed:.3}, inert={inert_sorbed:.3}"
    );
    assert!(
        active.full_state().tan_mg_n_per_l() < inert.full_state().tan_mg_n_per_l(),
        "CEC adsorption must buffer peak water TAN"
    );
    assert!(
        (active.full_state().total_nitrogen() - initial_n).abs() < 1e-9,
        "adsorption must conserve total N"
    );
    assert!(
        (charge_balance_meq(active.full_state()) - initial_charge).abs() < 1e-9,
        "NH4+ <-> H+ adsorption must conserve alkalinity charge balance"
    );

    // Flush water TAN via 90% clean water change; sorbed NH4+ must now desorb back.
    active.apply_action(PlayerAction::WaterChangePercent {
        percent: 90.0,
        source_profile_id: "clean".into(),
    })?;
    active.step_hours(1)?;
    let tan_right_after_wc = active.full_state().water.ammonia_total_mg_n_total;
    let sorbed_right_after_wc =
        active.full_state().substrate_layers[0].exchangeable_ammonia_mg_n_total;

    active.step_hours(24 * 7)?;
    assert!(
        active.full_state().water.ammonia_total_mg_n_total > tan_right_after_wc,
        "buffered NH4+ must desorb back into low-TAN water after water change"
    );
    assert!(
        active.full_state().substrate_layers[0].exchangeable_ammonia_mg_n_total
            < sorbed_right_after_wc,
        "sorbed pool must decrease during post-change desorption"
    );
    Ok(())
}

#[test]
fn aquasoil_leaching_followed_by_nitrification_causes_net_alkalinity_acidification(
) -> Result<(), SimError> {
    let mut active_state =
        abiotic_substrate_tank(SimSeed(9203), SubstrateKind::ActivePlanted, 0.9, 30.0);
    let mut inert_state = abiotic_substrate_tank(SimSeed(9203), SubstrateKind::InertSand, 0.1, 0.0);

    for state in [&mut active_state, &mut inert_state] {
        state.microbe.ammonia_oxidizer_biomass_g = 0.25;
        state.microbe.nitrite_oxidizer_biomass_g = 0.25;
        state.filter_state.biofilter_maturity_index = 1.0;
        state.hardware.aeration.enabled = true;
        state.hardware.aeration.intensity = 0.8;
        state.process_params.reaeration_kla_base = 0.5;
        state.process_params.aeration_kla_boost = 1.0;
    }

    let mut active = Engine::from_parts(active_state, vec![]);
    let mut inert = Engine::from_parts(inert_state, vec![]);

    active.step_hours(24 * 14)?;
    inert.step_hours(24 * 14)?;

    assert!(
        active.full_state().water.nitrate_mg_n_total
            > inert.full_state().water.nitrate_mg_n_total + 10.0,
        "leached aquasoil NH4+ must nitrify to nitrate"
    );
    assert!(
        active.full_state().water.alkalinity_meq_total
            < inert.full_state().water.alkalinity_meq_total - 0.5,
        "net leaching (+1 meq/mmol) + nitrification (-2 meq/mmol) must consume alkalinity: active={:.3}, inert={:.3}",
        active.full_state().water.alkalinity_meq_total,
        inert.full_state().water.alkalinity_meq_total
    );
    Ok(())
}

#[test]
fn inert_substrates_ignore_even_a_positive_exchangeable_reservoir() {
    for kind in [SubstrateKind::InertSand, SubstrateKind::InertGravel] {
        let mut state = abiotic_substrate_tank(SimSeed(9204), kind, 0.9, 30.0);
        let before = state.clone();
        assert_eq!(
            step_substrate_cec_exchange(&mut state),
            Default::default(),
            "{kind:?}"
        );
        assert_eq!(state, before, "{kind:?}");
    }
}

#[test]
fn same_hour_nitrification_uses_carbonate_equilibrium_after_cec_exchange() -> Result<(), SimError> {
    let mut initial =
        abiotic_substrate_tank(SimSeed(9205), SubstrateKind::ActivePlanted, 0.9, 120.0);
    initial.process_params.substrate_cec_exchange_rate_per_hour = 0.5;
    initial.water.alkalinity_meq_total = 0.2;
    initial.water.dissolved_inorganic_carbon_mg_c_total = 5.0;
    initial.water.temperature_c = 25.0;
    initial.environment.ambient_temp_c = 25.0;
    initial.microbe.ammonia_oxidizer_biomass_g = 0.05;
    initial.filter_state.biofilter_maturity_index = 1.0;
    let volume_l = initial.water_volume_l();
    resolve_carbonate_state(&mut initial.water, volume_l);

    let mut exchanged = initial.clone();
    assert!(step_substrate_cec_exchange(&mut exchanged).net_desorbed_mg_n > 0.0);
    exchanged
        .process_params
        .substrate_cec_exchange_rate_per_hour = 0.0;
    let mut stale_reference = Engine::from_parts(exchanged.clone(), vec![]);
    resolve_carbonate_state(&mut exchanged.water, volume_l);
    let mut fresh_reference = Engine::from_parts(exchanged, vec![]);
    let mut actual = Engine::from_parts(initial, vec![]);

    for engine in [&mut actual, &mut fresh_reference, &mut stale_reference] {
        engine.step_hours(1)?;
    }
    let oxidized = |engine: &Engine| engine.full_state().water.nitrite_mg_n_total;
    let fresh = oxidized(&fresh_reference);
    let stale = oxidized(&stale_reference);
    let actual = oxidized(&actual);
    assert!((fresh - stale).abs() > 1e-3, "fresh={fresh}, stale={stale}");
    assert!(
        (actual - fresh).abs() < 1e-12,
        "actual={actual}, fresh={fresh}, stale={stale}"
    );
    Ok(())
}
