use std::error::Error;

use tank_core::PlantGuild::{FastStem, Moss, RootFeedingRosette};
use tank_core::{PlantGuild, PlayerAction, SaveFile, SimSeed, SimulationEngine};
use tank_harness::HarnessRun;
use tank_scenarios::{
    startup_defaults_for_scenario, usual_feed_g, StartupPlantSelection, StartupSubstratePreset,
};

const SEEDS: [u64; 3] = [42, 7, 1001];
const STARTING_TANKS: [(&str, &[PlantGuild]); 5] = [
    ("nano_cycle", &[FastStem]),
    ("medium_planted", &[FastStem, RootFeedingRosette, Moss]),
    ("warm_room", &[FastStem]),
    ("bee_tank", &[RootFeedingRosette, Moss]),
    ("sulawesi_tank", &[FastStem]),
];

#[derive(Clone, Copy, Debug)]
enum Care {
    Routine,
    Unattended,
    Dark,
    Hot,
    RecoveredSave(u8),
}

struct Outcome {
    guild: PlantGuild,
    initial_health: f64,
    initial_mass: f64,
    min_health: f64,
    min_health_from_day_60: f64,
    mass_day_90: f64,
    final_health: f64,
    final_mass: f64,
}

fn measure(
    seed: u64,
    scenario: &str,
    water: Option<&str>,
    care: Care,
    days: u32,
) -> Result<Vec<Outcome>, Box<dyn Error>> {
    let mut options = startup_defaults_for_scenario(scenario)?;
    if let Some(water) = water {
        options.source_water_profile_id = Some(water.into());
    }
    let source = options.source_water_profile_id.clone().unwrap();
    let mut run = HarnessRun::with_overrides(SimSeed(seed), scenario, options)?;
    match care {
        Care::Dark => run.apply_action(PlayerAction::ChangePhotoperiod { hours: 0.0 })?,
        Care::Hot => run.apply_action(PlayerAction::ChangeAmbientTemperature { target_c: 40.0 })?,
        Care::RecoveredSave(health) => {
            let mut state = run.engine().full_state().clone();
            for guild in &mut state.plant_guilds {
                guild.health_index = f64::from(health);
            }
            state.process_params.plant_respiration_fraction_per_day = 0.01;
            let mut save = serde_json::to_value(SaveFile::new(state, vec![]))?;
            save["schema_version"] = 20.into();
            for stage in ["adult", "sub_adult", "juvenile"] {
                save["state"]["animal"][stage]["maturation_accum"] = 0.0.into();
            }
            let params = save["state"]["process_params"].as_object_mut().unwrap();
            params.remove("plant_health_response_per_day");
            params.insert("plant_health_recovery_per_day".into(), 0.03.into());
            params.insert("plant_health_decline_per_day".into(), 0.08.into());
            *run.engine_mut() = SaveFile::load_engine_value(save)?;
            let loaded = run.engine().full_state();
            assert_eq!(loaded.process_params.plant_health_response_per_day, 0.03);
            for plant in &loaded.plant_guilds {
                assert_eq!(plant.health_index, f64::from(health));
            }
        }
        Care::Routine | Care::Unattended => {}
    }
    let state = run.engine().full_state();
    let capacity =
        state.geometry.footprint_area_m2() * state.process_params.plant_crowding_biomass_g_per_m2;
    let mut outcomes: Vec<_> = state
        .plant_guilds
        .iter()
        .map(|guild| Outcome {
            guild: guild.guild,
            initial_health: guild.health_index,
            initial_mass: guild.biomass_g,
            min_health: guild.health_index,
            min_health_from_day_60: f64::NAN,
            mass_day_90: f64::NAN,
            final_health: guild.health_index,
            final_mass: guild.biomass_g,
        })
        .collect();
    let mut peak_crowding: f64 = 0.0;
    for day in 1..=days {
        if matches!(
            care,
            Care::Routine | Care::Dark | Care::Hot | Care::RecoveredSave(_)
        ) {
            let grams = usual_feed_g(&run.engine().full_state().shrimp_params);
            run.apply_action(PlayerAction::Feed { grams })?;
            if day % 7 == 0 {
                run.apply_action(PlayerAction::WaterChangePercent {
                    percent: 25.0,
                    source_profile_id: source.clone(),
                })?;
            }
        }
        for hour in 1..=24 {
            run.step_hours(1)?;
            let guilds = &run.engine().full_state().plant_guilds;
            assert!(
                guilds
                    .iter()
                    .map(|plant| plant.guild)
                    .eq(outcomes.iter().map(|row| row.guild)),
                "{scenario} {care:?} seed {seed}: plant guilds changed on day {day}, hour {hour}"
            );
            peak_crowding = peak_crowding
                .max(guilds.iter().map(|guild| guild.biomass_g).sum::<f64>() / capacity);
            for (guild, outcome) in guilds.iter().zip(&mut outcomes) {
                outcome.min_health = outcome.min_health.min(guild.health_index);
                if day > 60 || (day == 60 && hour == 24) {
                    outcome.min_health_from_day_60 =
                        outcome.min_health_from_day_60.min(guild.health_index);
                }
                if day == 90 && hour == 24 {
                    outcome.mass_day_90 = guild.biomass_g;
                }
                outcome.final_health = guild.health_index;
                outcome.final_mass = guild.biomass_g;
            }
        }
    }
    for row in &outcomes {
        eprintln!(
            "M16 | {scenario} | {source} | {care:?} | {seed} | {:?} | {days} |              {:.4} | {:.4} | {:.4} | {:.4} | {:.4} | {:.4} | {:.4} | {:.6}",
            row.guild, row.min_health, row.min_health_from_day_60, row.final_health,
            row.initial_mass, row.mass_day_90, row.final_mass, peak_crowding,
            (row.final_mass / row.initial_mass).ln() / f64::from(days),
        );
    }
    assert!(peak_crowding <= 1.0, "{scenario}, {source}, {seed}");
    run.finish()?;
    Ok(outcomes)
}

