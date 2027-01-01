use tank_core::systems::shrimp::water_mismatch;
use tank_core::{compute_habitat_registry, PlantGuild, SimSeed, SimulationEngine};
use tank_scenarios::{
    load_named_scenario, seeded_state_with_full_overrides, startup_defaults_for_scenario,
    startup_shrimp_suitability, startup_tank_for_shrimp, ScenarioGeometryOverrides,
    StartupHeaterPreset, StartupLightPreset, StartupMoss, StartupOverrides, StartupPlantSelection,
    StartupSubstratePreset,
};

#[test]
fn startup_overrides_apply_heater_and_initial_shrimp() {
    let state = seeded_state_with_full_overrides(
        SimSeed(501),
        "nano_cycle",
        StartupOverrides {
            geometry: tank_scenarios::ScenarioGeometryOverrides::default(),
            source_water_profile_id: Some("moderate".to_string()),
            substrate_preset: Some(StartupSubstratePreset::InertSand),
            plant_selection: Some(StartupPlantSelection::FastStemOnly),
            filter_enabled: Some(true),
            light_preset: Some(StartupLightPreset::Hours8),
            heater_preset: Some(StartupHeaterPreset::Celsius26),
            aeration_enabled: Some(false),
            initial_adult_shrimp_count: Some(10),
            ..StartupOverrides::default()
        },
    )
    .expect("startup overrides should materialize");

    assert!(state.hardware.heater.enabled);
    assert!((state.hardware.heater.setpoint_c - 26.0).abs() < f64::EPSILON);
    assert_eq!(state.animal.adult.count, 10);
}

#[test]
fn startup_overrides_replace_source_water_profile() {
    let state = seeded_state_with_full_overrides(
        SimSeed(502),
        "nano_cycle",
        StartupOverrides {
            source_water_profile_id: Some("ro_like".to_string()),
            ..StartupOverrides::default()
        },
    )
    .expect("source water override should materialize");

    let volume_l = state.water_volume_l();
    let profile = &state.source_water_catalog["ro_like"];

    assert!((state.water.temperature_c - profile.temperature_c).abs() < 0.001);
    assert!(
        (state.water.alkalinity_meq_total - profile.alkalinity_meq_per_l * volume_l).abs() < 0.001
    );
    assert!((state.water.calcium_mg_total - profile.calcium_mg_per_l * volume_l).abs() < 0.001);
    assert!((state.water.sodium_mg_total - profile.sodium_mg_per_l * volume_l).abs() < 0.001);
}

#[test]
fn substrate_override_rebuilds_water_from_scenario_source_when_initial_volume_is_zero() {
    let scenario = load_named_scenario("medium_planted").expect("scenario should load");
    let state = seeded_state_with_full_overrides(
        SimSeed(503),
        "medium_planted",
        StartupOverrides {
            geometry: ScenarioGeometryOverrides {
                size_scale: 1.0,
                fill_ratio: 0.1,
            },
            substrate_preset: Some(StartupSubstratePreset::InertSand),
            ..StartupOverrides::default()
        },
    )
    .expect("substrate override should materialize");

    let volume_l = state.water_volume_l();
    let profile = state
        .source_water_catalog
        .get(&scenario.source_water_id)
        .expect("scenario source water should remain cached");

    assert!(
        volume_l > 0.0,
        "shallower substrate should restore positive water volume"
    );
    assert!((state.water.temperature_c - profile.temperature_c).abs() < 0.001);
    assert!((state.water.nitrate_mg_n_total - profile.nitrate_mg_n_per_l * volume_l).abs() < 0.001);
    assert!(
        (state.water.alkalinity_meq_total - profile.alkalinity_meq_per_l * volume_l).abs() < 0.001
    );
    assert!((state.water.calcium_mg_total - profile.calcium_mg_per_l * volume_l).abs() < 0.001);
}

#[test]
fn startup_overrides_keep_habitat_registry_current() {
    let state = seeded_state_with_full_overrides(
        SimSeed(504),
        "medium_planted",
        StartupOverrides {
            geometry: ScenarioGeometryOverrides {
                size_scale: 1.2,
                fill_ratio: 0.85,
            },
            substrate_preset: Some(StartupSubstratePreset::ActivePlantedWithCoarsePorous),
            plant_selection: Some(StartupPlantSelection::BothGuilds),
            filter_enabled: Some(true),
            light_preset: Some(StartupLightPreset::Hours10),
            heater_preset: Some(StartupHeaterPreset::Celsius25),
            aeration_enabled: Some(true),
            source_water_profile_id: Some("hard_shrimp".to_string()),
            initial_adult_shrimp_count: Some(12),
            ..StartupOverrides::default()
        },
    )
    .expect("startup overrides should materialize");

    assert_eq!(state.habitat_registry, compute_habitat_registry(&state));
}

