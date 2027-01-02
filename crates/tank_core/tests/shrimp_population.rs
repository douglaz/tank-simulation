use tank_core::systems::chemistry::compute_nh3_mg_n_per_l;
use tank_core::{
    systems::shrimp::step_daily_shrimp, AgeGroup, EggCohort, Engine, EventCause, EventKind,
    OrganicMass, PlayerAction, ProcessParams, SimError, SimSeed, SimulationEngine, TankState,
    ADULT_SHRIMP_BIOMASS_G, JUVENILE_SHRIMP_BIOMASS_G, LIVE_BIOMASS_ORGANIC_FRACTION_G_PER_G,
    SUB_ADULT_SHRIMP_BIOMASS_G,
};

/// Creates a well-conditioned tank with shrimp for population tests.
fn shrimp_test_state(seed: SimSeed) -> TankState {
    let geometry = tank_core::TankGeometry {
        length_cm: 40.0,
        width_cm: 30.0,
        height_cm: 35.0,
        fill_height_cm: 30.0,
        glass_thickness_mm: 5.0,
        open_top: true,
        lid_exchange_factor: 0.25,
        hardscape_area_cm2: 0.0,
    };
    let mut state = TankState::new(seed);
    state.geometry = geometry;
    state.water = tank_core::WaterState::default_for_volume_l(state.water_volume_l());
    state.water.temperature_c = 24.0;
    state.environment.ambient_temp_c = 24.0;

    let vol = state.water_volume_l();
    state.water.calcium_mg_total = 40.0 * vol;
    state.water.magnesium_mg_total = 10.0 * vol;
    state.water.alkalinity_meq_total = 8.0 * vol; // high buffer to avoid pH crash from nitrification
    state.water.dissolved_inorganic_carbon_mg_c_total = 5.0 * vol;
    state.water.dissolved_oxygen_mg_total = 8.0 * vol;
    state.water.bicarbonate_mg_total = 300.0 * vol;
    state.algae.set_periphyton_total(5.0);

    state.microbe.set_decomposer_total(0.1);
    state.microbe.ammonia_oxidizer_biomass_g = 0.8;
    state.microbe.nitrite_oxidizer_biomass_g = 1.2;
    state.microbe.comammox_biomass_g = 0.4;
    state.filter_state.biofilter_maturity_index = 1.0;

    state.hardware.aeration.enabled = true;
    state.hardware.aeration.intensity = 0.3;
    state.hardware.light.enabled = true;
    state.hardware.light.intensity_index = 0.6;
    state.hardware.light.photoperiod_hours = 8.0;

    state.animal.adult.count = 10;
    // They are full grown as soon as they mature, so that their stores are only what a test puts there.
    state.shrimp_params.mature_mass_g = state.shrimp_params.adult_mass_g - 1e-15;
    state.animal.set_population_condition_index(0.8);
    state.animal.molt_stress_index = 0.1;
    state.animal.reproductive_readiness_index = 0.5;

    state.process_params = ProcessParams::default();
    // Mature biofilter: faster nitrification to keep TAN near zero
    state.process_params.aob_vmax_mg_n_per_g_per_hour = 5.0;
    state.process_params.nob_vmax_mg_n_per_g_per_hour = 8.0;
    state.process_params.comammox_vmax_fraction = 0.8;
    // Well-established tank with good colonizable surfaces for periphyton
    state.process_params.periphyton_capacity_g_per_m2 = 30.0;

    // Initialize stability tracker from actual state to avoid day-1 instability spike
    state.stability_tracker.prev_temp_c = state.water.temperature_c;
    state.stability_tracker.prev_gh_d = state.gh_d();
    state.stability_tracker.prev_do_mg_l = state.do_mg_per_l();
    // pH will be computed on first tick; use a reasonable estimate
    state.stability_tracker.prev_ph = 7.5;

    state
}

/// The first `due` adults shed at the next midnight, and the others weeks later.
fn shed_next(state: &mut TankState, due: u32) {
    let one = |i| AgeGroup {
        count: 1,
        molts: if i < due { 4.999 } else { 4.2 },
        ..AgeGroup::default()
    };
    state.animal.adult.ages = (0..state.animal.adult.count).map(one).collect();
}

fn assert_close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "expected {expected}, got {actual} (tolerance {tolerance})"
    );
}

#[test]
fn spawning_creates_berried_females() -> Result<(), SimError> {
    let mut state = shrimp_test_state(SimSeed(7000));
    state.shrimp_params.mature_mass_g = tank_core::MATURE_SHRIMP_BIOMASS_G;
    let mut engine = Engine::from_parts(state, vec![]);

    // Run for 30 days with light feeding
    for _ in 0..30 {
        engine.apply_action(PlayerAction::Feed { grams: 0.1 })?;
        engine.step_hours(24)?;
    }

    let state = engine.full_state();
    let events = &state.event_log;

    // Over 30 days at good conditions, we should see ShrimpBerried events
    let berried_events = events
        .iter()
        .filter(|e| e.kind == EventKind::ShrimpBerried)
        .count();
    assert!(
        berried_events > 0,
        "Should have at least one ShrimpBerried event in 30 days of good conditions"
    );

    // All ShrimpBerried events must have non-empty cause codes
    for e in events.iter().filter(|e| e.kind == EventKind::ShrimpBerried) {
        assert!(
            !e.cause_codes.is_empty(),
            "ShrimpBerried must have cause codes"
        );
    }

    Ok(())
}

/// The females' half of the store holds the eggs that they carry, and new ones only from what is left. Eggs that
/// do not hatch were paid for and rot.
#[test]
fn females_lay_what_they_have_eaten_for_and_lost_eggs_rot() {
    let mut state = shrimp_test_state(SimSeed(7_006));
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.shrimp_params.base_spawn_rate = 1.0;
    state.shrimp_params.egg_duration_days = 5;
    state.shrimp_params.hatch_success_base = 0.0;
    state.animal.adult.count = 10;
    state.animal.set_population_condition_index(1.0);
    state.animal.reproductive_readiness_index = 1.0;
    // They have had their fill for days.
    state.animal.fed.given = 1.0;
    let clutch_g = 25.0 * state.shrimp_params.juvenile_mass_g;
    let laid = |clutches: f64| {
        let mut state = state.clone();
        // Nothing of the meal is kept, so the store is all that there is once ten shells of 3% are paid.
        state.process_params.shrimp_growth_fraction_of_assimilated = 0.0;
        let shells_g = 0.3 * state.shrimp_params.adult_mass_g;
        state.animal.adult.reserve =
            OrganicMass::shrimp(clutches * clutch_g + shells_g, &state.shrimp_params);
        shed_next(&mut state, 10);
        step_daily_shrimp(&mut state);
        step_daily_shrimp(&mut state);
        state
    };
    assert_eq!(laid(1.9).animal.berried_females_count, 0);
    assert_eq!(laid(4.1).animal.berried_females_count, 2);
    assert_eq!(laid(20.0).animal.berried_females_count, 5);
    // Of food that only keeps their weight they lay nothing, whatever they have grown.
    let mut hungry = state.clone();
    hungry.animal.adult.reserve = OrganicMass::shrimp(20.0 * clutch_g, &state.shrimp_params);
    (hungry.animal.fed.given, hungry.animal.fed.found) = (0.4, 0.0);
    hungry.animal.given_by_hour[0] = 1e-6;
    hungry.algae.set_periphyton_total(0.0);
    hungry.detritus = Default::default();
    // All shed every night, as one brood, or the first ones would eat for all.
    hungry.shrimp_params.base_molt_interval_days = 1.0;
    step_daily_shrimp(&mut hungry);
    assert!(hungry.animal.shed_last_night[0] >= 2);
    assert_eq!(hungry.animal.berried_females_count, 0);

    // None hatches on the last day, or all are dropped on the next.
    for (days, swing_c) in [(4, 0.0), (1, 100.0)] {
        let mut state = laid(4.1);
        state.shrimp_params.egg_drop_max_probability = 1.0;
        state.stability_tracker.last_temp_swing_c = swing_c;
        for _ in 0..days {
            step_daily_shrimp(&mut state);
        }
        assert_eq!(state.animal.total_count(), 10);
        let left = OrganicMass::shrimp(2.1 * clutch_g, &state.shrimp_params);
        assert_close(state.animal.adult.reserve.n_mg, left.n_mg, 1e-9);
    }
}

