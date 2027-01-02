use tank_core::systems::chemistry::solve_carbonate_equilibrium;
use tank_core::{
    compute_habitat_registry, AgeGroup, Engine, HabitatKind, HabitatMap, MicrobeState, OrganicMass,
    PlantGuild, PlayerAction, ProcessParams, SaveFile, SimError, SimSeed, SimulationEngine,
    SourceWaterProfile, TankState, APP_VERSION, SCHEMA_VERSION,
};

// Loader fixtures can contain data the public exporter refuses to write.
fn save_fixture_json(save: &SaveFile) -> String {
    serde_json::json!({
        "schema_version": save.schema_version,
        "app_version": save.app_version,
        "state": save.state,
        "queued_actions": save.queued_actions,
    })
    .to_string()
}

#[test]
fn new_engine_save_loads_before_first_hour() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(42));
    state.substrate_layers[0].depth_cm = 0.0;
    state.substrate_layers[0].detritus_trapping_index = 1.01;
    state.filter_state.clogging_index = -0.01;
    state.animal.spawn_progress_accum = -1.01;
    state.animal.juvenile.count = 2;
    state.animal.juvenile.ages = vec![AgeGroup {
        count: 3,
        days: 1.0,
        stored_g: 0.0,
        molts: 0.0,
    }];
    let queued = vec![PlayerAction::Feed { grams: 0.2 }];
    let engine = Engine::from_parts(state, queued.clone());

    let json = SaveFile::from_engine(&engine)?.to_json()?;
    let restored = SaveFile::load_engine_json(&json)?;

    let state = restored.full_state();
    assert_eq!(state.environment.hour_of_day, 0);
    assert_eq!(state.substrate_layers[0].detritus_trapping_index, 1.0);
    assert_eq!(state.substrate_layers[0].o2_penetration_depth_cm, 0.0);
    assert_eq!(state.filter_state.clogging_index, 0.0);
    assert_eq!(state.animal.spawn_progress_accum, -1.0);
    assert_eq!(state.animal.juvenile.ages[0].count, 2);
    assert_eq!(restored.queued_actions(), queued);
    Ok(())
}

#[test]
fn engine_save_rejects_inputs_that_cannot_resume() {
    let actions = vec![
        PlayerAction::RemoveShrimp { count: 25 },
        PlayerAction::AddShrimp { count: 25 },
    ];
    let engine = Engine::from_parts(TankState::new(SimSeed(42)), actions);
    assert!(matches!(
        SaveFile::from_engine(&engine),
        Err(SimError::ShrimpRemovalExceedsAvailable { .. })
    ));
}

#[test]
fn new_save_rebuilds_checked_habitat_caches() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(42));
    state.refresh_habitat_registry();
    let expected = state.clone();
    state.habitat_registry[0].flow_exposure = 1.1;
    let flow_save = SaveFile::new(state.clone(), vec![]);
    let json_error = SaveFile::load_engine_json(&flow_save.to_json()?).err();
    let typed_error = flow_save.into_engine().err();
    assert_eq!((json_error, typed_error), (None, None));

    state.plant_guilds[0].crowding_index = 1.1;
    state.substrate_layers[0].colonizable_area_factor = -1.0;
    state.substrate_layers[0].colonizable_area_cm2 = -1.0;
    let habitat = &mut state.habitat_registry[0];
    habitat.colonizable_area_cm2 = -1.0;
    habitat.flow_exposure = 1.1;
    habitat.oxygen_exposure = 1.1;
    habitat.light_exposure = 1.1;

    let save = SaveFile::new(state, vec![]);
    let decoded = SaveFile::load_engine_json(&save.to_json()?);
    let resumed = save.clone().into_engine();
    assert_eq!((decoded.err(), resumed.err()), (None, None));
    assert_eq!(save.state.plant_guilds, expected.plant_guilds);
    assert_eq!(save.state.substrate_layers, expected.substrate_layers);
    assert_eq!(save.state.habitat_registry, expected.habitat_registry);
    Ok(())
}

#[test]
fn engine_and_save_admission_share_the_projected_carbonate_limit() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(42));
    state.water.dissolved_inorganic_carbon_mg_c_total = 5.0e14;
    state.water.alkalinity_meq_total = 4.0e13;
    let json = save_fixture_json(&SaveFile::new(state.clone(), vec![]));
    let mut engine = Engine::from_parts(state.clone(), vec![]);
    let boundary_error = engine.step_hours(0).unwrap_err();
    assert!(matches!(
        boundary_error,
        SimError::InvariantViolation {
            field: "water.bicarbonate_mg_total",
            ..
        }
    ));
    assert_eq!(engine.full_state(), &state);
    assert_eq!(SaveFile::from_engine(&engine).unwrap_err(), boundary_error);
    assert_eq!(
        SaveFile::load_engine_json(&json).unwrap_err(),
        boundary_error
    );

    // Large inputs need the exact projection: this DIC total can still be
    // loaded when low alkalinity leaves most of it in dissolved CO2.
    state.water.alkalinity_meq_total = 0.0;
    let mut engine = Engine::from_parts(state, vec![]);
    engine.step_hours(0)?;
    SaveFile::load_engine_json(&SaveFile::from_engine(&engine)?.to_json()?)?;
    Ok(())
}

#[test]
fn save_load_roundtrip() -> Result<(), tank_core::SimError> {
    let mut engine = Engine::new(SimSeed(42));
    engine.apply_action(PlayerAction::Feed { grams: 1.25 })?;
    engine.apply_action(PlayerAction::ChangeAmbientTemperature { target_c: 25.5 })?;
    engine.step_hours(1)?;
    engine.apply_action(PlayerAction::ChangeLightIntensity {
        intensity_index: 0.6,
    })?;

    let save = SaveFile::from_engine(&engine)?;
    let compact = serde_json::to_string(&save).expect("serialize current-schema save");
    let json = save.to_json_pretty()?;
    let restored = SaveFile::from_json(&json)?;
    let restored_engine = restored.into_engine()?;

    let roundtrip = SaveFile::from_engine(&restored_engine)?;
    assert_eq!(json, roundtrip.to_json_pretty()?);
    assert_eq!(compact, roundtrip.to_json()?);
    assert_eq!(
        compact,
        format!(
            r#"{{"schema_version":{},"app_version":{},"state":{},"queued_actions":{}}}"#,
            save.schema_version,
            serde_json::to_string(&save.app_version).unwrap(),
            serde_json::to_string(&save.state).unwrap(),
            serde_json::to_string(&save.queued_actions).unwrap(),
        )
    );

    Ok(())
}

#[test]
fn current_schema_load_rebuilds_stale_habitat_registry() -> Result<(), tank_core::SimError> {
    let mut state = TankState::new(SimSeed(142));
    let stale_registry = state.habitat_registry.clone();
    state.plant_guilds[0].biomass_g *= 3.0;
    state.habitat_registry = stale_registry;

    let json = serde_json::to_string(&SaveFile {
        schema_version: SCHEMA_VERSION,
        app_version: APP_VERSION.to_string(),
        state,
        queued_actions: vec![],
    })
    .expect("serialize current-schema save");

    let loaded = SaveFile::from_json(&json)?;
    assert_eq!(
        loaded.state.habitat_registry,
        compute_habitat_registry(&loaded.state)
    );

    Ok(())
}

#[test]
fn current_schema_save_roundtrip_preserves_serialized_substrate_factor(
) -> Result<(), tank_core::SimError> {
    let mut state = TankState::new(SimSeed(143));
    state.substrate_layers[0].colonizable_area_factor = 0.73;
    state.refresh_habitat_registry();

    let json = serde_json::to_string(&SaveFile {
        schema_version: SCHEMA_VERSION,
        app_version: APP_VERSION.to_string(),
        state,
        queued_actions: vec![],
    })
    .expect("serialize current-schema save");

    let loaded = SaveFile::from_json(&json)?;
    assert!((loaded.state.substrate_layers[0].colonizable_area_factor - 0.73).abs() < 1e-9);

    let expected = loaded.state.geometry.footprint_area_cm2()
        * loaded.state.substrate_layers[0].depth_cm
        * 0.73;
    assert!((loaded.state.substrate_layers[0].colonizable_area_cm2 - expected).abs() < 0.01);

    Ok(())
}

#[test]
fn save_load_with_source_water_catalog() -> Result<(), tank_core::SimError> {
    let mut state = TankState::new(SimSeed(42));
    state
        .source_water_catalog
        .insert("ro_like".to_string(), SourceWaterProfile::zero());
    state.source_water_catalog.insert(
        "custom".to_string(),
        SourceWaterProfile {
            temperature_c: 25.0,
            ammonia_mg_n_per_l: 0.0,
            nitrite_mg_n_per_l: 0.0,
            nitrate_mg_n_per_l: 10.0,
            phosphate_mg_p_per_l: 0.5,
            dic_mg_c_per_l: 26.0,
            doc_mg_c_per_l: 0.0,
            don_mg_n_per_l: 0.0,
            alkalinity_meq_per_l: 2.0,
            calcium_mg_per_l: 30.0,
            magnesium_mg_per_l: 8.0,
            sodium_mg_per_l: 12.0,
            potassium_mg_per_l: 3.0,
            bicarbonate_mg_per_l: 80.0,
            chloride_mg_per_l: 15.0,
            sulfate_mg_per_l: 10.0,
        },
    );
    state.process_params = ProcessParams {
        mineralization_rate_per_day: 0.2,
        nitrification_vmax: 0.1,
        reaeration_kla_base: 0.5,
        aeration_kla_boost: 1.1,
        background_bod_mg_o2_per_g_biomass_per_hour: 0.07,
        plant_photosynthesis_o2_mg_per_g_per_hour: 0.22,
        respiration_dic_rate_mg_c_per_g_per_hour: 0.09,
        photosynthesis_dic_rate_mg_c_per_g_per_hour: 0.14,
        k_surface_w_per_m2_k: 12.0,
        k_wall_w_per_m2_k: 6.0,
        ..ProcessParams::default()
    };

    let mut engine = Engine::from_parts(state, vec![]);
    engine.step_hours(1)?;

    let save = SaveFile::from_engine(&engine)?;
    let json = save.to_json_pretty()?;
    let restored = SaveFile::from_json(&json)?;
    let restored_engine = restored.into_engine()?;

    assert_eq!(engine.full_state(), restored_engine.full_state());

    Ok(())
}

