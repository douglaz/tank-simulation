use tank_core::{
    plant_carbon_mg, plant_nitrogen_mg,
    systems::{algae_growth::step_daily_algae, plant_growth::step_daily_plants},
    Engine, EventKind, PlantGuild, PlantGuildState, PlayerAction, SimSeed, SimulationEngine,
    SubstrateKind, SubstrateLayerState, TankState, MG_N_PER_MEQ_AMMONIA,
};

fn base_growth_state(seed: SimSeed) -> TankState {
    let mut state = TankState::new(seed);
    state.environment.ambient_temp_c = 25.0;
    state.water.temperature_c = 25.0;
    state.water.ammonia_total_mg_n_total = 8.0;
    state.water.nitrate_mg_n_total = 40.0;
    state.water.phosphate_mg_p_total = 6.0;
    state.water.dissolved_inorganic_carbon_mg_c_total = 800.0;
    state.hardware.light.intensity_index = 0.9;
    state.hardware.light.photoperiod_hours = 10.0;
    // Keep carbon available so the fixtures exercise nutrient and light inputs.
    state.hardware.filter.enabled = false;
    state.hardware.aeration.enabled = false;
    state.process_params.reaeration_kla_base = 0.0;
    state.microfauna.population_index = 0.1;
    state.microfauna.grazing_pressure_index = 0.1;
    state
}

#[test]
fn producer_uptake_balances_ammonium_and_nitrate_charge() {
    for (name, step) in [
        ("plants", step_daily_plants as fn(&mut TankState)),
        ("algae", step_daily_algae),
    ] {
        for (tan, nitrate) in [(40.0, 0.0), (0.0, 40.0)] {
            let mut state = base_growth_state(SimSeed(8099));
            state.plant_guilds[0].biomass_g = 4.0;
            state.algae.suspended_biomass_g = 0.5;
            state.water.ammonia_total_mg_n_total = tan;
            state.water.nitrate_mg_n_total = nitrate;
            let before = state.water.alkalinity_meq_total;

            step(&mut state);

            let tan_used = tan - state.water.ammonia_total_mg_n_total;
            let nitrate_used = nitrate - state.water.nitrate_mg_n_total;
            assert!(tan_used + nitrate_used > 0.0, "{name} did not assimilate N");
            let expected = (nitrate_used - tan_used) / MG_N_PER_MEQ_AMMONIA;
            assert!(
                (state.water.alkalinity_meq_total - before - expected).abs() < 1e-12,
                "{name} with TAN {tan} and nitrate {nitrate} mg N"
            );
        }
    }
}

#[test]
fn plant_growth_improves_with_light_and_nutrients() -> Result<(), tank_core::SimError> {
    let mut favorable = base_growth_state(SimSeed(8100));
    favorable.plant_guilds = vec![PlantGuildState {
        guild: PlantGuild::FastStem,
        biomass_g: 4.0,
        health_index: 0.8,
        crowding_index: 0.0,
        habitat_index: 0.8,
        ..PlantGuildState::default()
    }];
    let favorable_volume_l = favorable.water_volume_l();
    favorable.water.ammonia_total_mg_n_total = 2.0 * favorable_volume_l;
    favorable.water.nitrate_mg_n_total = 10.0 * favorable_volume_l;
    favorable.water.phosphate_mg_p_total = 1.2 * favorable_volume_l;
    favorable.water.dissolved_inorganic_carbon_mg_c_total = 45.0 * favorable_volume_l;

    let mut poor = favorable.clone();
    poor.hardware.light.intensity_index = 0.15;
    let poor_volume_l = poor.water_volume_l();
    poor.water.ammonia_total_mg_n_total = 0.02 * poor_volume_l;
    poor.water.nitrate_mg_n_total = 0.08 * poor_volume_l;
    poor.water.phosphate_mg_p_total = 0.01 * poor_volume_l;
    poor.water.dissolved_inorganic_carbon_mg_c_total = 2.0 * poor_volume_l;

    let mut favorable_engine = Engine::from_parts(favorable, vec![]);
    let mut poor_engine = Engine::from_parts(poor, vec![]);

    favorable_engine.step_hours(24 * 14)?;
    poor_engine.step_hours(24 * 14)?;

    assert!(
        favorable_engine.snapshot().fast_stem_biomass_g
            > poor_engine.snapshot().fast_stem_biomass_g * 1.2,
        "favorable conditions should support materially better growth"
    );

    Ok(())
}

