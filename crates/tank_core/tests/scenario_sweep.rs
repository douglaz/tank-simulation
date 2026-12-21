use tank_core::{
    Engine, PlayerAction, SaveFile, SimRng, SimSeed, SimulationEngine, SourceWaterProfile,
};
use tank_scenarios::{
    default_scenario_ids, seeded_state_with_full_overrides, startup_defaults_for_scenario,
    startup_source_water_ids, ScenarioGeometryOverrides, StartupHeaterPreset, StartupLightPreset,
    StartupOverrides, StartupPlantSelection, StartupSubstratePreset,
};

#[test]
fn shipped_scenarios_remain_valid() {
    sweep(4, 7);
}

#[test]
#[ignore = "180-day husbandry and startup matrix"]
fn long_scenario_sweep() {
    sweep(80, 180);
}

#[test]
fn seeded_extreme_actions_preserve_chemistry_and_replay() {
    use PlayerAction::*;

    for (index, scenario) in default_scenario_ids().iter().enumerate() {
        let seed = SimSeed(42 + index as u64);
        let mut random = SimRng::new(seed);
        let options = startup_defaults_for_scenario(scenario).unwrap();
        let mut state = seeded_state_with_full_overrides(seed, scenario, options).unwrap();
        let volume = state.water_volume_l();
        let mut dosed = SourceWaterProfile::zero();
        dosed.temperature_c = 40.0;
        dosed.ammonia_mg_n_per_l = 10_000.0;
        dosed.nitrite_mg_n_per_l = 10_000.0;
        dosed.alkalinity_meq_per_l = 100.0;
        dosed.dic_mg_c_per_l = 1300.0;
        dosed.chloride_mg_per_l = 10_000.0;
        state.source_water_catalog.insert("dosed".into(), dosed);
        let mut engine = Engine::from_parts(state, vec![]);

        for hour in 0..240 {
            #[rustfmt::skip]
            let (pick, fraction) = if hour < 12 {
                (hour, 1.0)
            } else {
                (random.next_u64() % 12, random.next_f64())
            };
            let state = engine.full_state();
            let animal = &state.animal;
            #[rustfmt::skip]
            let action = match pick {
                0 => Feed { grams: 100.0 * fraction },
                1 | 2 => WaterChangePercent {
                    percent: 100.0 * fraction,
                    source_profile_id: if pick == 1 { "dosed" } else { "ro_like" }.into(),
                },
                3 => TrimPlantsAndLeaveCuttings { fraction },
                4 => SiphonDetritus { fraction },
                5 => CleanFilter { intensity: fraction },
                6 => ChangeLightIntensity { intensity_index: fraction },
                7 => ChangePhotoperiod { hours: 24.0 * fraction },
                8 => ChangeHeaterSetpoint { setpoint_c: 40.0 * fraction.max(0.0001) },
                9 => ChangeAmbientTemperature { target_c: 40.0 * fraction.max(0.0001) },
                10 => ChangeAeration { enabled: fraction > 0.5, intensity: fraction },
                _ if fraction >= 0.5 => {
                    let space = tank_core::MAX_SHRIMP - animal.total_count();
                    AddShrimp { count: (f64::from(space) * fraction) as u32 }
                }
                _ => RemoveShrimp { count: (f64::from(animal.adult.count) * fraction * 2.0) as u32 },
            };

            let mut mixed = state.water.clone();
            if let WaterChangePercent {
                percent,
                source_profile_id,
            } = &action
            {
                let source = &state.source_water_catalog[source_profile_id];
                let replaced = percent / 100.0;
                mixed.chloride_mg_total = mixed.chloride_mg_total * (1.0 - replaced)
                    + source.chloride_mg_per_l * replaced * volume;
            }
            engine.apply_action(action).unwrap();
            let mut restored = reload(&engine);
            engine
                .step_hours(1)
                .unwrap_or_else(|err| panic!("{scenario} hour {hour}: {err}"));
            restored.step_hours(1).unwrap();
            assert_eq!(
                restored.full_state(),
                engine.full_state(),
                "{scenario} hour {hour}"
            );

            let view = engine.snapshot();
            assert!((5.5..=9.0).contains(&view.ph));
            assert!((0.0..=40.0).contains(&view.water_temp_c) && view.water_temp_c > 0.0);
            assert!((0.0..=30.0).contains(&view.do_mg_l));
            assert!((0.0..=10_000.0 * 50.0 / 17.848 + 1e-9).contains(&view.kh_d));
            let snapshot = serde_json::to_value(&view).unwrap();
            for (key, value) in snapshot.as_object().unwrap() {
                let valid = !value.is_null() && value.as_f64().is_none_or(|v| v >= 0.0);
                assert!(valid, "{scenario} hour {hour}: {key} = {value}");
            }

            let water = &engine.full_state().water;
            assert!((water.chloride_mg_total - mixed.chloride_mg_total).abs() < 1e-7);
        }
        assert_eq!(reload(&engine).full_state(), engine.full_state());
    }
}

