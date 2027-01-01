//! Consumers eat at midnight and breathe the meal out over the day. The debug engine also checks in every
//! hour of these tests that N, C, P and O₂ close.
use tank_core::{
    carbon_budget_components, Engine, OrganicMass, PlayerAction, SaveFile, SimError, SimSeed,
    SimulationEngine, TankState,
};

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

/// Shrimp that leave take their part of the meal along, and those that come bring none.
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

    engine.apply_action(PlayerAction::RemoveShrimp { count: 35 })?;
    engine.step_hours(1)?;
    assert_eq!(engine.full_state().animal.digesting, OrganicMass::default());
    Ok(())
}

/// Ten shrimp of whom none dies, with so much food at `hour`.
fn ten_at(hour: u8, grams: f64) -> Engine {
    let mut state = tank_scenarios::seeded_state(SimSeed(26), "medium_planted").unwrap();
    state.animal.adult.count = 10;
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.environment.hour_of_day = hour;
    Engine::from_parts(state, vec![PlayerAction::Feed { grams }])
}

/// They eat their fill in the hour that begins at `hour`, and find nothing else after it.
fn fed_at(hour: u8) -> Result<Engine, SimError> {
    let mut engine = ten_at(hour, 0.5);
    engine.step_hours(1)?;
    engine.apply_action(PlayerAction::SiphonDetritus { fraction: 1.0 })?;
    Ok(engine)
}

#[test]
fn given_food_takes_as_long_in_the_evening_as_in_the_morning() -> Result<(), SimError> {
    let digesting = |engine: &Engine| {
        let parts = carbon_budget_components(engine.full_state());
        let guts = parts
            .iter()
            .filter(|c| c.label.starts_with("animal.digesting"));
        guts.map(|c| c.amount_mg).sum::<f64>()
    };
    let (mut morning, mut evening) = (fed_at(8)?, fed_at(23)?);
    let first = digesting(&morning);
    assert!(first > 1.0);
    for (hours, all) in [(0, 1), (5, 6), (6, 12)] {
        morning.step_hours(hours)?;
        evening.step_hours(hours)?;
        let left = [&morning, &evening].map(|engine| digesting(engine) / first);
        assert!((left[0] - left[1]).abs() < 1e-9, "{all} h: {left:?}");
        assert!((left[0] - 0.8_f64.powi(all - 1)).abs() < 1e-9, "{all} h");
    }
    // The meal ends, and does not only shrink.
    evening.step_hours(48)?;
    let given = evening.full_state().animal.digesting_given;
    assert_eq!(given, OrganicMass::default());
    Ok(())
}

/// Given food that goes into the guts in each hour, in mg of C. A fifth of all in there is digested after it.
fn meals(engine: &mut Engine, hours: usize) -> Vec<f64> {
    let mut hour = || {
        let before = engine.full_state().animal.digesting_given.c_mg;
        engine.step_hours(1).unwrap();
        engine.full_state().animal.digesting_given.c_mg / 0.8 - before
    };
    (0..hours).map(|_| hour()).collect()
}

/// Too much food is eaten at the same pace whether midnight comes after one hour or after 16.
#[test]
fn too_much_food_fills_once_in_24_hours_whatever_the_clock_says() {
    for at in [8, 23] {
        let meals = meals(&mut ten_at(at, 0.5), 25);
        for (hours, fills) in [(2, 1.0), (6, 1.0), (12, 1.0), (24, 1.0), (25, 2.0)] {
            let all: f64 = meals[..hours].iter().sum();
            assert!((all / meals[0] - fills).abs() < 0.02, "{at}: {meals:?}");
        }
    }
}

