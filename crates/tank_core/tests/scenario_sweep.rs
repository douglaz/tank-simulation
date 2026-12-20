use tank_core::{Engine, PlayerAction, SaveFile, SimSeed, SimulationEngine};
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
                }
            };
            let state = seeded_state_with_full_overrides(SimSeed(42), scenario, options).unwrap();
            let mut engine = Engine::from_parts(state, vec![]);
            let mut restored = None;
            for hour in 0..days * 24 {
                let actions = if case == variants {
                    Vec::new()
                } else {
                    actions_for(case, hour, waters)
                };
                if hour == days * 12 {
                    let save = SaveFile::from_engine(&engine).to_json_pretty().unwrap();
                    restored = Some(SaveFile::from_json(&save).unwrap().into_engine().unwrap());
                }
                for action in actions {
                    engine.apply_action(action.clone()).unwrap();
                    if let Some(copy) = &mut restored {
                        copy.apply_action(action).unwrap();
                    }
                }
                engine
                    .step_hours(1)
                    .unwrap_or_else(|err| panic!("{scenario} case {case} hour {hour}: {err}"));
                let view = engine.snapshot();
                for (value, min, max) in [
                    (view.water_temp_c, 0.0, 45.0),
                    (view.ph, 0.0, 14.0),
                    (view.do_mg_l, 0.0, 30.0),
                    (view.gh_d, 0.0, 100.0),
                    (view.kh_d, 0.0, 100.0),
                    (view.tds_mg_l, 0.0, 2_000.0),
                    (view.tan_mg_l, 0.0, 1_000.0),
                    (view.nitrite_mg_l, 0.0, 1_000.0),
                    (view.nitrate_mg_l, 0.0, 1_000.0),
                ] {
                    assert!(
                        (min..=max).contains(&value),
                        "{scenario} case {case} hour {hour}: {value} outside {min}..={max}"
                    );
                }
                let animal = &engine.full_state().animal;
                assert!(animal.berried_females_count <= animal.adults_count);
                assert!(animal.adults_count + animal.juveniles_count <= tank_core::MAX_SHRIMP);
                assert!(engine.full_state().detritus.plant_litter_g <= view.detritus_fine_g_total);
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
            if case == variants {
                let s = engine.snapshot();
                println!("{scenario}: adults {}, juveniles {}, plant {:.2} g, TAN {:.2}, nitrite {:.2}, nitrate {:.2}, DO {:.2}, pH {:.2}", s.adult_shrimp_count, s.juveniles_count, s.total_plant_biomass_g, s.tan_mg_l, s.nitrite_mg_l, s.nitrate_mg_l, s.do_mg_l, s.ph);
            }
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
            PlayerAction::TrimPlants { fraction: 1.0 },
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

#[test]
fn routine_husbandry_cycles_a_nano_and_sustains_a_planted_colony() {
    for (scenario, food, water) in [
        ("nano_cycle", 0.01, "soft_acidic"),
        ("medium_planted", 0.02, "moderate"),
    ] {
        let options = startup_defaults_for_scenario(scenario).unwrap();
        let state = seeded_state_with_full_overrides(SimSeed(42), scenario, options).unwrap();
        let mut engine = Engine::from_parts(state, vec![]);
        let mut first_rise = [None; 3];
        let mut saw_recruitment = false;
        for hour in 0_u32..120 * 24 {
            if hour.is_multiple_of(24) {
                engine
                    .apply_action(PlayerAction::Feed { grams: food })
                    .unwrap();
            }
            if hour % (7 * 24) == 6 * 24 {
                engine
                    .apply_action(PlayerAction::WaterChangePercent {
                        percent: 25.0,
                        source_profile_id: water.into(),
                    })
                    .unwrap();
            }
            engine.step_hours(1).unwrap();
            saw_recruitment |= engine.full_state().animal.juveniles_count > 0;
            if scenario == "nano_cycle" {
                let s = engine.snapshot();
                // Comammox can make trace nitrate before nitrite rises.
                for (rise, (concentration, threshold)) in first_rise.iter_mut().zip([
                    (s.tan_mg_l, 0.02),
                    (s.nitrite_mg_l, 0.02),
                    (s.nitrate_mg_l, 0.1),
                ]) {
                    if concentration > threshold {
                        rise.get_or_insert(hour);
                    }
                }
            }
        }
        let s = engine.snapshot();
        assert!(
            s.tan_mg_l < 0.1 && s.nitrite_mg_l < 0.1,
            "{scenario}: {s:?}"
        );
        if scenario == "nano_cycle" {
            let [Some(tan), Some(nitrite), Some(nitrate)] = first_rise else {
                panic!("a cycling phase never appeared: {first_rise:?}");
            };
            assert!(tan < nitrite && nitrite < nitrate, "{first_rise:?}");
            assert!(s.nitrate_mg_l > 1.0);
        } else {
            assert!(saw_recruitment && s.adult_shrimp_count >= 8);
            assert!(s.total_plant_biomass_g >= 8.0);
            assert!(s.do_mg_l > 6.0);
        }
    }
}
