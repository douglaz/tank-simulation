use tank_core::{
    Engine, PlayerAction, SaveFile, SimError, SimSeed, SimulationEngine, MAX_SIMULATION_DAY,
};

#[test]
fn action_validation() {
    let mut engine = Engine::new(SimSeed(9));

    assert_eq!(
        engine.apply_action(PlayerAction::Feed { grams: -0.1 }),
        Err(SimError::NegativeValue {
            field: "grams",
            value: -0.1,
        })
    );
    assert_eq!(
        engine.apply_action(PlayerAction::WaterChangePercent {
            percent: 120.0,
            source_profile_id: "moderate".to_string(),
        }),
        Err(SimError::PercentOutOfRange {
            field: "percent",
            value: 120.0,
        })
    );
    assert_eq!(
        engine.apply_action(PlayerAction::TrimPlants { fraction: 1.1 }),
        Err(SimError::FractionOutOfRange {
            field: "fraction",
            value: 1.1,
        })
    );
    assert_eq!(
        engine.apply_action(PlayerAction::CleanFilter { intensity: -0.5 }),
        Err(SimError::FractionOutOfRange {
            field: "intensity",
            value: -0.5,
        })
    );
    assert_eq!(
        engine.apply_action(PlayerAction::ChangeLightIntensity {
            intensity_index: 1.2,
        }),
        Err(SimError::FractionOutOfRange {
            field: "intensity_index",
            value: 1.2,
        })
    );
    assert_eq!(
        engine.apply_action(PlayerAction::ChangeAmbientTemperature { target_c: 0.0 }),
        Err(SimError::TemperatureTooLow {
            field: "target_c",
            value: 0.0,
        })
    );
}

#[test]
fn action_queuing() -> Result<(), tank_core::SimError> {
    let mut engine = Engine::new(SimSeed(12));

    // Add shrimp first, then remove — validates state-aware queuing
    engine.apply_action(PlayerAction::AddShrimp { count: 2 })?;
    engine.apply_action(PlayerAction::RemoveShrimp { count: 1 })?;
    engine.step_hours(1)?;

    assert_eq!(engine.full_state().animal.adults_count, 1);

    Ok(())
}

#[test]
fn apply_action_rejects_bad_source_profile() {
    let mut engine = Engine::new(SimSeed(13));

    let result = engine.apply_action(PlayerAction::WaterChangePercent {
        percent: 25.0,
        source_profile_id: "nonexistent".to_string(),
    });

    assert_eq!(
        result,
        Err(SimError::UnknownSourceProfile {
            id: "nonexistent".to_string(),
        })
    );
    assert!(
        engine.queued_actions().is_empty(),
        "invalid water change should not be enqueued"
    );
}

#[test]
fn physically_unsupported_actions_are_rejected_before_queuing() {
    let mut engine = Engine::new(SimSeed(12));
    for action in [
        PlayerAction::Feed { grams: 1e308 },
        PlayerAction::ChangeAmbientTemperature { target_c: 100.0 },
        PlayerAction::ChangeHeaterSetpoint { setpoint_c: 100.0 },
        PlayerAction::AddShrimp { count: u32::MAX },
    ] {
        assert!(engine.apply_action(action).is_err());
    }
    assert!(engine.queued_actions().is_empty());
}

#[test]
fn stocking_limit_accounts_for_juveniles_and_pending_actions() {
    let mut state = tank_core::TankState::new(SimSeed(12));
    state.animal.adults_count = 9_999;
    state.animal.juveniles_count = 1;
    let mut engine = Engine::from_parts(state, vec![]);
    assert!(engine
        .apply_action(PlayerAction::AddShrimp { count: 1 })
        .is_err());
    engine
        .apply_action(PlayerAction::RemoveShrimp { count: 1 })
        .unwrap();
    engine
        .apply_action(PlayerAction::AddShrimp { count: 1 })
        .unwrap();
    assert!(engine
        .apply_action(PlayerAction::AddShrimp { count: 1 })
        .is_err());
    engine.step_hours(1).unwrap();
    assert_eq!(engine.snapshot().adult_shrimp_count, 9_999);
}