#[test]
#[ignore = "180-day plant survival matrix across seeds and source waters"]
fn starting_plants_survive_documented_care_and_startup() -> Result<(), Box<dyn Error>> {
    let mut failures = Vec::new();
    for seed in SEEDS {
        for (scenario, expected_guilds) in STARTING_TANKS {
            let unattended_days = if scenario == "nano_cycle" { 14 } else { 60 };
            let mut cases = vec![
                (None, Care::Routine, 180),
                (None, Care::Unattended, unattended_days),
            ];
            cases.extend([0, 1].map(|health| (None, Care::RecoveredSave(health), 60)));
            if scenario != "nano_cycle" {
                cases.extend(
                    ["soft_acidic", "hard_shrimp", "ro_like"]
                        .map(|water| (Some(water), Care::Routine, 90)),
                );
            }
            for (water, care, days) in cases {
                let rows = measure(seed, scenario, water, care, days)?;
                assert_eq!(
                    rows.len(),
                    expected_guilds.len(),
                    "{scenario} {care:?} seed {seed}"
                );
                for (row, &guild) in rows.iter().zip(expected_guilds) {
                    assert_eq!(row.guild, guild, "{scenario} {care:?} seed {seed}");
                    let failed = match (water, care) {
                        (Some("ro_like"), _) => false,
                        (Some(_), _) => {
                            row.min_health < 0.4 || row.final_mass < 0.9 * row.initial_mass
                        }
                        (None, Care::Routine) => {
                            row.min_health < 0.4
                                || row.min_health_from_day_60 < 0.7
                                || row.mass_day_90 < row.initial_mass
                                || row.final_mass < row.initial_mass
                        }
                        (None, Care::RecoveredSave(_)) => {
                            // Older saves keep their higher shoot loss, so stems
                            // that shrink must still stay out of the dying band.
                            let holds_mass = row.final_mass >= row.initial_mass;
                            let floor = if holds_mass || scenario == "medium_planted" {
                                0.7
                            } else {
                                0.4
                            };
                            row.final_health < floor
                        }
                        _ => row.min_health < 0.4,
                    };
                    if failed {
                        failures.push(format!(
                            "{scenario} {water:?} {care:?} seed {seed}, guild {guild:?}"
                        ));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "failed cases: {}", failures.join("; "));
    Ok(())
}

/// The food of the shrimp feeds the plants. On the gravel of the Sulawesi Tank the leaves find all there is.
#[test]
fn plants_live_a_year_on_what_the_animals_leave() {
    std::thread::scope(|scope| {
        for (scenario, _) in STARTING_TANKS {
            scope.spawn(move || {
                for row in measure(42, scenario, None, Care::Routine, 365).unwrap() {
                    let (start, end) = (row.initial_mass, row.final_mass);
                    let guild = row.guild;
                    assert!(end >= start, "{scenario} {guild:?}: {start} to {end}");
                }
            });
        }
    });
}

/// Keepers grow *Cryptocoryne* on plain gravel for years on what the animals leave, slowly. Without animals and
/// food the poorest of the tanks starves them.
#[test]
fn rosettes_hold_on_gravel_with_animals() {
    let two_years = |scenario: &str, animals: bool| -> Result<[f64; 2], Box<dyn Error>> {
        let mut options = startup_defaults_for_scenario(scenario)?;
        options.substrate_preset = Some(StartupSubstratePreset::InertGravel);
        options.fresh_exchange_acidity = Some(false);
        options.plant_selection = Some(StartupPlantSelection::RootFeedingRosetteOnly);
        if !animals {
            options.initial_adult_shrimp_count = Some(0);
        }
        let source = options.source_water_profile_id.clone().unwrap();
        let mut run = HarnessRun::with_overrides(SimSeed(42), scenario, options)?;
        let start = run.engine().full_state().plant_guilds[0].biomass_g;
        for day in 1..=730 {
            if animals {
                if day == 60 && scenario == "nano_cycle" {
                    run.apply_action(PlayerAction::AddShrimp { count: 10 })?;
                }
                let grams = usual_feed_g(&run.engine().full_state().shrimp_params);
                run.apply_action(PlayerAction::Feed { grams })?;
            }
            if day % 7 == 0 {
                run.apply_action(PlayerAction::WaterChangePercent {
                    percent: 25.0,
                    source_profile_id: source.clone(),
                })?;
            }
            run.step_hours(24)?;
        }
        Ok([start, run.engine().full_state().plant_guilds[0].biomass_g])
    };
    std::thread::scope(|scope| {
        for (scenario, _) in STARTING_TANKS {
            scope.spawn(move || {
                let [start, end] = two_years(scenario, true).unwrap();
                assert!(end >= start, "{scenario}: {start} to {end} g");
            });
        }
        scope.spawn(move || {
            let [start, end] = two_years("sulawesi_tank", false).unwrap();
            assert!(end < start, "without animals: {start} to {end} g");
        });
    });
}

#[test]
fn plant_health_and_mass_decline_without_resources_or_in_heat() -> Result<(), Box<dyn Error>> {
    let mut failures = Vec::new();
    for seed in SEEDS {
        let cases = STARTING_TANKS
            .iter()
            .map(|&(scenario, _)| (scenario, None, Care::Dark, 30))
            .chain([
                ("nano_cycle", Some("ro_like"), Care::Unattended, 90),
                ("medium_planted", None, Care::Hot, 30),
            ]);
        for (scenario, water, care, days) in cases {
            for (guild, row) in measure(seed, scenario, water, care, days)?
                .iter()
                .enumerate()
            {
                let health_limit = if matches!(care, Care::Dark) {
                    0.4
                } else {
                    row.initial_health
                };
                if row.final_health >= health_limit || row.final_mass >= row.initial_mass {
                    failures.push(format!("{scenario} {care:?} seed {seed}, guild {guild}"));
                }
            }
        }
    }
    assert!(failures.is_empty(), "failed cases: {}", failures.join("; "));
    Ok(())
}
