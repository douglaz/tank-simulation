use tank_core::{
    EggCohort, Engine, MicrobeState, PlayerAction, ProcessParams, SaveFile, SimError, SimSeed,
    SimulationEngine, SourceWaterProfile, TankState,
};

#[test]
fn save_load_roundtrip() -> Result<(), tank_core::SimError> {
    let mut engine = Engine::new(SimSeed(42));
    engine.apply_action(PlayerAction::Feed { grams: 1.25 })?;
    engine.apply_action(PlayerAction::ChangeAmbientTemperature { target_c: 25.5 })?;
    engine.step_hours(1)?;
    engine.apply_action(PlayerAction::ChangeLightIntensity {
        intensity_index: 0.6,
    })?;

    let save = SaveFile::from_engine(&engine);
    let json = save.to_json_pretty()?;
    let restored = SaveFile::from_json(&json)?;
    let restored_engine = restored.clone().into_engine()?;

    assert_eq!(save, restored);
    assert_eq!(engine.full_state(), restored_engine.full_state());
    assert_eq!(engine.queued_actions(), restored_engine.queued_actions());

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
            dic_mg_c_per_l: 15.0,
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

    let save = SaveFile::from_engine(&engine);
    let json = save.to_json_pretty()?;
    let restored = SaveFile::from_json(&json)?;
    let restored_engine = restored.into_engine()?;

    // Source water catalog and process params must survive roundtrip
    assert_eq!(
        engine.full_state().source_water_catalog,
        restored_engine.full_state().source_water_catalog
    );
    assert_eq!(
        engine.full_state().process_params,
        restored_engine.full_state().process_params
    );
    assert_eq!(
        engine.full_state().hardware.heater.last_output_w,
        restored_engine.full_state().hardware.heater.last_output_w
    );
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

    let save = SaveFile::from_engine(&engine_split);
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
        ammonia_oxidizer_biomass_g: 0.00075,
        nitrite_oxidizer_biomass_g: 0.0003,
        comammox_biomass_g: 0.00015,
        maturity_index: 0.5,
    };
    state.filter_state.biofilter_maturity_index = 0.5;

    let mut engine = Engine::from_parts(state, vec![]);

    // Feed and run to generate active cycle state
    engine.apply_action(PlayerAction::Feed { grams: 1.0 })?;
    engine.step_hours(48)?;

    // Save, load, continue — compare with uninterrupted
    let save = SaveFile::from_engine(&engine);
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
fn saved_rng_can_resume_past_32_bit_draw_positions() {
    let repr = serde_json::json!({ "seed": 42, "draws": 4_294_967_296_u64 });
    let mut rng: tank_core::SimRng = serde_json::from_value(repr).unwrap();
    rng.next_u64();
    let mut restored: tank_core::SimRng =
        serde_json::from_str(&serde_json::to_string(&rng).unwrap()).unwrap();
    assert_eq!(restored.next_u64(), rng.next_u64());
}

#[test]
fn saved_rng_at_the_previous_limit_can_advance_and_reload() {
    let mut save = SaveFile::from_engine(&Engine::new(SimSeed(42)));
    save.state.environment.hour_of_day = 23;
    save.state.animal.adults_count = 10;
    let legacy_max = u64::from(u32::MAX) * u64::from(tank_core::MAX_SHRIMP) * 3;
    save.state.rng =
        serde_json::from_value(serde_json::json!({ "seed": 42, "draws": legacy_max })).unwrap();

    let mut engine = save.into_engine().unwrap();
    engine.step_hours(1).unwrap();
    assert!(engine.full_state().rng.draws() > legacy_max);
    let json = SaveFile::from_engine(&engine).to_json_pretty().unwrap();
    let resumed = SaveFile::from_json(&json).unwrap().into_engine().unwrap();
    assert_eq!(engine, resumed);
}