#[test]
fn guild_differentiated_uptake_prefers_expected_pools() -> Result<(), tank_core::SimError> {
    let mut fast_stem_state = base_growth_state(SimSeed(8101));
    fast_stem_state.plant_guilds = vec![PlantGuildState {
        guild: PlantGuild::FastStem,
        biomass_g: 5.0,
        health_index: 0.85,
        crowding_index: 0.0,
        habitat_index: 0.8,
        ..PlantGuildState::default()
    }];
    fast_stem_state.substrate_layers = vec![SubstrateLayerState {
        kind: SubstrateKind::ActivePlanted,
        depth_cm: 3.0,
        nutrient_store_mg_n_total: 60.0,
        nutrient_store_mg_p_total: 12.0,
        cation_exchange_capacity_index: 0.8,
        detritus_trapping_index: 0.4,
        colonizable_area_factor: SubstrateKind::ActivePlanted.default_colonizable_area_factor(),
        colonizable_area_cm2: 500.0,
        low_oxygen_tendency_index: 0.3,
        grazing_surface_index: 0.4,
        ..SubstrateLayerState::default()
    }];

    let mut rosette_state = fast_stem_state.clone();
    rosette_state.plant_guilds[0].guild = PlantGuild::RootFeedingRosette;
    rosette_state.plant_guilds[0].water_column_uptake_bias = Some(0.3);
    rosette_state.plant_guilds[0].substrate_uptake_bias = Some(0.9);

    let fast_initial_water = fast_stem_state.water.ammonia_total_mg_n_total
        + fast_stem_state.water.nitrate_mg_n_total
        + fast_stem_state.water.phosphate_mg_p_total;
    let fast_initial_substrate = fast_stem_state.substrate_layers[0].nutrient_store_mg_n_total
        + fast_stem_state.substrate_layers[0].nutrient_store_mg_p_total;
    let rosette_initial_water = rosette_state.water.ammonia_total_mg_n_total
        + rosette_state.water.nitrate_mg_n_total
        + rosette_state.water.phosphate_mg_p_total;
    let rosette_initial_substrate = rosette_state.substrate_layers[0].nutrient_store_mg_n_total
        + rosette_state.substrate_layers[0].nutrient_store_mg_p_total;

    step_daily_plants(&mut fast_stem_state);
    step_daily_plants(&mut rosette_state);

    let fast = &fast_stem_state;
    let rosette = &rosette_state;
    let fast_water_loss = fast_initial_water
        - (fast.water.ammonia_total_mg_n_total
            + fast.water.nitrate_mg_n_total
            + fast.water.phosphate_mg_p_total);
    let fast_substrate_loss = fast_initial_substrate
        - (fast.substrate_layers[0].nutrient_store_mg_n_total
            + fast.substrate_layers[0].nutrient_store_mg_p_total);
    let rosette_water_loss = rosette_initial_water
        - (rosette.water.ammonia_total_mg_n_total
            + rosette.water.nitrate_mg_n_total
            + rosette.water.phosphate_mg_p_total);
    let rosette_substrate_loss = rosette_initial_substrate
        - (rosette.substrate_layers[0].nutrient_store_mg_n_total
            + rosette.substrate_layers[0].nutrient_store_mg_p_total);

    assert!(
        fast_water_loss > fast_substrate_loss,
        "fast stems should pull more nutrients from the water column"
    );
    assert!(
        rosette_substrate_loss > rosette_water_loss,
        "root-feeding rosettes should pull more nutrients from substrate stores"
    );

    Ok(())
}

#[test]
fn algae_bloom_conditions_emit_events_and_overfeeding_raises_nuisance(
) -> Result<(), tank_core::SimError> {
    let mut bloom_state = base_growth_state(SimSeed(8102));
    bloom_state.plant_guilds.clear();
    bloom_state.algae.suspended_biomass_g = 2.5;
    bloom_state.algae.set_periphyton_total(0.5);
    bloom_state.water.ammonia_total_mg_n_total = 12.0;
    bloom_state.water.nitrate_mg_n_total = 50.0;
    bloom_state.water.phosphate_mg_p_total = 8.0;
    bloom_state.environment.ambient_temp_c = 28.0;
    bloom_state.water.temperature_c = 28.0;

    let mut bloom_engine = Engine::from_parts(bloom_state.clone(), vec![]);
    bloom_engine.step_hours(24)?;

    assert!(
        bloom_engine
            .full_state()
            .event_log
            .iter()
            .any(|event| event.kind == EventKind::AlgaeBloom),
        "daily algae step should emit an AlgaeBloom event when suspended biomass crosses threshold"
    );

    let mut control = base_growth_state(SimSeed(8104));
    control.plant_guilds.clear();
    control.environment.ambient_temp_c = 28.0;
    control.water.temperature_c = 28.0;
    control.algae.suspended_biomass_g = 0.05;
    control.algae.set_periphyton_total(0.2);
    control.water.ammonia_total_mg_n_total = 0.2;
    control.water.nitrate_mg_n_total = 1.0;
    control.water.phosphate_mg_p_total = 0.4;
    control.microfauna.population_index = 0.0;
    control.microfauna.grazing_pressure_index = 0.0;
    // Zero out turbidity extinction so detritus self-shading doesn't mask
    // the nutrient-driven algae response this assertion verifies.
    control
        .process_params
        .detritus_extinction_coeff_per_cm_per_g_l = 0.0;
    control
        .process_params
        .doc_extinction_coeff_per_cm_per_mg_c_l = 0.0;
    control.process_params.algae_extinction_coeff_per_cm_per_g_l = 0.0;
    let overfed = control.clone();

    let mut control_engine = Engine::from_parts(control, vec![]);
    let mut overfed_engine = Engine::from_parts(overfed, vec![]);
    for _ in 0..21 {
        control_engine.apply_action(PlayerAction::Feed { grams: 0.0 })?;
        overfed_engine.apply_action(PlayerAction::Feed { grams: 2.5 })?;
        control_engine.step_hours(24)?;
        overfed_engine.step_hours(24)?;
    }

    assert!(
        overfed_engine.snapshot().algae_nuisance_index
            > control_engine.snapshot().algae_nuisance_index,
        "overfeeding should increase algae nuisance pressure (control={:.3}, overfed={:.3})",
        control_engine.snapshot().algae_nuisance_index,
        overfed_engine.snapshot().algae_nuisance_index
    );

    Ok(())
}