fn reload(engine: &Engine) -> Engine {
    let json = SaveFile::from_engine(engine).to_json_pretty().unwrap();
    SaveFile::from_json(&json).unwrap().into_engine().unwrap()
}

fn sweep(variants: usize, days: u32) {
    let waters = startup_source_water_ids();
    for scenario in default_scenario_ids() {
        for case in 0..=variants {
            let options = if case == variants {
                startup_defaults_for_scenario(scenario).unwrap()
            } else {
                StartupOverrides {
                    geometry: ScenarioGeometryOverrides {
                        size_scale: [0.8, 1.0, 1.25][case % 3],
                        fill_ratio: [0.75, 0.9, 1.0][(case / 3) % 3],
                    },
                    source_water_profile_id: Some(waters[case % 4].into()),
                    substrate_preset: Some(StartupSubstratePreset::ALL[(case + case / 4) % 4]),
                    plant_selection: Some(StartupPlantSelection::ALL[(case + case / 3) % 4]),
                    light_preset: Some(StartupLightPreset::ALL[(case + case / 5) % 4]),
                    heater_preset: Some(StartupHeaterPreset::ALL[(case + case / 7) % 4]),
                    filter_enabled: Some(case % 3 != 0),
                    aeration_enabled: Some((case / 4).is_multiple_of(2)),
                    initial_adult_shrimp_count: Some([0, 5, 10, 15, 20][case % 5]),
                    ..StartupOverrides::default()
                }
            };
            let state = seeded_state_with_full_overrides(SimSeed(42), scenario, options).unwrap();
            let mut engine = Engine::from_parts(state, vec![]);
            let mut restored = None;
            let mut nitrogen_supplied_mg = engine.full_state().total_nitrogen();
            for hour in 0..days * 24 {
                let actions = if case == variants {
                    Vec::new()
                } else {
                    actions_for(case, hour, waters)
                };
                if hour == days * 12 {
                    restored = Some(reload(&engine));
                }
                for action in actions {
                    let state = engine.full_state();
                    match &action {
                        PlayerAction::Feed { grams } => {
                            nitrogen_supplied_mg +=
                                tank_core::OrganicMass::feed(*grams, &state.process_params).n_mg;
                        }
                        PlayerAction::WaterChangePercent {
                            percent,
                            source_profile_id,
                        } => {
                            let source = &state.source_water_catalog[source_profile_id];
                            let exchanged_l = state.water_volume_l() * (percent / 100.0);
                            nitrogen_supplied_mg += exchanged_l
                                * (source.ammonia_mg_n_per_l
                                    + source.nitrite_mg_n_per_l
                                    + source.nitrate_mg_n_per_l
                                    + source.don_mg_n_per_l);
                        }
                        _ => {}
                    }
                    engine.apply_action(action.clone()).unwrap();
                    if let Some(copy) = &mut restored {
                        copy.apply_action(action).unwrap();
                    }
                }
                engine
                    .step_hours(1)
                    .unwrap_or_else(|err| panic!("{scenario} case {case} hour {hour}: {err}"));
                SaveFile::from_engine(&engine)
                    .into_engine()
                    .unwrap_or_else(|err| {
                        panic!("{scenario} case {case} hour {hour} reload: {err}")
                    });
                let view = engine.snapshot();
                // This matrix includes sustained overfeeding. Bound N by the
                // material that entered the tank instead of a care threshold.
                let nitrogen_limit = nitrogen_supplied_mg / view.water_volume_l + 1e-6;
                let inorganic_n =
                    view.tan_mg_n_per_l + view.nitrite_mg_n_per_l + view.nitrate_mg_n_per_l;
                assert!((0.0..=nitrogen_limit).contains(&inorganic_n),
                    "{scenario} case {case} hour {hour}: inorganic N {inorganic_n} exceeds available N {nitrogen_limit}");
                for (field, value, min, max) in [
                    ("temperature", view.water_temp_c, 0.0, 45.0),
                    ("pH", view.ph, 5.5, 9.0),
                    ("DO", view.do_mg_l, 0.0, 30.0),
                    ("GH", view.gh_d, 0.0, 100.0),
                    ("KH", view.kh_d, 0.0, 100.0),
                    (
                        "TDS estimate",
                        view.estimated_tds_7_ion_mg_per_l,
                        0.0,
                        2_000.0,
                    ),
                    ("TAN", view.tan_mg_n_per_l, 0.0, nitrogen_limit),
                    ("nitrite", view.nitrite_mg_n_per_l, 0.0, nitrogen_limit),
                    ("nitrate", view.nitrate_mg_n_per_l, 0.0, nitrogen_limit),
                ] {
                    assert!(
                        (min..=max).contains(&value),
                        "{scenario} case {case} hour {hour}: {field} {value} outside {min}..={max}"
                    );
                }
                let animal = &engine.full_state().animal;
                assert!(animal.berried_females_count <= animal.adult.count);
                assert!(animal.total_count() <= tank_core::MAX_SHRIMP);
                assert_eq!(
                    animal.berried_females_count,
                    animal
                        .egg_cohorts
                        .iter()
                        .map(|cohort| cohort.count)
                        .sum::<u32>()
                );
                if let Some(copy) = &mut restored {
                    copy.step_hours(1).unwrap();
                    assert_eq!(engine.full_state(), copy.full_state());
                }
            }
            assert_eq!(reload(&engine).full_state(), engine.full_state());
        }
    }
}