/// A female has room for eggs by her body: 25 when she is full grown, and ten on the day on which she matures.
#[test]
fn a_small_female_carries_fewer_eggs() {
    let mut state = shrimp_test_state(SimSeed(7_008));
    let params = &mut state.shrimp_params;
    params.mature_mass_g = tank_core::MATURE_SHRIMP_BIOMASS_G;
    params.hatch_success_base = 1.0;
    state.animal.set_population_condition_index(1.0);
    state.animal.berried_females_count = 1;
    state.animal.egg_cohorts = vec![EggCohort {
        count: 1,
        progress_days: 99.0,
        eggs: 25,
        ripened_c: None,
    }];
    // They find nothing to eat, so only the eggs move the store.
    state.algae.set_periphyton_total(0.0);
    state.detritus = Default::default();
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    let params = &state.shrimp_params;
    let young = |grown_g: f64| {
        let mut state = state.clone();
        state.animal.adult.reserve = OrganicMass::shrimp(10.0 * grown_g, &state.shrimp_params);
        state.animal.egg_cohorts[0].eggs = state.animal.clutch(&state.shrimp_params);
        let before = state.animal.adult.reserve.n_mg;
        step_daily_shrimp(&mut state);
        assert!(state.animal.juvenile.count > 0);
        let egg = OrganicMass::shrimp(params.juvenile_mass_g, params);
        (before - state.animal.adult.reserve.n_mg) / egg.n_mg
    };
    for (grown_g, eggs) in [(0.001, 11.0), (0.07, 25.0), (0.2, 25.0)] {
        assert_close(young(grown_g), eggs, 1e-9);
    }
}

/// What a small female has laid stays as many eggs when grown ones come to the tank, whether they hatch or are dropped.
#[test]
fn a_clutch_keeps_its_eggs_when_others_are_bought() {
    let mut state = shrimp_test_state(SimSeed(7_009));
    state.shrimp_params.mature_mass_g = tank_core::MATURE_SHRIMP_BIOMASS_G;
    state.shrimp_params.base_spawn_rate = 1.0;
    state.shrimp_params.hatch_success_base = 1.0;
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    let kept = std::mem::take(&mut state.process_params.shrimp_growth_fraction_of_assimilated);
    state.animal.adult.count = 2;
    state.animal.set_population_condition_index(1.0);
    state.animal.reproductive_readiness_index = 1.0;
    // Two shells of it are shed before the eggs are laid.
    state.animal.adult.reserve = OrganicMass::shrimp(0.034, &state.shrimp_params);
    shed_next(&mut state, 2);
    step_daily_shrimp(&mut state);
    step_daily_shrimp(&mut state);
    let eggs = state.animal.egg_cohorts[0].eggs;
    assert_eq!((state.animal.berried_females_count, eggs), (1, 14));

    state.process_params.shrimp_growth_fraction_of_assimilated = kept;
    let mut engine = Engine::from_parts(state, vec![]);
    engine
        .apply_action(PlayerAction::AddShrimp { count: 10 })
        .unwrap();
    engine.step_hours(1).unwrap();
    let mut state = engine.full_state().clone();
    state.shrimp_params.base_spawn_rate = 0.0;
    // They find nothing to eat, so only the eggs move the store.
    state.animal.digesting = Default::default();
    state.animal.adult.shells.clear();
    state.algae.set_periphyton_total(0.0);
    state.microbe.surface_film_biomass_g = 0.0;
    state.detritus = Default::default();
    assert_eq!(state.animal.clutch(&state.shrimp_params), 23);

    let egg_mg = OrganicMass::shrimp(state.shrimp_params.juvenile_mass_g, &state.shrimp_params);
    for dropped in [false, true] {
        let mut state = state.clone();
        if dropped {
            state.shrimp_params.egg_drop_max_probability = 1.0;
            state.stability_tracker.last_temp_swing_c = 100.0;
        } else {
            state.stability_tracker.instability_index = 0.0;
            state.animal.egg_cohorts[0].progress_days = 99.0;
        }
        let before = state.animal.adult.reserve.n_mg;
        step_daily_shrimp(&mut state);
        assert_eq!(state.animal.berried_females_count, 0);
        let hatched = |event: &tank_core::SimEvent| {
            event
                .summary
                .contains("1 clutch hatched into 14 hatchlings")
        };
        assert_eq!(state.event_log.iter().any(hatched), !dropped);
        let paid = (before - state.animal.adult.reserve.n_mg) / egg_mg.n_mg;
        assert_close(paid, f64::from(eggs), 1e-9);
    }
}

