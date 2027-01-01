//! The organic matter of a planted soil rots, takes O₂ and gives CO₂, ammonium and phosphorus.
use tank_core::*;

/// Still water with no plants, algae or animals over 5 cm of bed, and no air that could change it.
fn closed(kind: SubstrateKind, celsius: f64, oxygen_mg_per_l: f64) -> TankState {
    let mut state = TankState::new(SimSeed(49));
    state.plant_guilds.clear();
    state.animal = AnimalState::default();
    state.detritus = Default::default();
    state.water.dissolved_organic_carbon_mg_c_total = 0.0;
    state.algae.set_periphyton_total(0.0);
    let life = &mut state.microbe;
    life.set_decomposer_total(0.0);
    (
        life.ammonia_oxidizer_biomass_g,
        life.nitrite_oxidizer_biomass_g,
    ) = (0.0, 0.0);
    life.comammox_biomass_g = 0.0;
    for part in [
        &mut state.hardware.light.enabled,
        &mut state.hardware.filter.enabled,
        &mut state.hardware.heater.enabled,
        &mut state.hardware.aeration.enabled,
    ] {
        *part = false;
    }
    let air = &mut state.process_params;
    (air.reaeration_kla_base, air.aeration_kla_boost) = (0.0, 0.0);
    (state.water.temperature_c, state.environment.ambient_temp_c) = (celsius, celsius);
    let liters = state.geometry.footprint_area_cm2() * 5.0 / 1000.0;
    state.substrate_layers = vec![SubstrateLayerState {
        kind,
        depth_cm: 5.0,
        organic_matter: kind.fresh_organic_matter(liters),
        cation_exchange_capacity_index: 0.5,
        ..Default::default()
    }];
    state.water.dissolved_oxygen_mg_total = oxygen_mg_per_l * state.water_volume_l();
    state.refresh_habitat_registry();
    state
}

fn store(state: &TankState) -> OrganicMass {
    state.substrate_layers[0].organic_matter
}

/// What an hour takes from the store, and what the same hour without the store lacks: O₂, carbon, N and P, mg.
fn hour(state: TankState) -> Result<(OrganicMass, [f64; 4]), SimError> {
    let after = |state: &TankState| {
        let mut engine = Engine::from_parts(state.clone(), vec![]);
        engine.enable_budget_tracking();
        engine.step_hours(1)?;
        Ok(engine.full_state().clone())
    };
    let pools = |state: &TankState| {
        let (water, bed) = (&state.water, &state.substrate_layers[0]);
        let nitrogen = water.ammonia_total_mg_n_total + bed.exchangeable_ammonia_mg_n_total;
        let carbon = water.dissolved_inorganic_carbon_mg_c_total;
        let phosphorus = bed.nutrient_store_mg_p_total;
        [
            water.dissolved_oxygen_mg_total,
            carbon,
            nitrogen,
            phosphorus,
        ]
    };
    let mut washed = state.clone();
    washed.substrate_layers[0].organic_matter = OrganicMass::default();
    let (with, without) = (after(&state)?, after(&washed)?);
    let (old, new) = (store(&state), store(&with));
    let gone = OrganicMass {
        n_mg: old.n_mg - new.n_mg,
        c_mg: old.c_mg - new.c_mg,
        p_mg: old.p_mg - new.p_mg,
    };
    let (with, without) = (pools(&with), pools(&without));
    Ok((gone, std::array::from_fn(|i| with[i] - without[i])))
}

fn near(a: f64, b: f64) {
    assert!((a / b - 1.0).abs() < 1e-3, "{a} for {b}");
}

#[test]
fn soil_rots_by_kind_warmth_and_oxygen_and_each_pool_gets_its_part() -> Result<(), SimError> {
    use SubstrateKind::*;
    // 0.0143% of 55.1 g of carbon a kg of soil, 0.74 kg a liter, in a day at 25 °C.
    let most = |state: &TankState| {
        state.geometry.footprint_area_cm2() * 5.0 / 1000.0 * 0.74 * 55_100.0 * 1.43e-4 / 24.0
    };
    for (celsius, oxygen, part) in [
        (25.0, 8.0, 8.0 / 8.5),
        (15.0, 8.0, 4.0 / 8.5),
        (30.0, 8.0, 2f64.sqrt() * 8.0 / 8.5),
        (25.0, 0.5, 0.5),
    ] {
        let state = closed(ActivePlanted, celsius, oxygen);
        let expected = most(&state) * part;
        let (gone, [o2, c, n, p]) = hour(state)?;
        near(gone.c_mg, expected);
        near(c, gone.c_mg);
        near(o2, -gone.c_mg * 32.0 / 12.0 / 0.9);
        near(n, gone.n_mg);
        near(p, gone.p_mg);
    }
    assert_eq!(hour(closed(ActivePlanted, 25.0, 0.0))?.0.c_mg, 0.0);
    for kind in [InertSand, InertGravel, CoarsePorous] {
        assert_eq!(hour(closed(kind, 25.0, 8.0))?, Default::default());
    }
    Ok(())
}

#[test]
fn the_store_runs_down_and_the_breath_with_it() -> Result<(), SimError> {
    let mut state = closed(SubstrateKind::ActivePlanted, 25.0, 8.0);
    let (full, _) = hour(state.clone())?;
    state.substrate_layers[0].organic_matter.take_fraction(0.75);
    near(hour(state)?.0.c_mg, full.c_mg / 4.0);

    let mut open = closed(SubstrateKind::ActivePlanted, 25.0, 8.0);
    open.process_params = TankState::new(SimSeed(49)).process_params;
    open.hardware.filter.enabled = true;
    let fresh = store(&open).c_mg;
    let mut engine = Engine::from_parts(open, vec![]);
    engine.step_hours(24 * 30)?;
    let left = store(engine.full_state()).c_mg / fresh;
    assert!((0.9957..0.9961).contains(&left), "{left}");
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
    assert!(store(young.full_state()).c_mg > 0.0);

    old["state"]["environment"]["day"] = 730.into();
    let aged = SaveFile::load_engine_value(old)?;
    near(
        store(aged.full_state()).c_mg / store(young.full_state()).c_mg,
        (-1.43e-4 * 730.0_f64).exp(),
    );
    assert_eq!(
        aged.full_state().substrate_layers[1].organic_matter,
        OrganicMass::default()
    );
    Ok(())
}
