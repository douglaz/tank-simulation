//! Hatchlings are lost in a crowd of grown shrimp.

use tank_core::{
    find_habitat, AgeGroup, AnimalState, Engine, HabitatKind, OrganicMass, PlantGuild,
    PlantGuildState, SaveFile, SimError, SimSeed, SimulationEngine, TankState,
};

/// A tank without plants in which nobody dies or is born but by what a test adds, with so many grown shrimp of a species
/// and young that have grown by `gained_g`. Litter feeds them all.
fn tank(species: &str, grown: u32, young: u32, gained_g: f64) -> TankState {
    let mut state = TankState::new(SimSeed(50));
    state.process_params.shrimp_base_mortality_per_day = 0.0;
    state.process_params.shrimp_stress_mortality_scale = 0.0;
    let params = tank_data::load_shrimp(species).unwrap();
    state.shrimp_params = params.runtime_params(36.0);
    state.shrimp_params.base_spawn_rate = 0.0;
    state.shrimp_params.failed_molt_mortality_scale = 0.0;
    state.plant_guilds.clear();
    state.detritus.fine_detritus = OrganicMass::algae(20.0);
    state.animal = AnimalState::with_adults(grown, &state.shrimp_params);
    let juvenile = &mut state.animal.juvenile;
    juvenile.count = young;
    juvenile.ages = vec![AgeGroup {
        count: young,
        stored_g: gained_g,
        ..AgeGroup::default()
    }];
    juvenile.reserve = OrganicMass::shrimp(f64::from(young) * gained_g, &state.shrimp_params);
    state.refresh_habitat_registry();
    state.reseed_shrimp_acclimation();
    state.reseed_stability_tracker();
    state
}

/// How many young are gone after a night in which all balances close.
fn lost(state: &TankState) -> Result<f64, SimError> {
    let mut engine = Engine::from_parts(state.clone(), vec![]);
    engine.enable_budget_tracking();
    engine.step_hours(24)?;
    let now = &engine.full_state().animal;
    assert_eq!(now.adult.count, state.animal.adult.count);
    Ok(f64::from(state.animal.juvenile.count - now.juvenile.count))
}

/// How many should be, if each grown one clears so many cm² of what has no leaves.
fn cleared(state: &TankState, cm2: f64) -> f64 {
    let (tank, animal) = (&state.geometry, &state.animal);
    let around_cm = 2.0 * (tank.length_cm + tank.width_cm);
    let open = tank.footprint_area_cm2() + around_cm * state.water_depth_above_substrate_cm();
    let leaves = find_habitat(&state.habitat_registry, HabitatKind::PlantSurfaces).unwrap();
    let all = open + leaves.colonizable_area_cm2;
    let grown = animal.wet_biomass_g(&state.shrimp_params) / state.shrimp_params.adult_mass_g;
    f64::from(animal.juvenile.count) * cm2 * grown / all * open / all
}

fn assert_by_chance(lost: f64, expected: f64) {
    assert!(
        (lost - expected).abs() < 4.0 * expected.sqrt(),
        "{lost} lost, not {expected}"
    );
}

#[test]
fn more_grown_shrimp_lose_more_hatchlings() -> Result<(), SimError> {
    for grown in [60, 120] {
        let state = tank("neocaridina_davidi", grown, 1000, 0.0);
        assert_by_chance(lost(&state)?, cleared(&state, 8.0));
    }
    assert_eq!(lost(&tank("neocaridina_davidi", 0, 100, 0.0))?, 0.0);
    Ok(())
}

#[test]
fn smaller_species_clear_less_by_the_square_of_their_length() -> Result<(), SimError> {
    let state = tank("caridina_dennerli", 200, 1000, 0.0);
    let [cardinal, cherry] = ["caridina_dennerli", "neocaridina_davidi"]
        .map(|species| tank_data::shrimp_length_cm(species).unwrap());
    let cm2 = 8.0 * (cardinal / cherry).powi(2);
    assert_by_chance(lost(&state)?, cleared(&state, cm2));
    Ok(())
}

#[test]
fn moss_shelters_hatchlings() -> Result<(), SimError> {
    let mut state = tank("neocaridina_davidi", 120, 1000, 0.0);
    let bare = lost(&state)?;
    state.plant_guilds.push(PlantGuildState {
        guild: PlantGuild::Moss,
        biomass_g: 20.0,
        water_column_uptake_bias: None,
        substrate_uptake_bias: None,
        ..Default::default()
    });
    state.refresh_habitat_registry();
    let sheltered = lost(&state)?;
    assert!(sheltered < 0.7 * bare, "{sheltered} of {bare}");
    assert_by_chance(sheltered, cleared(&state, 8.0));
    Ok(())
}

#[test]
fn only_those_under_5_mm_are_lost_and_no_larvae_in_salt_water() -> Result<(), SimError> {
    // 5 mm are 1.085 mg, and a hatchling has 0.2.
    for species in ["neocaridina_davidi", "caridina_dennerli"] {
        assert!(lost(&tank(species, 120, 1000, 0.000_7))? > 0.0);
        assert_eq!(lost(&tank(species, 120, 1000, 0.000_9))?, 0.0);
    }
    let mut state = tank("caridina_multidentata", 60, 0, 0.0);
    state.animal.saltwater_larvae = [1000, 0];
    let mut engine = Engine::from_parts(state, vec![]);
    engine.step_hours(24)?;
    assert_eq!(engine.full_state().animal.saltwater_larvae, [0, 1000]);
    Ok(())
}

#[test]
fn a_crowd_goes_on_from_its_save_as_it_would_have() -> Result<(), SimError> {
    let state = tank("neocaridina_davidi", 120, 1000, 0.0);
    let mut straight = Engine::from_parts(state, vec![]);
    straight.step_hours(36)?;
    let mut loaded = SaveFile::load_engine_json(&SaveFile::from_engine(&straight)?.to_json()?)?;
    for engine in [&mut straight, &mut loaded] {
        engine.step_hours(36)?;
    }
    assert!(straight.full_state().animal.juvenile.count < 600);
    assert_eq!(straight.full_state(), loaded.full_state());
    Ok(())
}