#[test]
fn save_load_resume_determinism() -> Result<(), tank_core::SimError> {
    // Run 240 hours, save, load, run 480 more vs uninterrupted 720
    let mut engine_continuous = Engine::new(SimSeed(77));
    engine_continuous.step_hours(720)?;

    let mut engine_split = Engine::new(SimSeed(77));
    engine_split.step_hours(240)?;

    let save = SaveFile::from_engine(&engine_split)?;
    let json = save.to_json_pretty()?;
    let restored = SaveFile::from_json(&json)?;
    let mut engine_resumed = restored.into_engine()?;
    engine_resumed.step_hours(480)?;

    assert_eq!(
        engine_continuous.full_state(),
        engine_resumed.full_state(),
        "Save/load/resume must produce identical state to uninterrupted run"
    );

    Ok(())
}

#[test]
fn save_load_with_active_cycle_state() -> Result<(), tank_core::SimError> {
    let mut state = TankState::new(SimSeed(78));
    // Set up active nitrogen cycle state
    state.microbe = MicrobeState {
        decomposer_biomass_g: 0.2,
        ammonia_oxidizer_biomass_g: 0.15,
        nitrite_oxidizer_biomass_g: 0.12,
        comammox_biomass_g: 0.03,
        maturity_index: 0.5,
        // Empty map: ensure_habitat_pools() will distribute using registry
        // weights on engine creation, keeping scalar and map in sync.
        decomposer_by_habitat: HabitatMap::default(),
        denitrifier_activity_index: 0.0,
        surface_film_biomass_g: 0.03,
    };
    state.filter_state.biofilter_maturity_index = 0.5;

    let mut engine = Engine::from_parts(state, vec![]);

    // Feed and run to generate active cycle state
    engine.apply_action(PlayerAction::Feed { grams: 1.0 })?;
    engine.step_hours(48)?;

    // Save, load, continue — compare with uninterrupted
    let save = SaveFile::from_engine(&engine)?;
    let json = save.to_json_pretty()?;
    let restored = SaveFile::from_json(&json)?;
    let mut resumed = restored.into_engine()?;

    let mut continued = engine;
    continued.step_hours(48)?;
    resumed.step_hours(48)?;

    assert_eq!(
        continued.full_state(),
        resumed.full_state(),
        "Save/load with active cycle state must produce identical results"
    );

    Ok(())
}

#[test]
fn schema_18_is_too_old() {
    let mut save = SaveFile::from_engine(&Engine::new(SimSeed(42))).unwrap();
    save.schema_version = 18;
    let error = SaveFile::from_json(&save_fixture_json(&save)).unwrap_err();

    assert_eq!(
        error,
        SimError::SchemaVersionTooOld {
            actual: 18,
            min_supported: tank_core::save::MIN_SUPPORTED_SCHEMA_VERSION,
        }
    );
    assert!(error
        .to_string()
        .contains("minimum supported version is 19"));
}

#[test]
fn future_schema_is_too_new() {
    let mut save = SaveFile::from_engine(&Engine::new(SimSeed(42))).unwrap();
    save.schema_version = SCHEMA_VERSION + 1;
    let error = SaveFile::from_json(&save_fixture_json(&save)).unwrap_err();

    assert_eq!(
        error,
        SimError::SchemaVersionTooNew {
            actual: SCHEMA_VERSION + 1,
            max_supported: SCHEMA_VERSION,
        }
    );
    assert!(error
        .to_string()
        .contains(&format!("newer than supported version {SCHEMA_VERSION}")));
}

#[test]
fn invalid_schema_versions_have_specific_diagnostics() {
    let overflow = format!("4294967296 is newer than supported version {SCHEMA_VERSION}");
    for (json, expected) in [
        ("{}", "missing field `schema_version`"),
        (r#"{"schema_version":"20"}"#, "must be an unsigned integer"),
        (r#"{"schema_version":20.5}"#, "must be an unsigned integer"),
        (r#"{"schema_version":4294967296}"#, overflow.as_str()),
    ] {
        let error = SaveFile::from_json(json).unwrap_err().to_string();
        assert!(error.contains("schema_version"), "{error}");
        assert!(error.contains(expected), "{error}");
    }
}

#[test]
fn malformed_current_save_with_negative_reserve_is_rejected() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(101));
    state.animal.adult.reserve.n_mg = -0.01;

    let json = serde_json::json!({
        "schema_version": SCHEMA_VERSION,
        "app_version": APP_VERSION,
        "state": state,
        "queued_actions": [],
    })
    .to_string();

    let err = SaveFile::from_json(&json).unwrap_err();

    assert_eq!(
        err,
        SimError::InvariantViolation {
            field: "animal.adult.reserve",
            value: -0.01,
        }
    );

    Ok(())
}

#[test]
fn malformed_current_save_with_invalid_shrimp_partition_sum_is_rejected() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(102));
    state
        .process_params
        .shrimp_respiration_fraction_of_assimilated = 0.6;
    state
        .process_params
        .shrimp_excretion_fraction_of_assimilated = 0.1;
    state.process_params.shrimp_growth_fraction_of_assimilated = 0.1;

    let json = serde_json::json!({
        "schema_version": SCHEMA_VERSION,
        "app_version": APP_VERSION,
        "state": state,
        "queued_actions": [],
    })
    .to_string();

    let err = SaveFile::from_json(&json).unwrap_err();

    match err {
        SimError::InvariantViolation { field, value } => {
            assert_eq!(field, "process.shrimp_assimilated_partition_sum");
            assert!(
                (value - 0.8).abs() < 1e-12,
                "unexpected partition sum: {value}"
            );
        }
        other => panic!("expected shrimp partition invariant violation, got: {other:?}"),
    }

    Ok(())
}

#[test]
fn malformed_current_save_with_invalid_shrimp_stage_duration_is_rejected() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(112));
    state.shrimp_params.juvenile_to_subadult_days = 0.0;

    let json = serde_json::json!({
        "schema_version": SCHEMA_VERSION,
        "app_version": APP_VERSION,
        "state": state,
        "queued_actions": [],
    })
    .to_string();

    let err = SaveFile::from_json(&json).unwrap_err();

    assert_eq!(
        err,
        SimError::InvariantViolation {
            field: "shrimp_params.juvenile_to_subadult_days",
            value: 0.0,
        }
    );

    Ok(())
}

#[test]
fn malformed_current_save_with_invalid_molt_mineral_parameters_is_rejected() {
    let invalid_cases = [
        ("shrimp_params.ca_min_mg_per_l", -1.0),
        ("shrimp_params.mg_min_mg_per_l", 0.0),
        ("shrimp_params.molt_reserve_fraction", 0.0),
        ("shrimp_params.molt_condition_weight", 1.2),
        ("shrimp_params.molt_reserve_weight", -0.1),
        (
            "shrimp_params.failed_molt_accum_increase_per_failed_stage",
            -0.1,
        ),
        (
            "shrimp_params.failed_molt_accum_recovery_per_successful_stage",
            -0.1,
        ),
        ("shrimp_params.failed_molt_stress_blend", 1.2),
        ("shrimp_params.molt_failure_poor_condition_threshold", 1.2),
        ("shrimp_params.molt_failure_instability_threshold", -0.1),
        ("shrimp_params.temp_condition_low_divisor_c", 0.0),
        ("shrimp_params.temp_condition_high_divisor_c", 0.0),
        ("shrimp_params.temp_condition_min_factor", 1.2),
        ("shrimp_params.molt_stress_warning_threshold", 1.2),
        ("shrimp_params.molt_stress_mortality_threshold", 1.2),
        ("shrimp_params.molt_stress_mineral_gh_weight", 1.2),
        ("shrimp_params.molt_stress_mineral_ca_weight", -0.1),
        ("shrimp_params.molt_stress_mineral_mg_weight", 1.2),
        ("shrimp_params.molt_stress_pressure_hourly_weight", 1.2),
        ("shrimp_params.molt_stress_condition_midpoint", 1.2),
        ("shrimp_params.molt_stress_thermal_cap", 1.2),
        ("shrimp_params.molt_stress_rise_smoothing", 1.2),
        ("shrimp_params.molt_stress_decay_smoothing", -0.1),
        ("shrimp_params.molt_gh_excess_penalty_divisor", 0.0),
        ("shrimp_params.molt_mineral_factor_floor", 1.2),
        ("shrimp_params.juvenile_molt_interval_days", 0.0),
        ("shrimp_params.sub_adult_molt_interval_days", 0.0),
        ("shrimp_params.molt_success_threshold", 1.2),
        ("shrimp_params.critical_molt_gh_ratio", 1.2),
        ("shrimp_params.chloride_protection_factor", -1.0),
        ("shrimp_params.nh3_stress_threshold_mg_n_per_l", -0.1),
        ("shrimp_params.nh3_stress_response_scale", -0.1),
        ("shrimp_params.condition_do_reference_mg_l", 0.0),
        ("shrimp_params.condition_nh3_sensitivity", -0.1),
        ("shrimp_params.condition_nitrite_sensitivity", -0.1),
        ("shrimp_params.condition_hourly_stress_penalty_weight", 1.2),
        ("shrimp_params.low_temp_repro_ramp_width_c", 0.0),
        ("shrimp_params.tan_repro_full_suppression_mg_n_per_l", 0.0),
        ("shrimp_params.no2_repro_full_suppression_mg_n_per_l", 0.0),
        ("shrimp_params.egg_drop_max_probability", 1.2),
        ("shrimp_params.egg_oxygen_reference_mg_l", 0.0),
        ("shrimp_params.reproductive_readiness_smoothing", -0.1),
        ("shrimp_params.full_clutch_condition_threshold", 1.2),
    ];

    let save = serde_json::to_value(SaveFile::new(TankState::new(SimSeed(120)), vec![])).unwrap();
    for (field, value) in invalid_cases {
        let mut invalid = save.clone();
        let key = field.strip_prefix("shrimp_params.").unwrap();
        let params = invalid["state"]["shrimp_params"].as_object_mut().unwrap();
        *params.get_mut(key).unwrap() = value.into();
        let err = SaveFile::from_value(invalid).unwrap_err();
        assert_eq!(err, SimError::InvariantViolation { field, value });
    }
}