#[test]
fn trim_plants_and_leave_cuttings_routes_mass_to_detritus() -> Result<(), tank_core::SimError> {
    let mut state = base_growth_state(SimSeed(8103));
    state.process_params.fine_detritus_dissolution_rate_per_hour = 0.0;
    state.plant_guilds = vec![PlantGuildState {
        guild: PlantGuild::FastStem,
        biomass_g: 10.0,
        health_index: 0.9,
        crowding_index: 0.0,
        habitat_index: 0.8,
        ..PlantGuildState::default()
    }];

    let mut engine = Engine::from_parts(state, vec![]);
    engine.apply_action(PlayerAction::TrimPlantsAndLeaveCuttings { fraction: 0.25 })?;
    engine.step_hours(1)?;

    let state = engine.full_state();
    let trimmed_biomass_g = 2.5;
    let expected_detritus_g =
        (plant_nitrogen_mg(trimmed_biomass_g) + plant_carbon_mg(trimmed_biomass_g)) / 1000.0;
    assert!((state.plant_guilds[0].biomass_g - 7.5).abs() < 1e-6);
    assert!((state.detritus.fine_detritus_g_total() - expected_detritus_g).abs() < 1e-6);

    Ok(())
}

#[test]
fn plant_water_column_limitation_is_volume_invariant_at_fixed_concentration() {
    let build_state = |fill_height_cm: f64| {
        let mut state = base_growth_state(SimSeed(8105));
        state.geometry.fill_height_cm = fill_height_cm;
        state.substrate_layers.clear();
        // Zero out extinction coefficients so depth-dependent light attenuation
        // doesn't break concentration-invariance (tested separately).
        state.process_params.base_extinction_coeff_per_cm = 0.0;
        state.process_params.algae_extinction_coeff_per_cm_per_g_l = 0.0;
        state.process_params.doc_extinction_coeff_per_cm_per_mg_c_l = 0.0;
        state
            .process_params
            .detritus_extinction_coeff_per_cm_per_g_l = 0.0;
        let volume_l = state.water_volume_l();
        state.plant_guilds = vec![PlantGuildState {
            guild: PlantGuild::FastStem,
            biomass_g: 4.0,
            health_index: 0.8,
            crowding_index: 0.0,
            habitat_index: 0.8,
            water_column_uptake_bias: Some(1.0),
            substrate_uptake_bias: Some(0.0),
        }];
        state.water.ammonia_total_mg_n_total = 0.5 * volume_l;
        state.water.nitrate_mg_n_total = 2.0 * volume_l;
        state.water.phosphate_mg_p_total = 0.3 * volume_l;
        // Keep both volumes above the whole-tank carbon stock limit so this
        // comparison isolates the concentration-based nutrient response.
        state.water.dissolved_inorganic_carbon_mg_c_total = 20.0 * volume_l;
        state.water.alkalinity_meq_total = 1.0 * volume_l;
        state
    };

    let mut shallow = build_state(8.0);
    let mut deep = build_state(18.0);

    step_daily_plants(&mut shallow);
    step_daily_plants(&mut deep);

    assert!(
        (shallow.plant_guilds[0].biomass_g - deep.plant_guilds[0].biomass_g).abs() <= 1e-9,
        "Same water-column nutrient concentrations should yield the same plant growth regardless of tank volume"
    );
}

#[test]
fn later_plant_guilds_see_updated_water_column_chemistry() {
    let mut state = base_growth_state(SimSeed(8108));
    state.substrate_layers.clear();
    state.plant_guilds = vec![
        PlantGuildState {
            guild: PlantGuild::FastStem,
            biomass_g: 4.0,
            health_index: 0.8,
            crowding_index: 0.0,
            habitat_index: 0.8,
            water_column_uptake_bias: Some(1.0),
            substrate_uptake_bias: Some(0.0),
        },
        PlantGuildState {
            guild: PlantGuild::FastStem,
            biomass_g: 4.0,
            health_index: 0.8,
            crowding_index: 0.0,
            habitat_index: 0.8,
            water_column_uptake_bias: Some(1.0),
            substrate_uptake_bias: Some(0.0),
        },
    ];

    let volume_l = state.water_volume_l();
    state.water.ammonia_total_mg_n_total = 0.1 * volume_l;
    state.water.nitrate_mg_n_total = 0.6 * volume_l;
    state.water.phosphate_mg_p_total = 0.08 * volume_l;
    state.water.dissolved_inorganic_carbon_mg_c_total = 30.0 * volume_l;

    step_daily_plants(&mut state);

    assert!(
        state.plant_guilds[0].biomass_g > state.plant_guilds[1].biomass_g + 0.005,
        "later guilds should compute growth against the depleted water column after earlier guild uptake"
    );
    assert!(
        state.plant_guilds[0].health_index > state.plant_guilds[1].health_index,
        "later guilds should also register the stronger nutrient stress after earlier guild uptake"
    );
}

