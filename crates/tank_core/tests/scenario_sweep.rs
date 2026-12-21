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
        let volume = state.geometry.water_volume_l();
        let mut dosed = SourceWaterProfile::zero();
        dosed.temperature_c = 40.0;
        dosed.ammonia_mg_n_per_l = 10_000.0;
        dosed.nitrite_mg_n_per_l = 10_000.0;
        dosed.alkalinity_meq_per_l = 10_000.0;
        dosed.chloride_mg_per_l = 10_000.0;
        state.source_water_catalog.insert("dosed".into(), dosed);
        let mut engine = Engine::from_parts(state, vec![]);

        for hour in 0..240 {
            let pick = if hour < 12 {
                hour
            } else {
                random.next_u64() % 12
            };
            let fraction = if hour < 12 { 1.0 } else { random.next_f64() };
            let state = engine.full_state();
            let animal = &state.animal;
            let action = match pick {
                0 => Feed {
                    grams: 100.0 * fraction,
                },
                1 | 2 => WaterChangePercent {
                    percent: 100.0 * fraction,
                    source_profile_id: if pick == 1 { "dosed" } else { "ro_like" }.into(),
                },
                3 => TrimPlants { fraction },
                4 => SiphonDetritus { fraction },
                5 => CleanFilter {
                    intensity: fraction,
                },
                6 => ChangeLightIntensity {
                    intensity_index: fraction,
                },
                7 => ChangePhotoperiod {
                    hours: 24.0 * fraction,
                },
                8 => ChangeHeaterSetpoint {
                    setpoint_c: 40.0 * fraction.max(0.0001),
                },
                9 => ChangeAmbientTemperature {
                    target_c: 40.0 * fraction.max(0.0001),
                },
                10 => ChangeAeration {
                    enabled: fraction > 0.5,
                    intensity: fraction,
                },
                _ if fraction >= 0.5 => AddShrimp {
                    count: ((tank_core::MAX_SHRIMP - animal.adults_count - animal.juveniles_count)
                        as f64
                        * fraction) as u32,
                },
                _ => RemoveShrimp {
                    count: (f64::from(animal.adults_count) * fraction * 2.0) as u32,
                },
            };

            let mut mixed = state.water.clone();
            if let WaterChangePercent {
                percent,
                source_profile_id,
            } = &action
            {
                let source = &state.source_water_catalog[source_profile_id];
                let replaced = percent / 100.0;
                for (total, concentration) in [
                    (&mut mixed.chloride_mg_total, source.chloride_mg_per_l),
                    (&mut mixed.alkalinity_meq_total, source.alkalinity_meq_per_l),
                    (&mut mixed.nitrite_mg_n_total, source.nitrite_mg_n_per_l),
                    (&mut mixed.nitrate_mg_n_total, source.nitrate_mg_n_per_l),
                ] {
                    *total = *total * (1.0 - replaced) + concentration * replaced * volume;
                }
            }
            let alk_per_n = state.process_params.alkalinity_meq_per_mg_n_nitrified;
            engine.apply_action(action).unwrap();
            let mut restored = reload(&engine);
            engine
                .step_hours(1)
                .unwrap_or_else(|err| panic!("{scenario} hour {hour}: {err}"));
            restored.step_hours(1).unwrap();
            assert_eq!(restored, engine, "{scenario} hour {hour}");

            let view = engine.snapshot();
            assert!((5.5..=8.5).contains(&view.ph));
            assert!((0.0..=40.0).contains(&view.water_temp_c) && view.water_temp_c > 0.0);
            assert!((0.0..=30.0).contains(&view.do_mg_l));
            assert!((0.0..=10_000.0 * 50.0 / 17.848 + 1e-9).contains(&view.kh_d));
            let snapshot = serde_json::to_value(&view).unwrap();
            for (key, value) in snapshot.as_object().unwrap() {
                assert!(
                    !value.is_null() && value.as_f64().is_none_or(|v| v >= 0.0),
                    "{scenario} hour {hour}: {key} = {value}"
                );
            }

            let water = &engine.full_state().water;
            assert!((water.chloride_mg_total - mixed.chloride_mg_total).abs() < 1e-7);
            assert!(water.alkalinity_meq_total <= mixed.alkalinity_meq_total + 1e-7);
            if view.hour != 0 {
                // The daily plant/algae layer can take up nitrate. During an
                // hourly-only tick, new nitrite plus nitrate measures TAN oxidation.
                let oxidized_n = (water.nitrate_mg_n_total - mixed.nitrate_mg_n_total)
                    + (water.nitrite_mg_n_total - mixed.nitrite_mg_n_total);
                let spent_alk = mixed.alkalinity_meq_total - water.alkalinity_meq_total;
                assert!((spent_alk - oxidized_n * alk_per_n).abs() < 1e-7);
            }
        }
        assert_eq!(reload(&engine), engine);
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
                    restored = Some(reload(&engine));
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
                // JSON continuation is checked at the midpoint. Exercise state
                // and queue admission directly after every simulated hour.
                SaveFile::from_engine(&engine)
                    .into_engine()
                    .unwrap_or_else(|err| {
                        panic!("{scenario} case {case} hour {hour} reload: {err}")
                    });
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