#[test]
fn malformed_current_save_with_invalid_molt_condition_weight_sum_is_rejected(
) -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(127));
    state.shrimp_params.molt_condition_weight = 0.8;
    state.shrimp_params.molt_reserve_weight = 0.3;

    let json = serde_json::json!({
        "schema_version": SCHEMA_VERSION,
        "app_version": APP_VERSION,
        "state": state,
        "queued_actions": [],
    })
    .to_string();

    let err = SaveFile::from_json(&json).unwrap_err();

    assert_eq!(
        err,
        SimError::InvariantViolation {
            field: "shrimp_params.molt_condition_weight + shrimp_params.molt_reserve_weight",
            value: 1.1,
        }
    );

    Ok(())
}

#[test]
fn malformed_current_save_with_invalid_molt_stress_mineral_weight_sum_is_rejected(
) -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(128));
    state.shrimp_params.molt_stress_mineral_gh_weight = 0.6;
    state.shrimp_params.molt_stress_mineral_ca_weight = 0.3;
    state.shrimp_params.molt_stress_mineral_mg_weight = 0.3;

    let json = serde_json::json!({
        "schema_version": SCHEMA_VERSION,
        "app_version": APP_VERSION,
        "state": state,
        "queued_actions": [],
    })
    .to_string();

    let err = SaveFile::from_json(&json).unwrap_err();

    assert_eq!(
        err,
        SimError::InvariantViolation {
            field: "shrimp_params.molt_stress_mineral_gh_weight + shrimp_params.molt_stress_mineral_ca_weight + shrimp_params.molt_stress_mineral_mg_weight",
            value: 1.2,
        }
    );

    Ok(())
}

#[test]
fn malformed_current_save_with_inverted_shrimp_thermal_penalty_range_is_rejected(
) -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(113));
    state.shrimp_params.high_temp_repro_penalty_start_c = 33.0;
    state.shrimp_params.high_temp_repro_penalty_full_c = 30.0;

    let json = serde_json::json!({
        "schema_version": SCHEMA_VERSION,
        "app_version": APP_VERSION,
        "state": state,
        "queued_actions": [],
    })
    .to_string();

    let err = SaveFile::from_json(&json).unwrap_err();

    assert_eq!(
        err,
        SimError::OrderingViolation {
            lower_field: "shrimp_params.high_temp_repro_penalty_start_c",
            lower_value: 33.0,
            upper_field: "shrimp_params.high_temp_repro_penalty_full_c",
            upper_value: 30.0,
        }
    );

    Ok(())
}

#[test]
fn malformed_current_save_with_inverted_stage_molt_intervals_is_rejected() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(126));
    state.shrimp_params.juvenile_molt_interval_days = 12.0;
    state.shrimp_params.sub_adult_molt_interval_days = 10.0;

    let json = serde_json::json!({
        "schema_version": SCHEMA_VERSION,
        "app_version": APP_VERSION,
        "state": state,
        "queued_actions": [],
    })
    .to_string();

    let err = SaveFile::from_json(&json).unwrap_err();

    assert_eq!(
        err,
        SimError::OrderingViolation {
            lower_field: "shrimp_params.juvenile_molt_interval_days",
            lower_value: 12.0,
            upper_field: "shrimp_params.sub_adult_molt_interval_days",
            upper_value: 10.0,
        }
    );

    Ok(())
}

#[test]
fn current_save_rejects_missing_shrimp_egg_cohort_bookkeeping() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(114));
    state.animal.adult.count = 4;
    state.animal.berried_females_count = 3;
    state.animal.egg_progress_days = 6.0;
    state.animal.egg_cohorts = vec![
        tank_core::EggCohort {
            count: 2,
            progress_days: 4.0,
            eggs: 25,
            ripened_c: None,
        },
        tank_core::EggCohort {
            count: 0,
            progress_days: 9.0,
            eggs: 25,
            ripened_c: None,
        },
    ];

    let json = serde_json::json!({
        "schema_version": SCHEMA_VERSION,
        "app_version": APP_VERSION,
        "state": state,
        "queued_actions": [],
    })
    .to_string();

    assert!(matches!(
        SaveFile::from_json(&json),
        Err(SimError::InvariantViolation {
            field: "animal.egg_cohort_count_total",
            ..
        })
    ));
    Ok(())
}

#[test]
fn malformed_current_save_with_out_of_range_death_biomass_fraction_is_rejected(
) -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(104));
    state.process_params.death_biomass_to_detritus_fraction = 2.0;

    let json = serde_json::json!({
        "schema_version": SCHEMA_VERSION,
        "app_version": APP_VERSION,
        "state": state,
        "queued_actions": [],
    })
    .to_string();

    let err = SaveFile::from_json(&json).unwrap_err();

    assert_eq!(
        err,
        SimError::InvariantViolation {
            field: "process.death_biomass_to_detritus_fraction",
            value: 2.0,
        }
    );

    Ok(())
}

#[test]
fn load_rejects_out_of_range_caches_before_rebuilding_them() {
    let save =
        serde_json::to_value(SaveFile::from_engine(&Engine::new(SimSeed(42))).unwrap()).unwrap();
    for (pointer, value, field) in [
        ("/state/water/ph", 20.0, "water.ph"),
        ("/state/water/ph", 5.49, "water.ph"),
        (
            "/state/plant_guilds/0/crowding_index",
            1.01,
            "plant.crowding_index",
        ),
        (
            "/state/habitat_registry/0/flow_exposure",
            -0.01,
            "habitat.flow_exposure",
        ),
        (
            "/state/substrate_layers/0/o2_penetration_depth_cm",
            20.0,
            "substrate.o2_penetration_depth_cm",
        ),
    ] {
        let mut invalid = save.clone();
        *invalid.pointer_mut(pointer).unwrap() = value.into();
        let error = SaveFile::from_value(invalid).unwrap_err();
        assert!(error.to_string().contains(field), "{error}");
    }
}

#[test]
fn typed_resume_preserves_in_range_carbonate_and_stability() -> Result<(), SimError> {
    let mut save = SaveFile::from_engine(&Engine::new(SimSeed(42)))?;
    save.state.water.ph = 6.5;
    save.state.water.bicarbonate_mg_total = 1.0;
    save.state.stability_tracker.prev_ph = 6.3;

    let loaded = save.into_engine()?;
    let state = loaded.full_state();
    assert_eq!(state.water.ph, 6.5);
    assert_eq!(state.water.bicarbonate_mg_total, 1.0);
    assert_eq!(state.stability_tracker.prev_ph, 6.3);
    Ok(())
}

#[test]
fn current_schema_load_repairs_stale_carbonate_caches() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(103));
    let volume_l = state.water_volume_l();
    let expected = solve_carbonate_equilibrium(
        state.water.dissolved_inorganic_carbon_mg_c_total,
        state.water.alkalinity_meq_total,
        state.water.temperature_c,
        volume_l,
    );

    state.water.ph = 6.05;
    state.water.bicarbonate_mg_total = 1.0;
    state.stability_tracker.prev_ph = 6.05;
    state.stability_tracker.instability_index = 0.42;

    let json = serde_json::json!({
        "schema_version": SCHEMA_VERSION,
        "app_version": APP_VERSION,
        "state": state,
        "queued_actions": [],
    })
    .to_string();

    let loaded = SaveFile::from_json(&json)?;

    assert!((loaded.state.water.ph - expected.ph).abs() < 1e-9);
    assert!(
        (loaded.state.water.bicarbonate_mg_total - expected.hco3_mmol_per_l * 61.0 * volume_l)
            .abs()
            < 1e-6
    );
    assert!((loaded.state.stability_tracker.prev_ph - expected.ph).abs() < 1e-9);
    assert!(
        (loaded.state.stability_tracker.instability_index - 0.42).abs() < 1e-12,
        "repairing stale caches should not wipe tracker history"
    );

    Ok(())
}

// ---- oxic/suboxic zone state round-trip tests ----

#[test]
fn save_load_roundtrip_preserves_o2_penetration_depth() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(200));
    // Set a non-default penetration depth on each layer.
    for layer in &mut state.substrate_layers {
        layer.o2_penetration_depth_cm = layer.depth_cm * 0.35;
    }
    state.refresh_habitat_registry();

    let save = SaveFile {
        schema_version: SCHEMA_VERSION,
        app_version: APP_VERSION.to_string(),
        state: state.clone(),
        queued_actions: vec![],
    };
    let json = save.to_json_pretty()?;
    let loaded = SaveFile::from_json(&json)?;

    for (orig, loaded_layer) in state
        .substrate_layers
        .iter()
        .zip(&loaded.state.substrate_layers)
    {
        assert!(
            (orig.o2_penetration_depth_cm - loaded_layer.o2_penetration_depth_cm).abs() < 1e-12,
            "o2_penetration_depth_cm should survive round-trip: original={}, loaded={}",
            orig.o2_penetration_depth_cm,
            loaded_layer.o2_penetration_depth_cm,
        );
        assert!(
            (orig.porosity - loaded_layer.porosity).abs() < 1e-12,
            "porosity should survive round-trip: original={}, loaded={}",
            orig.porosity,
            loaded_layer.porosity,
        );
    }

    Ok(())
}