/// Clutches are part of the store of the adults. Whoever leaves takes eggs and store along, so that what stays pays
/// for every clutch that stays.
#[test]
fn no_clutch_stays_unpaid_when_adults_leave() {
    let mut state = shrimp_test_state(SimSeed(7_007));
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.shrimp_params.base_spawn_rate = 0.0;
    state.shrimp_params.egg_duration_days = 99;
    state.animal.adult.count = 20;
    state.animal.set_population_condition_index(1.0);
    state.animal.berried_females_count = 4;
    state.animal.egg_cohorts = [(1, 9.0), (3, 2.0)]
        .map(|(count, progress_days)| EggCohort {
            count,
            progress_days,
            eggs: 25,
            ripened_c: None,
        })
        .into();
    let clutch = OrganicMass::shrimp(
        25.0 * state.shrimp_params.juvenile_mass_g,
        &state.shrimp_params,
    );
    state.animal.adult.reserve = OrganicMass::shrimp(
        8.0 * 25.0 * state.shrimp_params.juvenile_mass_g,
        &state.shrimp_params,
    );
    let clutches = |state: &TankState| state.animal.adult.reserve.n_mg / clutch.n_mg;

    // 14 of 20 take 3 of the 4 clutches and 14 of 20 parts of the other 4 along.
    let mut engine = Engine::from_parts(state.clone(), vec![]);
    engine
        .apply_action(PlayerAction::RemoveShrimp { count: 14 })
        .unwrap();
    engine.step_hours(1).unwrap();
    let left = engine.full_state();
    assert_eq!(left.animal.berried_females_count, 1);
    assert_eq!(left.animal.egg_cohort_count_total(), 1);
    assert_close(clutches(left), 1.0 + 4.0 * 0.3, 1e-9);

    // Nor when they die, a few on each day.
    let mut carriers_died = 0;
    state.process_params.shrimp_growth_fraction_of_assimilated = 0.0;
    for seed in 0..20 {
        let mut state = state.clone();
        state.rng = tank_core::SimRng::new(SimSeed(seed));
        state.process_params.shrimp_base_mortality_per_day = 0.4;
        while state.animal.adult.count > 0 {
            step_daily_shrimp(&mut state);
            let carried = state.animal.berried_females_count;
            assert_eq!(state.animal.egg_cohort_count_total(), carried);
            assert!(carried <= state.animal.adult.count);
            assert!(clutches(&state) >= f64::from(carried) - 1e-9, "seed {seed}");
            carriers_died += u32::from(carried < 4);
        }
        assert_eq!(state.animal.adult.reserve_g(), 0.0);
    }
    assert!(carriers_died > 0);
}

/// Nobody grows up on what others ate: those that come to a stage keep what they had beyond the body it begins with.
#[test]
fn those_that_grow_up_keep_their_surplus() {
    let mut state = shrimp_test_state(SimSeed(7_008));
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.algae.set_periphyton_total(0.0);
    state.detritus.fine_detritus = Default::default();
    state.animal.set_population_condition_index(1.0);
    let params = state.shrimp_params.clone();
    let brood = |count, days, stored_g| AgeGroup {
        count,
        days,
        stored_g,
        molts: 0.0,
    };
    let body_g = params.sub_adult_mass_g - params.juvenile_mass_g;
    let days = params.juvenile_to_subadult_days;
    state.animal.sub_adult.count = 10;
    state.animal.sub_adult.ages = vec![brood(10, 5.0, 0.02)];
    state.animal.sub_adult.reserve = OrganicMass::shrimp(0.2, &params);
    state.animal.juvenile.count = 5;
    state.animal.juvenile.ages = vec![brood(3, days, body_g + 0.01), brood(2, days, body_g)];
    state.animal.juvenile.reserve = OrganicMass::shrimp(5.0 * body_g + 0.03, &params);
    for _ in 0..3 {
        step_daily_shrimp(&mut state);
        let broods: Vec<_> = state.animal.sub_adult.ages.iter().collect();
        assert_eq!(broods.len(), 3);
        for (brood, (count, stored_g)) in broods.iter().zip([(10, 0.02), (3, 0.01), (2, 0.0)]) {
            assert_eq!(brood.count, count);
            assert_close(brood.stored_g, stored_g, 1e-9);
        }
    }
    let grown_g = params.mature_mass_g - params.sub_adult_mass_g + 0.01;
    let last = &mut state.animal.sub_adult;
    last.ages = vec![brood(15, params.subadult_to_adult_days, grown_g)];
    last.reserve = OrganicMass::shrimp(15.0 * grown_g, &params);
    for days in 0..3 {
        step_daily_shrimp(&mut state);
        let new = state.animal.adult.ages.last().unwrap();
        assert_eq!((new.count, new.days), (15, f64::from(days)));
        assert_close(new.stored_g, 0.01, 1e-9);
    }
}

/// How many are ready adds up by food and condition from night to night, and only those who shed lay.
#[test]
fn females_that_are_ready_lay_on_the_night_of_their_molt() {
    let mut state = shrimp_test_state(SimSeed(7_005));
    state.algae.set_periphyton_total(5.0);
    // They have had their fill for days, and enough crumbs of food lie there.
    state.animal.fed.given = 1.0;
    state.detritus.fine_detritus = OrganicMass::feed(2.0, &state.process_params);
    state.detritus.origins.food = state.detritus.fine_detritus;
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.shrimp_params.base_spawn_rate = 0.24;
    state.shrimp_params.egg_duration_days = 99;
    state.animal.set_population_condition_index(1.0);
    state.animal.molt_stress_index = 0.0;
    state.animal.reproductive_readiness_index = 1.0;
    state.stability_tracker.instability_index = 0.0;
    state.animal.adult.reserve = OrganicMass::shrimp(0.1, &state.shrimp_params);
    shed_next(&mut state, 0);

    let mut unfed = state.clone();
    unfed.algae.set_periphyton_total(0.0);
    unfed.detritus.fine_detritus = Default::default();
    step_daily_shrimp(&mut unfed);
    assert_eq!(unfed.animal.spawn_progress_accum, 0.0);
    // Shrimp bought for an empty tank are no readier for those that lived there.
    unfed.animal = tank_core::AnimalState::default();
    unfed.animal.spawn_progress_accum = 1.0;
    step_daily_shrimp(&mut unfed);
    assert_eq!(unfed.animal.spawn_progress_accum, 0.0);

    for ready in [1.2, 2.4] {
        step_daily_shrimp(&mut state);
        assert_eq!(state.animal.berried_females_count, 0);
        assert_close(state.animal.spawn_progress_accum, ready, 1e-9);
    }
    // Of two that shed one is a female. Of one nobody knows.
    let laid = |due, seed| {
        let mut state = state.clone();
        state.rng = tank_core::SimRng::new(SimSeed(seed));
        shed_next(&mut state, due);
        step_daily_shrimp(&mut state);
        assert_close(
            state.animal.spawn_progress_accum,
            3.6 - f64::from(state.animal.berried_females_count),
            1e-9,
        );
        state.animal.berried_females_count
    };
    assert_eq!(laid(2, 1), 1);
    let odd: u32 = (0..40).map(|seed| laid(1, seed)).sum();
    assert!((12..=28).contains(&odd), "{odd}");
    // All shed, and only those lay that are ready.
    assert_eq!(laid(10, 1), 4);
    // In a sudden crowd few of the five stay so.
    let mut crowd = state.clone();
    crowd.shrimp_params.density_repro_threshold_per_l = 1e-3;
    crowd.shrimp_params.density_repro_half_suppression_per_l = 2e-3;
    shed_next(&mut crowd, 10);
    step_daily_shrimp(&mut crowd);
    assert_eq!(crowd.animal.berried_females_count, 0);
    assert_close(crowd.animal.spawn_progress_accum, 0.25, 1e-9);

    // A save on the night before the molt goes on the same.
    shed_next(&mut state, 3);
    state.environment.hour_of_day = 23;
    let mut engine = Engine::from_parts(state, vec![]);
    let saved = tank_core::SaveFile::from_engine(&engine).unwrap();
    let mut loaded = tank_core::SaveFile::load_engine_json(&saved.to_json().unwrap()).unwrap();
    for engine in [&mut engine, &mut loaded] {
        engine.step_hours(1).unwrap();
        assert!(engine.full_state().animal.berried_females_count > 0);
    }
    assert_eq!(engine.full_state(), loaded.full_state());
}

