use tank_core::{
    Engine, EventCause, EventKind, EventSeverity, GlassPane, GlassPart, PlayerAction, SaveFile,
    SimError, SimEvent, SimSeed, SimulationEngine, MAX_SIMULATION_DAY,
};
use tank_scenarios::{seeded_state_with_full_overrides, startup_defaults_for_scenario};
use tank_web::{
    action::ActionKind,
    history::{History, Reading},
    model::Tank,
    scene::Scene,
};

#[test]
fn builds_and_checks_care_actions() {
    use ActionKind::*;
    assert_eq!(
        WaterChange
            .build(
                "25",
                "hard_shrimp",
                false,
                (GlassPane::Front, GlassPart::Whole)
            )
            .unwrap(),
        PlayerAction::WaterChangePercent {
            percent: 25.0,
            source_profile_id: "hard_shrimp".into()
        }
    );
    assert_eq!(
        Aeration
            .build("0.4", "", false, (GlassPane::Front, GlassPart::Whole))
            .unwrap(),
        PlayerAction::ChangeAeration {
            enabled: false,
            intensity: 0.4
        }
    );
    let options = startup_defaults_for_scenario("nano_cycle").unwrap();
    let tank = Tank::start("nano_cycle", SimSeed(1), options).unwrap();
    for kind in ActionKind::ALL {
        assert!(
            kind.build(
                &kind.opening(tank.equipment()),
                "moderate",
                true,
                (GlassPane::Left, GlassPart::Whole)
            )
            .is_ok(),
            "{}",
            kind.label()
        );
    }
    for (kind, input) in [
        (Feed, "101"),
        (AddShrimp, "1.5"),
        (Heater, "0"),
        (Ambient, "41"),
        (Photoperiod, "NaN"),
        (WaterChange, "-1"),
        (CleanGlass, "1.1"),
        (FilterFlow, "20.1"),
    ] {
        assert!(
            kind.build(input, "moderate", true, (GlassPane::Left, GlassPart::Whole))
                .is_err(),
            "{}",
            kind.label()
        );
    }
}

#[test]
fn sliced_steps_match_native_after_reloading_queued_care() {
    let seed = SimSeed(42);
    let options = startup_defaults_for_scenario("nano_cycle").unwrap();
    let state = seeded_state_with_full_overrides(seed, "nano_cycle", options.clone()).unwrap();
    let mut native = Engine::from_parts(state, vec![]);
    let mut tank = Tank::start("nano_cycle", seed, options).unwrap();
    let feed = PlayerAction::Feed { grams: 0.2 };
    native.apply_action(feed.clone()).unwrap();
    tank.queue(feed).unwrap();
    assert!(tank.queue(PlayerAction::RemoveShrimp { count: 1 }).is_err());
    let mut tank = Tank::load(&tank.save().unwrap()).unwrap();
    tank.schedule(25).unwrap();
    tank.advance_slice(|| false).unwrap();
    assert_eq!(tank.remaining(), 25);
    // The hour that feeds ends its slice, so the food is drawn at its fullest.
    tank.advance_slice(|| true).unwrap();
    assert_eq!((tank.snapshot().hour, tank.remaining()), (1, 24));
    assert_eq!(Scene::new(&tank).fed, 1.0);
    let mut checks = 0;
    tank.advance_slice(|| {
        checks += 1;
        checks <= 2
    })
    .unwrap();
    assert_eq!(tank.snapshot().hour, 3);
    assert_eq!(tank.remaining(), 22);
    let cue = Scene::new(&tank).fed;
    assert_eq!(cue, 1.0 - 2.0 / 6.0);
    assert_eq!(
        Scene::new(&Tank::load(&tank.save().unwrap()).unwrap()).fed,
        cue
    );

    tank.advance_slice(|| true).unwrap();
    native.step_hours(25).unwrap();
    assert_eq!(tank.remaining(), 0);
    assert_eq!(
        tank.save().unwrap(),
        SaveFile::from_engine(&native).unwrap().to_json().unwrap()
    );
}

