use tank_core::systems::shrimp::step_daily_shrimp;
use tank_core::{
    AgeGroup, AnimalState, Engine, OrganicMass, PlayerAction, SaveFile, Shells, SimError, SimSeed,
    SimulationEngine, TankState,
};

/// Healthy shrimp in good water, of which none dies and none lays.
fn colony(adults: u32) -> TankState {
    let mut state = TankState::new(SimSeed(31));
    state.water.temperature_c = 24.0;
    state.environment.ambient_temp_c = 24.0;
    let volume_l = state.water_volume_l();
    state.water.calcium_mg_total = 40.0 * volume_l;
    state.water.magnesium_mg_total = 10.0 * volume_l;
    state.animal = AnimalState::with_adults(adults, &state.shrimp_params);
    state.shrimp_params.base_spawn_rate = 0.0;
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.reseed_shrimp_acclimation();
    state.reseed_stability_tracker();
    state
}

/// All N, C and P that the shrimp, their shells and the crumbs hold.
fn held(state: &TankState) -> OrganicMass {
    let mut all = state.detritus.fine_detritus + state.animal.shell_matter();
    for stage in [
        &state.animal.adult,
        &state.animal.sub_adult,
        &state.animal.juvenile,
    ] {
        all += stage.reserve;
    }
    all + state.animal.digesting
}

#[test]
fn a_steady_colony_sheds_on_all_days_and_the_small_shed_more_often() -> Result<(), SimError> {
    let nights = |adults: u32, juveniles: u32| -> Result<Vec<u32>, SimError> {
        let mut state = colony(adults);
        state.animal.juvenile.count = juveniles;
        let mut engine = Engine::from_parts(state, vec![]);
        let mut nights = Vec::new();
        for _ in 0..84 {
            engine.apply_action(PlayerAction::Feed { grams: 0.05 })?;
            engine.step_hours(24)?;
            nights.push(engine.full_state().animal.shed_last_night.iter().sum());
        }
        Ok(nights)
    };
    let adults = nights(56, 0)?;
    // Three intervals of 28 days, and two shells a night in the mean.
    assert!(
        (160..=172).contains(&adults.iter().sum::<u32>()),
        "{adults:?}"
    );
    // No night has more than 3 of the 56 that an interval brings.
    assert!(adults.iter().all(|&shed| shed <= 3), "{adults:?}");
    let first_month = |nights: &[u32]| nights[..28].iter().sum::<u32>();
    let young = nights(0, 56)?;
    assert!(first_month(&young) > 2 * first_month(&adults), "{young:?}");
    Ok(())
}

#[test]
fn shells_are_paid_for_by_the_store_and_end_as_crumbs() {
    let mut state = colony(10);
    let due = AgeGroup {
        count: 1,
        molts: 4.999,
        ..AgeGroup::default()
    };
    state.animal.adult.ages = vec![due; 10];
    state.process_params.shrimp_condition_smoothing = 0.0;
    state.shrimp_params.molt_success_threshold = 0.0;
    // Nothing to eat, so that nothing else moves the store.
    state.algae.set_periphyton_total(0.0);
    let body = OrganicMass::shrimp(1.0, &state.shrimp_params);
    // Ten bodies of 70 mg pay a shell of 3% each. With 1 mg in store each makes a thinner one of that.
    for (store_g, shells_g) in [(0.2, 0.021), (0.01, 0.01), (0.0, 0.0)] {
        let mut state = state.clone();
        state.animal.adult.reserve = body.scale(store_g);
        step_daily_shrimp(&mut state);
        let shells = state.animal.shell_matter();
        assert!((shells.c_mg - shells_g * body.c_mg).abs() < 1e-9);
        let left = state.animal.adult.reserve;
        assert!(left.n_mg >= 0.0 && ((left + shells).n_mg - store_g * body.n_mg).abs() < 1e-9);
        // Those that leave no shell have shed too.
        assert_eq!(state.animal.shed_last_night, [10, 0, 0]);
    }

    // Without shrimp they lie for some weeks.
    step_daily_shrimp(&mut state);
    state.animal.adult.count = 0;
    state.animal.adult.ages.clear();
    let whole = held(&state);
    let shed_mg = state.animal.shell_matter().c_mg;
    let mut days = 0;
    while !state.animal.adult.shells.is_empty() {
        step_daily_shrimp(&mut state);
        days += 1;
        if days == 7 {
            assert!((state.animal.shell_matter().c_mg / shed_mg - 0.5).abs() < 1e-9);
        }
    }
    assert!((25..=35).contains(&days), "{days}");
    assert!((held(&state).c_mg - whole.c_mg).abs() < 1e-9);
}