/// Of ten, three carry eggs and do not shed. Two others do, in water without minerals, and each lives or dies.
#[test]
fn who_dies_of_her_molt_lays_nothing_and_carried_none() {
    let mut state = shrimp_test_state(SimSeed(7_010));
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.shrimp_params.failed_molt_mortality_scale = 9.0;
    (state.water.calcium_mg_total, state.water.magnesium_mg_total) = (0.0, 0.0);
    state.animal.fed.given = 1.0;
    state.animal.adult.reserve = OrganicMass::shrimp(0.2, &state.shrimp_params);
    state.animal.spawn_progress_accum = 2.0;
    state.animal.berried_females_count = 3;
    state.animal.egg_cohorts = vec![EggCohort {
        count: 3,
        progress_days: 1.0,
        eggs: 5,
        ripened_c: None,
    }];
    let mut seen = [0; 3];
    for seed in 0..60 {
        let mut state = state.clone();
        state.rng = tank_core::SimRng::new(SimSeed(seed));
        shed_next(&mut state, 2);
        step_daily_shrimp(&mut state);
        let animal = &state.animal;
        let dead = 10 - animal.adult.count;
        let new = animal.berried_females_count - 3;
        assert_eq!(animal.egg_cohorts[0].count, 3);
        assert!(new <= 2 - dead, "{new} of {dead} dead");
        seen[dead as usize] += new;
    }
    assert!(seen[0] > 0 && seen[1] > 0, "{seen:?}");
}

#[test]
fn hatch_produces_juveniles() {
    let mut state = shrimp_test_state(SimSeed(7100));
    state
        .process_params
        .shrimp_periphyton_grazing_g_per_shrimp_per_day = 0.0;
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.shrimp_params.base_spawn_rate = 0.0;
    state.shrimp_params.hatch_success_base = 1.0;
    state.animal.set_population_condition_index(1.0);
    state.animal.molt_stress_index = 0.0;
    state.animal.reproductive_readiness_index = 1.0;
    state.stability_tracker.instability_index = 0.0;
    state.animal.berried_females_count = 1;
    state.animal.egg_progress_days = 20.0;
    state.animal.egg_cohorts = vec![EggCohort {
        count: 1,
        progress_days: 20.0,
        eggs: 25,
        ripened_c: None,
    }];
    state.animal.adult.reserve = tank_core::OrganicMass::from_grams(
        f64::from(25) * JUVENILE_SHRIMP_BIOMASS_G * LIVE_BIOMASS_ORGANIC_FRACTION_G_PER_G,
        0.16,
    )
    .with_shrimp_reserve_phosphorus(&state.shrimp_params);

    // Keep all hatch factors at 1.0 so this test exercises a deterministic
    // success path instead of depending on a lucky RNG draw through the engine.
    step_daily_shrimp(&mut state);

    let final_view = state.concentrations();
    assert!(
        state.animal.juvenile.count == 25,
        "An ideal near-hatch clutch should deterministically produce 25 juveniles. \
         Adults: {}, Juveniles: {}, Reserve={:.3}, TAN={:.3} mg/L, NH3={:.4} mg/L, NO2={:.3} mg/L, DO={:.3} mg/L, GH={:.3} dGH, condition={:.3}, instability={:.3}, periphyton={:.3} g",
        state.animal.adult.count,
        state.animal.juvenile.count,
        state.animal.adult.reserve_g(),
        final_view.tan_mg_n_per_l(),
        compute_nh3_mg_n_per_l(
            final_view.tan_mg_n_per_l(),
            state.water.ph,
            state.water.temperature_c,
        ),
        final_view.nitrite_mg_n_per_l(),
        final_view.do_mg_per_l(),
        final_view.gh_d(),
        state.animal.population_condition_index(),
        state.stability_tracker.instability_index,
        state.algae.periphyton_biomass_g
    );
    assert_eq!(state.animal.berried_females_count, 0);
    assert_close(state.animal.adult.reserve_g(), 0.0, 1e-9);
}

#[test]
fn hatch_resolution_uses_deterministic_counts() {
    let mut state = shrimp_test_state(SimSeed(7_106));
    state
        .process_params
        .shrimp_periphyton_grazing_g_per_shrimp_per_day = 0.0;
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.shrimp_params.base_spawn_rate = 0.0;
    state.shrimp_params.hatch_success_base = 0.5;
    state.shrimp_params.base_clutch_size = 2;
    state.animal.adult.count = 6;
    state.animal.set_population_condition_index(1.0);
    state.animal.molt_stress_index = 0.0;
    state.animal.reproductive_readiness_index = 1.0;
    state.stability_tracker.instability_index = 0.0;
    state.animal.berried_females_count = 3;
    state.animal.egg_progress_days = 20.0;
    state.animal.egg_cohorts = vec![EggCohort {
        count: 3,
        progress_days: 20.0,
        eggs: 2,
        ripened_c: None,
    }];
    state.animal.adult.reserve = tank_core::OrganicMass::from_grams(
        f64::from(4) * JUVENILE_SHRIMP_BIOMASS_G * LIVE_BIOMASS_ORGANIC_FRACTION_G_PER_G,
        0.16,
    )
    .with_shrimp_reserve_phosphorus(&state.shrimp_params);

    step_daily_shrimp(&mut state);

    assert_eq!(state.animal.juvenile.count, 4);
    assert_eq!(state.animal.berried_females_count, 0);
    assert_eq!(state.animal.egg_cohorts.len(), 0);
    // What is left of a clutch counts for the next, also of a female that carries one at a time.
    step_daily_shrimp(&mut state);
    assert_close(state.animal.hatch_success_carry, -0.5, 1e-9);
}

