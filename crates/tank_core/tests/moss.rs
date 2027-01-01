//! Moss: the guild on stones and wood that feeds from the water alone.
use tank_core::{PlayerAction::*, *};

fn with_moss(tank: &str, grams: f64) -> TankState {
    let mut state = tank_scenarios::seeded_state(SimSeed(48), tank).unwrap();
    state
        .plant_guilds
        .retain(|plant| plant.guild != PlantGuild::Moss);
    state.plant_guilds.push(PlantGuildState {
        guild: PlantGuild::Moss,
        biomass_g: grams,
        water_column_uptake_bias: None,
        substrate_uptake_bias: None,
        ..Default::default()
    });
    state.refresh_habitat_registry();
    state
}

fn moss_g(state: &TankState) -> f64 {
    let moss = |plant: &&PlantGuildState| plant.guild == PlantGuild::Moss;
    state.plant_guilds.iter().find(moss).unwrap().biomass_g
}

/// Grams of moss after `days`, in a tank that `set` changed.
fn after(days: u32, grams: f64, set: impl Fn(&mut TankState)) -> f64 {
    let mut state = with_moss("medium_planted", grams);
    set(&mut state);
    let mut engine = Engine::from_parts(state, vec![]);
    engine.step_hours(24 * days).unwrap();
    moss_g(engine.full_state())
}

#[test]
fn every_budget_closes_while_moss_grows_and_is_cut() -> Result<(), SimError> {
    let mut engine = Engine::from_parts(with_moss("medium_planted", 2.0), vec![]);
    engine.enable_budget_tracking();
    engine.step_hours(96)?;
    let grown = moss_g(engine.full_state());
    assert!(grown > 2.0, "{grown}");
    engine.apply_action(TrimPlantsAndLeaveCuttings { fraction: 0.5 })?;
    engine.step_hours(24)?;
    assert!(moss_g(engine.full_state()) < 0.55 * grown);
    engine.apply_action(TrimPlantsAndRemove { fraction: 1.0 })?;
    engine.step_hours(48)?;
    assert_eq!(moss_g(engine.full_state()), 0.0);
    Ok(())
}

#[test]
fn moss_shrinks_in_heat_shade_and_on_stones_that_it_covers() {
    let grows = after(20, 1.0, |_| {});
    assert!(grows > 1.03, "{grows}");
    let rooted = |state: &mut TankState| state.plant_guilds[2].substrate_uptake_bias = Some(0.9);
    assert_eq!(after(20, 1.0, rooted), grows, "moss feeds from the soil");
    let hot = after(20, 1.0, |state| {
        state.water.temperature_c = 34.0;
        state.environment.ambient_temp_c = 34.0;
        state.hardware.heater.enabled = false;
    });
    assert!(hot < 1.0, "{hot}");
    // Beside a few grams the moss runs short of phosphorus, and 60 g that thin out give it some.
    let [alone, shaded] =
        [0.0, 60.0].map(|grams| after(20, 1.0, |state| state.plant_guilds[0].biomass_g = grams));
    assert!(shaded < alone, "{shaded} of {alone}");
    let full = with_moss("medium_planted", 1.0).full_moss_g();
    let covered = after(20, full, |_| {});
    assert!(covered < full, "{covered} of {full}");
}

#[test]
fn moss_without_mass_changes_no_other_figure() -> Result<(), SimError> {
    let states = [true, false].map(|moss| {
        let mut state = with_moss("medium_planted", 0.0);
        if !moss {
            state.plant_guilds.pop();
        }
        let mut engine = Engine::from_parts(state, vec![]);
        engine.step_hours(72).unwrap();
        let mut state = engine.full_state().clone();
        state.plant_guilds.truncate(2);
        serde_json::to_value(state).unwrap()
    });
    assert_eq!(states[0], states[1]);
    Ok(())
}

#[test]
fn a_save_keeps_one_moss_and_older_ones_have_none() -> Result<(), SimError> {
    let state = with_moss("medium_planted", 1.5);
    let save = SaveFile::new(state.clone(), vec![]);
    let mut stored = serde_json::to_value(&save).unwrap();
    let back = SaveFile::load_engine_value(stored.clone())?;
    assert_eq!(moss_g(back.full_state()), 1.5);
    let guilds = stored["state"]["plant_guilds"].as_array_mut().unwrap();
    guilds.push(guilds[2].clone());
    let error = SaveFile::load_engine_value(stored.clone()).err().unwrap();
    assert!(
        error.to_string().contains("plant_guilds of one guild"),
        "{error}"
    );
    let guilds = stored["state"]["plant_guilds"].as_array_mut().unwrap();
    guilds.truncate(2);
    stored["schema_version"] = 32.into();
    let old = SaveFile::load_engine_value(stored)?;
    assert_eq!(old.snapshot().moss_biomass_g, 0.0);
    Ok(())
}