fn queue_daily_husbandry(engine: &mut Engine, food: f64, water: &str) {
    let next_day = engine.full_state().environment.day + 1;
    engine
        .apply_action(PlayerAction::Feed { grams: food })
        .unwrap();
    if next_day.is_multiple_of(7) {
        engine
            .apply_action(PlayerAction::WaterChangePercent {
                percent: 25.0,
                source_profile_id: water.into(),
            })
            .unwrap();
    }
}

#[test]
fn routine_fishless_nano_cycles_in_three_to_eight_weeks() {
    let options = startup_defaults_for_scenario("nano_cycle").unwrap();
    let state = seeded_state_with_full_overrides(SimSeed(42), "nano_cycle", options).unwrap();
    let mut engine = Engine::from_parts(state, vec![]);
    let initial_nitrate = engine.snapshot().nitrate_mg_l;
    let mut tan_peak = (0, 0.0);
    let mut nitrite_peak = (0, 0.0);
    let mut last_unclear_day = 0;
    for day in 1..=56 {
        queue_daily_husbandry(&mut engine, 0.01, "soft_acidic");
        engine.step_hours(24).unwrap();
        let s = engine.snapshot();
        if s.tan_mg_l > tan_peak.1 {
            tan_peak = (day, s.tan_mg_l);
        }
        if s.nitrite_mg_l > nitrite_peak.1 {
            nitrite_peak = (day, s.nitrite_mg_l);
        }
        if s.tan_mg_l >= 0.1 || s.nitrite_mg_l >= 0.1 {
            last_unclear_day = day;
        }
    }
    let cleared = engine.snapshot();
    assert!(tan_peak.1 > 0.1 && nitrite_peak.1 > 0.1);
    assert!(
        tan_peak.0 < nitrite_peak.0,
        "{tan_peak:?}, {nitrite_peak:?}"
    );
    assert!((21..=56).contains(&(last_unclear_day + 1)));
    assert!(cleared.nitrate_mg_l > initial_nitrate + 0.5);

    // With the same feeding, stripping the filter gives a nitrogen spike.
    let mut wiped = engine.clone();
    wiped
        .apply_action(PlayerAction::CleanFilter { intensity: 1.0 })
        .unwrap();
    let mut wipe_peak = 0.0_f64;
    for _ in 0..7 {
        for tank in [&mut engine, &mut wiped] {
            queue_daily_husbandry(tank, 0.01, "soft_acidic");
            tank.step_hours(24).unwrap();
        }
        let control = engine.snapshot();
        let after = wiped.snapshot();
        assert!(control.tan_mg_l < 0.1 && control.nitrite_mg_l < 0.1);
        wipe_peak = wipe_peak.max(after.tan_mg_l.max(after.nitrite_mg_l));
    }
    assert!(wipe_peak > 0.1, "post-wipe peak: {wipe_peak:.4} mg N/L");
}

#[test]
fn routine_planted_tank_retains_stock_plants_and_biofilter() {
    let mut options = startup_defaults_for_scenario("medium_planted").unwrap();
    options.initial_adult_shrimp_count = Some(0);
    options.source_water_profile_id = Some("hard_shrimp".into());
    let state = seeded_state_with_full_overrides(SimSeed(42), "medium_planted", options).unwrap();
    let mut engine = Engine::from_parts(state, vec![]);
    for _ in 0..35 {
        queue_daily_husbandry(&mut engine, 0.02, "hard_shrimp");
        engine.step_hours(24).unwrap();
    }

    let established = engine.snapshot();
    assert!(established.nitrite_oxidizer_biomass_g > 0.0005);
    engine
        .apply_action(PlayerAction::AddShrimp { count: 10 })
        .unwrap();
    for day in 1_u32..=180 {
        queue_daily_husbandry(&mut engine, 0.02, "hard_shrimp");
        if day.is_multiple_of(30) {
            engine
                .apply_action(PlayerAction::CleanFilter { intensity: 0.15 })
                .unwrap();
        }
        for _ in 0..24 {
            engine.step_hours(1).unwrap();
            let s = engine.snapshot();
            assert!(
                s.tan_mg_l < 0.25 && s.nitrite_mg_l < 0.25,
                "day {} hour {}: TAN {}, nitrite {}",
                s.day,
                s.hour,
                s.tan_mg_l,
                s.nitrite_mg_l
            );
        }
    }
    let s = engine.snapshot();
    assert!(s.adult_shrimp_count > 0);
    assert!(s.nitrite_oxidizer_biomass_g > 0.8 * established.nitrite_oxidizer_biomass_g);
    assert!(s.total_plant_biomass_g >= 8.0);
    assert!(s.do_mg_l > 6.0);
}
