use tank_core::{
    Engine, OrganicMass, PlayerAction, SaveFile, SimSeed, SimulationEngine, TankState, MAX_SHRIMP,
    MAX_SIMULATION_DAY,
};
use tank_scenarios::{seeded_state_with_full_overrides, startup_defaults_for_scenario};
use tank_web::{
    action::ActionKind,
    compare::{self, Comparison, Loaded, Metric, Rule, CSV_HEADER},
    model::Tank,
    quick::{preferred_source, QuickAction},
    scene::Scene,
};

const FEED: PlayerAction = PlayerAction::Feed { grams: 0.2 };

fn water_change(percent: f64) -> PlayerAction {
    PlayerAction::WaterChangePercent {
        percent,
        source_profile_id: "moderate".into(),
    }
}

fn stocked(seed: u64) -> (Tank, Engine) {
    let mut options = startup_defaults_for_scenario("medium_planted").unwrap();
    options.initial_adult_shrimp_count = Some(20);
    let state = seeded_state_with_full_overrides(SimSeed(seed), "medium_planted", options.clone());
    let tank = Tank::start("medium_planted", SimSeed(seed), options).unwrap();
    (tank, Engine::from_parts(state.unwrap(), vec![]))
}

fn save(comparison: &Comparison, side: usize) -> String {
    comparison.sides()[side].tank().save().unwrap()
}

fn run(comparison: &mut Comparison, hours: u32) {
    comparison.schedule(hours).unwrap();
    assert!(comparison.advance_slice(|| true).is_empty());
    assert_eq!(comparison.remaining(), 0);
}

#[test]
fn sides_start_identical_and_step_in_lockstep() {
    let (mut tank, mut native) = stocked(7);
    tank.queue(FEED).unwrap();
    native.apply_action(FEED).unwrap();
    tank.schedule(10).unwrap();
    while tank.remaining() > 0 {
        tank.advance_slice(|| true).unwrap();
    }
    native.step_hours(10).unwrap();
    tank.queue(FEED).unwrap();
    native.apply_action(FEED).unwrap();
    let mut comparison = Comparison::fork(&tank);
    for side in 0..2 {
        assert_eq!(save(&comparison, side), tank.save().unwrap());
    }

    comparison.schedule(30).unwrap();
    let mut checks = 0;
    assert!(comparison
        .advance_slice(|| {
            checks += 1;
            checks <= 7
        })
        .is_empty());
    let hours = comparison.sides().each_ref().map(|side| side.tank().hour());
    assert_eq!(hours, [14, 13]);
    assert!(!comparison.synchronized());
    let Err(message) = comparison.save() else {
        panic!("saved sides an hour apart")
    };
    assert_eq!(message, "Running sides must be at the same hour.");
    comparison.cancel();
    assert_eq!(comparison.remaining(), 1);
    comparison.advance_slice(|| true);
    assert_eq!(comparison.sides()[1].tank().hour(), 14);
    assert!(comparison.synchronized());
    assert!(matches!(
        compare::load(&comparison.save().unwrap()),
        Ok(Loaded::Comparison(_))
    ));

    run(&mut comparison, 30);
    native.step_hours(34).unwrap();
    let native = SaveFile::from_engine(&native).unwrap().to_json().unwrap();
    assert_eq!(save(&comparison, 0), native);
    assert_eq!(save(&comparison, 1), native);
}