/// Only a file made by hand holds so much. As many shells as may load run on, and too much matter stops the tank
/// in a state that can still be saved.
#[test]
fn a_tank_full_of_shells_runs_on_and_saves() {
    let mut state = colony(10);
    let shell = Shells {
        count: 1,
        days: 1,
        body_g: 0.1,
        shed: OrganicMass::shrimp(0.001, &state.shrimp_params),
        left: 1.0,
    };
    state.animal.adult.shells = vec![shell; 32];
    let mut engine = Engine::from_parts(state.clone(), vec![]);
    engine.step_hours(24 * 40).unwrap();
    assert!((1..32).contains(&engine.full_state().animal.adult.shells.len()));

    // Shells just within what may lie as crumbs, and food that adds to those within the hour.
    state.animal.adult.shells[0].shed = OrganicMass::from_nc(1e8, 8.999e8);
    state.detritus.particulate_organics = OrganicMass::from_nc(1e6, 8e6);
    let mut engine = Engine::from_parts(state, vec![]);
    SaveFile::from_engine(&engine).unwrap();
    let hours = (0..23).take_while(|_| engine.step_hours(1).is_ok()).count();
    assert!(hours < 23);
    SaveFile::from_engine(&engine).unwrap();
}

#[test]
fn a_siphon_takes_shells_along() -> Result<(), SimError> {
    let mut state = colony(10);
    state.animal.juvenile.count = 40;
    let mut engine = Engine::from_parts(state, vec![]);
    engine.step_hours(24 * 10)?;
    // One that is all but gone may be halved too.
    let mut state = engine.full_state().clone();
    state.animal.adult.shells[0].left = 3e-308;
    let mut engine = Engine::from_parts(state, vec![]);
    let before = engine.full_state().animal.shell_matter().c_mg;
    assert!(before > 0.0);
    engine.apply_action(PlayerAction::SiphonDetritus { fraction: 0.5 })?;
    engine.step_hours(1)?;
    let after = engine.full_state().animal.shell_matter().c_mg;
    assert!((after / before - 0.5).abs() < 1e-9);

    // Who shed last night did so whether or not the shells still lie there.
    let shed = engine.snapshot().shrimp_molted_last_night;
    assert!(shed > 0);
    engine.apply_action(PlayerAction::SiphonDetritus { fraction: 1.0 })?;
    engine.step_hours(1)?;
    assert_eq!(engine.full_state().animal.shell_matter().c_mg, 0.0);
    assert_eq!(engine.snapshot().shrimp_molted_last_night, shed);
    Ok(())
}

#[test]
fn shrimp_added_five_at_a_time_shed_on_as_many_days_as_those_added_at_once() -> Result<(), SimError>
{
    let nights = |lots: u32| -> Result<Vec<u32>, SimError> {
        let mut engine = Engine::from_parts(colony(0), vec![]);
        for _ in 0..lots {
            engine.apply_action(PlayerAction::AddShrimp { count: 40 / lots })?;
        }
        let mut nights = Vec::new();
        for _ in 0..28 {
            engine.step_hours(24)?;
            nights.push(engine.snapshot().shrimp_molted_last_night);
        }
        Ok(nights)
    };
    let at_once = nights(1)?;
    assert!(at_once.iter().sum::<u32>() > 30, "{at_once:?}");
    assert_eq!(nights(8)?, at_once);
    Ok(())
}

#[test]
fn shrimp_pick_at_shells_and_less_where_film_is_thick() {
    let left_after_a_week = |film_g: f64| {
        let mut state = colony(20);
        state.animal.adult.shells = vec![Shells {
            count: 5,
            days: 0,
            body_g: 0.12,
            shed: OrganicMass::shrimp(0.018, &state.shrimp_params),
            left: 1.0,
        }];
        for _ in 0..7 {
            state.algae.set_periphyton_total(film_g);
            state.detritus.fine_detritus = OrganicMass::default();
            step_daily_shrimp(&mut state);
        }
        state.animal.adult.shells[0].left
    };
    let [hungry, fed] = [0.0, 100.0].map(left_after_a_week);
    // A fifth goes on each night beside what falls apart.
    assert!((hungry - 0.5 * 0.8_f64.powi(7)).abs() < 1e-9, "{hungry}");
    assert!((2.0 * hungry..0.5).contains(&fed), "{fed}");
}

#[test]
fn a_profile_with_next_to_no_days_between_molts_keeps_the_risk_a_number() {
    let mut state = colony(10);
    state.water.calcium_mg_total = 0.0;
    state.water.magnesium_mg_total = 0.0;
    state.shrimp_params.base_molt_interval_days = f64::from_bits(1);
    state
        .shrimp_params
        .failed_molt_accum_increase_per_failed_stage = 0.0;
    for _ in 0..3 {
        step_daily_shrimp(&mut state);
    }
    assert!(state.animal.failed_molt_accum.is_finite());
}
