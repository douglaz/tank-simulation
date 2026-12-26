//! Consumers eat at midnight and breathe the meal out over the day. The debug engine also checks in every
//! hour of these tests that N, C, P and O₂ close.
use tank_core::{Engine, OrganicMass, PlayerAction, SaveFile, SimError, SimSeed, SimulationEngine};

/// Medium Planted a few hours after its shrimp and microfauna ate.
fn after_a_meal(hours: u32) -> Engine {
    let mut state = tank_scenarios::seeded_state(SimSeed(26), "medium_planted").unwrap();
    state.animal.adult.count = 10;
    let mut engine = Engine::from_parts(state, vec![]);
    engine.step_hours(24 + hours).unwrap();
    engine
}

#[test]
fn a_meal_is_breathed_out_in_equal_parts_until_the_next_one() {
    let mut engine = after_a_meal(0);
    let meal = [
        engine.full_state().animal.digesting,
        engine.full_state().microfauna.digesting,
    ];
    engine.enable_budget_tracking();
    for hour in 1..=23 {
        engine.step_hours(1).unwrap();
        let state = engine.full_state();
        for (meal, left) in meal
            .iter()
            .zip([state.animal.digesting, state.microfauna.digesting])
        {
            assert!(meal.c_mg > 0.0);
            assert!((left.c_mg / meal.c_mg - (1.0 - f64::from(hour) / 24.0)).abs() < 1e-12);
        }
    }
    engine.step_hours(1).unwrap();
    for stage in ["system:hourly_shrimp", "system:hourly_microfauna"] {
        let used: Vec<f64> = engine
            .budget_ledger()
            .unwrap()
            .ticks
            .iter()
            .flat_map(|tick| &tick.entries)
            .filter(|entry| entry.label == stage)
            .map(|entry| entry.delta.oxygen.out_mg)
            .collect();
        assert_eq!(used.len(), 24);
        assert!(
            used.iter()
                .all(|mg| *mg > 0.0 && (mg / used[0] - 1.0).abs() < 1e-9),
            "{stage}: {used:?}"
        );
    }
}

/// Shrimp that leave or die take their part of the meal along, and those that come bring none.
#[test]
fn the_meal_goes_with_the_shrimp_that_leave() -> Result<(), SimError> {
    let mut engine = after_a_meal(6);
    let before = engine.full_state().animal.clone();
    assert_eq!(before.total_count(), before.adult.count);

    engine.apply_action(PlayerAction::RemoveShrimp {
        count: before.adult.count / 2,
    })?;
    engine.step_hours(1)?;
    let left = engine.full_state().animal.digesting.c_mg;
    assert!((left / before.digesting.c_mg - 0.5 * 17.0 / 18.0).abs() < 1e-12);

    engine.apply_action(PlayerAction::AddShrimp { count: 30 })?;
    engine.step_hours(1)?;
    let with_guests = engine.full_state().animal.digesting.c_mg;
    assert!((with_guests / left - 16.0 / 17.0).abs() < 1e-12);

    // In lethal water some die each night, until nobody is left to digest anything.
    let mut state = engine.full_state().clone();
    state.water.temperature_c = 38.0;
    state.environment.ambient_temp_c = 38.0;
    let mut dying = Engine::from_parts(state, vec![]);
    dying.step_hours(24 * 40)?;
    assert_eq!(dying.full_state().animal.total_count(), 0);
    assert_eq!(dying.full_state().animal.digesting, OrganicMass::default());

    engine.apply_action(PlayerAction::RemoveShrimp { count: 35 })?;
    engine.step_hours(1)?;
    assert_eq!(engine.full_state().animal.digesting, OrganicMass::default());
    Ok(())
}

#[test]
fn hours_one_by_one_many_at_once_or_through_a_save_give_the_same_tank() -> Result<(), SimError> {
    let mut whole = after_a_meal(10);
    let mut single = whole.clone();
    let json = SaveFile::from_engine(&whole)?.to_json()?;
    let mut loaded = SaveFile::load_engine_json(&json)?;
    whole.step_hours(60)?;
    loaded.step_hours(60)?;
    for _ in 0..60 {
        single.step_hours(1)?;
    }
    assert_eq!(whole.full_state(), loaded.full_state());
    assert_eq!(whole.full_state(), single.full_state());
    Ok(())
}

/// Schema 24 tanks have breathed their last meal out already, whatever the hour.
#[test]
fn an_older_save_has_nothing_left_to_digest_and_a_false_meal_is_refused() -> Result<(), SimError> {
    let save = SaveFile::from_engine(&after_a_meal(10))?.to_json()?;
    let json: serde_json::Value = serde_json::from_str(&save).unwrap();
    let mut old = json.clone();
    old["schema_version"] = 24.into();
    for eater in ["animal", "microfauna"] {
        assert!(old["state"][eater]
            .as_object_mut()
            .unwrap()
            .remove("digesting")
            .is_some());
        for bad in [-1.0, 1e300] {
            let mut json = json.clone();
            json["state"][eater]["digesting"]["c_mg"] = bad.into();
            let error = SaveFile::load_engine_value(json).err().unwrap().to_string();
            assert!(error.contains(&format!("{eater}.digesting")), "{error}");
        }
    }
    let mut engine = SaveFile::load_engine_value(old)?;
    engine.step_hours(13)?;
    assert_eq!(engine.full_state().animal.digesting, OrganicMass::default());
    engine.step_hours(1)?;
    assert!(engine.full_state().animal.digesting.c_mg > 0.0);
    Ok(())
}