#[test]
fn reserve_funds_hatching_before_dissolved_pools() {
    let mut state = shrimp_test_state(SimSeed(7_150));
    state
        .process_params
        .shrimp_periphyton_grazing_g_per_shrimp_per_day = 0.0;
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.shrimp_params.base_spawn_rate = 0.0;
    // Both clutches would hatch, and the reserve pays for one.
    state.shrimp_params.hatch_success_base = 0.7;
    state.animal.hatch_success_carry = 0.5;
    state.water.ammonia_total_mg_n_total = 0.0;
    state.water.dissolved_organic_nitrogen_mg_n_total = 0.0;
    state.water.dissolved_organic_carbon_mg_c_total = 0.0;
    state.water.dissolved_inorganic_carbon_mg_c_total = 0.0;
    state.animal.adult.count = 4;
    state.animal.juvenile.count = 0;
    state.animal.berried_females_count = 2;
    state.animal.egg_progress_days = 20.0;
    state.animal.egg_cohorts = vec![
        EggCohort {
            count: 1,
            progress_days: 20.0,
            eggs: 25,
            ripened_c: None,
        };
        2
    ];
    state.animal.adult.reserve = tank_core::OrganicMass::from_grams(
        f64::from(25) * JUVENILE_SHRIMP_BIOMASS_G * LIVE_BIOMASS_ORGANIC_FRACTION_G_PER_G,
        0.16,
    )
    .with_shrimp_reserve_phosphorus(&state.shrimp_params);

    step_daily_shrimp(&mut state);

    assert_eq!(state.animal.juvenile.count, 25);
    assert_eq!(state.animal.berried_females_count, 0);
    assert_close(state.animal.adult.reserve_g(), 0.0, 1e-9);
    assert_close(state.water.ammonia_total_mg_n_total, 0.0, 1e-9);
    assert_close(state.water.dissolved_organic_nitrogen_mg_n_total, 0.0, 1e-9);
    assert_close(state.water.dissolved_organic_carbon_mg_c_total, 0.0, 1e-9);
    assert_close(state.water.dissolved_inorganic_carbon_mg_c_total, 0.0, 1e-9);
    let says = |kind| {
        let mut events = state.event_log.iter().filter(|event| event.kind == kind);
        events
            .next()
            .unwrap()
            .cause_codes
            .contains(&EventCause::Starvation)
    };
    assert_eq!(
        [EventKind::ShrimpHatched, EventKind::EggFailure].map(says),
        [false, true]
    );
}

#[test]
fn dissolved_pools_do_not_fund_hatching_when_reserve_is_short() {
    let mut state = shrimp_test_state(SimSeed(7_152));
    state
        .process_params
        .shrimp_periphyton_grazing_g_per_shrimp_per_day = 0.0;
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.shrimp_params.base_spawn_rate = 0.0;
    state.shrimp_params.hatch_success_base = 1.0;
    state.animal.adult.count = 1;
    state.animal.juvenile.count = 0;
    state.animal.berried_females_count = 1;
    state.animal.egg_progress_days = 20.0;
    state.animal.egg_cohorts = vec![EggCohort {
        count: 1,
        progress_days: 20.0,
        eggs: 25,
        ripened_c: None,
    }];
    state.animal.adult.reserve = Default::default();
    state.water.ammonia_total_mg_n_total = 100.0;
    state.water.dissolved_organic_nitrogen_mg_n_total = 100.0;
    state.water.dissolved_organic_carbon_mg_c_total = 100.0;
    state.water.dissolved_inorganic_carbon_mg_c_total = 100.0;

    step_daily_shrimp(&mut state);

    assert_eq!(state.animal.juvenile.count, 0);
    assert_eq!(state.animal.berried_females_count, 0);
    assert_close(state.animal.adult.reserve_g(), 0.0, 1e-9);
    assert_close(state.water.ammonia_total_mg_n_total, 100.0, 1e-9);
    assert_close(
        state.water.dissolved_organic_nitrogen_mg_n_total,
        100.0,
        1e-9,
    );
    assert_close(state.water.dissolved_organic_carbon_mg_c_total, 100.0, 1e-9);
    assert_close(
        state.water.dissolved_inorganic_carbon_mg_c_total,
        100.0,
        1e-9,
    );
}

#[test]
fn reserve_funds_juvenile_maturation_before_dissolved_pools() {
    let mut state = shrimp_test_state(SimSeed(7_151));
    state
        .process_params
        .shrimp_periphyton_grazing_g_per_shrimp_per_day = 0.0;
    // Use the new stage-structured param for juvenile -> sub_adult transition.
    state.shrimp_params.juvenile_to_subadult_days = 1.0;
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.shrimp_params.base_spawn_rate = 0.0;
    state.water.ammonia_total_mg_n_total = 0.0;
    state.water.dissolved_organic_nitrogen_mg_n_total = 0.0;
    state.water.dissolved_organic_carbon_mg_c_total = 0.0;
    state.water.dissolved_inorganic_carbon_mg_c_total = 0.0;
    state.animal.adult.count = 0;
    state.animal.juvenile.count = 1;
    // Reserve lives on the juvenile cohort and must cover growth to sub_adult.
    state.animal.juvenile.reserve = tank_core::OrganicMass::from_grams(
        (SUB_ADULT_SHRIMP_BIOMASS_G - JUVENILE_SHRIMP_BIOMASS_G)
            * LIVE_BIOMASS_ORGANIC_FRACTION_G_PER_G,
        0.16,
    )
    .with_shrimp_reserve_phosphorus(&state.shrimp_params);
    state.animal.adult.reserve = Default::default();

    step_daily_shrimp(&mut state);

    // Juvenile -> sub_adult (not directly to adult) in the new two-stage model.
    assert_eq!(state.animal.sub_adult.count, 1);
    assert_eq!(state.animal.juvenile.count, 0);
    assert_close(state.animal.juvenile.reserve_g(), 0.0, 1e-9);
    assert_close(state.water.ammonia_total_mg_n_total, 0.0, 1e-9);
    assert_close(state.water.dissolved_organic_nitrogen_mg_n_total, 0.0, 1e-9);
    assert_close(state.water.dissolved_organic_carbon_mg_c_total, 0.0, 1e-9);
    assert_close(state.water.dissolved_inorganic_carbon_mg_c_total, 0.0, 1e-9);
}

#[test]
fn dissolved_pools_do_not_fund_juvenile_maturation_when_reserve_is_short() {
    let mut state = shrimp_test_state(SimSeed(7_153));
    state
        .process_params
        .shrimp_periphyton_grazing_g_per_shrimp_per_day = 0.0;
    // Use the new stage-structured param for juvenile -> sub_adult transition.
    state.shrimp_params.juvenile_to_subadult_days = 1.0;
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.shrimp_params.base_spawn_rate = 0.0;
    state.animal.adult.count = 0;
    state.animal.juvenile.count = 1;
    // Zero reserve on the juvenile cohort -- maturation should be blocked.
    state.animal.juvenile.reserve = Default::default();
    state.animal.adult.reserve = Default::default();
    state.water.ammonia_total_mg_n_total = 100.0;
    state.water.dissolved_organic_nitrogen_mg_n_total = 100.0;
    state.water.dissolved_organic_carbon_mg_c_total = 100.0;
    state.water.dissolved_inorganic_carbon_mg_c_total = 100.0;

    step_daily_shrimp(&mut state);

    // Juvenile should NOT have matured because reserve is empty.
    assert_eq!(state.animal.sub_adult.count, 0);
    assert_eq!(state.animal.juvenile.count, 1);
    assert_close(state.animal.juvenile.reserve_g(), 0.0, 1e-9);
    assert_close(state.water.ammonia_total_mg_n_total, 100.0, 1e-9);
    assert_close(
        state.water.dissolved_organic_nitrogen_mg_n_total,
        100.0,
        1e-9,
    );
    assert_close(state.water.dissolved_organic_carbon_mg_c_total, 100.0, 1e-9);
    assert_close(
        state.water.dissolved_inorganic_carbon_mg_c_total,
        100.0,
        1e-9,
    );
}