#[test]
fn legacy_biofilter_keeps_its_guild_oxidation_potential() {
    let mut legacy = SaveFile::from_engine(&Engine::new(SimSeed(42)));
    legacy.schema_version = 3;
    let params = &mut legacy.state.process_params;
    params.aob_vmax_mg_n_per_g_per_hour = 1.6; // custom rate
    params.nob_vmax_mg_n_per_g_per_hour = 1.2;
    params.comammox_vmax_fraction = 0.3; // custom fraction
    let microbes = &mut legacy.state.microbe;
    microbes.ammonia_oxidizer_biomass_g = 0.2;
    microbes.nitrite_oxidizer_biomass_g = 0.15;
    microbes.comammox_biomass_g = 0.05;

    let potential = |state: &tank_core::TankState| {
        let p = &state.process_params;
        let m = &state.microbe;
        [
            p.aob_vmax_mg_n_per_g_per_hour * m.ammonia_oxidizer_biomass_g,
            p.nob_vmax_mg_n_per_g_per_hour * m.nitrite_oxidizer_biomass_g,
            p.aob_vmax_mg_n_per_g_per_hour * p.comammox_vmax_fraction * m.comammox_biomass_g,
        ]
    };
    let previous = potential(&legacy.state);
    let legacy_json = serde_json::to_value(&legacy).unwrap();
    let engine = legacy.into_engine().unwrap();
    let s = engine.snapshot();
    assert_eq!(s.ammonia_oxidizer_biomass_g, 0.001);
    assert_eq!(s.nitrite_oxidizer_biomass_g, 0.000375);
    assert_eq!(s.comammox_biomass_g, 0.00025);
    for (before, after) in previous.into_iter().zip(potential(engine.full_state())) {
        assert!((before - after).abs() < 1e-12);
    }
    assert_eq!(
        SaveFile::from_engine(&engine).into_engine().unwrap(),
        engine
    );

    for (version, legacy_yields, migrated_yields) in [
        (
            2,
            [0.05, 0.04, 0.03],
            [0.05 / 200.0, 0.04 / 400.0, 0.03 / 200.0],
        ),
        (3, [0.00018, 0.00006, 0.00010], [0.00018, 0.00006, 0.00010]),
    ] {
        let mut omitted = legacy_json.clone();
        omitted["schema_version"] = version.into();
        let params = omitted["state"]["process_params"].as_object_mut().unwrap();
        for field in [
            "aob_vmax_mg_n_per_g_per_hour",
            "nob_vmax_mg_n_per_g_per_hour",
            "aob_growth_yield",
            "nob_growth_yield",
            "comammox_growth_yield",
            "comammox_k_tan_mg",
            "nob_decay_rate_per_hour",
            "comammox_decay_rate_per_hour",
        ] {
            params.remove(field).unwrap();
        }
        let save = SaveFile::from_json(&omitted.to_string()).unwrap();
        let params = &save.state.process_params;
        assert_eq!(params.aob_vmax_mg_n_per_g_per_hour, 1.5, "schema {version}");
        assert_eq!(params.nob_vmax_mg_n_per_g_per_hour, 1.2, "schema {version}");
        assert_eq!(
            [
                params.aob_growth_yield,
                params.nob_growth_yield,
                params.comammox_growth_yield
            ],
            legacy_yields,
            "schema {version}"
        );
        assert_eq!(params.nob_decay_rate_per_hour, 0.003);
        assert_eq!(params.comammox_decay_rate_per_hour, 0.004);

        let engine = save.into_engine().unwrap();
        let params = &engine.full_state().process_params;
        assert_eq!(params.aob_vmax_mg_n_per_g_per_hour, 300.0);
        assert_eq!(params.nob_vmax_mg_n_per_g_per_hour, 480.0);
        assert_eq!(
            [
                params.aob_growth_yield,
                params.nob_growth_yield,
                params.comammox_growth_yield
            ],
            migrated_yields
        );
        assert_eq!(params.nob_decay_rate_per_hour, 0.0015);
        assert_eq!(params.comammox_decay_rate_per_hour, 0.002);
        assert_eq!(params.comammox_k_tan_mg, 0.8);
        assert_eq!(params.comammox_vmax_fraction, 0.3);
    }
}

#[test]
fn version_two_preserves_recorded_temperature_and_converts_legacy_yield() {
    for old_yield in [0.04, 0.05] {
        let mut old =
            serde_json::to_value(SaveFile::from_engine(&Engine::new(SimSeed(42)))).unwrap();
        old["schema_version"] = 2.into();
        old["state"]["environment"]["ambient_temp_c"] = 41.0.into();
        old["state"]["process_params"]["nob_growth_yield"] = old_yield.into();
        old["state"]["detritus"]
            .as_object_mut()
            .unwrap()
            .remove("plant_litter_g");
        let mut engine = SaveFile::from_json(&old.to_string())
            .unwrap()
            .into_engine()
            .unwrap();
        assert_eq!(
            engine.full_state().process_params.nob_growth_yield,
            old_yield / 400.0
        );
        assert_eq!(engine.full_state().environment.ambient_temp_c, 41.0);
        assert_eq!(engine.full_state().detritus.plant_litter_g, 0.0);
        engine.step_hours(48).unwrap();
        assert!(engine.full_state().water.temperature_c <= 41.0);
    }
}

#[test]
fn loaded_egg_cohorts_must_agree_with_the_saved_population() {
    let mut save = SaveFile::from_engine(&Engine::new(SimSeed(42)));
    save.state.animal.egg_cohorts.push(EggCohort {
        count: 1,
        progress_days: 20.0,
    });
    assert!(save.clone().into_engine().is_err());

    save.state.animal.egg_cohorts.clear();
    save.state.animal.adults_count = 2;
    save.state.animal.berried_females_count = 1;
    save.state.animal.egg_progress_days = 12.0;
    assert!(save.clone().into_engine().is_err());
    save.schema_version = 2;
    let loaded = save.into_engine().unwrap();
    assert_eq!(
        loaded.full_state().animal.egg_cohorts[0].progress_days,
        12.0
    );
}