#[test]
fn save_load_roundtrip_preserves_zero_penetration_depth() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(202));
    for layer in &mut state.substrate_layers {
        layer.o2_penetration_depth_cm = 0.0;
    }
    state.refresh_habitat_registry();

    let json = SaveFile {
        schema_version: SCHEMA_VERSION,
        app_version: APP_VERSION.to_string(),
        state,
        queued_actions: vec![],
    }
    .to_json_pretty()?;
    let loaded = SaveFile::from_json(&json)?;

    assert!(
        loaded
            .state
            .substrate_layers
            .iter()
            .all(|layer| layer.o2_penetration_depth_cm.abs() < 1e-12),
        "valid 0 cm penetration should survive round-trip without being treated as uncomputed"
    );
    assert!(
        loaded.state.substrate_oxic_zone_geometry().volume_cm3.abs() < 1e-12,
        "0 cm penetration should leave no oxic substrate volume after load"
    );

    Ok(())
}

/// Until schema 26 adults weighed 120 mg from the day on which they matured, and stored without a limit beside it.
#[test]
fn a_schema_26_colony_weighs_what_it_did() {
    let mut state = tank_core::TankState::new(SimSeed(9));
    let params = &mut state.shrimp_params;
    (params.mature_mass_g, params.sub_adult_mass_g) = (0.12 - 1e-9, 0.08);
    for (stage, count, stored_g) in [
        (&mut state.animal.adult, 9, 0.11),
        (&mut state.animal.sub_adult, 4, 0.01),
        (&mut state.animal.juvenile, 70, 0.003),
    ] {
        stage.count = count;
        stage.reserve = tank_core::OrganicMass::shrimp(f64::from(count) * stored_g, params);
        stage.ages = vec![tank_core::AgeGroup {
            count,
            days: 1.0,
            stored_g,
            molts: 0.0,
        }];
    }
    state.animal.adult.ages.clear();
    let mut old = serde_json::to_value(
        SaveFile::from_engine(&Engine::from_parts(state.clone(), vec![])).unwrap(),
    )
    .unwrap();
    old["schema_version"] = 26.into();
    let params = old["state"]["shrimp_params"].as_object_mut().unwrap();
    params.remove("mature_mass_g");
    // Body that is counted anew does not make up for a store below nothing.
    let mut damaged = old.clone();
    damaged["state"]["animal"]["adult"]["reserve"]["n_mg"] = (-1.0).into();
    assert!(SaveFile::load_engine_value(damaged).is_err());
    let mut engine = SaveFile::load_engine_json(&old.to_string()).unwrap();
    let new = engine.full_state();
    assert!((new.total_nitrogen() - state.total_nitrogen()).abs() < 1e-6);
    assert!((new.total_carbon() - state.total_carbon()).abs() < 1e-5);
    let params = &new.shrimp_params;
    assert_eq!(
        [params.mature_mass_g, params.sub_adult_mass_g],
        [0.05, 0.024]
    );
    // Masses that differ by rounding alone leave the curve of growth no way to go.
    let mut near = params.clone();
    (near.sub_adult_mass_g, near.adult_mass_g) = (0.05 - 1e-15, 0.05 + 1e-15);
    assert!(tank_core::invariants::validate_shrimp_runtime_params(&near).is_err());
    engine.step_hours(24).unwrap();
    assert!(engine.full_state().animal.adult.count <= 13);
}

/// Until schema 27 the adults of the day on which a clutch hatched decided how many eggs it had.
#[test]
fn a_clutch_of_schema_27_has_what_it_would_have_hatched() {
    let mut state = TankState::new(SimSeed(9));
    state.animal = tank_core::AnimalState::with_adults(4, &state.shrimp_params);
    state.animal.adult.reserve = state.animal.adult.reserve.scale(0.5);
    state.animal.berried_females_count = 1;
    let eggs = state.animal.clutch(&state.shrimp_params);
    assert!((10..25).contains(&eggs));
    state.animal.egg_cohorts = vec![tank_core::EggCohort {
        count: 1,
        progress_days: 3.0,
        eggs,
        ripened_c: None,
    }];
    let engine = Engine::from_parts(state, vec![]);
    let new = serde_json::to_value(SaveFile::from_engine(&engine).unwrap()).unwrap();
    let cohort = |value: &mut serde_json::Value| {
        value["state"]["animal"]["egg_cohorts"][0]
            .as_object_mut()
            .unwrap()
            .clone()
    };
    let mut old = new.clone();
    old["schema_version"] = 27.into();
    let mut without = cohort(&mut old);
    without.remove("eggs");
    old["state"]["animal"]["egg_cohorts"][0] = without.into();
    // What later schemas added is not there while the eggs are counted.
    for later in ["shed_last_night", "digesting_given"] {
        old["state"]["animal"]
            .as_object_mut()
            .unwrap()
            .remove(later);
    }
    let params = old["state"]["shrimp_params"].as_object_mut().unwrap();
    params.remove("hatchling_loss_cm2_per_day").unwrap();
    let loaded = SaveFile::from_json(&old.to_string()).unwrap();
    assert_eq!(loaded.state.animal.egg_cohorts[0].eggs, eggs);
    for damage in [26.into(), 0.into(), (-1).into(), serde_json::Value::Null] {
        let mut damaged = new.clone();
        damaged["state"]["animal"]["egg_cohorts"][0]["eggs"] = damage;
        assert!(SaveFile::from_json(&damaged.to_string()).is_err());
    }
    old["state"]["animal"]["egg_cohorts"][0] = 5.into();
    assert!(SaveFile::from_json(&old.to_string()).is_err());
}

/// The step from schema 25 rebuilds the stages from counts, days and sums that nobody has checked yet, and body
/// composition turns reserves into bodies.
#[test]
fn a_damaged_colony_of_an_older_save_is_refused() {
    let engine = Engine::from_parts(TankState::new(SimSeed(1)), vec![]);
    let mut old = serde_json::to_value(SaveFile::from_engine(&engine).unwrap()).unwrap();
    old["schema_version"] = 25.into();
    for stage in ["adult", "sub_adult", "juvenile"] {
        old["state"]["animal"][stage]["count"] = 10.into();
        old["state"]["animal"][stage]["maturation_accum"] = 10.0.into();
    }
    // From schema 26 on nothing before the last step looks at the stages.
    let mut later = old.clone();
    later["schema_version"] = 26.into();
    for stage in ["adult", "sub_adult", "juvenile"] {
        later["state"]["animal"][stage] = 5.into();
        assert!(SaveFile::load_engine_value(later.clone()).is_err());
        later["state"]["animal"][stage] = old["state"]["animal"][stage].clone();
    }
    let load = |changes: &[(&str, serde_json::Value)]| {
        let mut old = old.clone();
        for (at, bad) in changes {
            *old.pointer_mut(at).unwrap() = bad.clone();
        }
        SaveFile::load_engine_value(old)
    };
    load(&[]).unwrap();
    let (params, count) = ("/state/shrimp_params", "/state/animal/juvenile/count");
    let days = "/state/shrimp_params/juvenile_to_subadult_days";
    let sum = "/state/animal/juvenile/maturation_accum";
    // Halfway through a stage longer than any count of days.
    load(&[(days, 1e20.into()), (sum, 5.0.into())]).unwrap();
    let [n, c, p] = ["nitrogen", "carbon", "phosphorus"]
        .map(|element| format!("{params}/body_{element}_mg_per_g_wet_mass"));
    let mut damaged = vec![
        vec![(params, serde_json::json!(5))],
        vec![(params, serde_json::json!([]))],
        vec![(count, u64::MAX.into())],
        vec![
            (count, 4_000_000_000_u64.into()),
            (sum, 2e9.into()),
            (days, 1e300.into()),
        ],
        vec![(sum, (-1e-9).into())],
        vec![(sum, 10.001.into())],
        vec![(sum, 1e300.into())],
        // As a number that is not finite is written.
        vec![(sum, serde_json::Value::Null)],
        vec![(sum, "4".into())],
        vec![("/state/animal/sub_adult/maturation_accum", 11.0.into())],
        vec![("/state/animal/adult/maturation_accum", 11.0.into())],
        vec![
            (&n, 1e-308.into()),
            (&c, 1e-308.into()),
            (&p, 1e-308.into()),
        ],
    ];
    damaged.retain(|changes| load(changes).is_ok());
    assert!(damaged.is_empty(), "accepted: {damaged:?}");
    let stage = old["state"]["animal"]["juvenile"].as_object_mut().unwrap();
    stage.remove("maturation_accum");
    let error = SaveFile::load_engine_value(old).err().unwrap().to_string();
    assert!(error.contains("juvenile.maturation_accum"), "{error}");
}

/// All of a stage shed on one day until schema 29, which kept the days since then and not who sheds when.
#[test]
fn a_colony_of_schema_28_sheds_no_more_on_the_first_night_than_later() {
    let mut state = TankState::new(SimSeed(1));
    state.animal.adult.count = 56;
    let brood = tank_core::AgeGroup {
        count: 1,
        ..Default::default()
    };
    state.animal.adult.ages = vec![brood; 56];
    let engine = Engine::from_parts(state, vec![]);
    let mut old = serde_json::to_value(SaveFile::from_engine(&engine).unwrap()).unwrap();
    old["schema_version"] = 28.into();
    old["state"]["animal"]["adult"]["molt_timer_days"] = 27.0.into();
    for group in old["state"]["animal"]["adult"]["ages"]
        .as_array_mut()
        .unwrap()
    {
        group.as_object_mut().unwrap().remove("molts");
    }
    let mut lone = old.clone();
    let mut engine = SaveFile::load_engine_value(old).unwrap();
    let molts = |engine: &Engine| -> Vec<f64> {
        let ages = &engine.full_state().animal.adult.ages;
        ages.iter().map(|group| group.molts).collect()
    };
    let before = molts(&engine);
    engine.step_hours(24).unwrap();
    let after = molts(&engine);
    assert_eq!(after.len(), 56, "all of them live");
    let shed = before
        .iter()
        .zip(&after)
        .filter(|(before, after)| after < before);
    // Two in the mean, from 21 to 28 days apart.
    let shed = shed.count();
    assert!((1..=4).contains(&shed), "{shed} shed at once");

    // Shrimp in no brood are one, spread like any other.
    lone["state"]["animal"]["adult"]["ages"] = serde_json::json!([]);
    let mut engine = SaveFile::load_engine_value(lone).unwrap();
    let ages = &engine.full_state().animal.adult.ages;
    assert_eq!((ages.len(), ages[0].count), (1, 56));
    for _ in 0..28 {
        engine.step_hours(24).unwrap();
        let [shed, ..] = engine.full_state().animal.shed_last_night;
        assert!(shed <= 4, "{shed} shed at once");
    }
}