#[test]
fn startup_overrides_can_override_filter_media_area() {
    let explicit_media_area_cm2 = 4321.0;
    let state = seeded_state_with_full_overrides(
        SimSeed(505),
        "nano_cycle",
        StartupOverrides {
            geometry: ScenarioGeometryOverrides {
                size_scale: 1.3,
                fill_ratio: 1.0,
            },
            filter_media_area_cm2: Some(explicit_media_area_cm2),
            ..StartupOverrides::default()
        },
    )
    .expect("startup overrides should materialize");

    assert!(
        (state.hardware.filter.media_area_cm2 - explicit_media_area_cm2).abs() < f64::EPSILON,
        "explicit filter media area should override geometry-scaled default"
    );
}

#[test]
fn zero_filter_media_keeps_nitrifiers_on_other_habitats() {
    let startup = |area| {
        seeded_state_with_full_overrides(
            SimSeed(506),
            "medium_planted",
            StartupOverrides {
                filter_enabled: Some(true),
                filter_media_area_cm2: area,
                ..StartupOverrides::default()
            },
        )
        .expect("startup overrides should materialize")
    };
    let default = startup(None);
    let zero = startup(Some(0.0));
    assert_eq!(zero.hardware.filter.media_area_cm2, 0.0);
    for (remaining, original) in [
        (
            zero.microbe.ammonia_oxidizer_biomass_g,
            default.microbe.ammonia_oxidizer_biomass_g,
        ),
        (
            zero.microbe.nitrite_oxidizer_biomass_g,
            default.microbe.nitrite_oxidizer_biomass_g,
        ),
        (
            zero.microbe.comammox_biomass_g,
            default.microbe.comammox_biomass_g,
        ),
    ] {
        assert!(
            remaining > 0.0 && remaining < original,
            "remaining {remaining}, original {original}"
        );
    }
}

#[test]
fn extreme_geometry_overrides_fail_during_materialization() {
    for size_scale in [1.0e-200, 1.0e200] {
        let overrides = tank_scenarios::ScenarioGeometryOverrides {
            size_scale,
            ..Default::default()
        };
        assert!(tank_scenarios::seeded_state_with_overrides(
            tank_core::SimSeed(12),
            "nano_cycle",
            overrides
        )
        .is_err());
    }
}

#[test]
fn every_shrimp_has_a_starting_tank_that_suits_it() -> Result<(), Box<dyn std::error::Error>> {
    for id in tank_data::shrimp_ids() {
        let tank = startup_tank_for_shrimp(id)?.expect(id);
        // It must still suit once the water has met the air, the soil and the plants.
        let mut setup = startup_defaults_for_scenario(tank)?;
        setup.shrimp_profile_id = Some((*id).into());
        let state = seeded_state_with_full_overrides(SimSeed(42), tank, setup)?;
        let mut engine = tank_core::Engine::from_parts(state, vec![]);
        engine.step_hours(96)?;
        let mut mismatch = 0.0;
        for _ in 0..24 {
            engine.step_hours(1)?;
            let now = engine.full_state();
            let kh = now.concentrations().kh_d();
            mismatch += water_mismatch(now.water.ph, kh, &now.shrimp_params) / 24.0;
        }
        assert!(mismatch < 0.25, "{id} in {tank}: {mismatch}");
    }
    assert_eq!(
        startup_tank_for_shrimp("caridina_dennerli")?,
        Some("sulawesi_tank")
    );
    Ok(())
}

