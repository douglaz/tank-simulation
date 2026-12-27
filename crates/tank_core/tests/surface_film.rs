//! The film on the water's surface gathers where it is calm, goes back to the water when it is torn, and is counted.

use tank_core::{
    systems::surface_film::{film_g_per_m2, surface_speed_cm_per_s},
    Engine, PlayerAction, SaveFile, SimSeed, SimulationEngine, TankState,
};

fn tank() -> TankState {
    let mut state = tank_scenarios::seeded_state(SimSeed(3), "medium_planted").unwrap();
    // The usual outflow leaves a surface that ripples, a fifth of it a calm one.
    assert!((12.0..20.0).contains(&surface_speed_cm_per_s(&state)));
    state.hardware.filter.flow_lph *= 0.2;
    assert!(surface_speed_cm_per_s(&state) < 4.0);
    state
}

/// A tank cared for as usual, after so many days.
fn after(state: &TankState, days: u32) -> TankState {
    let mut engine = Engine::from_parts(state.clone(), vec![]);
    for day in 1..=days {
        let feed = PlayerAction::Feed { grams: 0.02 };
        engine.apply_action(feed).unwrap();
        if day % 7 == 0 {
            let water = PlayerAction::WaterChangePercent {
                percent: 25.0,
                source_profile_id: "moderate".into(),
            };
            engine.apply_action(water).unwrap();
        }
        engine.step_hours(24).unwrap();
    }
    engine.full_state().clone()
}

#[test]
fn a_film_gathers_in_weeks_on_calm_water_and_moving_water_ends_it() {
    let new = tank();
    assert_eq!(new.microbe.surface_film_biomass_g, 0.0);
    assert!(film_g_per_m2(&after(&new, 2)) < 0.02);
    let old = after(&new, 60);
    let film = film_g_per_m2(&old);
    assert!((0.15..1.0).contains(&film), "{film}");
    // The filter of the first weeks would not have let it come.
    let mut rippled = new.clone();
    rippled.hardware.filter.flow_lph *= 5.0;
    assert!(film_g_per_m2(&after(&rippled, 60)) < 0.001);

    // An air stone, or the usual outflow, ends it within a day or two.
    let air = PlayerAction::ChangeAeration {
        enabled: true,
        intensity: 0.35,
    };
    let flow = PlayerAction::ChangeFilterFlow {
        turnovers_per_hour: 10.0,
    };
    let [_, strong] = [air, flow].map(|care| {
        let mut engine = Engine::from_parts(old.clone(), vec![]);
        engine.apply_action(care.clone()).unwrap();
        engine.step_hours(1).unwrap();
        let left = film_g_per_m2(&after(engine.full_state(), 2)) / film;
        assert!(left < 0.1, "{care:?} leaves {left}");
        engine.full_state().clone()
    });
    // The same filter lets the film stand again once it is clogged.
    let mut clogged = strong.clone();
    clogged.hardware.filter.cleanliness_index = 0.15;
    assert!(film_g_per_m2(&after(&clogged, 2)) > 0.9 * film);

    // Microbes need something to live on.
    let mut poor = old;
    poor.detritus = Default::default();
    poor.water.dissolved_organic_carbon_mg_c_total = 0.0;
    poor.microbe.set_decomposer_total(0.0);
    let mut engine = Engine::from_parts(poor, vec![]);
    engine.step_hours(24).unwrap();
    assert!(film_g_per_m2(engine.full_state()) < film);
}

