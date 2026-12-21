use tank_core::{EventKind, PlayerAction, SimSeed, SimulationEngine};
use tank_harness::HarnessRun;
use tank_scenarios::startup_defaults_for_scenario;

const SEEDS: [u64; 3] = [42, 7, 1001];

#[derive(Default)]
struct Outcome {
    peak_tan: (f64, u32),
    peak_nitrite: (f64, u32),
    last_polluted_day: u32,
    nitrate_rises: u32,
    ceiling_hours: u32,
    max_daily_swing: f64,
    adults_at_six_weeks: u32,
    condition_at_six_weeks: f64,
    adults_at_two_months: u32,
    hatch_days: u32,
    final_count: u32,
}

fn routine(
    seed: u64,
    scenario: &str,
    ambient_c: f64,
    stock_day: Option<u32>,
    days: u32,
    aerated: bool,
) -> Result<Outcome, Box<dyn std::error::Error>> {
    let mut options = startup_defaults_for_scenario(scenario)?;
    if aerated {
        options.aeration_enabled = Some(true);
    }
    let mut run = HarnessRun::with_overrides(SimSeed(seed), scenario, options)?;
    run.apply_action(PlayerAction::ChangeAmbientTemperature {
        target_c: ambient_c,
    })?;
    let mut result = Outcome::default();
    let mut previous_nitrate = run.snapshot().nitrate_mg_n_per_l;
    for day in 1..=days {
        if stock_day == Some(day) {
            run.apply_action(PlayerAction::AddShrimp { count: 10 })?;
        }
        run.apply_action(PlayerAction::Feed { grams: 0.02 })?;
        if day % 7 == 0 {
            run.apply_action(PlayerAction::WaterChangePercent {
                percent: 25.0,
                source_profile_id: "moderate".into(),
            })?;
        }
        let (mut ph_min, mut ph_max) = (f64::INFINITY, 0.0_f64);
        for _ in 0..24 {
            run.step_hours(1)?;
            let s = run.snapshot();
            if s.tan_mg_n_per_l > result.peak_tan.0 {
                result.peak_tan = (s.tan_mg_n_per_l, day);
            }
            if s.nitrite_mg_n_per_l > result.peak_nitrite.0 {
                result.peak_nitrite = (s.nitrite_mg_n_per_l, day);
            }
            if s.tan_mg_n_per_l >= 0.25 || s.nitrite_mg_n_per_l >= 0.25 {
                result.last_polluted_day = day;
            }
            ph_min = ph_min.min(s.ph);
            ph_max = ph_max.max(s.ph);
            result.ceiling_hours += u32::from(s.ph == 9.0);
        }
        let s = run.snapshot();
        if day == 42 {
            result.adults_at_six_weeks = s.adult_shrimp_count;
            result.condition_at_six_weeks = s.shrimp_condition_index;
        }
        if day == 60 {
            result.adults_at_two_months = s.adult_shrimp_count;
        }
        if day > 14 && day % 7 != 0 {
            result.max_daily_swing = result.max_daily_swing.max(ph_max - ph_min);
            result.nitrate_rises += u32::from(s.nitrate_mg_n_per_l > previous_nitrate);
        }
        previous_nitrate = s.nitrate_mg_n_per_l;
        let state = run.engine().full_state();
        result.hatch_days += u32::from(state.event_log.iter().any(|event| {
            event.day == state.environment.day - 1 && event.kind == EventKind::ShrimpHatched
        }));
        result.final_count = s.total_shrimp_count;
    }
    run.finish()?;
    Ok(result)
}

#[test]
fn routine_care_cycles_and_supports_recruitment() -> Result<(), Box<dyn std::error::Error>> {
    for seed in SEEDS {
        let cycle = routine(seed, "nano_cycle", 24.0, None, 180, false)?;
        assert!(cycle.peak_tan.1 < cycle.peak_nitrite.1, "seed {seed}");
        assert!((20..56).contains(&cycle.last_polluted_day), "seed {seed}");
        assert!(cycle.nitrate_rises > 90, "seed {seed}");

        for (scenario, stock_day, starting_count) in [
            ("nano_cycle", Some(60), 10),
            ("medium_planted", None, 10),
            ("warm_room", None, 5),
        ] {
            let cool = routine(seed, scenario, 24.0, stock_day, 180, false)?;
            assert!(
                cool.final_count >= starting_count && cool.hatch_days > 0,
                "{scenario}, seed {seed}"
            );
            assert!(
                cool.max_daily_swing < 1.2 && cool.ceiling_hours < 12,
                "{scenario}, seed {seed}"
            );
            if scenario == "warm_room" {
                let warm = routine(seed, scenario, 29.0, None, 180, false)?;
                assert!(
                    warm.adults_at_six_weeks > 0 && warm.hatch_days < cool.hatch_days,
                    "seed {seed}"
                );
                assert!(warm.final_count < cool.final_count, "seed {seed}");
            }
        }
    }
    Ok(())
}

#[test]
#[ignore = "longer aerated husbandry and early stocking comparison"]
fn extended_routine_care() -> Result<(), Box<dyn std::error::Error>> {
    for seed in SEEDS {
        let planted = routine(seed, "medium_planted", 24.0, None, 360, true)?;
        assert!(
            planted.ceiling_hours < 12 && planted.max_daily_swing < 1.2,
            "seed {seed}"
        );
        assert!(
            planted.final_count < 600 && planted.hatch_days > 0,
            "seed {seed}"
        );
        let early = routine(seed, "nano_cycle", 24.0, Some(1), 60, false)?;
        assert!(
            early.peak_nitrite.0 > 1.0 && early.condition_at_six_weeks < 0.75,
            "seed {seed}: early stocking should impair condition within six weeks"
        );
        assert!(
            early.adults_at_two_months < 10,
            "seed {seed}: early stocking should lose adults within two months"
        );
    }
    Ok(())
}