#[test]
fn rules_follow_one_off_actions_in_list_order() {
    let rule = Rule::new(water_change(30.0), "7", "9", 1).unwrap();
    let due: Vec<_> = (0..16).filter(|&day| rule.due(day, 9)).collect();
    assert_eq!(due, [1, 8, 15]);
    assert!(!rule.due(8, 10));
    for (every, hour) in [("0", "9"), ("366", "9"), ("7", "24"), ("x", "9")] {
        assert!(Rule::new(FEED, every, hour, 0).is_err());
    }
    assert_eq!(
        rule.describe(),
        "Water change 30 % · moderate · weekly at 09:00 from day 1"
    );

    let (tank, mut native) = stocked(3);
    let mut comparison = Comparison::fork(&tank);
    let b = comparison.side_mut(1).unwrap();
    b.rules = vec![
        Rule::new(water_change(30.0), "1", "2", 0).unwrap(),
        Rule::new(FEED, "1", "2", 0).unwrap(),
    ];
    run(&mut comparison, 2);
    comparison.side_mut(1).unwrap().queue(FEED).unwrap();
    run(&mut comparison, 25);
    let [a, b] = comparison
        .sides()
        .each_ref()
        .map(|side| Scene::new(side.tank()));
    assert_eq!((a.fed, a.water_changed), (0.0, 0.0));
    assert_eq!((b.fed, b.water_changed), (1.0, 1.0));

    native.step_hours(2).unwrap();
    for action in [FEED, water_change(30.0), FEED] {
        native.apply_action(action).unwrap();
    }
    native.step_hours(24).unwrap();
    for action in [water_change(30.0), FEED] {
        native.apply_action(action).unwrap();
    }
    native.step_hours(1).unwrap();
    assert_eq!(
        save(&comparison, 1),
        SaveFile::from_engine(&native).unwrap().to_json().unwrap()
    );
    let markers: Vec<_> = comparison.sides()[1]
        .markers()
        .iter()
        .map(|marker| (marker.hour, marker.kind))
        .collect();
    use ActionKind::{Feed, WaterChange};
    assert_eq!(
        markers,
        [
            (2, Feed),
            (2, WaterChange),
            (2, Feed),
            (26, WaterChange),
            (26, Feed)
        ]
    );
    assert!(comparison.sides()[0].markers().is_empty());

    // A water change from a source the side's tank lacks would stop it when due.
    let spring = PlayerAction::WaterChangePercent {
        percent: 30.0,
        source_profile_id: "spring".into(),
    };
    let b = comparison.side_mut(1).unwrap();
    let rule = Rule::new(spring, "7", "0", 0).unwrap();
    assert!(b.add_rule(rule.clone()).is_err());
    assert!(b.replace_rule(0, rule).is_err());
    // Nor are there other rules, sides or days than these.
    let meal = Rule::new(FEED, "1", "2", 0).unwrap();
    assert!(b.replace_rule(2, meal.clone()).is_err());
    let never = Rule {
        every_days: 0,
        ..meal
    };
    assert!(b.replace_rule(0, never.clone()).is_err());
    assert!(b.add_rule(never).is_err());
    assert_eq!(b.rules.len(), 2);
    assert!(comparison.side_mut(2).is_err() && !comparison.is_behind(2));
    assert!(comparison.keep(2).is_none());
}