/// What is torn drifts in the water, whether air tears it or a water change, and N, C, P, O2 and charge close every hour.
#[test]
fn torn_film_goes_back_to_the_water_and_every_budget_closes() {
    let mut state = tank();
    state.microbe.surface_film_biomass_g = 5.0;
    // Nobody eats, so that flakes are all that comes to the fine detritus.
    state.animal = Default::default();
    state.microfauna.population_index = 0.0;
    let mut stirred = state.clone();
    stirred.hardware.aeration.enabled = true;
    stirred.hardware.aeration.intensity = 1.0;
    let hour = |state: &TankState, action: Option<PlayerAction>| {
        let mut engine = Engine::from_parts(state.clone(), vec![]);
        // The engine refuses an hour in which an element is not accounted for.
        engine.enable_budget_tracking();
        if let Some(action) = action {
            engine.apply_action(action).unwrap();
        }
        engine.step_hours(1).unwrap();
        engine.full_state().clone()
    };
    let calm = hour(&state, None);
    let half = PlayerAction::WaterChangePercent {
        percent: 50.0,
        source_profile_id: "moderate".into(),
    };
    for (torn, share) in [
        (hour(&stirred, None), 0.15),
        (hour(&state, Some(half)), 0.45),
    ] {
        let lost_g = calm.microbe.surface_film_biomass_g - torn.microbe.surface_film_biomass_g;
        assert!(lost_g > 5.0 * share, "{lost_g}");
        let flakes = tank_core::OrganicMass::microbe(lost_g);
        let came = torn.detritus.fine_detritus;
        let before = calm.detritus.fine_detritus;
        for (came, lost) in [
            (came.n_mg - before.n_mg, flakes.n_mg),
            (came.c_mg - before.c_mg, flakes.c_mg),
            (came.p_mg - before.p_mg, flakes.p_mg),
        ] {
            assert!((0.9..1.0).contains(&(came / lost)), "{came} of {lost}");
        }
    }
}

/// Shrimp under the surface eat of the film what they reach, and what they eat is accounted for.
#[test]
fn shrimp_eat_of_the_film_and_every_budget_closes() {
    let mut state = tank();
    state.microbe.surface_film_biomass_g = 0.1;
    // Twenty shrimp, and little else to eat.
    state.animal.adult.count = 20;
    state.algae.set_periphyton_total(0.0);
    state.detritus = Default::default();
    let day = |state: &TankState| {
        let mut engine = Engine::from_parts(state.clone(), vec![]);
        engine.enable_budget_tracking();
        engine.step_hours(24).unwrap();
        engine.full_state().clone()
    };
    let grazed = day(&state);
    state.microbe.surface_film_biomass_g = 0.0;
    let bare = day(&state);
    let food_g = |state: &TankState| state.animal.fed.found;
    state.microbe.surface_film_biomass_g = 0.1;
    state.animal = Default::default();
    let alone = day(&state);
    assert!(food_g(&grazed) > food_g(&bare));
    let [grazed, alone] = [grazed, alone].map(|state| state.microbe.surface_film_biomass_g);
    assert!(
        grazed > 0.5 * alone && grazed < 0.99 * alone,
        "{grazed} {alone}"
    );
}

#[test]
fn a_save_keeps_its_film_and_a_damaged_one_is_refused() {
    let mut state = tank();
    state.microbe.surface_film_biomass_g = 0.05;
    let save = SaveFile::from_engine(&Engine::from_parts(state, vec![])).unwrap();
    let new = serde_json::to_value(&save).unwrap();
    let film = |value: &serde_json::Value| {
        let engine = SaveFile::load_engine_value(value.clone())?;
        Ok::<_, tank_core::SimError>(engine.full_state().microbe.surface_film_biomass_g)
    };
    assert_eq!(film(&new).unwrap(), 0.05);
    for damage in [
        (-1e-9).into(),
        1e300.into(),
        serde_json::Value::Null,
        "0".into(),
    ] {
        let mut damaged = new.clone();
        damaged["state"]["microbe"]["surface_film_biomass_g"] = damage;
        assert!(film(&damaged).is_err());
    }
    let mut old = new.clone();
    old["schema_version"] = 27.into();
    let microbe = old["state"]["microbe"].as_object_mut().unwrap();
    microbe.remove("surface_film_biomass_g");
    assert_eq!(film(&old).unwrap(), 0.0);
    old["state"]["microbe"] = 5.into();
    assert!(film(&old).is_err());
}

/// The oldest save that still loads has no film, and none leaps up in its first day, even where the water is calm.
#[test]
fn an_old_save_starts_without_a_film() {
    let old = include_str!("fixtures/schema19.json");
    let mut state = SaveFile::load_engine_json(old)
        .unwrap()
        .full_state()
        .clone();
    assert_eq!(state.microbe.surface_film_biomass_g, 0.0);
    state.hardware.filter.flow_lph = 0.0;
    let mut engine = Engine::from_parts(state, vec![]);
    engine.enable_budget_tracking();
    engine.step_hours(24).unwrap();
    let film = film_g_per_m2(engine.full_state());
    assert!(film > 0.0 && film < 0.02, "{film}");
}