#[test]
fn hatch_into_empty_juvenile_resets_stale_stage_state() {
    let mut state = shrimp_test_state(SimSeed(7_154));
    state
        .process_params
        .shrimp_periphyton_grazing_g_per_shrimp_per_day = 0.0;
    state.process_params.shrimp_condition_smoothing = 0.0;
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.shrimp_params.base_spawn_rate = 0.0;
    state.shrimp_params.hatch_success_base = 1.0;
    state.shrimp_params.base_clutch_size = 1;
    state.shrimp_params.juvenile_to_subadult_days = 10.0;
    state.shrimp_params.subadult_to_adult_days = 10.0;
    state.animal.adult.count = 1;
    state.animal.adult.condition_index = 0.9;
    state.animal.juvenile.condition_index = 0.05;
    state.animal.juvenile.ages = vec![AgeGroup {
        count: 1,
        days: 10.0,
        stored_g: 0.0,
        molts: 0.0,
    }];
    state.animal.juvenile.reserve = tank_core::OrganicMass::from_grams(
        (SUB_ADULT_SHRIMP_BIOMASS_G - JUVENILE_SHRIMP_BIOMASS_G)
            * LIVE_BIOMASS_ORGANIC_FRACTION_G_PER_G,
        0.16,
    )
    .with_shrimp_reserve_phosphorus(&state.shrimp_params);
    state.animal.berried_females_count = 1;
    state.animal.egg_progress_days = 20.0;
    state.animal.egg_cohorts = vec![EggCohort {
        count: 1,
        progress_days: 20.0,
        eggs: 1,
        ripened_c: None,
    }];
    state.animal.adult.reserve = tank_core::OrganicMass::from_grams(
        JUVENILE_SHRIMP_BIOMASS_G * LIVE_BIOMASS_ORGANIC_FRACTION_G_PER_G,
        0.16,
    )
    .with_shrimp_reserve_phosphorus(&state.shrimp_params);

    step_daily_shrimp(&mut state);

    assert_eq!(state.animal.berried_females_count, 0);
    assert_eq!(state.animal.juvenile.count, 1);
    assert_eq!(state.animal.sub_adult.count, 0);
    assert_close(state.animal.juvenile.condition_index, 0.9, 1e-12);
    assert_close(state.animal.juvenile.ages[0].days, 1.0, 1e-12);
    assert_close(state.animal.juvenile.reserve_g(), 0.0, 1e-12);
}

#[test]
fn promotion_into_empty_subadult_resets_stale_stage_state() {
    let mut state = shrimp_test_state(SimSeed(7_155));
    state
        .process_params
        .shrimp_periphyton_grazing_g_per_shrimp_per_day = 0.0;
    state.process_params.shrimp_condition_smoothing = 0.0;
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.shrimp_params.base_spawn_rate = 0.0;
    state.shrimp_params.juvenile_to_subadult_days = 10.0;
    state.shrimp_params.subadult_to_adult_days = 10.0;
    state.animal.adult.count = 0;
    state.animal.juvenile.count = 1;
    state.animal.juvenile.condition_index = 0.9;
    state.animal.juvenile.ages = vec![AgeGroup {
        count: 1,
        days: 10.0,
        stored_g: 0.0,
        molts: 0.0,
    }];
    state.animal.juvenile.reserve = tank_core::OrganicMass::from_grams(
        (SUB_ADULT_SHRIMP_BIOMASS_G - JUVENILE_SHRIMP_BIOMASS_G)
            * LIVE_BIOMASS_ORGANIC_FRACTION_G_PER_G,
        0.16,
    )
    .with_shrimp_reserve_phosphorus(&state.shrimp_params);
    state.animal.sub_adult.condition_index = 0.05;
    state.animal.sub_adult.ages = vec![AgeGroup {
        count: 1,
        days: 1000.0,
        stored_g: 0.0,
        molts: 0.0,
    }];
    state.animal.sub_adult.reserve = tank_core::OrganicMass::from_grams(
        (ADULT_SHRIMP_BIOMASS_G - SUB_ADULT_SHRIMP_BIOMASS_G)
            * LIVE_BIOMASS_ORGANIC_FRACTION_G_PER_G,
        0.16,
    )
    .with_shrimp_reserve_phosphorus(&state.shrimp_params);
    state.animal.last_molt_success = true;

    step_daily_shrimp(&mut state);

    assert_eq!(state.animal.juvenile.count, 0);
    assert_eq!(state.animal.sub_adult.count, 1);
    assert_eq!(state.animal.adult.count, 0);
    assert_close(state.animal.sub_adult.condition_index, 0.9, 1e-12);
    assert_close(state.animal.sub_adult.ages[0].days, 1.0, 1e-12);
    assert_close(state.animal.sub_adult.reserve_g(), 0.0, 1e-12);
}

#[test]
fn stage_model_conserves_population_counts_across_births_and_deaths() {
    let mut state = shrimp_test_state(SimSeed(7_156));
    state
        .process_params
        .shrimp_periphyton_grazing_g_per_shrimp_per_day = 0.0;
    state.process_params.shrimp_condition_smoothing = 0.0;
    state.process_params.shrimp_base_mortality_per_day = 0.25;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.shrimp_params.base_spawn_rate = 0.0;
    state.shrimp_params.hatch_success_base = 1.0;
    state.shrimp_params.base_clutch_size = 4;
    state.shrimp_params.juvenile_to_subadult_days = 10_000.0;
    state.shrimp_params.subadult_to_adult_days = 10_000.0;
    state.animal.adult.count = 1;
    state.animal.juvenile.count = 0;
    state.animal.set_population_condition_index(1.0);
    state.animal.berried_females_count = 1;
    state.animal.egg_progress_days = 20.0;
    state.animal.egg_cohorts = vec![EggCohort {
        count: 1,
        progress_days: 20.0,
        eggs: 4,
        ripened_c: None,
    }];
    state.animal.adult.reserve = tank_core::OrganicMass::from_grams(
        4.0 * JUVENILE_SHRIMP_BIOMASS_G * LIVE_BIOMASS_ORGANIC_FRACTION_G_PER_G,
        0.16,
    )
    .with_shrimp_reserve_phosphorus(&state.shrimp_params);

    let initial_total = state.animal.total_count();
    let mut total_births = 0u32;
    let mut total_deaths = 0u32;

    for _ in 0..30 {
        let prev_adult = state.animal.adult.count;
        let prev_juvenile = state.animal.juvenile.count;
        let births_today = state
            .animal
            .egg_cohorts
            .iter()
            .filter(|cohort| {
                cohort.progress_days + 1.0 >= f64::from(state.shrimp_params.egg_duration_days)
            })
            .map(|cohort| cohort.count * state.shrimp_params.base_clutch_size)
            .sum::<u32>();

        step_daily_shrimp(&mut state);

        assert_eq!(state.animal.sub_adult.count, 0);

        let adult_deaths = prev_adult.saturating_sub(state.animal.adult.count);
        let juvenile_deaths = prev_juvenile
            .saturating_add(births_today)
            .saturating_sub(state.animal.juvenile.count);
        total_births += births_today;
        total_deaths += adult_deaths + juvenile_deaths;
    }

    assert!(total_births > 0);
    assert!(total_deaths > 0);
    assert_eq!(
        i64::from(state.animal.total_count()) - i64::from(initial_total),
        i64::from(total_births) - i64::from(total_deaths),
    );
}