#[test]
fn plant_substrate_limitation_drops_when_areal_store_is_depleted() {
    let build_state = |substrate_n_mg_total: f64, substrate_p_mg_total: f64| {
        let mut state = base_growth_state(SimSeed(8107));
        let volume_l = state.water_volume_l();
        state.plant_guilds = vec![PlantGuildState {
            guild: PlantGuild::RootFeedingRosette,
            biomass_g: 4.0,
            health_index: 0.8,
            crowding_index: 0.0,
            habitat_index: 0.8,
            water_column_uptake_bias: Some(0.2),
            substrate_uptake_bias: Some(0.8),
        }];
        state.substrate_layers = vec![SubstrateLayerState {
            kind: SubstrateKind::ActivePlanted,
            depth_cm: 4.0,
            nutrient_store_mg_n_total: substrate_n_mg_total,
            nutrient_store_mg_p_total: substrate_p_mg_total,
            cation_exchange_capacity_index: 0.9,
            detritus_trapping_index: 0.4,
            colonizable_area_factor: SubstrateKind::ActivePlanted.default_colonizable_area_factor(),
            colonizable_area_cm2: state.geometry.footprint_area_cm2(),
            low_oxygen_tendency_index: 0.4,
            grazing_surface_index: 0.5,
            ..SubstrateLayerState::default()
        }];
        state.water.ammonia_total_mg_n_total = 0.08 * volume_l;
        state.water.nitrate_mg_n_total = 0.24 * volume_l;
        state.water.phosphate_mg_p_total = 0.04 * volume_l;
        // Provide excess DIC above the default 1.5 meq/L alkalinity so free
        // CO2(aq) stays non-limiting for the CO2-reliant rosette guild while
        // isolating substrate N/P depletion.
        state.water.dissolved_inorganic_carbon_mg_c_total = 24.0 * volume_l;
        state
    };

    let mut rich = build_state(40.0, 6.0);
    let mut depleted = build_state(8.0, 1.2);

    assert!(
        rich.substrate_n_mg_n_per_m2() > depleted.substrate_n_mg_n_per_m2(),
        "rich substrate should start with a higher areal N density"
    );
    assert!(
        rich.substrate_p_mg_p_per_m2() > depleted.substrate_p_mg_p_per_m2(),
        "rich substrate should start with a higher areal P density"
    );

    step_daily_plants(&mut rich);
    step_daily_plants(&mut depleted);

    assert!(
        rich.plant_guilds[0].biomass_g > depleted.plant_guilds[0].biomass_g + 0.03,
        "depleted substrate should materially reduce rooted-plant growth"
    );
}

#[test]
fn algae_water_column_limitation_is_volume_invariant_at_fixed_concentration() {
    let build_state = |substrate_depth_cm: f64| {
        let mut state = base_growth_state(SimSeed(8106));
        state.plant_guilds.clear();
        // Zero out extinction coefficients so depth-dependent light attenuation
        // doesn't break concentration-invariance (tested separately).
        state.process_params.base_extinction_coeff_per_cm = 0.0;
        state.process_params.algae_extinction_coeff_per_cm_per_g_l = 0.0;
        state.process_params.doc_extinction_coeff_per_cm_per_mg_c_l = 0.0;
        state
            .process_params
            .detritus_extinction_coeff_per_cm_per_g_l = 0.0;
        state.substrate_layers = vec![SubstrateLayerState {
            kind: SubstrateKind::InertSand,
            depth_cm: substrate_depth_cm,
            nutrient_store_mg_n_total: 0.0,
            nutrient_store_mg_p_total: 0.0,
            cation_exchange_capacity_index: 0.1,
            detritus_trapping_index: 0.3,
            colonizable_area_factor: SubstrateKind::InertSand.default_colonizable_area_factor(),
            colonizable_area_cm2: 500.0,
            low_oxygen_tendency_index: 0.2,
            grazing_surface_index: 0.4,
            ..SubstrateLayerState::default()
        }];
        let volume_l = state.water_volume_l();
        state.algae.suspended_biomass_g = 0.5;
        state.algae.set_periphyton_total(0.4);
        state.water.ammonia_total_mg_n_total = 0.5 * volume_l;
        state.water.nitrate_mg_n_total = 2.0 * volume_l;
        state.water.phosphate_mg_p_total = 0.3 * volume_l;
        state
    };

    let mut shallow = build_state(1.0);
    let mut deep = build_state(6.0);

    step_daily_algae(&mut shallow);
    step_daily_algae(&mut deep);

    assert!(
        (shallow.algae.suspended_biomass_g - deep.algae.suspended_biomass_g).abs() <= 1e-9,
        "Same nutrient concentrations should yield the same suspended-algae growth regardless of tank volume"
    );
    assert!(
        (shallow.algae.periphyton_biomass_g - deep.algae.periphyton_biomass_g).abs() <= 1e-9,
        "Same nutrient concentrations should yield the same periphyton growth regardless of tank volume"
    );
}

/// Tank-size-independence: identical concentrations in geometrically different
/// tanks (different fill heights → different volumes) produce identical
/// suspended-algae limitation factors and growth.
#[test]
fn algae_size_independence_different_geometries() {
    let build_state = |fill_height_cm: f64| {
        let mut state = base_growth_state(SimSeed(8201));
        state.geometry.fill_height_cm = fill_height_cm;
        state.plant_guilds.clear();
        state.substrate_layers.clear();
        // Zero out extinction coefficients so depth-dependent light attenuation
        // doesn't break concentration-invariance (tested separately).
        state.process_params.base_extinction_coeff_per_cm = 0.0;
        state.process_params.algae_extinction_coeff_per_cm_per_g_l = 0.0;
        state.process_params.doc_extinction_coeff_per_cm_per_mg_c_l = 0.0;
        state
            .process_params
            .detritus_extinction_coeff_per_cm_per_g_l = 0.0;
        state.microfauna.population_index = 0.0;
        state.microfauna.grazing_pressure_index = 0.0;
        let volume_l = state.water_volume_l();
        state.algae.suspended_biomass_g = 0.5;
        state.algae.set_periphyton_total(0.0);
        state.water.ammonia_total_mg_n_total = 0.4 * volume_l;
        state.water.nitrate_mg_n_total = 1.5 * volume_l;
        state.water.phosphate_mg_p_total = 0.2 * volume_l;
        state.water.dissolved_inorganic_carbon_mg_c_total = 20.0 * volume_l;
        state.water.alkalinity_meq_total = 1.5 * volume_l;
        state
    };

    let mut small = build_state(8.0);
    let mut large = build_state(20.0);
    assert!(
        (small.water_volume_l() - large.water_volume_l()).abs() > 1.0,
        "tanks must differ in volume for this test to be meaningful"
    );

    step_daily_algae(&mut small);
    step_daily_algae(&mut large);

    assert!(
        (small.algae.suspended_biomass_g - large.algae.suspended_biomass_g).abs() <= 1e-9,
        "Identical concentrations in {:.1}L and {:.1}L tanks must yield \
         equal suspended-algae growth",
        small.water_volume_l(),
        large.water_volume_l(),
    );
}