#[test]
fn failed_side_stops_while_the_other_continues() {
    let (tank, _) = stocked(5);
    let mut comparison = Comparison::fork(&tank);
    comparison.side_mut(0).unwrap().rules = vec![
        Rule::new(FEED, "1", "3", 0).unwrap(),
        Rule::new(PlayerAction::RemoveShrimp { count: 500 }, "1", "3", 0).unwrap(),
    ];
    run(&mut comparison, 3);
    let one_off = PlayerAction::SiphonDetritus { fraction: 0.5 };
    comparison
        .side_mut(0)
        .unwrap()
        .queue(one_off.clone())
        .unwrap();
    comparison.schedule(7).unwrap();
    let stopped = comparison.advance_slice(|| true);
    assert_eq!(stopped.len(), 1);
    assert!(stopped[0].starts_with("A stopped: rule 2 (Remove shrimp) failed on day 0 at 03:00"));
    assert!(comparison.side_mut(0).unwrap().queue(FEED).is_err());
    // The earlier rule's Feed from that hour is not left queued.
    assert_eq!(comparison.sides()[0].tank().queued_actions(), [one_off]);
    run(&mut comparison, 10);
    let hours = comparison.sides().each_ref().map(|side| side.tank().hour());
    assert_eq!(hours, [3, 20]);
    let saved = comparison.save().unwrap();
    let Ok(Loaded::Comparison(loaded)) = compare::load(&saved) else {
        panic!("comparison did not load")
    };
    assert_eq!(loaded.save().unwrap(), saved);
    let kept = loaded.keep(1).unwrap();
    assert_eq!(kept.save().unwrap(), save(&comparison, 1));

    // An hour that fails after its rules queue also keeps only the one-off actions.
    let mut state = TankState::new(SimSeed(15));
    state.process_params.fine_detritus_dissolution_rate_per_hour = 0.0;
    state.process_params.litter_dissolution_rate_per_hour = 0.0;
    state.process_params.feed_leach_rate_per_hour = 1.0;
    state.detritus.fine_detritus = OrganicMass::from_nc(0.0, 999_950_000.0);
    let tank = Tank::load(&SaveFile::new(state, vec![]).to_json().unwrap()).unwrap();
    let mut comparison = Comparison::fork(&tank);
    let meal = PlayerAction::Feed { grams: 100.0 };
    comparison.side_mut(0).unwrap().rules = vec![Rule::new(meal, "1", "0", 0).unwrap()];
    comparison.side_mut(0).unwrap().queue(FEED).unwrap();
    comparison.schedule(1).unwrap();
    let stopped = comparison.advance_slice(|| true);
    assert_eq!(stopped.len(), 1);
    assert!(stopped[0].starts_with("A stopped: invariant violation"));
    let [a, b] = comparison.sides();
    assert_eq!(a.tank().queued_actions(), [FEED]);
    assert_eq!(Scene::new(a.tank()).fed, 0.0);
    assert!(a.markers().is_empty());
    assert_eq!([a.tank().hour(), b.tank().hour()], [0, 1]);
    assert_eq!(comparison.keep(0).unwrap().save().unwrap(), {
        let mut single = tank.fork();
        single.queue(FEED).unwrap();
        single.save().unwrap()
    });
}