#[test]
fn no_24_hours_hold_more_than_a_day_and_a_moved_ration_is_eaten() -> Result<(), SimError> {
    let mut engine = ten_at(8, 0.5);
    let mut all = vec![];
    for hours in [23, 17, 25, 31, 15, 24, 25, 56] {
        all.extend(meals(&mut engine, hours));
        engine.apply_action(PlayerAction::Feed { grams: 0.1 })?;
    }
    let days = all.windows(24).map(|day| day.iter().sum::<f64>());
    // They grow by 3% in these days, and their appetite with them.
    let most = days.fold(0.0, f64::max) / all[0];
    assert!((1.0..1.05).contains(&most), "{most}");
    // A ration of nearly half the appetite, and the next one 12, 20 or 23 hours later.
    for hours in [12, 20, 23] {
        let mut engine = ten_at(8, 0.0065);
        engine.step_hours(hours)?;
        engine.apply_action(PlayerAction::Feed { grams: 0.0065 })?;
        engine.step_hours(1)?;
        let left = engine.full_state().detritus.particulate_organics;
        assert_eq!(left, OrganicMass::default(), "{hours}");
    }
    Ok(())
}

#[test]
fn those_that_leave_take_their_meal_along_and_those_that_come_are_hungry() -> Result<(), SimError> {
    let mut engine = ten_at(8, 0.5);
    engine.step_hours(1)?;
    for (out, new) in [(5, 0), (0, 5), (10, 10)] {
        let animal = &engine.full_state().animal;
        let gone = animal.digesting_given.c_mg * f64::from(out) / f64::from(animal.adult.count);
        engine.apply_action(PlayerAction::RemoveShrimp { count: out })?;
        engine.apply_action(PlayerAction::AddShrimp { count: new })?;
        let meal = meals(&mut engine, 1)[0] + gone;
        // New ones are full-grown.
        let fills = f64::from(new) * 0.6015625;
        assert!((meal - fills).abs() < 0.01, "{out} {new}: {meal}");
    }
    Ok(())
}

/// What schema 31 had counted since midnight fills until the next one, and no longer.
#[test]
fn an_older_save_neither_eats_its_day_twice_nor_goes_hungry() -> Result<(), SimError> {
    let mut engine = ten_at(8, 0.5);
    let fill = meals(&mut engine, 4)[0];
    let new = serde_json::to_value(SaveFile::from_engine(&engine)?).unwrap();
    let mut old = new.clone();
    old["schema_version"] = 31.into();
    let animal = old["state"]["animal"].as_object_mut().unwrap();
    animal.remove("given_by_hour");
    let eaten_g = engine.full_state().animal.given_last_day_g() / 2.0;
    animal.insert("daily_food_consumed_g".into(), eaten_g.into());
    let mut loaded = SaveFile::load_engine_value(old)?;
    for (hours, fills) in [(1, 0.5), (11, 0.0), (1, 0.5), (12, 0.5)] {
        let meal: f64 = meals(&mut loaded, hours).iter().sum();
        assert!((meal / fill - fills).abs() < 0.02, "{hours} h: {meal}");
    }
    for bad in [(-1.0).into(), 1e300.into(), serde_json::Value::Null] {
        let mut json = new.clone();
        json["state"]["animal"]["given_by_hour"][5] = bad;
        let error = SaveFile::load_engine_value(json).err().unwrap().to_string();
        assert!(error.contains("animal.given_by_hour"), "{error}");
    }
    Ok(())
}

/// Some are taken out before midnight and some die in the night, while the food of the evening is in their guts.
#[test]
fn an_evening_meal_closes_over_a_removal_deaths_and_a_save() -> Result<(), SimError> {
    let mut state = after_a_meal(0).full_state().clone();
    state.animal.adult.count = 100;
    state.shrimp_params.base_spawn_rate = 0.0;
    state.process_params.shrimp_base_mortality_per_day = 0.2;
    let mut engine = Engine::from_parts(state, vec![]);
    engine.step_hours(22)?;
    engine.apply_action(PlayerAction::Feed { grams: 1.0 })?;
    engine.step_hours(1)?;
    let fed = engine.full_state().animal.digesting_given.c_mg;
    engine.apply_action(PlayerAction::RemoveShrimp { count: 50 })?;
    engine.step_hours(1)?;
    let animal = &engine.full_state().animal;
    assert!((1..50).contains(&animal.adult.count));
    let alive = f64::from(animal.adult.count) / 100.0;
    assert!((animal.digesting_given.c_mg / fed - 0.8 * alive).abs() < 1e-9);

    let json = SaveFile::from_engine(&engine)?.to_json()?;
    let mut loaded = SaveFile::load_engine_json(&json)?;
    engine.step_hours(50)?;
    loaded.step_hours(50)?;
    assert_eq!(engine.full_state(), loaded.full_state());
    Ok(())
}

