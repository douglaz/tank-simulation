use tank_core::{EventKind, PlayerAction, SimSeed, SimTracer, SimulationEngine, Verbosity};
use tank_harness::HarnessRun;
use tank_scenarios::{startup_defaults_for_scenario, usual_feed_g};

const SEEDS: [u64; 3] = [42, 7, 1001];
/// Widest daily pH swing. Ordinary ponds swing by 1.5, from a dawn at 7.5 to the recommended upper limit
/// of 9.0 (`docs/experiments/nitrogen-startup-evaluation.md`). No source for planted aquaria was found.
const WIDEST_PH_SWING: f64 = 1.2;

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
                    && cool.max_daily_swing < WIDEST_PH_SWING
                    && cool.ceiling_hours == 0,
                "{scenario}, seed {seed}: min_swing={}, max_swing={}, ceiling_hours={}",
                cool.min_daily_swing,
                cool.max_daily_swing,
                cool.ceiling_hours
            );
            // Shrimp breed at 29 °C about as well as at 24 °C, and at 31 °C clearly worse.
            let rooms: &[f64] = if scenario == "warm_room" {
                &[29.0, 31.0]
            } else {
                &[]
            };
            for &room_c in rooms {
                let warm = routine(seed, scenario, room_c, None, 180, false)?;
                assert!(
                    warm.adults_at_six_weeks > 0 && warm.final_count > 0 && warm.hatch_days > 0,
                    "{room_c} °C must keep adults for six weeks and a colony for 180 days, seed {seed}"
                );
                assert!(
                    warm.ceiling_hours == 0 && warm.peak_count < 600,
                    "{room_c} °C must avoid the pH ceiling and a crowd, seed {seed}"
                );
                assert!(
                    room_c < 31.0
                        || warm.hatch_days < cool.hatch_days && warm.final_count < cool.final_count,
                    "31 °C must have fewer hatch days and shrimp than 24 °C, seed {seed}"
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
            planted.ceiling_hours == 0
                && planted.min_daily_swing > 1e-5
                && planted.max_daily_swing < WIDEST_PH_SWING,
            "seed {seed}"
        );
        // The limit only stops a colony that runs away, and 1000 is a choice without a source: 16 seeds reach 470 to 748.
        assert!(
            planted.peak_count < 1000 && planted.hatch_days > 0,
            "seed {seed}"
        );
        assert_eq!(
            planted.hatch_days - planted.hatch_days_before_last_day,
            u32::from(planted.terminal_hatch_logged),
            "seed {seed}: count the hatch logged on the final daily update"
        );
    }
    for seed in SEEDS {
        let soft = caridina_care(seed, "bee_tank", "caridina_logemanni", None, 365)?;
        let tap = caridina_care(
            seed,
            "bee_tank",
            "caridina_logemanni",
            Some("moderate"),
            365,
        )?;
        eprintln!("M18 soil longevity {seed}: {soft:?}, KH 4: {tap:?}");
        assert!(soft.soil_acidity_meq > 0.0 && soft.daily_ph.0 >= 5.8 && soft.daily_ph.1 <= 6.8);
        assert!(
            tap.soil_exhaustion_day
                .is_some_and(|day| (28..365).contains(&day)),
            "KH 4 must spend the soil exchange charge within months"
        );
    }
    Ok(())
}

/// Shrimp breathe out what they eat through the day and the night, so the dark hours of a stocked tank
/// are calm and pH is at its lowest when the lamp comes on. The low may come some hours earlier, since by then
/// little of the meal is left, but no pH meter of a keeper would tell the two apart: they show steps of 0.01.
#[test]
fn the_night_of_a_stocked_nano_tank_is_calm_and_ends_at_its_lowest_ph(
) -> Result<(), Box<dyn std::error::Error>> {
    for seed in SEEDS {
        let options = startup_defaults_for_scenario("nano_cycle")?;
        let mut run = HarnessRun::with_overrides(SimSeed(seed), "nano_cycle", options)?;
        let lamp = run.engine().full_state().hardware.light.photoperiod_hours;
        let dawn = (12.0 - lamp / 2.0) as usize;
        let mut ph = Vec::new(); // At the start of each hour.
        for day in 1..=180 {
            if day == 60 {
                run.apply_action(PlayerAction::AddShrimp { count: 10 })?;
            }
            if day % 7 == 0 {
                run.apply_action(PlayerAction::WaterChangePercent {
                    percent: 25.0,
                    source_profile_id: "moderate".into(),
                })?;
            }
            for hour in 0..24 {
                // Fed by day, as a keeper does.
                if hour == dawn {
                    run.apply_action(PlayerAction::Feed { grams: 0.02 })?;
                }
                ph.push(run.snapshot().ph);
                run.step_hours(1)?;
            }
        }
        // From noon to noon, so that a day holds one whole night.
        for day in (61..180).filter(|day| day % 7 != 0) {
            let midnight = (day - 1) * 24;
            let ph = &ph[midnight - 12..midnight + 12];
            let night = &ph[11..=12 + dawn]; // From 23:00, so that midnight itself is in it.
            let step = |hour: &[f64]| (hour[1] - hour[0]).abs();
            let widest = night.windows(2).map(step).fold(0.0, f64::max);
            assert!(widest < 0.05, "seed {seed}, day {day}: {widest} in an hour");
            let lowest = ph.iter().copied().fold(f64::INFINITY, f64::min);
            let above = ph[12 + dawn] - lowest;
            assert!(
                above < 0.01,
                "seed {seed}, day {day}: {above} at dawn, {ph:?}"
            );
        }
        run.finish()?;
    }
    Ok(())
}

