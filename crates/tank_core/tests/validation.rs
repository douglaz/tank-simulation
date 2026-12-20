use tank_core::{Engine, PlayerAction, SimError, SimSeed, SimulationEngine};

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
fn clock_exhaustion_leaves_state_and_actions_intact() {
    let mut state = tank_core::TankState::new(SimSeed(12));
    state.environment.day = u32::MAX;
    state.environment.hour_of_day = 22;
    let mut engine = Engine::from_parts(state, vec![PlayerAction::Feed { grams: 0.1 }]);
    let before = engine.clone();
    assert!(engine.step_hours(2).is_err());
    assert_eq!(engine, before);
    engine.step_hours(1).unwrap();
    assert_eq!(engine.snapshot().hour, 23);
    assert!(engine.step_hours(1).is_err());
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
