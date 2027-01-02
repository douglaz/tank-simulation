use tank_core::{
    AnimalState, CrumbOrigins, Engine, OrganicMass, SaveFile, SimError, SimSeed, SimulationEngine,
    TankState, SCHEMA_VERSION,
};

/// A tank in which nobody eats crumbs and no algae drift, with so many g of them on its floor.
fn crumbs_alone(grams: f64, origins: impl Fn(OrganicMass) -> CrumbOrigins) -> TankState {
    let mut state = TankState::new(SimSeed(50));
    let crumbs = OrganicMass::algae(grams * 1000.0 / 253.75);
    state.detritus.fine_detritus = crumbs;
    state.detritus.origins = origins(crumbs);
    state.animal = AnimalState::default();
    state.microfauna.population_index = 0.0;
    state.process_params.microfauna_population_smoothing = 0.0;
    state.plant_guilds.clear();
    state.algae.set_periphyton_total(0.0);
    state.algae.suspended_biomass_g = 0.0;
    state
}

#[test]
fn litter_lasts_for_weeks_and_bodies_and_food_do_not() -> Result<(), SimError> {
    // What is left after a day, by 5% and 53.5% a day and 8% an hour, in the steps of a quarter of an hour.
    let litter = |_| CrumbOrigins::default();
    let bodies = |bodies| CrumbOrigins {
        bodies,
        ..Default::default()
    };
    let food = |food| CrumbOrigins {
        food,
        ..Default::default()
    };
    let cases = [
        (crumbs_alone(1.0, litter), 0.95),
        (crumbs_alone(1.0, bodies), 0.58),
        (crumbs_alone(1.0, food), 0.14),
    ];
    for (state, left) in cases {
        let mut engine = Engine::from_parts(state, vec![]);
        engine.step_hours(24)?;
        let now = engine.full_state().detritus.fine_detritus_g_total();
        assert!((now - left).abs() < 0.015, "{now} left, not {left}");
    }
    Ok(())
}

#[test]
fn litter_on_the_floor_neither_dims_the_light_nor_fills_the_filter() -> Result<(), SimError> {
    let [clean, covered] = [0.0, 10.0].map(|grams| crumbs_alone(grams, |_| Default::default()));
    // Share of the light that comes through 22 cm of water, over ten times what lies in a planted tank.
    let [bright, dim] =
        [&clean, &covered].map(|state| (-22.0 * state.extinction_coefficient()).exp());
    assert!(dim < bright && dim > 0.97 * bright, "{dim} of {bright}");

    let clogged = |state: TankState| -> Result<f64, SimError> {
        let mut engine = Engine::from_parts(state, vec![]);
        engine.step_hours(24)?;
        Ok(engine.full_state().hardware.filter.cleanliness_index)
    };
    let (clean, covered) = (clogged(clean)?, clogged(covered)?);
    assert!((clean - covered).abs() < 0.002, "{clean} {covered}");
    Ok(())
}

/// 20 grown shrimp with nothing but 50 g of litter, where nothing rots, dies or is born.
fn on_litter() -> TankState {
    let mut state = crumbs_alone(50.0, |_| CrumbOrigins::default());
    state.animal = AnimalState::with_adults(20, &state.shrimp_params);
    state.shrimp_params.base_spawn_rate = 0.0;
    let params = &mut state.process_params;
    params.shrimp_base_mortality_per_day = 0.0;
    params.shrimp_stress_mortality_scale = 0.0;
    params.fine_detritus_dissolution_rate_per_hour = 0.0;
    params.litter_dissolution_rate_per_hour = 0.0;
    state.reseed_shrimp_acclimation();
    state.reseed_stability_tracker();
    state
}

/// What they ate in their first night, in mg for each, if the crumbs are of these origins and worth so much.
fn eaten_a_night(
    worth: f64,
    origins: impl Fn(OrganicMass) -> CrumbOrigins,
) -> Result<(f64, TankState), SimError> {
    let mut state = on_litter();
    state.detritus.origins = origins(state.detritus.fine_detritus);
    let assimilated = state.process_params.shrimp_assimilation_efficiency * worth;
    let before_g = state.detritus.fine_detritus_g_total();
    let mut engine = Engine::from_parts(state, vec![]);
    engine.step_hours(24)?;
    // What the crumbs lost is what the shrimp assimilated.
    let after = engine.full_state().clone();
    let lost_g = before_g - after.detritus.fine_detritus_g_total();
    Ok((1000.0 * lost_g / assimilated / 20.0, after))
}