/// Uptake ends at pH 8.75, so nothing that grows brings the smallest and softest tank to the ceiling of
/// the model, whether it is left alone or fed and changed with its own soft water.
#[test]
fn a_nano_tank_without_shrimp_never_sits_at_the_ph_ceiling(
) -> Result<(), Box<dyn std::error::Error>> {
    for (seed, cared) in SEEDS
        .into_iter()
        .flat_map(|seed| [(seed, false), (seed, true)])
    {
        let options = startup_defaults_for_scenario("nano_cycle")?;
        let water = options.source_water_profile_id.clone().unwrap();
        let mut run = HarnessRun::with_overrides(SimSeed(seed), "nano_cycle", options)?;
        let mut highest = 0.0_f64;
        for day in 1..=365 {
            if cared {
                run.apply_action(PlayerAction::Feed { grams: 0.02 })?;
                if day % 7 == 0 {
                    run.apply_action(PlayerAction::WaterChangePercent {
                        percent: 25.0,
                        source_profile_id: water.clone(),
                    })?;
                }
            }
            for _ in 0..24 {
                run.step_hours(1)?;
                highest = highest.max(run.snapshot().ph);
            }
        }
        assert!(highest < 8.75, "seed {seed}, care {cared}: {highest}");
        run.finish()?;
    }
    Ok(())
}