/// Verify suspended-algae growth from known inputs matches hand-computed
/// values derived from the model formulas:
///   light_factor    = half_sat(intensity × clamp(photoperiod/9, 0, 1), light_ks)
///   temp_factor     = exp(-(T − T_opt)² / (2σ²))
///   nutrient_factor = min(half_sat(DIN, N_ks), half_sat(PO₄, P_ks))
///   gross_growth    = seed × max_rate × light × temp × nutrient
#[test]
fn algae_growth_matches_hand_computed_limitation_product() {
    let mut state = base_growth_state(SimSeed(8202));
    state.plant_guilds.clear();
    state.substrate_layers.clear();
    state.microfauna.population_index = 0.0;
    state.microfauna.grazing_pressure_index = 0.0;
    // Zero out extinction coefficients so the hand-computed formula below
    // matches the pre-Beer-Lambert formulation this test was built around.
    state.process_params.base_extinction_coeff_per_cm = 0.0;
    state.process_params.algae_extinction_coeff_per_cm_per_g_l = 0.0;
    state.process_params.doc_extinction_coeff_per_cm_per_mg_c_l = 0.0;
    state
        .process_params
        .detritus_extinction_coeff_per_cm_per_g_l = 0.0;

    let volume_l = state.water_volume_l();
    let tan_conc = 0.5_f64;
    let no3_conc = 2.0_f64;
    let po4_conc = 0.3_f64;
    let dic_conc = 20.0_f64;
    state.water.ammonia_total_mg_n_total = tan_conc * volume_l;
    state.water.nitrate_mg_n_total = no3_conc * volume_l;
    state.water.phosphate_mg_p_total = po4_conc * volume_l;
    state.water.dissolved_inorganic_carbon_mg_c_total = dic_conc * volume_l;

    let initial_biomass = 1.0;
    state.algae.suspended_biomass_g = initial_biomass;
    state.algae.set_periphyton_total(0.0);

    state.hardware.light.enabled = true;
    state.hardware.light.intensity_index = 0.8;
    state.hardware.light.photoperiod_hours = 10.0;

    state.water.temperature_c = 27.0;
    state.process_params.algae_temp_optimum_c = 27.0;
    state.process_params.algae_temp_sigma_c = 8.0;
    state.process_params.algae_half_saturation_n_mg_n_per_l = 0.25;
    state.process_params.algae_half_saturation_p_mg_p_per_l = 0.04;
    state.process_params.algae_light_half_saturation = 0.35;
    state.process_params.algae_max_growth_rate_per_day = 0.2;
    state.process_params.algae_respiration_fraction_per_day = 0.03;

    // Hand-computed limitation factors.
    let photoperiod_norm = (10.0_f64 / 9.0).min(1.0); // 1.0
    let eff_light = 0.8 * photoperiod_norm;
    let light_factor = eff_light / (eff_light + 0.35);
    let temp_factor = 1.0_f64; // at optimum
    let din = tan_conc + no3_conc;
    let n_factor = din / (din + 0.25);
    let p_factor = po4_conc / (po4_conc + 0.04);
    let nutrient_factor = n_factor.min(p_factor);

    let gross = initial_biomass * 0.2 * light_factor * temp_factor * nutrient_factor;
    let respiration = initial_biomass * 0.03;
    let expected = initial_biomass + gross - respiration;

    step_daily_algae(&mut state);

    assert!(
        (state.algae.suspended_biomass_g - expected).abs() < 1e-6,
        "Growth must match hand-computed product of limitation factors: \
         expected {expected:.6}, got {:.6} \
         (light={light_factor:.4}, temp={temp_factor:.4}, \
          nutrient={nutrient_factor:.4})",
        state.algae.suspended_biomass_g,
    );
}

/// Temperature one sigma below optimum should reduce gross growth by
/// exp(−0.5) relative to growth at the optimum.
#[test]
fn algae_temperature_one_sigma_below_reduces_growth() {
    let build = |temperature_c: f64| {
        let mut state = base_growth_state(SimSeed(8203));
        state.plant_guilds.clear();
        state.substrate_layers.clear();
        state.microfauna.population_index = 0.0;
        state.microfauna.grazing_pressure_index = 0.0;
        let volume_l = state.water_volume_l();
        state.water.ammonia_total_mg_n_total = 1.0 * volume_l;
        state.water.nitrate_mg_n_total = 5.0 * volume_l;
        state.water.phosphate_mg_p_total = 0.5 * volume_l;
        state.water.dissolved_inorganic_carbon_mg_c_total = 25.0 * volume_l;
        state.algae.suspended_biomass_g = 1.0;
        state.algae.set_periphyton_total(0.0);
        state.water.temperature_c = temperature_c;
        state.process_params.algae_temp_optimum_c = 27.0;
        state.process_params.algae_temp_sigma_c = 8.0;
        state
    };

    let mut at_optimum = build(27.0);
    let mut one_sigma_below = build(19.0); // 27 − 8

    step_daily_algae(&mut at_optimum);
    step_daily_algae(&mut one_sigma_below);

    let growth_opt = at_optimum.algae.suspended_biomass_g - 1.0;
    let growth_cold = one_sigma_below.algae.suspended_biomass_g - 1.0;

    assert!(growth_opt > 0.0, "growth at optimum should be positive");
    assert!(
        growth_cold > 0.0,
        "growth one sigma below should still be positive"
    );

    // Gross growth scales linearly with temp_factor; respiration is identical.
    // Recover the gross values: gross = net_growth + respiration.
    let resp = 1.0 * at_optimum.process_params.algae_respiration_fraction_per_day;
    let gross_opt = growth_opt + resp;
    let gross_cold = growth_cold + resp;
    let ratio = gross_cold / gross_opt;
    let expected_ratio = (-0.5_f64).exp();

    assert!(
        (ratio - expected_ratio).abs() < 1e-6,
        "Gross-growth ratio should equal exp(−0.5) ≈ {expected_ratio:.6}, \
         got {ratio:.6}"
    );
}