#[test]
fn large_saved_cohort_lists_are_normalized_bounded_and_processed() {
    let mut save = SaveFile::from_engine(&Engine::new(SimSeed(42)));
    save.state.environment.hour_of_day = 23;
    let animal = &mut save.state.animal;
    animal.adults_count = 6_000;
    animal.berried_females_count = 6_000;
    animal.egg_cohorts = (0..50_000)
        .map(|index| EggCohort {
            count: u32::from(index < 6_000),
            progress_days: if index % 2 == 0 { 365.0 } else { 0.0 },
        })
        .collect();
    save.state.shrimp_params.egg_duration_days = 1;
    assert!(matches!(
        save.clone().into_engine(),
        Err(SimError::InvariantViolation {
            field: "animal.egg_cohorts.len",
            ..
        })
    ));
    save.state.shrimp_params.egg_duration_days = 366;
    save.state.shrimp_params.hatch_success_base = 0.0;
    save.state.process_params.shrimp_base_mortality_per_day = 0.0;
    save.state.process_params.shrimp_stress_mortality_scale = 0.0;
    save.queued_actions = vec![PlayerAction::RemoveShrimp { count: 1 }; 2_000];
    save.queued_actions
        .push(PlayerAction::AddShrimp { count: 2_000 });

    let mut loaded = save.into_engine().unwrap();
    assert_eq!(loaded.full_state().animal.egg_cohorts.len(), 6_000);
    loaded.step_hours(1).unwrap();
    let animal = &loaded.full_state().animal;
    assert_eq!(animal.adults_count, 6_000);
    assert_eq!(animal.berried_females_count, 2_000);
    assert_eq!(animal.egg_cohorts.len(), 2_000);
    assert_eq!(animal.egg_progress_days, 1.0);
}

#[test]
fn stocking_submission_and_restore_scale_with_queue_length() {
    use std::{sync::mpsc, thread, time::Duration};
    use tank_core::{SimError, MAX_SHRIMP};

    let (done, result) = mpsc::channel();
    let worker = thread::spawn(move || {
        let mut state = TankState::new(SimSeed(42));
        state.animal.adults_count = MAX_SHRIMP - 1;
        state.animal.juveniles_count = 1;
        state.process_params.shrimp_juvenile_maturation_days = 1.0;
        state.process_params.shrimp_base_mortality_per_day = 0.0;
        state.process_params.shrimp_stress_mortality_scale = 0.0;
        let mut live = Engine::from_parts(state, vec![]);
        for _ in 0..250_000 {
            live.apply_action(PlayerAction::AddShrimp { count: 0 })
                .unwrap();
        }
        live.apply_action(PlayerAction::RemoveShrimp {
            count: MAX_SHRIMP - 1,
        })
        .unwrap();
        live.apply_action(PlayerAction::AddShrimp { count: 2 })
            .unwrap();
        let mut save = SaveFile::from_engine(&live);
        let mut restored = save.clone().into_engine().unwrap();
        assert_eq!(restored, live);
        for engine in [&mut live, &mut restored] {
            assert!(matches!(
                engine.apply_action(PlayerAction::RemoveShrimp { count: 3 }),
                Err(SimError::ShrimpRemovalExceedsAvailable { available: 2, .. })
            ));
            engine
                .apply_action(PlayerAction::RemoveShrimp { count: 2 })
                .unwrap();
            engine.step_hours(1).unwrap();
            assert_eq!(engine.full_state().animal.adults_count, 0);
            assert!(engine
                .apply_action(PlayerAction::RemoveShrimp { count: 1 })
                .is_err());
            engine.step_hours(23).unwrap();
            assert_eq!(engine.full_state().animal.adults_count, 1);
            engine
                .apply_action(PlayerAction::RemoveShrimp { count: 1 })
                .unwrap();
        }
        save.queued_actions
            .push(PlayerAction::RemoveShrimp { count: 3 });
        assert!(matches!(
            save.into_engine(),
            Err(SimError::ShrimpRemovalExceedsAvailable { available: 2, .. })
        ));
        done.send(()).unwrap();
    });
    // The previous queue scan visits over 31 billion entries here. Allow
    // seconds of scheduler headroom for the linear work, which takes milliseconds.
    let completion = result.recv_timeout(Duration::from_secs(10));
    if matches!(completion, Err(mpsc::RecvTimeoutError::Disconnected)) {
        worker.join().unwrap();
    }
    completion.expect("stocking submission and restore must scale linearly");
}