#[test]
fn comparison_save_round_trips_and_rejects_bad_files() {
    let (tank, _) = stocked(11);
    let mut comparison = Comparison::fork(&tank);
    comparison.side_mut(0).unwrap().name = "Weekly".into();
    comparison.side_mut(1).unwrap().rules =
        vec![Rule::new(water_change(30.0), "7", "0", 0).unwrap()];
    run(&mut comparison, 30);
    comparison.side_mut(1).unwrap().queue(FEED).unwrap();
    let saved = comparison.save().unwrap();
    let Ok(Loaded::Comparison(mut loaded)) = compare::load(&saved) else {
        panic!("comparison did not load")
    };
    assert_eq!(loaded.save().unwrap(), saved);
    assert_eq!(loaded.start_hour(), 0);
    assert_eq!(loaded.sides()[0].name, "Weekly");
    for side in [&mut comparison, &mut loaded] {
        run(side, 200);
    }
    assert_eq!(loaded.save().unwrap(), comparison.save().unwrap());
    assert!(matches!(
        compare::load(&tank.save().unwrap()),
        Ok(Loaded::Tank(_))
    ));

    // Only the comparison wrapper's own fields mark a comparison, not `format` alone.
    for format in ["custom".into(), 19.into(), "tank-comparison".into()] {
        let mut single: serde_json::Value = serde_json::from_str(&tank.save().unwrap()).unwrap();
        single["format"] = format;
        assert!(matches!(
            compare::load(&single.to_string()),
            Ok(Loaded::Tank(_))
        ));
    }

    let clock_hours = (u64::from(MAX_SIMULATION_DAY) + 1) * 24;
    let max_count = u64::from(MAX_SHRIMP) * clock_hours;
    let (max_water, max_food) = (1.0e9 * clock_hours as f64, 1.0e6 * clock_hours as f64);
    let mut misaligned: serde_json::Value = serde_json::from_str(&saved).unwrap();
    misaligned["sides"][1]["save"] = serde_json::from_str(&tank.save().unwrap()).unwrap();
    for (pointer, value, error) in [
        ("/version", 2.into(), "version 1"),
        ("/sides/0/name", "".into(), "names have"),
        ("/sides/1/rules/0/every_days", 0.into(), "1 to 365"),
        ("/sides/0/totals/min_ph", (-1.0).into(), "finite"),
        (
            "/sides/0/totals/shrimp_entrants",
            u64::MAX.into(),
            "at most",
        ),
        (
            "/sides/1/totals/shrimp_hatched",
            (max_count + 1).into(),
            "at most",
        ),
        (
            "/sides/1/totals/shrimp_removed",
            (max_count + 1).into(),
            "at most",
        ),
        ("/sides/0/totals/water_changed_l", 1e300.into(), "exceed"),
        ("/sides/1/totals/food_added_g", 1e300.into(), "exceed"),
        (
            "/sides/1/rules/0/action/WaterChangePercent/source_profile_id",
            "spring".into(),
            "Side B: rule 1: Water source `spring` is not in this tank.",
        ),
        ("/start_hour", 1000.into(), "older than"),
    ] {
        let mut file: serde_json::Value = serde_json::from_str(&saved).unwrap();
        *file.pointer_mut(pointer).unwrap() = value;
        let Err(message) = compare::load(&file.to_string()) else {
            panic!("{pointer} loaded")
        };
        assert!(message.contains(error), "{pointer}: {message}");
    }
    // Totals at their limit stay there and keep the summary's arithmetic in range.
    let mut full: serde_json::Value = serde_json::from_str(&saved).unwrap();
    for counter in ["shrimp_entrants", "shrimp_hatched", "shrimp_removed"] {
        full["sides"][0]["totals"][counter] = max_count.into();
    }
    full["sides"][1]["totals"]["water_changed_l"] = max_water.into();
    full["sides"][1]["totals"]["food_added_g"] = max_food.into();
    let Ok(Loaded::Comparison(mut full)) = compare::load(&full.to_string()) else {
        panic!("totals at their limit did not load")
    };
    full.side_mut(0)
        .unwrap()
        .queue(PlayerAction::AddShrimp { count: 5 })
        .unwrap();
    full.side_mut(0)
        .unwrap()
        .queue(PlayerAction::RemoveShrimp { count: 5 })
        .unwrap();
    full.side_mut(1).unwrap().queue(FEED).unwrap();
    full.side_mut(1).unwrap().queue(water_change(10.0)).unwrap();
    run(&mut full, 2);
    let [a, b] = full.sides();
    assert_eq!(a.totals().shrimp_entrants, max_count);
    assert_eq!(a.totals().shrimp_removed, max_count);
    assert_eq!(b.totals().water_changed_l, max_water);
    assert_eq!(b.totals().food_added_g, max_food);
    assert!(a.metric(Metric::Survival).unwrap() > 0.0);
    // The app reopens every file it writes, counters at their limit included.
    let saved_full = full.save().unwrap();
    let Ok(Loaded::Comparison(reloaded)) = compare::load(&saved_full) else {
        panic!("a saved comparison with full counters did not reopen")
    };
    assert_eq!(reloaded.save().unwrap(), saved_full);

    let Err(message) = compare::load(&misaligned.to_string()) else {
        panic!("misaligned sides loaded")
    };
    assert_eq!(message, "Running sides must be at the same hour.");
}

#[test]
fn a_kept_side_offers_its_own_source_water() {
    let (tank, _) = stocked(5);
    let mut file: serde_json::Value =
        serde_json::from_str(&Comparison::fork(&tank).save().unwrap()).unwrap();
    let catalog = file["sides"][1]["save"]["state"]["source_water_catalog"]
        .as_object_mut()
        .unwrap();
    let mut spring = catalog.remove("moderate").unwrap();
    spring["id"] = "spring".into();
    catalog.clear();
    catalog.insert("spring".into(), spring);
    let Ok(Loaded::Comparison(comparison)) = compare::load(&file.to_string()) else {
        panic!("sides with different source water did not load")
    };
    // Side A offers the selected water, so keeping A keeps the selection.
    let selected = "hard_shrimp";
    let kept_a = comparison.sides()[0].tank();
    assert_eq!(preferred_source(Some(selected), kept_a.sources()), selected);
    assert_eq!(
        preferred_source(Some("no such water"), kept_a.sources()),
        "moderate"
    );
    // Side B does not, so keeping B selects water that it has.
    let mut kept = comparison.keep(1).unwrap();
    assert!(kept
        .queue_quick(QuickAction::WaterChange, selected)
        .is_err());
    let source = preferred_source(Some(selected), kept.sources()).to_owned();
    assert_eq!(source, "spring");
    kept.queue_quick(QuickAction::WaterChange, &source).unwrap();
    kept.step_hour().unwrap();
}