#[test]
fn clock_exhaustion_preserves_the_last_save_and_rejects_new_actions() {
    let mut save = SaveFile::from_engine(&Engine::new(SimSeed(12)));
    save.state.environment.day = MAX_SIMULATION_DAY + 1;
    save.state.environment.hour_of_day = 23;
    assert!(matches!(
        save.clone().into_engine(),
        Err(SimError::ClockExhausted)
    ));

    save.state.environment.day = MAX_SIMULATION_DAY - 1;
    save.queued_actions.push(PlayerAction::Feed { grams: 0.1 });
    let mut engine = save.into_engine().unwrap();
    let before = engine.clone();
    assert_eq!(engine.step_hours(25), Err(SimError::ClockExhausted));
    assert_eq!(engine, before);

    engine.step_hours(24).unwrap();
    assert_eq!(
        (engine.snapshot().day, engine.snapshot().hour),
        (MAX_SIMULATION_DAY, 23)
    );
    assert_eq!(
        engine.apply_action(PlayerAction::Feed { grams: 0.1 }),
        Err(SimError::ClockExhausted)
    );
    assert!(engine.queued_actions().is_empty());
    let json = SaveFile::from_engine(&engine).to_json_pretty().unwrap();
    let mut loaded = SaveFile::from_json(&json).unwrap().into_engine().unwrap();
    assert_eq!(loaded.step_hours(1), Err(SimError::ClockExhausted));
    assert_eq!(loaded, engine);
}

#[test]
fn failed_tick_leaves_state_and_actions_intact() {
    let mut state = tank_core::TankState::new(SimSeed(12));
    state.process_params.reaeration_kla_base = -1.0;
    let mut engine = Engine::from_parts(state, vec![PlayerAction::Feed { grams: 0.1 }]);
    let before = engine.clone();

    assert!(engine.step_hours(1).is_err());
    assert_eq!(engine, before);
}

#[test]
fn double_guild_trim_cannot_commit_an_unloadable_state() {
    let mut save = SaveFile::from_engine(&Engine::new(SimSeed(12)));
    save.state
        .process_params
        .fine_detritus_dissolution_rate_per_hour = 0.0;
    for guild in &mut save.state.plant_guilds {
        guild.biomass_g = 6e11;
    }
    assert!(save.clone().into_engine().is_err());

    for guild in &mut save.state.plant_guilds {
        guild.biomass_g = 6e5;
    }
    save.queued_actions
        .push(PlayerAction::TrimPlants { fraction: 1.0 });
    let mut engine = save.into_engine().unwrap();
    let before = engine.clone();
    assert!(matches!(
        engine.step_hours(1),
        Err(SimError::InvariantViolation {
            field: "detritus.fine_detritus_g_total",
            ..
        })
    ));
    assert_eq!(engine, before);
    assert_eq!(
        SaveFile::from_engine(&engine).into_engine().unwrap(),
        before
    );
}

#[test]
fn queued_feed_respects_pool_capacity_and_siphon_order() {
    let mut engine = Engine::new(SimSeed(42));
    let feed = PlayerAction::Feed { grams: 100.0 };
    let mut state = engine.full_state().clone();
    state.detritus.particulate_organics_g_total = 999_900.0;
    engine = Engine::from_parts(state, vec![feed.clone()]);
    let before = engine.clone();
    assert!(matches!(
        engine.apply_action(feed.clone()),
        Err(SimError::QueuedFeedExceedsCapacity { .. })
    ));
    assert_eq!(engine, before);
    engine
        .apply_action(PlayerAction::SiphonDetritus { fraction: 1.0 })
        .unwrap();
    engine.apply_action(feed).unwrap();
    engine.step_hours(1).unwrap();
}