#[test]
fn egg_failure_under_stress() -> Result<(), SimError> {
    let mut state = shrimp_test_state(SimSeed(7200));
    // Force berried state with cohort tracking
    state.animal.berried_females_count = 3;
    state.animal.egg_progress_days = 20.0; // About to hatch
    state.animal.egg_cohorts = vec![EggCohort {
        count: 3,
        progress_days: 20.0,
        eggs: 25,
        ripened_c: None,
    }];

    // Create stressful conditions: low DO, high temp
    let vol = state.water_volume_l();
    state.water.dissolved_oxygen_mg_total = 2.0 * vol; // Low DO
    state.water.temperature_c = 32.0;
    state.environment.ambient_temp_c = 32.0;
    state.water.calcium_mg_total = 5.0 * vol; // Low minerals
    state.water.magnesium_mg_total = 1.0 * vol;

    let mut engine = Engine::from_parts(state, vec![]);
    // Run one day to trigger clutch resolution
    engine.step_hours(24)?;

    let events = &engine.full_state().event_log;
    let egg_failures = events
        .iter()
        .filter(|e| e.kind == EventKind::EggFailure)
        .collect::<Vec<_>>();

    // Under these stressful conditions, egg failures should occur
    assert!(
        !egg_failures.is_empty(),
        "Should have EggFailure events under stress"
    );

    // EggFailure must have cause codes tied to oxygen, temperature, minerals, or instability
    for e in &egg_failures {
        assert!(
            !e.cause_codes.is_empty(),
            "EggFailure must have non-empty cause_codes"
        );
    }

    // Failure invariant: berried_females_count resolved (back to 0)
    let state = engine.full_state();
    assert_eq!(state.animal.berried_females_count, 0);
    assert_eq!(state.animal.egg_progress_days, 0.0);

    Ok(())
}

#[test]
fn mortality_under_combined_stress() -> Result<(), SimError> {
    let mut state = shrimp_test_state(SimSeed(7300));
    state.animal.adult.count = 20;
    state.animal.juvenile.count = 10;

    // Create combined low-DO + high-NH3 stress
    let vol = state.water_volume_l();
    state.water.dissolved_oxygen_mg_total = 1.5 * vol; // Very low DO
    state.water.ammonia_total_mg_n_total = 2.0 * vol; // Very high ammonia
    state.water.alkalinity_meq_total = 8.0 * vol; // High pH -> more NH3
    state.process_params.reaeration_kla_base = 0.05; // Slow recovery

    let mut engine = Engine::from_parts(state, vec![]);

    // Run 14 days under stress
    for _ in 0..14 {
        engine.step_hours(24)?;
    }

    let snap = engine.snapshot();
    let total_survivors = snap.total_shrimp_count;
    assert!(
        total_survivors < 30,
        "Population should decline under combined stress. Survivors: {}",
        total_survivors
    );

    Ok(())
}

#[test]
fn microfauna_suppression_under_heavy_grazing() -> Result<(), SimError> {
    // Tank with many shrimp should suppress microfauna
    let mut state = shrimp_test_state(SimSeed(7400));
    state.animal.adult.count = 50; // Heavy stocking
    state.microfauna.population_index = 0.8; // Start with healthy microfauna

    let initial_pop = state.microfauna.population_index;

    let mut engine = Engine::from_parts(state, vec![]);
    for _ in 0..30 {
        engine.apply_action(PlayerAction::Feed { grams: 0.3 })?;
        engine.step_hours(24)?;
    }

    let snap = engine.snapshot();
    assert!(
        snap.microfauna_population_index < initial_pop,
        "Heavy shrimp grazing should suppress microfauna. Start: {}, End: {}",
        initial_pop,
        snap.microfauna_population_index
    );

    Ok(())
}

#[test]
fn shrimp_removal_validation() -> Result<(), SimError> {
    let mut state = shrimp_test_state(SimSeed(7500));
    state.animal.adult.count = 5;
    state.animal.berried_females_count = 2;
    state.animal.egg_cohorts = vec![EggCohort {
        count: 2,
        progress_days: 5.0,
        eggs: 25,
        ripened_c: None,
    }];

    let mut engine = Engine::from_parts(state, vec![]);

    // Try to remove more than available
    let result = engine.apply_action(PlayerAction::RemoveShrimp { count: 10 });
    assert!(
        matches!(result, Err(SimError::ShrimpRemovalExceedsAvailable { .. })),
        "Should fail when removing more shrimp than available"
    );

    // Verify state is unchanged after failed removal
    assert_eq!(engine.full_state().animal.adult.count, 5);
    assert_eq!(engine.full_state().animal.berried_females_count, 2);

    // Remove valid amount
    engine.apply_action(PlayerAction::RemoveShrimp { count: 3 })?;
    engine.step_hours(1)?;

    let state = engine.full_state();
    assert_eq!(state.animal.adult.count, 2);
    // berried_females_count must be <= adults_count
    assert!(
        state.animal.berried_females_count <= state.animal.adult.count,
        "berried_females ({}) must be <= adults ({})",
        state.animal.berried_females_count,
        state.animal.adult.count
    );

    Ok(())
}

#[test]
fn shrimp_removal_exports_removed_adult_reserve() -> Result<(), SimError> {
    let mut state = shrimp_test_state(SimSeed(7_550));
    state.animal.adult.count = 4;
    state.animal.juvenile.count = 6;
    state.animal.adult.reserve = tank_core::OrganicMass::from_grams(10.0, 0.16)
        .with_shrimp_reserve_phosphorus(&state.shrimp_params);

    let mut engine = Engine::from_parts(state, vec![]);
    engine.apply_action(PlayerAction::RemoveShrimp { count: 4 })?;
    engine.step_hours(1)?;

    let state = engine.full_state();
    assert_eq!(state.animal.adult.count, 0);
    assert_eq!(state.animal.juvenile.count, 6);
    assert_close(state.animal.total_reserve_g(), 0.0, 1e-9);

    Ok(())
}