fn actions_for(case: usize, hour: u32, waters: &[&str]) -> Vec<PlayerAction> {
    let mut actions = Vec::new();
    if (case % 4 == 1 || case % 4 == 2) && hour.is_multiple_of(24) {
        actions.push(PlayerAction::Feed {
            grams: if case % 4 == 1 { 0.02 } else { 0.8 },
        });
    }
    if case % 4 != 3 && hour % (7 * 24) == 24 {
        actions.push(PlayerAction::WaterChangePercent {
            percent: if case.is_multiple_of(4) { 90.0 } else { 30.0 },
            source_profile_id: waters[(case + (hour / (7 * 24)) as usize) % waters.len()].into(),
        });
    }
    if case % 20 == 18 && hour == 48 {
        actions.extend([
            PlayerAction::Feed { grams: 100.0 },
            PlayerAction::WaterChangePercent {
                percent: 100.0,
                source_profile_id: waters[case % waters.len()].into(),
            },
            PlayerAction::ChangeHeaterSetpoint { setpoint_c: 40.0 },
            PlayerAction::ChangePhotoperiod { hours: 24.0 },
            PlayerAction::ChangeLightIntensity {
                intensity_index: 1.0,
            },
            PlayerAction::ChangeAeration {
                enabled: true,
                intensity: 1.0,
            },
        ]);
    }
    if case % 4 == 3 && hour == 48 {
        actions.extend([
            PlayerAction::TrimPlantsAndLeaveCuttings { fraction: 1.0 },
            PlayerAction::CleanFilter { intensity: 1.0 },
            PlayerAction::ChangeAmbientTemperature { target_c: 8.0 },
            PlayerAction::ChangeAeration {
                enabled: false,
                intensity: 0.0,
            },
        ]);
    }
    actions
}