/// Light off → no gross growth; only respiration loss.
#[test]
fn algae_light_off_causes_biomass_decline() {
    let mut state = base_growth_state(SimSeed(8204));
    state.plant_guilds.clear();
    state.substrate_layers.clear();
    state.microfauna.population_index = 0.0;
    state.microfauna.grazing_pressure_index = 0.0;
    let volume_l = state.water_volume_l();
    state.water.ammonia_total_mg_n_total = 1.0 * volume_l;
    state.water.nitrate_mg_n_total = 5.0 * volume_l;
    state.water.phosphate_mg_p_total = 0.5 * volume_l;
    state.water.dissolved_inorganic_carbon_mg_c_total = 25.0 * volume_l;
    state.algae.suspended_biomass_g = 1.0;
    state.algae.set_periphyton_total(0.0);
    state.hardware.light.enabled = false;
    state.process_params.algae_respiration_fraction_per_day = 0.03;

    let expected = 1.0 - (1.0 * 0.03); // only respiration loss

    step_daily_algae(&mut state);

    assert!(
        (state.algae.suspended_biomass_g - expected).abs() < 1e-9,
        "With light off, biomass should decline by exactly the respiration \
         fraction: expected {expected:.6}, got {:.6}",
        state.algae.suspended_biomass_g,
    );
}

/// Phosphorus depletion makes P the limiting nutrient, reducing growth
/// well below what nitrogen availability alone would allow.
#[test]
fn algae_phosphorus_limits_growth_below_nitrogen_potential() {
    let build = |po4_conc: f64| {
        let mut state = base_growth_state(SimSeed(8205));
        state.plant_guilds.clear();
        state.substrate_layers.clear();
        state.microfauna.population_index = 0.0;
        state.microfauna.grazing_pressure_index = 0.0;
        let volume_l = state.water_volume_l();
        state.water.ammonia_total_mg_n_total = 1.0 * volume_l;
        state.water.nitrate_mg_n_total = 5.0 * volume_l;
        state.water.phosphate_mg_p_total = po4_conc * volume_l;
        state.water.dissolved_inorganic_carbon_mg_c_total = 25.0 * volume_l;
        state.algae.suspended_biomass_g = 1.0;
        state.algae.set_periphyton_total(0.0);
        state.water.temperature_c = 27.0;
        state.process_params.algae_temp_optimum_c = 27.0;
        state
    };

    let mut p_rich = build(0.5);
    let mut p_poor = build(0.01);

    step_daily_algae(&mut p_rich);
    step_daily_algae(&mut p_poor);

    let growth_rich = p_rich.algae.suspended_biomass_g - 1.0;
    let growth_poor = p_poor.algae.suspended_biomass_g - 1.0;

    assert!(
        growth_rich > growth_poor * 2.0,
        "P-rich growth ({growth_rich:.6}) should be substantially greater \
         than P-depleted growth ({growth_poor:.6})"
    );
}

#[test]
fn low_buffer_uptake_and_mineralization_restore_starting_charge() {
    let mut state = base_growth_state(SimSeed(8099));
    state.plant_guilds.truncate(1);
    state.substrate_layers.clear();
    state.detritus = Default::default();
    state.plant_guilds[0].biomass_g = 4.0;
    state.water.ammonia_total_mg_n_total = 40.0;
    state.water.nitrate_mg_n_total = 0.0;
    state.water.alkalinity_meq_total = 0.001;
    let start_alk = state.water.alkalinity_meq_total;
    let start_tan = state.water.ammonia_total_mg_n_total;
    let start_biomass = state.plant_guilds[0].biomass_g;
    state.process_params.plant_respiration_fraction_per_day = 0.0;
    state.process_params.plant_senescence_fraction_per_day = 0.0;

    step_daily_plants(&mut state);
    let growth_g = state.plant_guilds[0].biomass_g - start_biomass;
    assert!(growth_g > 0.0);
    state.plant_guilds[0].biomass_g = start_biomass;
    state.water.dissolved_oxygen_mg_total = 1e6;
    state.microbe.ammonia_oxidizer_biomass_g = 0.0;
    state.microbe.nitrite_oxidizer_biomass_g = 0.0;
    state.microbe.comammox_biomass_g = 0.0;
    state.process_params.decomposer_growth_yield = 0.0;
    state.process_params.decomposer_decay_rate_per_hour = 0.0;
    state.process_params.decomposer_vmax_per_hour = 1e6;
    state.process_params.decomposer_k_doc_mg_c_per_l = 0.0;
    state.water.dissolved_organic_carbon_mg_c_total = plant_carbon_mg(growth_g);
    state.water.dissolved_organic_nitrogen_mg_n_total = plant_nitrogen_mg(growth_g);
    tank_core::systems::nitrogen_cycle::step_nitrogen_cycle(&mut state);

    assert!(
        (state.water.ammonia_total_mg_n_total - start_tan).abs() < 1e-8,
        "TAN {}",
        state.water.ammonia_total_mg_n_total
    );
    assert!(
        (state.water.alkalinity_meq_total - start_alk).abs() < 1e-8,
        "alkalinity {}",
        state.water.alkalinity_meq_total
    );
}