#[test]
fn a_slice_ends_on_each_hour_with_a_care_cue() {
    let options = startup_defaults_for_scenario("nano_cycle").unwrap();
    let change = PlayerAction::WaterChangePercent {
        percent: 25.0,
        source_profile_id: "moderate".into(),
    };
    for (action, cues) in [
        (PlayerAction::Feed { grams: 0.02 }, (1.0, 0.0)),
        (change, (0.0, 1.0)),
    ] {
        let mut tank = Tank::start("nano_cycle", SimSeed(42), options.clone()).unwrap();
        tank.queue(action).unwrap();
        tank.schedule(168).unwrap();
        tank.advance_slice(|| true).unwrap();
        assert_eq!((tank.snapshot().hour, tank.remaining()), (1, 167));
        let scene = Scene::new(&tank);
        assert_eq!((scene.fed, scene.water_changed), cues);
        tank.advance_slice(|| true).unwrap();
        assert_eq!(tank.remaining(), 0, "the rest of the batch runs at once");
    }

    // Care that draws no cue does not hold time back.
    let mut tank = Tank::start("nano_cycle", SimSeed(42), options).unwrap();
    tank.queue(PlayerAction::AddShrimp { count: 5 }).unwrap();
    tank.queue(PlayerAction::Feed { grams: 0.0 }).unwrap();
    tank.schedule(24).unwrap();
    tank.advance_slice(|| true).unwrap();
    assert_eq!(tank.remaining(), 0);
}

#[test]
fn browser_keeps_more_than_64_pending_actions() {
    let options = startup_defaults_for_scenario("nano_cycle").unwrap();
    let state = seeded_state_with_full_overrides(SimSeed(15), "nano_cycle", options).unwrap();
    let action = PlayerAction::ChangePhotoperiod { hours: 8.0 };
    let mut native = Engine::from_parts(state, vec![]);
    for _ in 0..65 {
        native.apply_action(action.clone()).unwrap();
    }
    let save = SaveFile::from_engine(&native).unwrap();
    let mut tank = Tank::load(&save.to_json_pretty().unwrap()).unwrap();
    assert_eq!(tank.save().unwrap(), save.to_json().unwrap());
    let extra = PlayerAction::ChangePhotoperiod { hours: 9.0 };
    tank.queue(extra.clone()).unwrap();
    native.apply_action(extra).unwrap();
    assert_eq!(
        tank.save().unwrap(),
        SaveFile::from_engine(&native).unwrap().to_json().unwrap()
    );
    tank.schedule(1).unwrap();
    tank.advance_slice(|| true).unwrap();
    native.step_hours(1).unwrap();
    assert_eq!(
        tank.save().unwrap(),
        SaveFile::from_engine(&native).unwrap().to_json().unwrap()
    );
}

#[test]
fn batches_use_the_final_hours_before_the_clock_stops() {
    let options = startup_defaults_for_scenario("nano_cycle").unwrap();
    let mut state = seeded_state_with_full_overrides(SimSeed(42), "nano_cycle", options).unwrap();
    state.environment.day = MAX_SIMULATION_DAY;
    state.environment.hour_of_day = 13;
    let json = SaveFile::new(state, vec![]).to_json_pretty().unwrap();
    for hours in [24, 168] {
        let mut tank = Tank::load(&json).unwrap();
        tank.schedule(hours).unwrap();
        assert_eq!(tank.remaining(), 10);
        tank.advance_slice(|| true).unwrap();
        assert_eq!(tank.snapshot().day, MAX_SIMULATION_DAY);
        assert_eq!(tank.snapshot().hour, 23);
        assert_eq!(tank.remaining(), 0);
        assert_eq!(tank.schedule(1), Err(SimError::ClockExhausted));
    }
}

#[test]
fn history_keeps_endpoints_and_bounded_order_through_360_days() {
    let start = Reading {
        hour: 37,
        nitrogen: [0.0; 3],
        ph: 7.0,
        temperature: 24.0,
        shrimp: 5.0,
        ..Reading::default()
    };
    let end = start.hour + 360 * 24 + 1;
    let mut history = History::new(start);
    for hour in start.hour + 1..=end {
        history.record(Reading { hour, ..start });
        assert!(history.points().count() <= 960);
    }
    let hours: Vec<_> = history.points().map(|point| point.hour).collect();
    assert_eq!(hours.first(), Some(&start.hour));
    assert_eq!(hours.last(), Some(&end));
    assert!(hours.len() >= 480);
    assert!(hours
        .windows(2)
        .all(|pair| pair[0] < pair[1] && pair[1] - pair[0] <= (end - start.hour) / 100));
}