/// All plants held the same nitrogen and phosphorus until schema 30.
#[test]
fn plants_of_schema_29_lack_no_nutrients() {
    let engine = Engine::from_parts(TankState::new(SimSeed(1)), vec![]);
    let new = serde_json::to_value(SaveFile::from_engine(&engine).unwrap()).unwrap();
    let mut old = new.clone();
    let plant = |file: &mut serde_json::Value, tissue: Option<[f64; 2]>| {
        let plant = file["state"]["plant_guilds"][0].as_object_mut().unwrap();
        plant.remove("tissue_mg_per_g").unwrap();
        plant.extend(tissue.map(|tissue| ("tissue_mg_per_g".into(), serde_json::json!(tissue))));
    };
    plant(&mut old, None);
    assert!(SaveFile::load_engine_value(old.clone()).is_err());
    old["schema_version"] = 29.into();
    let loaded = SaveFile::load_engine_value(old).unwrap();
    assert_eq!(loaded.full_state(), engine.full_state());

    let loads = |tissue| {
        let mut file = new.clone();
        plant(&mut file, Some(tissue));
        SaveFile::load_engine_value(file).is_ok()
    };
    assert!(loads(tank_core::LEAST_PLANT_TISSUE));
    for tissue in [[9.9, 4.0], [28.1, 4.0], [28.0, 0.7], [28.0, 4.1]] {
        assert!(!loads(tissue), "{tissue:?}");
    }
}

/// Broods that no tank can come to hold would stop it in the first days.
/// Each list and name may be as long as its bound and no longer. No tank comes near one.
#[test]
fn lists_and_names_of_a_save_have_bounds() {
    use serde_json::{json, Value};
    let mut engine = Engine::from_parts(TankState::seeded_example(SimSeed(1)), vec![]);
    let feed = PlayerAction::Feed { grams: 0.0 };
    let full = (0..=1000).try_for_each(|_| engine.apply_action(feed.clone()));
    assert_eq!(full, Err(SimError::QueueFull));
    assert_eq!(engine.queued_len(), 1000);
    engine.step_hours(1).unwrap();
    engine.apply_action(feed.clone()).unwrap();

    let save = serde_json::to_value(SaveFile::from_engine(&engine).unwrap()).unwrap();
    let first = |list: &str| save["state"][list][0].clone();
    let event = json!({"day": 0, "hour": 0, "severity": "Info", "kind": "Feeding", "cause_codes": [], "summary": ""});
    let water = json!(tank_core::SourceWaterProfile::zero());
    let cohort = json!({"count": 0, "progress_days": 0.0, "eggs": 1});
    let mut layer = first("substrate_layers");
    layer["depth_cm"] = 0.0.into();
    layer["o2_penetration_depth_cm"] = 0.0.into();
    let list = |item: &Value, n| json!(vec![item; n]);
    let map = |item: &Value, n| (0..n).map(|i| (i.to_string(), item.clone())).collect();
    let name = |item: &Value, n| json!({ "x".repeat(n): item });
    let text = |_: &Value, n| json!("x".repeat(n));
    type Long = fn(&Value, usize) -> Value;
    let bounds: [(&str, usize, Long, Value); 11] = [
        ("/queued_actions", 1000, list, json!(feed)),
        ("/state/plant_guilds", 1, list, first("plant_guilds")),
        ("/state/substrate_layers", 16, list, layer),
        (
            "/state/habitat_registry",
            64,
            list,
            first("habitat_registry"),
        ),
        ("/state/source_water_catalog", 64, map, water.clone()),
        ("/state/source_water_catalog", 64, name, water),
        ("/state/animal/egg_cohorts", 4000, list, cohort),
        ("/state/event_log", 1000, list, event.clone()),
        ("/state/event_log/0/summary", 1000, text, json!(0)),
        (
            "/state/event_log/0/cause_codes",
            32,
            list,
            json!("RoutineAction"),
        ),
        ("/state/shrimp_params/species_name", 100, text, json!(0)),
    ];
    for (field, most, long, item) in bounds {
        let load = |n| {
            let mut save = save.clone();
            save["state"]["event_log"] = json!([event]);
            *save.pointer_mut(field).unwrap() = long(&item, n);
            let read = SaveFile::from_value(save.clone()).map(drop);
            assert_eq!(SaveFile::load_engine_value(save).map(drop), read);
            read
        };
        assert_eq!(load(most), Ok(()), "{field}");
        let error = load(most + 1).expect_err(field).to_string();
        let name = field.rsplit(['/', '_']).next().unwrap();
        assert!(
            error.contains(name) && error.contains(&format!("at most {most}")),
            "{field}: {error}"
        );
    }
}

#[test]
fn a_save_names_only_events_that_there_are() {
    let mut state = TankState::seeded_example(SimSeed(1));
    state.last_event_day.insert("Feeding".into(), 0);
    let cause = "MoltFailure LowMinerals";
    state.last_event_day.insert(cause.into(), 0);
    let mut save = serde_json::to_value(SaveFile::new(state.clone(), vec![])).unwrap();
    SaveFile::from_value(save.clone()).unwrap();
    for name in ["Feeding LowMinerals", "MoltFailure Fed", "Fed"] {
        let mut other = state.clone();
        other.last_event_day.insert(name.into(), 0);
        assert!(SaveFile::from_engine(&Engine::from_parts(other, vec![])).is_err());
        save["state"]["last_event_day"] = serde_json::json!({ name: 0 });
        let error = SaveFile::from_value(save.clone()).unwrap_err().to_string();
        assert!(error.contains(name), "{error}");
    }
}

#[test]
fn a_save_with_impossible_broods_is_refused() {
    let mut state = TankState::new(SimSeed(1));
    state.animal.juvenile.count = 1;
    let engine = Engine::from_parts(state, vec![]);
    let save = serde_json::to_value(SaveFile::from_engine(&engine).unwrap()).unwrap();
    SaveFile::load_engine_value(save.clone()).unwrap();
    let brood = |count: u32| serde_json::json!({"count": count, "days": 1.0, "stored_g": 0.0, "molts": 0.0});
    let aged =
        |days: f64| serde_json::json!({"count": 1, "days": days, "stored_g": 0.0, "molts": 0.0});
    let shed = |molts: f64| serde_json::json!([{"count": 1, "days": 1.0, "stored_g": 0.0, "molts": molts}]);
    let shell = |count: u32, left: f64| {
        let shed = serde_json::json!({"n_mg": 0.1, "c_mg": 1.0, "p_mg": 0.01});
        serde_json::json!([{"count": count, "days": 1, "body_g": 0.1, "shed": shed, "left": left}])
    };
    let mut littered = save.clone();
    littered["state"]["animal"]["adult"]["shells"] = shell(1, 1.0);
    SaveFile::load_engine_value(littered).unwrap();
    // The days of a brood may be as many as those of its stage, however long a file makes that.
    let mut slow = save.clone();
    for stage in ["juvenile_to_subadult_days", "subadult_to_adult_days"] {
        slow["state"]["shrimp_params"][stage] = 3661.0.into();
    }
    slow["state"]["animal"]["juvenile"]["ages"] = serde_json::json!([aged(3661.0)]);
    let mut engine = SaveFile::load_engine_value(slow.clone()).unwrap();
    engine.step_hours(25).unwrap();
    let heavy = serde_json::json!({"n_mg": 1e8, "c_mg": 1e8, "p_mg": 1e8});
    // Each may lie in a tank, but not all of them, for they end as fine detritus.
    let mut heavy_shells = vec![shell(1, 1.0)[0].clone(); 11];
    for shell in &mut heavy_shells {
        shell["shed"]["n_mg"] = 1e8.into();
    }
    let accepted: Vec<_> = [
        (
            "animal/juvenile/ages",
            serde_json::json!([brood(1), brood(0)]),
        ),
        ("animal/juvenile/reserve", heavy),
        ("animal/juvenile/ages", serde_json::json!([aged(3662.0)])),
        ("animal/juvenile/ages", shed(-0.1)),
        ("animal/juvenile/ages", shed(5.1)),
        ("animal/adult/shells", shell(1, 0.0)),
        ("animal/adult/shells", shell(1, 1.1)),
        ("animal/adult/shells", shell(0, 1.0)),
        (
            "animal/adult/shells",
            vec![shell(1, 1.0)[0].clone(); 33].into(),
        ),
        ("animal/adult/shells", heavy_shells.into()),
    ]
    .into_iter()
    .filter(|(at, bad)| {
        let mut save = save.clone();
        // The least body that a file may name, so that the reserve is of many grams.
        for element in ["nitrogen", "carbon", "phosphorus"] {
            save["state"]["shrimp_params"][format!("body_{element}_mg_per_g_wet_mass")] =
                1.0.into();
        }
        SaveFile::load_engine_value(save.clone()).unwrap();
        *save.pointer_mut(&format!("/state/{at}")).unwrap() = bad.clone();
        // The refusal names what is wrong.
        SaveFile::load_engine_value(save)
            .err()
            .is_none_or(|error| !error.to_string().contains(&at.replace('/', ".")))
    })
    .collect();
    assert!(
        accepted.is_empty(),
        "accepted, or by another name: {accepted:?}"
    );
}

/// Stores that do not add up to the reserve are brought to it, however small they are.
#[test]
fn vanishing_stores_beside_a_reserve_do_not_stop_the_tank() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(1));
    state.animal.juvenile.count = 10;
    state.animal.juvenile.reserve = OrganicMass::shrimp(0.1, &state.shrimp_params);
    state.animal.juvenile.ages = vec![AgeGroup {
        count: 10,
        days: 1.0,
        stored_g: f64::from_bits(1),
        molts: 0.0,
    }];
    // Nobody keeps anything of what they eat, so no share of the reserve is anybody's.
    state.animal.fed.found = 0.0;
    let mut engine = Engine::from_parts(state, vec![]);
    engine.step_hours(48)
}