#[test]
fn producers_take_no_carbon_past_the_end_of_the_taper() -> Result<(), tank_core::SimError> {
    let mut state = base_growth_state(SimSeed(8100));
    let volume = state.water_volume_l();
    let dic = 0.01 * volume;
    state.water.alkalinity_meq_total = 4.0 * volume;
    state.water.dissolved_inorganic_carbon_mg_c_total = dic;
    state.water.ammonia_total_mg_n_total = 0.0;
    state.water.dissolved_organic_carbon_mg_c_total = 0.0;
    state.process_params.decomposer_vmax_per_hour = 0.0;
    state
        .process_params
        .photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.0;
    state
        .process_params
        .respiration_dic_rate_mg_c_per_g_per_hour = 0.0;
    state.hardware.light.photoperiod_hours = 24.0;
    state.algae.suspended_biomass_g = 2.0;
    state.algae.set_periphyton_total(2.0);
    for plant in &mut state.plant_guilds {
        plant.biomass_g = 4.0;
    }
    let mut engine = Engine::from_parts(state, vec![]);
    engine.step_hours(1)?;
    let used = dic
        - engine
            .full_state()
            .water
            .dissolved_inorganic_carbon_mg_c_total;
    assert_eq!(used, 0.0, "of {dic} mg C at pH 9");
    Ok(())
}

#[test]
fn attached_algae_go_on_with_bicarbonate_where_co2_is_gone() {
    // Drifting ones do not: nothing in the model settles or filters them.
    // Carbon that each kind takes when it is alone, as a multiple of the CO₂ in the water.
    let taken = |attached: bool, alkalinity: f64| {
        let mut state = base_growth_state(SimSeed(8101));
        let volume = state.water_volume_l();
        state.water.dissolved_inorganic_carbon_mg_c_total = 20.0 * volume;
        state.water.alkalinity_meq_total = alkalinity * volume;
        state.algae.suspended_biomass_g = if attached { 0.0 } else { 1.0 };
        state
            .algae
            .set_periphyton_total(f64::from(u8::from(attached)));
        // So much growth that CO₂ covers next to nothing of it.
        let rate = |on: bool| if on { 50.0 } else { 0.0 };
        state.process_params.algae_max_growth_rate_per_day = rate(!attached);
        state.process_params.periphyton_max_growth_rate_per_day = rate(attached);
        let co2 = tank_core::systems::chemistry::tracked_molecular_co2_mg_c(&state);
        let before = state.water.dissolved_inorganic_carbon_mg_c_total;
        step_daily_algae(&mut state);
        (before - state.water.dissolved_inorganic_carbon_mg_c_total) / co2
    };
    let (attached, drifting) = (taken(true, 1.665), taken(false, 1.665));
    assert!(
        attached > 1.5 && (0.5..=1.0 + 1e-9).contains(&drifting),
        "{attached} {drifting}"
    );
    // Past the end of the taper neither does.
    assert_eq!([taken(true, 2.6), taken(false, 2.6)], [0.0; 2]);
}

