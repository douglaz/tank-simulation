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
    min_daily_swing: f64,
    adults_at_six_weeks: u32,
    peak_count: u32,
    hatch_days: u32,
    hatch_days_before_last_day: u32,
    terminal_hatch_logged: bool,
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
    let mut result = Outcome {
        min_daily_swing: f64::INFINITY,
        ..Outcome::default()
    };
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
            result.peak_count = result.peak_count.max(s.total_shrimp_count);
        }
        let s = run.snapshot();
        if day == 42 {
            result.adults_at_six_weeks = s.adult_shrimp_count;
        }
        if day > 14 && day % 7 != 0 {
            result.max_daily_swing = result.max_daily_swing.max(ph_max - ph_min);
            result.min_daily_swing = result.min_daily_swing.min(ph_max - ph_min);
            result.nitrate_rises += u32::from(s.nitrate_mg_n_per_l > previous_nitrate);
        }
        previous_nitrate = s.nitrate_mg_n_per_l;
        let state = run.engine().full_state();
        if day == days {
            result.hatch_days_before_last_day = result.hatch_days;
        }
        result.hatch_days += u32::from(state.event_log.iter().any(|event| {
            event.day == state.environment.day && event.kind == EventKind::ShrimpHatched
        }));
        result.final_count = s.total_shrimp_count;
    }
    result.terminal_hatch_logged = run
        .engine()
        .full_state()
        .event_log
        .iter()
        .any(|event| event.kind == EventKind::ShrimpHatched && event.day == days);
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
                cool.final_count >= starting_count && cool.hatch_days > 0 && cool.peak_count < 600,
                "{scenario}, seed {seed}"
            );
            assert!(
                cool.min_daily_swing > 1e-5
                    && cool.max_daily_swing < 1.2
                    && cool.ceiling_hours < 12,
                "{scenario}, seed {seed}: min_swing={}, max_swing={}, ceiling_hours={}",
                cool.min_daily_swing,
                cool.max_daily_swing,
                cool.ceiling_hours
            );
            if scenario == "warm_room" {
                let warm = routine(seed, scenario, 29.0, None, 180, false)?;
                assert!(
                    warm.adults_at_six_weeks > 0 && warm.final_count > 0,
                    "warm room must retain adults through six weeks and a colony through day 180, seed {seed}"
                );
                assert!(
                    warm.hatch_days > 0 && warm.hatch_days < cool.hatch_days,
                    "warm room must have fewer hatch days than the paired cool arm, seed {seed}"
                );
                assert_eq!(
                    warm.ceiling_hours, 0,
                    "warm room must avoid the pH ceiling, seed {seed}"
                );
                assert!(
                    warm.final_count < cool.final_count && warm.peak_count < 600,
                    "seed {seed}"
                );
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
            planted.ceiling_hours < 12
                && planted.min_daily_swing > 1e-5
                && planted.max_daily_swing < 1.2,
            "seed {seed}"
        );
        assert!(
            planted.peak_count < 600 && planted.hatch_days > 0,
            "seed {seed}"
        );
        assert_eq!(
            planted.hatch_days - planted.hatch_days_before_last_day,
            u32::from(planted.terminal_hatch_logged),
            "seed {seed}: count the hatch logged on the final daily update"
        );
    }
    Ok(())
}

#[test]
fn nano_stocked_early_with_heavier_feed_and_soft_water_loses_shrimp(
) -> Result<(), Box<dyn std::error::Error>> {
    let mut run = HarnessRun::new(SimSeed(42), "nano_cycle")?;
    for _ in 0..30 {
        run.apply_action(PlayerAction::Feed { grams: 0.05 })?;
        run.step_hours(24)?;
    }
    run.apply_action(PlayerAction::AddShrimp { count: 8 })?;
    run.step_hours(1)?;
    assert_eq!(run.snapshot().adult_shrimp_count, 8);
    for _ in 0..4 {
        for _ in 0..7 {
            run.apply_action(PlayerAction::Feed { grams: 0.1 })?;
            run.step_hours(24)?;
        }
        run.apply_action(PlayerAction::WaterChangePercent {
            percent: 20.0,
            source_profile_id: "soft_acidic".into(),
        })?;
        run.step_hours(1)?;
    }
    let end = run.snapshot();
    assert!(
        end.total_shrimp_count == 0,
        "expected the early-stock colony to be lost by week four, got {end:?}"
    );
    run.finish()?;
    Ok(())
}