#[test]
fn malformed_save_reports_the_field_path() {
    let mut save =
        serde_json::to_value(SaveFile::from_engine(&Engine::new(SimSeed(42))).unwrap()).unwrap();
    save["state"]["water"]["temperature_c"] = "hot".into();
    let error = SaveFile::from_value(save).unwrap_err();
    assert!(
        error.to_string().contains("state.water.temperature_c"),
        "{error}"
    );

    let mut save =
        serde_json::to_value(SaveFile::from_engine(&Engine::new(SimSeed(42))).unwrap()).unwrap();
    save["state"]["animal"]
        .as_object_mut()
        .unwrap()
        .remove("hourly_cold_stress_accum");
    let error = SaveFile::from_value(save).unwrap_err();
    assert!(
        error.to_string().contains("hourly_cold_stress_accum"),
        "{error}"
    );
}

#[test]
fn rng_position_past_32_bits_replays() {
    let mut save =
        serde_json::to_value(SaveFile::from_engine(&Engine::new(SimSeed(42))).unwrap()).unwrap();
    save["state"]["rng"]["draws"] = (u64::from(u32::MAX) + 12).into();
    let mut save = SaveFile::from_value(save).unwrap();
    // ChaCha8 reference output for seed 42 at word offset 8_589_934_614.
    // Narrowing the saved draw position could otherwise replay a wrong stream.
    assert_eq!(save.state.rng.next_u64(), 12_859_975_634_561_946_396);
    let mut restored = SaveFile::from_json(&save.to_json_pretty().unwrap()).unwrap();
    assert_eq!(restored.state.rng.next_u64(), save.state.rng.next_u64());
}

#[test]
fn load_rejects_excess_eggs() {
    let mut state = TankState::new(SimSeed(42));
    state.animal.adult.count = 2;
    state.animal.berried_females_count = 2;
    state.animal.egg_cohorts = vec![
        tank_core::EggCohort {
            count: u32::MAX,
            progress_days: 1.0,
            eggs: 25,
            ripened_c: None,
        },
        tank_core::EggCohort {
            count: 4,
            progress_days: 2.0,
            eggs: 25,
            ripened_c: None,
        },
    ];
    let json = save_fixture_json(&SaveFile::new(state, vec![]));
    assert!(matches!(
        SaveFile::from_json(&json),
        Err(SimError::InvariantViolation {
            field: "animal.egg_cohort_count_total",
            ..
        })
    ));
}

#[test]
fn load_rejects_eggs_that_never_were() {
    let mut state = TankState::new(SimSeed(42));
    state.animal.adult.count = 2;
    state.animal.berried_females_count = 1;
    let cohort =
        serde_json::json!({"count": 1, "progress_days": 1.0, "eggs": 25, "ripened_c": 27.0});
    state.animal.egg_cohorts = vec![serde_json::from_value(cohort).unwrap()];
    // The curve only shares out these days, so a steep one makes too many of them in the cold or in the heat.
    state.shrimp_params.egg_duration_days = 1000;
    state.shrimp_params.juvenile_days_at_c = state.shrimp_params.egg_days_at_c;
    state.animal.juvenile_pace = 1.5;
    let save = serde_json::to_value(SaveFile::new(state, vec![])).unwrap();
    SaveFile::load_engine_value(save.clone()).unwrap();
    for (at, bad) in [
        ("animal/egg_cohorts/0/ripened_c", serde_json::json!(100.0)),
        ("shrimp_params/high_temp_repro_shoulder", 1.1.into()),
        ("shrimp_params/egg_days_at_c/1/0", 24.0.into()),
        ("shrimp_params/egg_days_at_c/2/1", 0.5.into()),
        ("shrimp_params/egg_days_at_c/1/0", 24.001.into()),
        ("shrimp_params/egg_days_at_c/0/1", 100.0.into()),
        ("shrimp_params/egg_days_at_c/2/1", 100.0.into()),
        ("shrimp_params/juvenile_days_at_c/1/0", 24.0.into()),
        ("animal/juvenile_pace", 0.0.into()),
    ] {
        let mut save = save.clone();
        *save.pointer_mut(&format!("/state/{at}")).unwrap() = bad;
        let error = SaveFile::load_engine_value(save).unwrap_err().to_string();
        assert!(
            error.contains(at.split('/').nth(1).unwrap()),
            "{at}: {error}"
        );
    }
}

#[test]
fn save_rejects_shrimp_composition_that_can_overflow_inventory() {
    let mut state = TankState::new(SimSeed(42));
    state.animal.adult.count = 20;
    state.shrimp_params.body_phosphorus_mg_per_g_wet_mass = 1e308;
    let json = save_fixture_json(&SaveFile::new(state, vec![]));
    let error = SaveFile::from_json(&json).unwrap_err();
    assert!(error
        .to_string()
        .contains("total_body_composition_mg_per_g_wet_mass"));
}

#[test]
fn invalid_recorded_settings_and_source_chemistry_are_rejected() {
    let save =
        serde_json::to_value(SaveFile::from_engine(&Engine::new(SimSeed(42))).unwrap()).unwrap();
    for (pointer, value, field) in [
        (
            "/state/hardware/light/intensity_index",
            1.1,
            "hardware.light.intensity_index",
        ),
        (
            "/state/hardware/heater/max_watts",
            -1.0,
            "hardware.heater.max_watts",
        ),
    ] {
        let mut invalid = save.clone();
        *invalid.pointer_mut(pointer).unwrap() = value.into();
        let error = SaveFile::from_value(invalid).unwrap_err();
        assert!(error.to_string().contains(field), "{error}");
    }

    let mut state = TankState::new(SimSeed(42));
    let mut source = SourceWaterProfile::zero();
    source.calcium_mg_per_l = 1e308;
    state.source_water_catalog.insert("extreme".into(), source);
    let save = SaveFile::new(state, vec![]);
    assert!(matches!(
        save.into_engine(),
        Err(SimError::InvalidSourceProfile {
            field: "calcium_mg_per_l",
            ..
        })
    ));
}

#[test]
fn excessive_queued_actions_name_the_action_and_limit() {
    let mut save =
        serde_json::to_value(SaveFile::from_engine(&Engine::new(SimSeed(42))).unwrap()).unwrap();
    for (action, name, limit) in [
        (
            serde_json::json!({"Feed": {"grams": 1e308}}),
            "Feed",
            "100 g",
        ),
        (
            serde_json::json!({"AddShrimp": {"count": 10_001}}),
            "AddShrimp",
            "10000",
        ),
        (
            serde_json::json!({"Feed": {"grams": 101.0}}),
            "Feed",
            "100 g",
        ),
        (
            serde_json::json!({"ChangeAmbientTemperature": {"target_c": 41.0}}),
            "ChangeAmbientTemperature",
            "40 C",
        ),
        (
            serde_json::json!({"ChangeHeaterSetpoint": {"setpoint_c": 41.0}}),
            "ChangeHeaterSetpoint",
            "40 C",
        ),
    ] {
        save["queued_actions"] = serde_json::json!([action]);
        let error = SaveFile::from_value(save.clone()).unwrap_err().to_string();
        assert!(error.contains(name) && error.contains(limit), "{error}");
    }
}

#[test]
fn cycling_fixture_pair_loads() -> Result<(), SimError> {
    let (seeded, unseeded) = tank_scenarios::cycling_fixture_pair(SimSeed(42));
    for state in [seeded, unseeded] {
        let json = SaveFile::new(state, vec![]).to_json()?;
        SaveFile::load_engine_json(&json)?;
    }
    Ok(())
}

// Produced at 8c78f4a from medium_planted, seed 520, after a 0.02 g feed and 37 hours.
#[test]
fn resume_schema_19_with_pending_aeration() -> Result<(), SimError> {
    let original = include_str!("fixtures/schema19.json");
    let mut stored: serde_json::Value = serde_json::from_str(original).unwrap();
    let migrated = SaveFile::from_json(original)?;
    assert_eq!(
        serde_json::to_value(&migrated.state.event_log).unwrap(),
        stored["state"]["event_log"],
    );
    assert_eq!(migrated.schema_version, SCHEMA_VERSION);
    assert_eq!(
        migrated.state.process_params.plant_health_response_per_day,
        0.03
    );
    let defaults = ProcessParams::default();
    assert_eq!(
        migrated
            .state
            .process_params
            .plant_bicarbonate_efficiency_fast_stem,
        defaults.plant_bicarbonate_efficiency_fast_stem
    );
    assert_eq!(
        migrated
            .state
            .process_params
            .plant_bicarbonate_efficiency_root_rosette,
        defaults.plant_bicarbonate_efficiency_root_rosette
    );
    let shrimp_defaults = tank_core::ShrimpRuntimeParams::default();
    assert_eq!(
        migrated.state.shrimp_params.osmotic_acclimation_tau_days,
        shrimp_defaults.osmotic_acclimation_tau_days
    );
    assert!(
        (migrated.state.animal.acclimated_gh_d - migrated.state.gh_d()).abs() < 1e-6,
        "schema 19 migration must seed acclimated_gh_d from loaded water"
    );
    assert!(
        (migrated.state.animal.acclimated_kh_d - migrated.state.kh_d()).abs() < 1e-6,
        "schema 19 migration must seed acclimated_kh_d from loaded water"
    );
    assert!(
        (migrated.state.animal.acclimated_tds_mg_per_l
            - migrated
                .state
                .water
                .osmotic_tds_mg_per_l(migrated.state.water_volume_l()))
        .abs()
            < 1e-6,
        "schema 19 migration must seed acclimated_tds_mg_per_l from loaded water"
    );
    assert_eq!(migrated.state.animal.osmotic_stress_index, 0.0);
    assert_eq!(
        migrated
            .state
            .process_params
            .substrate_cec_exchange_rate_per_hour,
        defaults.substrate_cec_exchange_rate_per_hour
    );
    assert!(
        migrated
            .state
            .substrate_layers
            .iter()
            .all(|layer| layer.exchangeable_ammonia_mg_n_total == 0.0),
        "migrated schema 19 substrate layers must default to zero exchangeable NH4+"
    );

    for guild in stored["state"]["plant_guilds"].as_array_mut().unwrap() {
        guild["health_index"] = 0.0.into();
    }
    let mut engine = SaveFile::load_engine_value(stored)?;
    let plants = |engine: &Engine| -> Vec<_> {
        let guilds = &engine.full_state().plant_guilds;
        guilds.iter().map(|p| (p.guild, p.health_index)).collect()
    };
    let loaded = plants(&engine);
    assert_eq!(
        loaded,
        [
            (PlantGuild::FastStem, 0.0),
            (PlantGuild::RootFeedingRosette, 0.0)
        ]
    );
    assert_eq!(engine.full_state().environment.hour_of_day, 13);
    assert_eq!(
        engine.queued_actions(),
        [PlayerAction::ChangeAeration {
            enabled: true,
            intensity: 0.75
        }]
    );
    engine.step_hours(1)?;
    let state = engine.full_state();
    assert_eq!(state.environment.hour_of_day, 14);
    assert!(state.hardware.aeration.enabled);
    assert_eq!(state.hardware.aeration.intensity, 0.75);
    assert!(engine.queued_actions().is_empty());
    engine.step_hours(23)?;
    let recovered = plants(&engine);
    assert_eq!(recovered.len(), loaded.len());
    for ((guild, health), (before, _)) in recovered.into_iter().zip(loaded) {
        assert_eq!(guild, before);
        assert!(health > 0.0, "{guild:?} did not recover");
    }
    Ok(())
}