/// Schema 30 had one pool, that was empty by midnight. What is left in it is digested by then, and once.
#[test]
fn an_older_save_digests_the_rest_of_its_meal_once() -> Result<(), SimError> {
    let mut old = serde_json::to_value(SaveFile::from_engine(&after_a_meal(10))?).unwrap();
    // Both get the same store of the soil.
    old["schema_version"] = 33.into();
    let mut engine = SaveFile::load_engine_value(old.clone())?;
    let animal = old["state"]["animal"].as_object_mut().unwrap();
    animal.remove("digesting_given").unwrap();
    assert!(SaveFile::load_engine_value(old.clone()).is_err());
    old["schema_version"] = 30.into();
    let mut loaded = SaveFile::load_engine_value(old)?;
    assert!(loaded.full_state().animal.meal().c_mg > 0.0);
    for hours in [1, 13, 24] {
        engine.step_hours(hours)?;
        loaded.step_hours(hours)?;
        assert_eq!(engine.full_state(), loaded.full_state());
    }
    Ok(())
}

/// The night after a hot day takes some of each stage, against the same tank in which nobody dies.
#[test]
fn the_dead_take_their_part_of_the_meal() -> Result<(), SimError> {
    let mut state = after_a_meal(0).full_state().clone();
    (state.animal.sub_adult.count, state.animal.juvenile.count) = (10, 40);
    (state.water.temperature_c, state.environment.ambient_temp_c) = (36.0, 36.0);
    let night = |deadly: f64| -> Result<_, SimError> {
        let mut state = state.clone();
        state.process_params.shrimp_base_mortality_per_day *= deadly;
        state.process_params.shrimp_stress_mortality_scale *= deadly;
        let mut engine = Engine::from_parts(state, vec![]);
        engine.step_hours(24)?;
        Ok(engine.full_state().clone())
    };
    let (all, some) = (night(0.0)?, night(5.0)?);
    let count = |s: &TankState| [s.animal.adult.count, s.animal.juvenile.count];
    let (before, after) = (count(&all), count(&some));
    assert!(
        (0..2).all(|stage| (1..before[stage]).contains(&after[stage])),
        "{before:?} {after:?}"
    );
    let [whole, left] = [&all, &some].map(|s| {
        (
            s.animal.digesting.c_mg,
            s.animal.feeding_units(&s.shrimp_params),
        )
    });
    assert!((left.0 / whole.0 - left.1 / whole.1).abs() < 1e-12);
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
    for stage in ["adult", "sub_adult", "juvenile"] {
        old["state"]["animal"][stage]["maturation_accum"] = 0.0.into();
    }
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
    // A meal in a file without shrimp becomes detritus in the first hour.
    let mut nobody = json;
    for count in ["/adult/count", "/berried_females_count"] {
        *nobody["state"]["animal"].pointer_mut(count).unwrap() = 0.into();
    }
    nobody["state"]["animal"]["adult"]["ages"] = serde_json::json!([]);
    nobody["state"]["animal"]["given_by_hour"][20] = 1.0.into();
    let mut much = nobody.clone();
    for pool in ["digesting", "digesting_given"] {
        much["state"]["animal"][pool]["c_mg"] = 6e8.into();
    }
    assert!(SaveFile::load_engine_value(much).is_err());
    let mut engine = SaveFile::load_engine_value(nobody)?;
    engine.step_hours(1)?;
    assert_eq!(engine.full_state().animal.digesting, OrganicMass::default());
    // Those that come then are not full from what others ate.
    engine.apply_action(PlayerAction::AddShrimp { count: 5 })?;
    engine.apply_action(PlayerAction::Feed { grams: 0.1 })?;
    assert!(meals(&mut engine, 1)[0] > 1.0);

    let mut engine = SaveFile::load_engine_value(old)?;
    engine.step_hours(13)?;
    assert_eq!(engine.full_state().animal.digesting, OrganicMass::default());
    engine.step_hours(1)?;
    assert!(engine.full_state().animal.digesting.c_mg > 0.0);
    Ok(())
}