#[test]
fn shrimp_removal_accounts_for_queued_actions() -> Result<(), SimError> {
    let mut state = shrimp_test_state(SimSeed(7600));
    state.animal.adult.count = 5;

    let mut engine = Engine::from_parts(state, vec![]);

    // Queue removal of 3
    engine.apply_action(PlayerAction::RemoveShrimp { count: 3 })?;

    // Try to remove 3 more (only 2 should be available)
    let result = engine.apply_action(PlayerAction::RemoveShrimp { count: 3 });
    assert!(
        matches!(result, Err(SimError::ShrimpRemovalExceedsAvailable { .. })),
        "Should fail because only 2 adults remain after pending removal"
    );

    // But removing 2 should succeed
    engine.apply_action(PlayerAction::RemoveShrimp { count: 2 })?;

    Ok(())
}

#[test]
fn population_fields_never_negative() -> Result<(), SimError> {
    let mut state = shrimp_test_state(SimSeed(7700));
    state.animal.adult.count = 3;
    state.animal.juvenile.count = 2;

    // Very hostile environment
    let vol = state.water_volume_l();
    state.water.dissolved_oxygen_mg_total = 0.5 * vol;
    state.water.ammonia_total_mg_n_total = 5.0 * vol;

    let mut engine = Engine::from_parts(state, vec![]);

    // Run many days under extreme stress
    for _ in 0..60 {
        engine.step_hours(24)?;
    }

    let state = engine.full_state();
    // All population counts must be non-negative (u32 can't be negative, but check invariants)
    assert!(state.animal.population_condition_index() >= 0.0);
    assert!(state.animal.population_condition_index() <= 1.0);
    assert!(state.animal.molt_stress_index >= 0.0);
    assert!(state.animal.molt_stress_index <= 1.0);
    assert!(state.animal.reproductive_readiness_index >= 0.0);
    assert!(state.animal.reproductive_readiness_index <= 1.0);
    assert!(state.animal.berried_females_count <= state.animal.adult.count);

    Ok(())
}

#[test]
fn severe_soft_water_forces_failed_molt_even_for_healthy_shrimp() {
    let mut state = shrimp_test_state(SimSeed(7_155));
    state
        .process_params
        .shrimp_periphyton_grazing_g_per_shrimp_per_day = 0.0;
    state.process_params.shrimp_condition_smoothing = 0.0;
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.shrimp_params.base_spawn_rate = 0.0;
    state.animal.set_population_condition_index(1.0);
    let due = AgeGroup {
        count: 1,
        molts: 4.999,
        ..AgeGroup::default()
    };
    state.animal.adult.ages = vec![due; state.animal.adult.count as usize];
    state.water.calcium_mg_total = 0.0;
    state.water.magnesium_mg_total = 0.0;
    state.stability_tracker.prev_gh_d = state.gh_d();

    step_daily_shrimp(&mut state);

    assert!(
        !state.animal.last_molt_success,
        "very soft water should still fail the molt gate even at high condition"
    );
    assert!(state.animal.failed_molt_accum > 0.0);
}

#[test]
fn prior_molt_failure_does_not_block_subadult_maturation() {
    let mut state = shrimp_test_state(SimSeed(7_156));
    state
        .process_params
        .shrimp_periphyton_grazing_g_per_shrimp_per_day = 0.0;
    state.process_params.shrimp_condition_smoothing = 0.0;
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.shrimp_params.base_spawn_rate = 0.0;
    state.animal.adult.count = 0;
    state.animal.sub_adult.count = 1;
    state.animal.sub_adult.condition_index = 0.9;
    state.animal.sub_adult.ages = vec![AgeGroup {
        count: 1,
        days: 1000.0,
        stored_g: 0.0,
        molts: 0.0,
    }];
    state.animal.sub_adult.reserve = tank_core::OrganicMass::from_grams(
        (ADULT_SHRIMP_BIOMASS_G - SUB_ADULT_SHRIMP_BIOMASS_G)
            * LIVE_BIOMASS_ORGANIC_FRACTION_G_PER_G,
        0.16,
    )
    .with_shrimp_reserve_phosphorus(&state.shrimp_params);
    state.animal.last_molt_success = false;

    step_daily_shrimp(&mut state);

    assert_eq!(state.animal.sub_adult.count, 0);
    assert_eq!(state.animal.adult.count, 1);
}

#[test]
fn a_hatch_needs_room_for_the_whole_clutch() {
    let mut state = shrimp_test_state(SimSeed(42));
    state
        .process_params
        .shrimp_periphyton_grazing_g_per_shrimp_per_day = 0.0;
    state.shrimp_params.failed_molt_mortality_scale = 0.0;
    state.shrimp_params.hatchling_loss_cm2_per_day = 0.0;
    state.shrimp_params.base_clutch_size = 2;
    state.shrimp_params.hatch_success_base = 1.0;
    state.shrimp_params.egg_drop_max_probability = 0.0;
    state.shrimp_params.base_spawn_rate = 0.0;
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    state.animal.adult.reserve = tank_core::OrganicMass::feed(1.0, &state.process_params);
    state.animal.berried_females_count = 1;
    state.animal.egg_cohorts = vec![EggCohort {
        count: 1,
        progress_days: f64::from(state.shrimp_params.egg_duration_days),
        eggs: 2,
        ripened_c: None,
    }];
    for (room, hatched) in [(1, 0), (2, 2)] {
        let mut tank = state.clone();
        tank.animal.adult.count = tank_core::MAX_SHRIMP - room;
        step_daily_shrimp(&mut tank);
        assert_eq!(tank.animal.juvenile.count, hatched);
        assert!(tank.animal.total_count() <= tank_core::MAX_SHRIMP);
        assert!(tank.animal.egg_cohorts.is_empty());
        if room == 1 {
            let failure = tank
                .event_log
                .iter()
                .find(|event| event.kind == EventKind::EggFailure)
                .unwrap();
            assert!(failure.cause_codes.contains(&EventCause::HighDensity));
            assert!(!failure.cause_codes.contains(&EventCause::Starvation));
        }
    }
}

#[test]
fn molt_warning_includes_cold_exposure_after_the_tank_warms() {
    let mut state = shrimp_test_state(SimSeed(42));
    state.animal.molt_stress_index = 1.0;
    state.shrimp_params.molt_stress_decay_smoothing = 0.0;

    for (cold, expect_cold_warning) in [(0.0, false), (0.4, true)] {
        let mut tank = state.clone();
        tank.animal.hourly_cold_stress_accum = cold;
        step_daily_shrimp(&mut tank);
        let warning = tank
            .event_log
            .iter()
            .find(|event| event.kind == EventKind::MoltStressWarning)
            .unwrap();
        assert_eq!(
            warning.cause_codes.contains(&EventCause::LowTemperature),
            expect_cold_warning
        );
    }
}