#[test]
fn shrimp_make_up_for_poor_food_with_more_as_far_as_their_gut_lets_them() -> Result<(), SimError> {
    let (food, _) = eaten_a_night(1.0, |food| CrumbOrigins {
        food,
        ..Default::default()
    })?;
    let (litter, after) = eaten_a_night(0.5, |_| CrumbOrigins::default())?;
    assert!((litter / food - 2.0).abs() < 0.02, "{litter} {food}");
    // What they leave of litter is not litter any more, and worth half as much. Some of it was shells.
    let origins = after.detritus.origins;
    assert!(origins.feces.dry_mass_g() > 0.0);
    assert!((0.249..0.27).contains(&origins.feces_worth));

    let (worst, _) = eaten_a_night(0.01, |feces| CrumbOrigins {
        feces,
        feces_worth: 0.01,
        ..Default::default()
    })?;
    assert!(worst > litter && worst < 6.1, "{worst} {litter}");
    Ok(())
}

/// What young shrimp keep of a night's meal of litter that has `share` of the N and P of their body for its carbon, as the
/// N and P a mg of carbon kept, and as shares of the N and P assimilated.
fn kept(share: f64) -> Result<([f64; 2], [f64; 2], OrganicMass), SimError> {
    let mut state = on_litter();
    state.animal = AnimalState::default();
    state.animal.juvenile.count = 20;
    // Microbes that die would add to the crumbs.
    state.microbe.set_decomposer_total(0.0);
    state.microbe.ammonia_oxidizer_biomass_g = 0.0;
    state.microbe.nitrite_oxidizer_biomass_g = 0.0;
    state.microbe.comammox_biomass_g = 0.0;
    state.reseed_shrimp_acclimation();
    let body = OrganicMass::shrimp(1.0, &state.shrimp_params);
    state.detritus.fine_detritus = OrganicMass {
        n_mg: 300.0 * share * body.n_mg,
        c_mg: 300.0 * body.c_mg,
        p_mg: 300.0 * share * body.p_mg,
    };
    state.shrimp_params.base_molt_interval_days = 1e6;
    let before = state.clone();
    let mut engine = Engine::from_parts(state, vec![]);
    // They eat at the first midnight, and build their body at the second of what they kept.
    engine.step_hours(47)?;
    let after = engine.full_state();
    let gained = after.animal.total_reserve() - before.animal.total_reserve();
    let eaten = before.detritus.fine_detritus - after.detritus.fine_detritus;
    let assimilated = eaten - after.animal.digesting;
    assert!(gained.c_mg > 0.1, "{gained:?}");
    Ok((
        [gained.n_mg / gained.c_mg, gained.p_mg / gained.c_mg],
        [
            gained.n_mg / assimilated.n_mg,
            gained.p_mg / assimilated.p_mg,
        ],
        body,
    ))
}

#[test]
fn shrimp_keep_the_nitrogen_and_phosphorus_that_their_food_is_short_of() -> Result<(), SimError> {
    let (ratio, _, body) = kept(0.9)?;
    for (ratio, body_mg) in ratio.into_iter().zip([body.n_mg, body.p_mg]) {
        assert!((ratio * body.c_mg / body_mg - 1.0).abs() < 1e-6, "{ratio}");
    }
    // Of food that has half of what they need they cannot keep all.
    let (_, shares, _) = kept(0.5)?;
    for share in shares {
        assert!((share - 0.76).abs() < 1e-6, "{share}");
    }
    Ok(())
}

// Saved by the page of schema 34 from medium_planted, seed 54, after 60 days of a 0.05 g feed a day and a quarter of the
// water each week, at nine in the morning with the next feed waiting.
#[test]
fn a_tank_saved_before_litter_was_told_apart_goes_on() -> Result<(), SimError> {
    let old = include_str!("fixtures/schema34.json");
    let stored: serde_json::Value = serde_json::from_str(old).unwrap();
    assert_eq!(stored["schema_version"], 34);
    let save = SaveFile::from_json(old)?;
    assert_eq!(save.schema_version, SCHEMA_VERSION);
    assert_eq!(save.queued_actions.len(), 1);
    let state = &save.state;
    assert_eq!(state.detritus.origins, CrumbOrigins::default());
    let crumbs: OrganicMass =
        serde_json::from_value(stored["state"]["detritus"]["fine_detritus"].clone()).unwrap();
    assert_eq!(state.detritus.fine_detritus, crumbs);
    assert_eq!(state.shrimp_params.hatchling_loss_cm2_per_day, 8.0);
    let shrimp = state.animal.total_count();
    let before = state.concentrations();

    let mut engine = SaveFile::load_engine_json(old)?;
    engine.step_hours(1)?;
    let after = engine.full_state();
    assert_eq!(after.animal.total_count(), shrimp);
    let now = after.concentrations();
    let (old_tan, tan) = (before.tan_mg_n_per_l(), now.tan_mg_n_per_l());
    assert!((tan - old_tan).abs() < 0.02, "TAN {old_tan} to {tan}");
    engine.step_hours(24 * 14)?;
    let again = SaveFile::from_engine(&engine)?.to_json()?;
    assert_eq!(
        SaveFile::load_engine_json(&again)?.full_state(),
        engine.full_state()
    );
    Ok(())
}