#[test]
fn stocked_schema_19_save_resumes_without_osmotic_stress() -> Result<(), SimError> {
    let mut old: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/schema19.json")).unwrap();
    old["state"]["animal"]["adult"]["count"] = 10.into();
    let mut engine = SaveFile::load_engine_json(&old.to_string())?;
    for _ in 0..6 {
        engine.step_hours(1)?;
        let animal = &engine.full_state().animal;
        assert_eq!(animal.adult.count, 10);
        assert_eq!(animal.osmotic_stress_index, 0.0);
        assert_eq!(animal.hourly_osmotic_stress_accum, 0.0);
    }
    Ok(())
}

#[test]
fn schema_19_tiny_volume_clamps_migrated_ionic_baselines() -> Result<(), SimError> {
    let mut old: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/schema19.json")).unwrap();
    let state = &mut old["state"];
    state["geometry"]["length_cm"] = 5e-13.into();
    state["geometry"]["width_cm"] = 1.0.into();
    state["geometry"]["fill_height_cm"] = 1.0.into();
    state["substrate_layers"] = serde_json::json!([]);
    state["water"]["alkalinity_meq_total"] = 1e13.into();
    let engine = SaveFile::load_engine_json(&old.to_string())?;
    let state = engine.full_state();
    let volume = state.water_volume_l();
    assert_eq!(state.animal.acclimated_gh_d, state.water.gh_d(volume));
    assert_eq!(state.animal.acclimated_kh_d, state.water.kh_d(volume));
    assert_eq!(
        state.animal.acclimated_tds_mg_per_l,
        state.water.osmotic_tds_mg_per_l(volume)
    );
    let mut state = state.clone();

    // Migration must reach the pre-existing carbonate admission check.
    // This water projects to more bicarbonate than the save format can hold.
    old["state"]["water"]["alkalinity_meq_total"] = 1e15.into();
    let error = SaveFile::load_engine_json(&old.to_string()).err().unwrap();
    assert!(matches!(
        error,
        SimError::InvariantViolation {
            field: "water.bicarbonate_mg_total",
            value,
        } if value > 1e15
    ));

    state.water.alkalinity_meq_total = 1e15;
    assert!(state.water.osmotic_tds_mg_per_l(volume) > 1e32);
    state.animal.adult.count = 0;
    tank_core::systems::shrimp::step_hourly_shrimp_stress(&mut state);
    assert_eq!(state.animal.acclimated_tds_mg_per_l, 1e32);
    state.animal.adult.count = 1;
    tank_core::systems::shrimp::step_hourly_shrimp_stress(&mut state);
    assert_eq!(state.animal.acclimated_tds_mg_per_l, 1e32);
    assert_eq!(state.animal.osmotic_stress_index, 0.0);
    Ok(())
}

#[test]
fn m9_fields_share_save_and_hourly_bounds() {
    let valid = SaveFile::from_engine(&Engine::new(SimSeed(42))).unwrap();
    let serialized = serde_json::to_value(&valid).unwrap();
    for (group, name, value) in [
        ("animal", "osmotic_stress_index", 1.5),
        ("animal", "hourly_osmotic_stress_accum", 101.0),
        ("animal", "acclimated_gh_d", -1.0),
        ("animal", "acclimated_kh_d", -1.0),
        ("animal", "acclimated_tds_mg_per_l", 2e32),
        (
            "substrate_layers/0",
            "exchangeable_ammonia_mg_n_total",
            -1.0,
        ),
        (
            "process_params",
            "plant_bicarbonate_efficiency_fast_stem",
            1.5,
        ),
        (
            "process_params",
            "plant_bicarbonate_efficiency_root_rosette",
            1.5,
        ),
        (
            "process_params",
            "substrate_cec_exchange_rate_per_hour",
            1.0,
        ),
        (
            "process_params",
            "substrate_cec_nh4_partition_l_per_l",
            51.0,
        ),
        ("process_params", "substrate_cec_max_mg_n_per_l", 5001.0),
        ("shrimp_params", "osmotic_acclimation_tau_days", 0.0),
        ("shrimp_params", "osmotic_shock_gh_scale_d", 0.0),
        ("shrimp_params", "osmotic_shock_kh_scale_d", 101.0),
        ("shrimp_params", "osmotic_shock_tds_scale_mg_per_l", 0.0),
        ("shrimp_params", "osmotic_shock_deadband", 0.96),
        ("shrimp_params", "osmotic_stress_response_scale", 11.0),
        ("shrimp_params", "osmotic_molt_risk_weight", 1.5),
    ] {
        let mut invalid = serialized.clone();
        *invalid
            .pointer_mut(&format!("/state/{group}/{name}"))
            .unwrap() = value.into();
        assert_save_and_hourly_reject(invalid, name, value);
    }
}

#[test]
fn inert_substrate_reservoir_is_rejected_at_every_boundary() {
    let valid = SaveFile::from_engine(&Engine::new(SimSeed(42))).unwrap();
    for kind in ["InertSand", "InertGravel"] {
        let mut invalid = serde_json::to_value(&valid).unwrap();
        let layer = &mut invalid["state"]["substrate_layers"][0];
        layer["kind"] = kind.into();
        layer["exchangeable_ammonia_mg_n_total"] = 1.0.into();
        assert_save_and_hourly_reject(
            invalid,
            "exchangeable_ammonia_mg_n_total (inert substrate)",
            1.0,
        );
    }
}

fn assert_save_and_hourly_reject(invalid: serde_json::Value, name: &str, value: f64) {
    let json_error = SaveFile::load_engine_json(&invalid.to_string()).unwrap_err();
    assert!(
        matches!(json_error, SimError::InvariantViolation { field, value: found }
            if field.ends_with(name) && found == value),
        "{name}: {json_error}"
    );
    let raw = SaveFile::new(
        serde_json::from_value(invalid["state"].clone()).unwrap(),
        vec![],
    );
    assert_eq!(raw.clone().into_engine().unwrap_err(), json_error);
    assert_eq!(raw.to_json().unwrap_err(), json_error);
    assert_eq!(raw.to_json_pretty().unwrap_err(), json_error);
    assert_eq!(
        serde_json::to_string(&raw).unwrap_err().to_string(),
        json_error.to_string()
    );
    let mut state = raw.state;
    assert_eq!(
        tank_core::invariants::enforce_invariants(&mut state).unwrap_err(),
        json_error
    );
    let mut engine = Engine::from_parts(state, vec![]);
    assert_eq!(SaveFile::from_engine(&engine).unwrap_err(), json_error);
    assert_eq!(engine.step_hours(1).unwrap_err(), json_error);
}

#[test]
fn rejects_corrupt_pools_before_rebuilding_derived_state() {
    let save =
        serde_json::to_value(SaveFile::from_engine(&Engine::new(SimSeed(42))).unwrap()).unwrap();
    for (pointer, field) in [
        ("/state/water/bicarbonate_mg_total", "bicarbonate_mg_total"),
        (
            "/state/algae/periphyton_by_habitat",
            "algae.periphyton_by_habitat[*]",
        ),
        (
            "/state/microbe/decomposer_by_habitat",
            "microbe.decomposer_by_habitat[*]",
        ),
    ] {
        let mut invalid = save.clone();
        let value = invalid.pointer_mut(pointer).unwrap();
        if let Some(map) = value.as_object_mut() {
            *map.values_mut().next().expect("habitat biomass fixture") = (-1.0).into();
        } else {
            *value = (-1.0).into();
        }
        assert!(
            matches!(
                SaveFile::from_value(invalid),
                Err(SimError::InvariantViolation { field: found, value: -1.0 }) if found == field
            ),
            "{pointer}"
        );
    }
}