#[test]
fn large_shrimp_eat_more_and_small_ones_less_than_neocaridina(
) -> Result<(), Box<dyn std::error::Error>> {
    // The largest species, the reference and the smallest, with demand as a multiple of the
    // reference. The second day digests the first meal and keeps a fixed share of it as reserve.
    let mut stored = Vec::new();
    for (id, demand) in [
        ("caridina_multidentata", 3.51),
        ("neocaridina_davidi", 1.0),
        ("caridina_spongicola", 0.141),
    ] {
        let mut setup = startup_defaults_for_scenario("medium_planted")?;
        setup.shrimp_profile_id = Some(id.into());
        setup.initial_adult_shrimp_count = Some(10);
        let mut state = seeded_state_with_full_overrides(SimSeed(42), "medium_planted", setup)?;
        state.algae.set_periphyton_total(5.0); // Enough for the largest.
        let units = state.animal.feeding_units(&state.shrimp_params);
        assert!((units / 10.0 / demand - 1.0).abs() < 0.01, "{id}: {units}");
        let mut engine = tank_core::Engine::from_parts(state, vec![]);
        engine.step_hours(48)?;
        stored.push(engine.full_state().animal.total_reserve_g());
    }
    assert!(
        stored[0] > 1.5 * stored[1] && stored[1] > 5.0 * stored[2],
        "{stored:?}"
    );
    Ok(())
}

#[test]
fn fresh_soil_warns_about_the_water_it_makes() -> Result<(), Box<dyn std::error::Error>> {
    let mut setup = startup_defaults_for_scenario("medium_planted")?;
    assert!(startup_shrimp_suitability("medium_planted", setup.clone())?.is_empty());
    setup.fresh_exchange_acidity = Some(true);
    let reasons = startup_shrimp_suitability("medium_planted", setup)?;
    assert!(reasons.iter().any(|r| r.contains("GH 2.")), "{reasons:?}");
    assert!(reasons.iter().any(|r| r.contains("shock")), "{reasons:?}");
    Ok(())
}

#[test]
fn the_bee_tank_opens_settled_and_new_water_meets_its_soil(
) -> Result<(), Box<dyn std::error::Error>> {
    let setup = startup_defaults_for_scenario("bee_tank")?;
    let start = seeded_state_with_full_overrides(SimSeed(42), "bee_tank", setup.clone())?;
    let needs = &start.shrimp_params;
    let water = start.concentrations();
    let reasons = needs.suitability(22.0, water.gh_d(), water.kh_d(), start.water.ph);
    assert!(reasons.is_empty(), "{reasons:?}");
    let soil = &start.substrate_layers[0].acidity;
    let fresh = |acidity: &tank_core::SoilAcidity| {
        assert!((acidity.remaining_meq - 291.6).abs() < 1e-9);
        acidity.calcium_mg
    };
    assert!(soil.calcium_mg > 0.0 && soil.remaining_meq > 285.0);
    assert!(soil.remaining_meq < 291.0, "the bed has met its water");
    let mut engine = tank_core::Engine::from_parts(start.clone(), vec![]);
    engine.step_hours(24)?;
    let next = engine.full_state();
    assert!((next.concentrations().gh_d() - water.gh_d()).abs() < 0.1);
    assert!((next.concentrations().kh_d() - water.kh_d()).abs() < 0.1);

    // Water that the person chose has not met the soil, and neither has the bed they lay.
    let mut poured = setup.clone();
    poured.source_water_profile_id = Some("moderate".into());
    let mut relaid = setup;
    relaid.substrate_preset = Some(StartupSubstratePreset::ActivePlantedWithCoarsePorous);
    for changed in [poured, relaid] {
        let state = seeded_state_with_full_overrides(SimSeed(42), "bee_tank", changed)?;
        assert!(fresh(&state.substrate_layers[0].acidity) < soil.calcium_mg);
    }
    Ok(())
}

#[test]
fn moss_starts_as_the_tank_or_the_person_chooses() {
    let share = |tank: &str, moss: Option<StartupMoss>| {
        let mut choices = startup_defaults_for_scenario(tank).unwrap();
        choices.moss = moss.or(choices.moss);
        let state = seeded_state_with_full_overrides(SimSeed(503), tank, choices).unwrap();
        let plants = &state.plant_guilds;
        let moss = plants.iter().find(|plant| plant.guild == PlantGuild::Moss);
        moss.map_or(0.0, |plant| plant.biomass_g / state.full_moss_g())
    };
    for (tank, some) in [
        ("medium_planted", true),
        ("bee_tank", true),
        ("nano_cycle", false),
        ("warm_room", false),
        ("sulawesi_tank", false),
    ] {
        assert_eq!(share(tank, None) > 0.0, some, "{tank}");
        let [none, tied, grown] = StartupMoss::ALL.map(|moss| share(tank, Some(moss)));
        assert!(none == 0.0 && tied > 0.0 && grown > 0.5, "{tank}");
    }
}