/// The limit takes nothing from a tank that stays below it: KH 4 and 5. Carbon taken by plants and by
/// algae in a year without shrimp, mg, from an engine without the limit, last taken when plants could thin their
/// tissue.
#[test]
fn a_buffered_tank_below_the_limit_grows_as_without_it() -> Result<(), Box<dyn std::error::Error>> {
    for (scenario, before) in [
        ("sulawesi_tank", [1793.9, 1085.3]),
        ("warm_room", [10024.8, 2117.0]),
    ] {
        let mut options = startup_defaults_for_scenario(scenario)?;
        options.initial_adult_shrimp_count = Some(0);
        let mut run = HarnessRun::with_overrides(SimSeed(42), scenario, options)?;
        run.engine_mut()
            .enable_tracing(SimTracer::new(Verbosity::Detail));
        let mut taken = [0.0; 2];
        for _ in 0..365 {
            run.step_hours(24)?;
            for tick in run.engine_mut().tracer_mut().unwrap().drain_ticks() {
                for (taken, name) in taken.iter_mut().zip(["plants", "algae"]) {
                    let stages = tick.systems.iter();
                    let stage =
                        stages.filter(|stage| stage.system == format!("system:hourly_{name}"));
                    *taken += stage
                        .flat_map(|stage| &stage.pool_deltas)
                        .filter(|pool| pool.pool == "water.dic_mg_c")
                        .map(|pool| pool.before - pool.after)
                        .sum::<f64>();
                }
            }
        }
        for (now, before) in taken.into_iter().zip(before) {
            let change = now / before - 1.0;
            assert!(change.abs() < 0.01, "{scenario}: {taken:?}, {change:+.3}");
        }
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

/// Fresh soil in KH 4 water kills stock added on its first day. A colony added once the tank has
/// settled must hold: each water change moves pH by about one unit there.
#[test]
fn neocaridina_holds_on_fresh_soil_once_it_has_settled() -> Result<(), Box<dyn std::error::Error>> {
    for seed in SEEDS {
        let mut overrides = startup_defaults_for_scenario("medium_planted")?;
        overrides.fresh_exchange_acidity = Some(true);
        overrides.initial_adult_shrimp_count = Some(0);
        let mut run = HarnessRun::with_overrides(SimSeed(seed), "medium_planted", overrides)?;
        for day in 1..=180 {
            if day == 28 {
                run.apply_action(PlayerAction::AddShrimp { count: 10 })?;
            }
            run.apply_action(PlayerAction::Feed { grams: 0.02 })?;
            if day % 7 == 0 {
                run.apply_action(PlayerAction::WaterChangePercent {
                    percent: 25.0,
                    source_profile_id: "moderate".into(),
                })?;
            }
            run.step_hours(24)?;
        }
        let end = run.snapshot().total_shrimp_count;
        assert!(end >= 10, "seed {seed} ended with {end}");
        run.finish()?;
    }
    Ok(())
}

const BEE: &str = "caridina_logemanni";
const CARDINAL: &str = "caridina_dennerli";
const AMANO: &str = "caridina_multidentata";
const NEO: &str = "neocaridina_davidi";

#[derive(Debug)]
struct CaridinaOutcome {
    total: u32,
    adults: u32,
    adults_after_six_weeks: u32,
    juveniles_hatched: u32,
    larvae_hatched: u32,
    larval_losses: u32,
    daily_ph: (f64, f64),
    peak_kh: f64,
    soil_acidity_meq: f64,
    soil_exhaustion_day: Option<u32>,
    unsuitable: Vec<String>,
}

fn caridina_care(
    seed: u64,
    scenario: &str,
    species: &str,
    replacement: Option<&str>,
    days: u32,
) -> Result<CaridinaOutcome, Box<dyn std::error::Error>> {
    let mut overrides = startup_defaults_for_scenario(scenario)?;
    overrides.shrimp_profile_id = Some(species.into());
    if let Some(water) = replacement {
        overrides.source_water_profile_id = Some(water.into());
    }
    let unsuitable = tank_scenarios::startup_shrimp_suitability(scenario, overrides.clone())?;
    let water = overrides.source_water_profile_id.clone().unwrap();
    let mut run = HarnessRun::with_overrides(SimSeed(seed), scenario, overrides)?;
    run.engine_mut().enable_budget_tracking();
    let mut result = CaridinaOutcome {
        total: 0,
        adults: 0,
        adults_after_six_weeks: 0,
        juveniles_hatched: 0,
        larvae_hatched: 0,
        larval_losses: 0,
        daily_ph: (f64::INFINITY, f64::NEG_INFINITY),
        peak_kh: 0.0,
        soil_acidity_meq: 0.0,
        soil_exhaustion_day: None,
        unsuitable,
    };
    let stock_day = if scenario == "nano_cycle" { 60 } else { 1 };
    for day in 1..=days {
        if scenario == "nano_cycle" && day == stock_day {
            run.apply_action(PlayerAction::AddShrimp { count: 10 })?;
        }
        let grams = usual_feed_g(&run.engine().full_state().shrimp_params);
        run.apply_action(PlayerAction::Feed { grams })?;
        if day % 7 == 0 {
            run.apply_action(PlayerAction::WaterChangePercent {
                percent: 25.0,
                source_profile_id: water.clone(),
            })?;
        }
        let mut ph_sum = 0.0;
        for _ in 0..24 {
            result.juveniles_hatched += run.engine_mut().step_hour_with_hatches()?;
            let state = run.engine().full_state();
            ph_sum += state.water.ph;
            result.peak_kh = result.peak_kh.max(state.concentrations().kh_d());
        }
        let state = run.engine().full_state();
        result.soil_acidity_meq = state
            .substrate_layers
            .iter()
            .map(|layer| layer.acidity.remaining_meq)
            .sum();
        if result.soil_acidity_meq < 1e-8 && scenario == "bee_tank" {
            result.soil_exhaustion_day.get_or_insert(day);
        }
        if day == stock_day + 41 {
            result.adults_after_six_weeks = state.animal.adult.count;
        }
        result.larvae_hatched += state.animal.saltwater_larvae[0];
        result.larval_losses += u32::from(
            state
                .event_log
                .iter()
                .rev()
                .take_while(|e| e.day == day)
                .any(|e| {
                    e.kind == EventKind::ShrimpLarvaeDied
                        && e.cause_codes
                            .contains(&tank_core::EventCause::SaltwaterRequired)
                }),
        );
        let daily_ph = ph_sum / 24.0;
        result.daily_ph.0 = result.daily_ph.0.min(daily_ph);
        result.daily_ph.1 = result.daily_ph.1.max(daily_ph);
    }
    let end = run.engine().full_state();
    result.adults = end.animal.adult.count;
    result.total = end.animal.total_count();
    run.finish()?;
    Ok(result)
}

#[test]
fn caridina_acceptance_matrix() -> Result<(), Box<dyn std::error::Error>> {
    let mut failures = Vec::new();
    for seed in SEEDS {
        let bee = caridina_care(seed, "bee_tank", BEE, None, 180)?;
        let cardinal = caridina_care(seed, "sulawesi_tank", CARDINAL, None, 180)?;
        for (scenario, species, water, result) in [
            ("bee_tank", BEE, None, Some(&bee)),
            ("bee_tank", "caridina_mariae", None, None),
            ("sulawesi_tank", CARDINAL, None, Some(&cardinal)),
            ("bee_tank", BEE, Some("hard_shrimp"), None),
            ("sulawesi_tank", BEE, None, None),
            ("bee_tank", CARDINAL, None, None),
            ("nano_cycle", NEO, None, None),
            ("medium_planted", NEO, None, None),
            ("warm_room", NEO, None, None),
            ("nano_cycle", AMANO, None, None),
            ("medium_planted", AMANO, None, None),
            ("warm_room", AMANO, None, None),
        ] {
            let observed;
            let actual = if let Some(result) = result {
                result
            } else {
                observed = caridina_care(seed, scenario, species, water, 180)?;
                &observed
            };
            let ph_in = |min, max| actual.daily_ph.0 >= min && actual.daily_ph.1 <= max;
            let holds = match (scenario, species, water) {
                ("bee_tank", BEE | "caridina_mariae", None) => {
                    actual.total > 10
                        && actual.juveniles_hatched > 0
                        && ph_in(5.8, 6.8)
                        && actual.peak_kh < 2.0
                }
                ("sulawesi_tank", CARDINAL, _) => {
                    actual.total >= 10
                        && actual.juveniles_hatched < bee.juveniles_hatched
                        && ph_in(7.6, 8.5)
                }
                ("bee_tank", BEE, Some(_)) => {
                    actual.juveniles_hatched * 2 < bee.juveniles_hatched
                        && actual
                            .unsuitable
                            .iter()
                            .any(|reason| reason.starts_with("KH"))
                }
                ("sulawesi_tank", BEE, _) | ("bee_tank", CARDINAL, _) => {
                    actual.total < 10 && !actual.unsuitable.is_empty()
                }
                (_, AMANO, _) => {
                    actual.adults > 0
                        && actual.larvae_hatched > 0
                        && actual.larval_losses > 0
                        && actual.juveniles_hatched == 0
                }
                _ => {
                    let initial = if scenario == "warm_room" { 5 } else { 10 };
                    actual.total >= initial && actual.juveniles_hatched > 0
                }
            };
            let label = format!("{scenario}/{species}/{water:?}/{seed}");
            eprintln!("M18 {label} {actual:?}");
            if !holds {
                failures.push(label);
            }
        }
    }
    assert!(failures.is_empty(), "failed M18 rows: {failures:?}");
    Ok(())
}

/// Two species never meet the same luck on one seed, so the rules that compare their numbers are
/// judged on eight fixed seeds. The seeds were chosen before their results were seen.
#[test]
fn caridina_rules_between_species_hold_on_average() {
    const COMPARED_SEEDS: std::ops::RangeInclusive<u64> = 1..=8;
    let counts = |scenario, species, days, count: fn(&CaridinaOutcome) -> u32| -> Vec<u32> {
        std::thread::scope(|scope| {
            let runs: Vec<_> = COMPARED_SEEDS
                .map(|seed| {
                    scope.spawn(move || {
                        count(&caridina_care(seed, scenario, species, None, days).unwrap())
                    })
                })
                .collect();
            runs.into_iter().map(|run| run.join().unwrap()).collect()
        })
    };
    let mut failures = Vec::new();
    let mut check = |label: &str, fewer: Vec<u32>, more: Vec<u32>| {
        let [low, high] = [&fewer, &more].map(|counts| counts.iter().sum::<u32>());
        eprintln!("M19 {label}: {fewer:?} against {more:?}, sums {low} and {high}");
        if low > high {
            failures.push(label.to_owned());
        }
    };
    // The nano tank is stocked on day 60, so six weeks end on day 101 there.
    for (scenario, days) in [
        ("nano_cycle", 101),
        ("medium_planted", 42),
        ("warm_room", 42),
    ] {
        let [neo, amano] =
            [NEO, AMANO].map(|id| counts(scenario, id, days, |end| end.adults_after_six_weeks));
        assert!(neo.iter().all(|&adults| adults > 0), "{scenario}: {neo:?}");
        check(scenario, neo, amano);
    }
    assert!(failures.is_empty(), "failed on average: {failures:?}");

    // Cardinals carry 8 to 14 eggs (von Rintelen and Cai 2009), bee shrimp mostly 20 to 30 by breeders. Until
    // day 90 all young are those of the first shrimp, so on any seed fewer cardinals hatch. No source
    // says which colony stays smaller (docs/REALISM_M26.md#cardinals-and-bee-shrimp).
    let cardinal = counts("sulawesi_tank", CARDINAL, 90, |end| end.juveniles_hatched);
    let bee = counts("bee_tank", BEE, 90, |end| end.juveniles_hatched);
    assert!(
        cardinal.iter().max() < bee.iter().min(),
        "hatched by day 90: {cardinal:?} cardinals, {bee:?} bee shrimp"
    );
}