#[test]
fn loaders_reject_oversized_habitat_biomass_before_reconstruction() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(42));
    state.microbe.decomposer_biomass_g = 0.1;
    state.microbe.decomposer_by_habitat = HabitatMap::from([(HabitatKind::BackGlass, 2e6)]);
    state.algae.periphyton_biomass_g = 0.1;
    let mut save = SaveFile::new(state, vec![]);
    for field in [
        "microbe.decomposer_by_habitat[*]",
        "algae.periphyton_by_habitat[*]",
    ] {
        let expected = SimError::InvariantViolation { field, value: 2e6 };
        assert_eq!(
            SaveFile::load_engine_json(&save_fixture_json(&save)).unwrap_err(),
            expected
        );
        assert_eq!(save.clone().into_engine().unwrap_err(), expected);
        // Nor does a new save of a tank whose size changed hide it by spreading it over the panes.
        let mut resized = save.state.clone();
        resized.geometry.length_cm += 1.0;
        assert_eq!(
            SaveFile::new(resized, vec![]).to_json().unwrap_err(),
            expected
        );
        save.state.microbe.decomposer_by_habitat =
            HabitatMap::from([(HabitatKind::BackGlass, 0.05)]);
        save.state.algae.periphyton_by_habitat = HabitatMap::from([(HabitatKind::BackGlass, 2e6)]);
    }
    save.state.algae.periphyton_by_habitat = HabitatMap::from([(HabitatKind::BackGlass, 0.2)]);
    for loaded in [
        SaveFile::load_engine_json(&save.to_json()?)?,
        save.into_engine()?,
    ] {
        assert_eq!(loaded.full_state().microbe.decomposer_biomass_g, 0.1);
        assert_eq!(loaded.full_state().algae.periphyton_biomass_g, 0.1);
    }
    Ok(())
}

#[test]
fn trace_decomposers_survive_habitat_rebuilds() -> Result<(), SimError> {
    let mut state = TankState::seeded_example(SimSeed(42));
    state.process_params.decomposer_decay_rate_per_hour = 0.0;
    let check = |m: &MicrobeState| {
        assert_eq!(
            m.decomposer_biomass_g,
            m.decomposer_by_habitat.values().sum::<f64>()
        );
        assert!((m.decomposer_biomass_g - 1e-16).abs() < 1e-30);
    };
    state.microbe.set_decomposer_total(0.0);
    state.microbe.set_decomposer_total(1e-16);
    check(&state.microbe);
    tank_core::systems::nitrogen_cycle::step_nitrogen_cycle(&mut state);
    check(&state.microbe);
    let engine = Engine::from_parts(state, vec![]);
    check(&engine.full_state().microbe);
    let mut loaded = SaveFile::load_engine_json(&SaveFile::from_engine(&engine)?.to_json()?)?;
    check(&loaded.full_state().microbe);
    loaded.step_hours(1)?;
    check(&loaded.full_state().microbe);
    loaded.apply_action(PlayerAction::CleanFilter { intensity: 0.5 })?;
    loaded.step_hours(1)?;
    let m = &loaded.full_state().microbe;
    assert_eq!(
        m.decomposer_biomass_g,
        m.decomposer_by_habitat.values().sum::<f64>()
    );
    assert!(m.decomposer_biomass_g > 0.0 && m.decomposer_biomass_g < 1e-16);
    Ok(())
}

#[test]
fn decomposer_setter_preserves_the_smallest_stock_and_clears_it() {
    let mut m = MicrobeState::default();
    for empty in [false, true] {
        if empty {
            m.decomposer_by_habitat.clear();
        }
        for total in [0.0, f64::from_bits(1), 0.0] {
            m.set_decomposer_total(total);
            assert_eq!(m.decomposer_biomass_g, total);
            assert_eq!(m.decomposer_by_habitat.values().sum::<f64>(), total);
        }
    }
}

fn assert_decomposer_units(microbe: &MicrobeState, units: u64) {
    let pools = &microbe.decomposer_by_habitat;
    assert_eq!(microbe.decomposer_biomass_g.to_bits(), units, "{pools:?}");
    assert_eq!(pools.values().sum::<f64>().to_bits(), units, "{pools:?}");
    assert!(
        pools
            .values()
            .all(|share| share.is_finite() && *share >= 0.0),
        "{pools:?}"
    );
}

#[test]
fn decomposer_setter_allocates_exact_subnormal_totals() {
    // Totals in units of the smallest positive number, with the sum of five
    // equal shares when each is rounded on its own.
    for (units, rounded_sum) in [(3, 5), (8, 10), (2, 0), (7, 5), (12, 10)] {
        let total = f64::from_bits(units);
        let mut m = MicrobeState::default();
        assert_eq!(m.decomposer_by_habitat.len(), 5);
        assert_eq!((total / 5.0).to_bits() * 5, rounded_sum);
        m.set_decomposer_total(0.0);
        m.set_decomposer_total(total);
        assert_decomposer_units(&m, units);
    }
    // Scale ordinary pools down to subnormal stocks, up to the largest one.
    for units in (1..=64).chain([1 << 51, f64::MIN_POSITIVE.to_bits() - 1]) {
        let mut m = MicrobeState::default();
        m.set_decomposer_total(f64::from_bits(units));
        assert_decomposer_units(&m, units);
    }
}

#[test]
fn save_load_keeps_exact_subnormal_decomposer_totals() -> Result<(), SimError> {
    // Loading drops the disabled filter's pool and rescales the other two.
    // Units of the smallest positive number: stored pools on glass, plants
    // and filter, with the sum of the two rescaled and rounded shares.
    for (pools, rounded_sum) in [
        ([1, 1, 1], 4),
        ([1, 1, 5], 8),
        ([1, 1, 3], 4),
        ([1, 2, 2], 5),
    ] {
        let units: u64 = pools.iter().sum();
        let total = f64::from_bits(units);
        let retained = f64::from_bits(pools[0] + pools[1]);
        let rescaled = |pool| (f64::from_bits(pool) * (total / retained)).to_bits();
        assert_eq!(rescaled(pools[0]) + rescaled(pools[1]), rounded_sum);

        let mut state = TankState::seeded_example(SimSeed(42));
        state.hardware.filter.enabled = false;
        state.microbe.decomposer_biomass_g = total;
        state.microbe.decomposer_by_habitat = HabitatMap::from([
            (HabitatKind::BackGlass, f64::from_bits(pools[0])),
            (HabitatKind::PlantSurfaces, f64::from_bits(pools[1])),
            (HabitatKind::FilterMedia, f64::from_bits(pools[2])),
        ]);
        let save = SaveFile::new(state, vec![]);
        for loaded in [
            SaveFile::load_engine_json(&save.to_json()?)?,
            save.into_engine()?,
        ] {
            let microbe = &loaded.full_state().microbe;
            assert!(!microbe
                .decomposer_by_habitat
                .contains_key(&HabitatKind::FilterMedia));
            assert_decomposer_units(microbe, units);
        }
    }
    Ok(())
}

#[test]
fn save_load_keeps_decomposers_when_all_habitat_weights_are_tiny() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(42));
    state.substrate_layers.clear();
    state.plant_guilds.clear();
    state.geometry.length_cm = 10_000.0;
    state.geometry.width_cm = 10_000.0;
    state.geometry.fill_height_cm = 1e-20;
    state.geometry.hardscape_area_cm2 = 0.0;
    state.hardware.filter.enabled = false;
    state.hardware.aeration.enabled = false;
    state.microbe.decomposer_biomass_g = 0.1;
    state.microbe.decomposer_by_habitat = HabitatMap::from([(HabitatKind::BackGlass, 0.1)]);

    let save = SaveFile::new(state, vec![]);
    let loaded = SaveFile::load_engine_json(&save.to_json()?)?;
    let microbe = &loaded.full_state().microbe;
    assert_eq!(microbe.decomposer_biomass_g, 0.1);
    assert_eq!(
        microbe.decomposer_by_habitat,
        HabitatMap::from([(HabitatKind::BackGlass, 0.1)])
    );
    Ok(())
}

#[test]
fn current_saves_preserve_caridina_and_schema_21_ages_soil() {
    let state = tank_scenarios::seeded_state(SimSeed(42), "bee_tank").unwrap();
    let mut engine = Engine::from_parts(state, vec![]);
    engine.step_hours(24).unwrap();
    let current = SaveFile::from_engine(&engine).unwrap();
    let encoded = current.to_json_pretty().unwrap();
    let restored = SaveFile::load_engine_json(&encoded).unwrap();
    assert_eq!(engine.full_state(), restored.full_state());
    let layer = &restored.full_state().substrate_layers[0];
    assert!(layer.acidity.remaining_meq > 0.0 && layer.acidity.calcium_mg > 0.0);
    assert_eq!(restored.snapshot().shrimp_species_id, "caridina_logemanni");

    let mut legacy: serde_json::Value = serde_json::from_str(&encoded).unwrap();
    for id in ["", " ", "caridina_unheard_of"] {
        legacy["state"]["shrimp_params"]["species_id"] = id.into();
        let refused = SaveFile::load_engine_value(legacy.clone()).unwrap_err();
        let message = refused.to_string();
        assert!(message.contains("shrimp_params.species_id"), "{message}");
    }
    // An older save never held a species, so what stands there does not matter.
    legacy["schema_version"] = 21.into();
    for stage in ["adult", "sub_adult", "juvenile"] {
        legacy["state"]["animal"][stage]["maturation_accum"] = 0.0.into();
    }
    let legacy = SaveFile::from_value(legacy).unwrap();
    assert_eq!(legacy.schema_version, SCHEMA_VERSION);
    assert_eq!(legacy.state.shrimp_params.species_id, "neocaridina_davidi");
    assert_eq!(legacy.state.substrate_layers[0].acidity, Default::default());
    assert!(legacy
        .state
        .shrimp_params
        .suitability(22.0, 5.0, 50.0, 9.0)
        .is_empty());
}

#[test]
fn a_save_after_shrimp_were_exchanged_within_an_hour_runs_on_alike() -> Result<(), SimError> {
    let state = tank_scenarios::seeded_state(SimSeed(42), "medium_planted").unwrap();
    let mut engine = Engine::from_parts(state, vec![PlayerAction::AddShrimp { count: 20 }]);
    engine.step_hours(10 * 24 + 1)?;
    // As many come as went, of another mass.
    engine.apply_action(PlayerAction::RemoveShrimp { count: 5 })?;
    engine.apply_action(PlayerAction::AddShrimp { count: 5 })?;
    engine.step_hours(1)?;
    let mut loaded = SaveFile::load_engine_json(&SaveFile::from_engine(&engine)?.to_json()?)?;
    engine.step_hours(1)?;
    loaded.step_hours(1)?;
    assert_eq!(engine.full_state(), loaded.full_state());
    Ok(())
}