#[test]
fn summary_and_csv_follow_a_known_run() {
    let (tank, mut native) = stocked(42);
    let volume = tank.snapshot().water_volume_l;
    let mut comparison = Comparison::fork(&tank);
    // Without food no female lays in time.
    let meal = PlayerAction::Feed { grams: 0.02 };
    comparison.side_mut(0).unwrap().rules = vec![Rule::new(meal.clone(), "1", "8", 0).unwrap()];
    comparison.side_mut(1).unwrap().rules = vec![
        Rule::new(water_change(30.0), "7", "0", 0).unwrap(),
        Rule::new(PlayerAction::Feed { grams: 0.05 }, "1", "8", 0).unwrap(),
    ];
    comparison
        .side_mut(1)
        .unwrap()
        .queue(PlayerAction::RemoveShrimp { count: 2 })
        .unwrap();
    let mut peak_nitrite = [0.0f64; 2];
    let mut expected_hatches = 0u64;
    for hour in 0..30 * 24 {
        if hour % 24 == 8 {
            native.apply_action(meal.clone()).unwrap();
        }
        expected_hatches += u64::from(native.step_hour_counted().unwrap().hatched);
        run(&mut comparison, 1);
        for (peak, side) in peak_nitrite.iter_mut().zip(comparison.sides()) {
            *peak = peak.max(side.tank().snapshot().nitrite_mg_n_per_l);
        }
    }
    let [a, b] = comparison.sides();
    let value = |side: &compare::Side, metric| side.metric(metric).unwrap();
    assert_eq!(value(a, Metric::WaterChanged), 0.0);
    assert!((value(b, Metric::WaterChanged) / (5.0 * 0.3 * volume) - 1.0).abs() < 0.01);
    assert!((value(b, Metric::FoodAdded) - 30.0 * 0.05).abs() < 1e-9);
    assert_eq!(
        value(a, Metric::PeakNitrite),
        peak_nitrite[0].max(tank.snapshot().nitrite_mg_n_per_l)
    );
    assert_ne!(
        value(b, Metric::FinalNitrate),
        value(a, Metric::FinalNitrate)
    );
    assert_eq!(b.totals().shrimp_removed, 2);
    assert!(expected_hatches > 0, "a clutch hatches on day 21");
    assert_eq!(a.totals().shrimp_hatched, expected_hatches);
    for side in [a, b] {
        let view = side.tank().snapshot();
        let totals = side.totals();
        assert_eq!(totals.shrimp_entrants, 20);
        let survival = (view.total_shrimp_count as f64 + totals.shrimp_removed as f64) * 100.0
            / (20 + totals.shrimp_hatched) as f64;
        assert_eq!(value(side, Metric::Survival), survival);
        assert_eq!(
            value(side, Metric::Juveniles),
            f64::from(view.juveniles_count)
        );
        assert!(value(side, Metric::PhRange) > 0.0);
        assert!(value(side, Metric::MinDo) <= view.do_mg_l);
    }

    let csv = comparison.csv();
    let rows: Vec<_> = csv.lines().collect();
    assert_eq!(format!("{}\n", rows[0]), CSV_HEADER);
    assert_eq!(rows.len(), 1 + 2 * (30 * 24 + 1));
    assert!(rows[1].starts_with("0,0,A,") && rows[2].starts_with("0,0,B,"));
    assert!(rows.last().unwrap().starts_with("720,30,B,"));
    let columns = CSV_HEADER.split(',').count();
    assert!(rows.iter().all(|row| row.split(',').count() == columns));
}