#[test]
fn a_loaded_hatch_event_ahead_of_the_clock_is_not_counted_again() {
    let options = startup_defaults_for_scenario("medium_planted").unwrap();
    let mut tank = Tank::start("medium_planted", SimSeed(7), options).unwrap();
    tank.step_hour().unwrap();
    let mut save = SaveFile::from_json(&tank.save().unwrap()).unwrap();
    let (day, hour) = (
        save.state.environment.day,
        save.state.environment.hour_of_day,
    );
    assert!(hour < 20, "the event must be later the same day");
    save.state.event_log.push(SimEvent::new(
        day,
        hour + 3,
        EventSeverity::Info,
        EventKind::ShrimpHatched,
        vec![EventCause::RoutineAction],
        "1 clutch(es) hatched into 20 juvenile(s)".to_owned(),
    ));
    let mut tank = Tank::load(&save.to_json().unwrap()).unwrap();
    let living = tank.snapshot().total_shrimp_count;
    for _ in 0..6 {
        tank.step_hour().unwrap();
    }
    assert_eq!(
        tank.snapshot().day,
        day,
        "no daily mortality in these hours"
    );
    assert_eq!(tank.snapshot().total_shrimp_count, living);
    assert_eq!(
        tank.deaths(),
        &[],
        "a hatch from before the load is not a birth now"
    );
}

#[test]
fn applied_care_stays_visible_after_event_log_eviction() {
    use tank_web::scene::{Scene, CARE_CUE_HOURS};

    let options = startup_defaults_for_scenario("nano_cycle").unwrap();
    let mut tank = Tank::start("nano_cycle", SimSeed(42), options).unwrap();
    tank.queue(PlayerAction::Feed { grams: 0.2 }).unwrap();
    tank.queue(PlayerAction::WaterChangePercent {
        percent: 25.0,
        source_profile_id: "moderate".into(),
    })
    .unwrap();
    for _ in 0..200 {
        tank.queue(PlayerAction::TrimPlantsAndRemove { fraction: 0.0 })
            .unwrap();
    }
    assert_eq!(Scene::new(&tank).fed, 0.0);
    tank.step_hour().unwrap();
    assert!(tank
        .events()
        .iter()
        .all(|event| !matches!(event.kind, EventKind::Feeding | EventKind::WaterChanged)));
    let mut fork = tank.fork();
    for elapsed in 0..=CARE_CUE_HOURS {
        let scene = Scene::new(&fork);
        let remaining = 1.0 - elapsed as f32 / CARE_CUE_HOURS as f32;
        assert_eq!((scene.fed, scene.water_changed), (remaining, remaining));
        fork.step_hour().unwrap();
    }
}

/// Ramps whose edges are expressions. Each rises for every value that its names take: widths are
/// above zero, and the bare pairs are arguments, checked as numbers where a skin gives them.
const RISING: [&str; 21] = [
    "a, b",
    "lo, hi",
    "from, to",
    "r * .55, r",
    "r * .7, r * 1.3",
    "h * .5, h * 1.4",
    "h * .65, h * 1.35",
    "h * .7, h * 1.3",
    "thick * .75, thick * 1.25",
    "cover - .10, cover + .10",
    "share - .12, share + .12",
    "top - .5, top + .35",
    "a - soft, a + soft",
    "b - soft, b + soft",
    "a - .006, a + .006",
    "b - .006, b + .006",
    "a - .03, a + .03",
    "b - .03, b + .03",
    "b - .025, b + .025",
    "b - .04, b + .04",
    "a - .04, a + .04",
];

/// GLSL leaves `smoothstep` undefined unless its first edge is below its second.
#[test]
fn shader_ramps_rise() {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/www/tank");
    let mut ramps = 0;
    for file in std::fs::read_dir(folder).unwrap() {
        let path = file.unwrap().path();
        let text = std::fs::read_to_string(&path).unwrap();
        // In a shader `smoothstep(a, b, …)`, in the skins `['smoothstep', a, b, …]`. The number says
        // how many arguments stand before the edges.
        for (call, before) in [
            ("smoothstep", 0),
            ("'fall'", 0),
            ("'along'", 0),
            ("'until'", 0),
            ("'hem'", 0),
            ("'worn'", 2),
            ("'cloud'", 2),
            ("'fleck'", 2),
        ] {
            for rest in text.split(call).skip(1) {
                let mut edges = rest
                    .trim_start_matches(['(', '\'', ',', ' '])
                    .split([',', ']', ')']);
                let mut edge = || edges.next().unwrap_or_default().trim();
                for _ in 0..before {
                    edge();
                }
                let [low, high] = [edge(), edge()];
                let rises = match (low.parse::<f64>(), high.parse::<f64>()) {
                    (Ok(low), Ok(high)) => low < high,
                    _ => RISING.contains(&format!("{low}, {high}").as_str()),
                };
                assert!(rises, "{call} {low}, {high} in {}", path.display());
                ramps += 1;
            }
        }
    }
    assert!(ramps > 60, "{ramps}");
}