#[test]
fn fast_stems_outgrow_rosettes_in_hard_alkaline_water_via_bicarbonate(
) -> Result<(), tank_core::SimError> {
    use tank_core::systems::chemistry::resolve_carbonate_state;
    use tank_core::systems::plant_growth::{
        bicarbonate_ph_taper, BICARBONATE_PH_COMPENSATION, BICARBONATE_PH_TAPER_START,
    };

    assert_eq!(bicarbonate_ph_taper(BICARBONATE_PH_TAPER_START), 1.0);
    assert_eq!(bicarbonate_ph_taper(BICARBONATE_PH_COMPENSATION), 0.0);
    let midpoint = 0.5 * (BICARBONATE_PH_TAPER_START + BICARBONATE_PH_COMPENSATION);
    assert!((bicarbonate_ph_taper(midpoint) - 0.5).abs() < 1e-12);

    let build_tank = |guild: PlantGuild, alk_meq_per_l: f64, dic_mg_c_per_l: f64, aerated: bool| {
        let mut state = base_growth_state(SimSeed(8150));
        // Match max growth rate, habitat, and nutrient access across guilds
        // so only CO2(aq) vs HCO3- utilization differentiates growth.
        state.process_params.plant_max_growth_rate_fast_stem_per_day = 0.08;
        state
            .process_params
            .plant_max_growth_rate_root_rosette_per_day = 0.08;
        state.substrate_layers = vec![SubstrateLayerState {
            kind: SubstrateKind::ActivePlanted,
            depth_cm: 5.0,
            nutrient_store_mg_n_total: 200.0,
            nutrient_store_mg_p_total: 40.0,
            cation_exchange_capacity_index: 0.95,
            detritus_trapping_index: 0.4,
            colonizable_area_factor: SubstrateKind::ActivePlanted.default_colonizable_area_factor(),
            colonizable_area_cm2: 600.0,
            low_oxygen_tendency_index: 0.3,
            grazing_surface_index: 0.5,
            ..SubstrateLayerState::default()
        }];
        let vol = state.water_volume_l();
        state.water.alkalinity_meq_total = alk_meq_per_l * vol;
        state.water.dissolved_inorganic_carbon_mg_c_total = dic_mg_c_per_l * vol;
        state.water.ammonia_total_mg_n_total = 0.0;
        state.water.nitrate_mg_n_total = 10.0 * vol;
        state.water.phosphate_mg_p_total = 1.0 * vol;
        resolve_carbonate_state(&mut state.water, vol);
        state.plant_guilds = vec![PlantGuildState {
            guild,
            // Too few to use up the carbon of their tank, which would level the guilds.
            biomass_g: 1.0,
            health_index: 0.85,
            crowding_index: 0.0,
            habitat_index: 0.95,
            water_column_uptake_bias: Some(1.0),
            substrate_uptake_bias: Some(0.0),
        }];
        state.algae.suspended_biomass_g = 0.0;
        state.algae.set_periphyton_total(0.0);
        if aerated {
            state.process_params.reaeration_kla_base = 0.35;
            state.hardware.aeration.enabled = true;
            state.hardware.aeration.intensity = 0.5;
        }
        state
            .process_params
            .photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.0;
        state
            .process_params
            .respiration_dic_rate_mg_c_per_g_per_hour = 0.0;
        state
    };

    // Aerated buffered alkaline water (KH ~4.2, pH ~8.3): low free CO2(aq), abundant HCO3-.
    let mut hard_stem =
        Engine::from_parts(build_tank(PlantGuild::FastStem, 1.5, 18.2, true), vec![]);
    let mut hard_rosette = Engine::from_parts(
        build_tank(PlantGuild::RootFeedingRosette, 1.5, 18.2, true),
        vec![],
    );
    // Soft CO2-rich water (KH ~1.4, pH ~6.6): ample free CO2(aq) for both guilds.
    let mut soft_stem =
        Engine::from_parts(build_tank(PlantGuild::FastStem, 0.5, 10.0, false), vec![]);
    let mut soft_rosette = Engine::from_parts(
        build_tank(PlantGuild::RootFeedingRosette, 0.5, 10.0, false),
        vec![],
    );

    let inorganic_n_charge = |state: &TankState| {
        state.water.alkalinity_meq_total
            + (state.water.nitrate_mg_n_total + state.water.nitrite_mg_n_total
                - state.water.ammonia_total_mg_n_total)
                / MG_N_PER_MEQ_AMMONIA
    };
    let hard_stem_start_charge = inorganic_n_charge(hard_stem.full_state());

    for engine in [
        &mut hard_stem,
        &mut hard_rosette,
        &mut soft_stem,
        &mut soft_rosette,
    ] {
        engine.enable_budget_tracking();
        engine.step_hours(24 * 21)?;
    }

    let hard_ratio = hard_stem.snapshot().fast_stem_biomass_g
        / hard_rosette.snapshot().root_feeding_rosette_biomass_g;
    let soft_ratio = soft_stem.snapshot().fast_stem_biomass_g
        / soft_rosette.snapshot().root_feeding_rosette_biomass_g;
    assert!(
        hard_ratio > soft_ratio + 0.05,
        "bicarbonate access should widen the FastStem advantage in hard alkaline water: hard_ratio={hard_ratio:.4}, soft_ratio={soft_ratio:.4}"
    );

    // Bicarbonate carbon fixation itself conserves total alkalinity (Brewer & Goldman 1976),
    // leaving the closed-system inorganic-nitrogen + alkalinity charge balance invariant.
    let hard_stem_end_charge = inorganic_n_charge(hard_stem.full_state());
    assert!(
        (hard_stem_end_charge - hard_stem_start_charge).abs() < 1e-9,
        "charge balance drifted under bicarbonate uptake: start={hard_stem_start_charge:.9}, end={hard_stem_end_charge:.9}"
    );

    // Limit both entry points with scarce free CO₂ and abundant bicarbonate.
    let mut strict = build_tank(PlantGuild::FastStem, 1.69, 20.0, false);
    strict.process_params.plant_bicarbonate_efficiency_fast_stem = 0.0;
    strict.plant_guilds[0].biomass_g = 20.0;
    strict.hardware.light.photoperiod_hours = 24.0;
    strict.process_params.plant_half_saturation_c_mg_c_per_l = 0.0;
    strict.process_params.plant_respiration_fraction_per_day = 0.0;
    strict.process_params.plant_senescence_fraction_per_day = 0.0;
    strict.process_params.decomposer_vmax_per_hour = 0.0;
    strict.microbe.ammonia_oxidizer_biomass_g = 0.0;
    strict.microbe.nitrite_oxidizer_biomass_g = 0.0;
    strict.microbe.comammox_biomass_g = 0.0;
    let dic_before = strict.water.dissolved_inorganic_carbon_mg_c_total;
    let equilibrium = tank_core::systems::chemistry::solve_carbonate_equilibrium(
        dic_before,
        strict.water.alkalinity_meq_total,
        strict.water.temperature_c,
        strict.water_volume_l(),
    );
    // Apply the equilibrium mole fraction to the actual tracked DIC stock.
    let co2_before = dic_before * equilibrium.co2_aq_mmol_per_l
        / (equilibrium.co2_aq_mmol_per_l
            + equilibrium.hco3_mmol_per_l
            + equilibrium.co3_mmol_per_l);
    let biomass_before = strict.plant_guilds[0].biomass_g;
    let mut strict_engine = Engine::from_parts(strict.clone(), vec![]);
    strict_engine.step_hours(1)?;
    step_daily_plants(&mut strict);
    let daily_dic_debit = dic_before - strict.water.dissolved_inorganic_carbon_mg_c_total;
    assert!(daily_dic_debit > 0.0 && daily_dic_debit <= co2_before + 1e-9);
    for (entry, state) in [("hourly", strict_engine.full_state()), ("daily", &strict)] {
        let growth = state.plant_guilds[0].biomass_g - biomass_before;
        assert!(growth > 0.0, "{entry} growth");
        let carbon_debit = plant_carbon_mg(growth);
        assert!(
            carbon_debit <= co2_before + 1e-9,
            "{entry} free CO₂ cap: used={carbon_debit:.6}, available={co2_before:.6}"
        );
    }

    Ok(())
}
