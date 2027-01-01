//! The store of a planted soil through the engine and in saves.
use tank_core::*;

/// Carbon of the organic matter of the soil, mg.
fn store(state: &TankState) -> f64 {
    state.substrate_layers[0].organic_matter.c_mg
}

fn near(a: f64, b: f64, by: f64) {
    assert!((a / b - 1.0).abs() < by, "{a} for {b}");
}

#[test]
fn a_month_closes_every_pool_and_runs_the_store_down() -> Result<(), SimError> {
    let state = tank_scenarios::seeded_state(SimSeed(49), "medium_planted").unwrap();
    let fresh = store(&state);
    let mut engine = Engine::from_parts(state, vec![]);
    engine.enable_budget_tracking();
    engine.step_hours(24 * 30)?;
    let state = engine.full_state();
    let oxygen = state.do_mg_per_l();
    let warmth = 2f64.powf((state.water.temperature_c - 25.0) / 10.0);
    let days = 30.0 * warmth * oxygen / (oxygen + 0.5);
    near(1.0 - store(state) / fresh, 1.43e-4 * days, 0.02);
    Ok(())
}

#[test]
fn a_save_of_schema_33_gets_the_store_of_its_soil_and_age() -> Result<(), SimError> {
    let state = tank_scenarios::seeded_state(SimSeed(49), "medium_planted").unwrap();
    let engine = Engine::from_parts(state, vec![]);
    let mut old = serde_json::to_value(SaveFile::from_engine(&engine)?).unwrap();
    for layer in old["state"]["substrate_layers"].as_array_mut().unwrap() {
        layer.as_object_mut().unwrap().remove("organic_matter");
    }
    assert!(SaveFile::load_engine_value(old.clone()).is_err());
    old["schema_version"] = 33.into();
    let young = SaveFile::load_engine_value(old.clone())?;
    assert_eq!(young.full_state(), engine.full_state());
    assert!(store(young.full_state()) > 0.0);

    old["state"]["environment"]["day"] = 730.into();
    let aged = SaveFile::load_engine_value(old)?;
    let mut rock = serde_json::to_value(SaveFile::from_engine(&engine)?).unwrap();
    rock["state"]["substrate_layers"][1]["kind"] = "CoarsePorous".into();
    assert!(SaveFile::load_engine_value(rock.clone()).is_ok());
    rock["state"]["substrate_layers"][1]["organic_matter"]["c_mg"] = 1.0.into();
    assert!(SaveFile::load_engine_value(rock).is_err());
    near(
        store(aged.full_state()) / store(young.full_state()),
        (-1.43e-4 * 730.0_f64).exp(),
        1e-9,
    );
    assert_eq!(
        aged.full_state().substrate_layers[1].organic_matter,
        OrganicMass::default()
    );
    Ok(())
}
