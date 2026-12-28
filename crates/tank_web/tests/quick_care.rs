use tank_core::{GlassPane, GlassPart, PlayerAction, SimSeed};
use tank_scenarios::startup_defaults_for_scenario;
use tank_web::{
    action::ActionKind,
    compare::Comparison,
    model::Tank,
    quick::{Flow, QuickAction, QuickResult},
    scene::Scene,
};

fn tank(scenario: &str) -> Tank {
    let options = startup_defaults_for_scenario(scenario).unwrap();
    Tank::start(scenario, SimSeed(15), options).unwrap()
}

fn queue(tank: &mut Tank, actions: &[PlayerAction]) {
    for action in actions {
        tank.queue(action.clone()).unwrap();
    }
}

/// Tap `quick`, which must take its last tap back.
fn untap(tank: &mut Tank, quick: QuickAction) {
    assert_eq!(tank.queue_quick(quick, ""), Ok(QuickResult::TakenBack));
}

fn status(tank: &Tank) -> String {
    tank.equipment()
        .status(&tank.planned_equipment(), tank.hour() as f64 * 3_600.0)
}

/// Tap `quick` and return what that one tap queued, before running it.
fn tap(tank: &mut Tank, quick: QuickAction) -> Vec<PlayerAction> {
    let before = tank.queued_actions().len();
    assert_eq!(tank.queue_quick(quick, "moderate"), Ok(QuickResult::Queued));
    tank.queued_actions().split_off(before)
}

fn air(enabled: bool, intensity: f64) -> PlayerAction {
    PlayerAction::ChangeAeration { enabled, intensity }
}

fn photoperiod(hours: f64) -> PlayerAction {
    PlayerAction::ChangePhotoperiod { hours }
}

fn light(intensity_index: f64) -> PlayerAction {
    PlayerAction::ChangeLightIntensity { intensity_index }
}

#[test]
fn quick_care_queues_the_amounts_its_buttons_name() {
    let mut tank = tank("nano_cycle");
    let plan = tank.planned_equipment();
    for (quick, label, action) in [
        (
            QuickAction::Feed,
            "Feed 0.02 g",
            PlayerAction::Feed { grams: 0.02 },
        ),
        (
            QuickAction::AddShrimp,
            "+5 shrimp",
            PlayerAction::AddShrimp { count: 5 },
        ),
        (
            QuickAction::WaterChange,
            "25% water change",
            PlayerAction::WaterChangePercent {
                percent: 25.0,
                source_profile_id: "moderate".into(),
            },
        ),
    ] {
        assert_eq!(quick.label(&plan), label);
        assert_eq!(tap(&mut tank, quick), [action]);
    }
    tank.step_hour().unwrap();
    assert_eq!(tank.snapshot().adult_shrimp_count, 5);
    assert!(tank
        .queue_quick(QuickAction::WaterChange, "no such water")
        .is_err());
    assert!(tank.queued_actions().is_empty());
}

/// A small species eats less, and the page gives and names a pinch that suits it. What waits in a save stays.
#[test]
fn the_usual_feed_suits_the_species() {
    for (species, grams, label) in [
        ("neocaridina_davidi", 0.02, "Feed 0.02 g"),
        ("caridina_logemanni", 0.014, "Feed 0.014 g"),
        ("caridina_dennerli", 0.004, "Feed 0.004 g"),
        ("caridina_multidentata", 0.02, "Feed 0.02 g"),
    ] {
        let mut options = startup_defaults_for_scenario("medium_planted").unwrap();
        options.shrimp_profile_id = Some(species.into());
        let mut tank = Tank::start("medium_planted", SimSeed(15), options).unwrap();
        let waiting = PlayerAction::Feed { grams: 0.02 };
        tank.queue(waiting.clone()).unwrap();
        let mut tank = Tank::load(&tank.save().unwrap()).unwrap();
        assert_eq!(QuickAction::Feed.label(&tank.planned_equipment()), label);
        tap(&mut tank, QuickAction::Feed);
        assert_eq!(
            tank.queued_actions(),
            [waiting, PlayerAction::Feed { grams }]
        );
        tank.step_hour().unwrap();
        let logged = format!("Feed added: {grams} g");
        assert!(tank.events().iter().any(|event| event.summary == logged));
    }
}

/// The care form begins with what the Feed button gives and with every setting as the tank has it, waiting care
/// included, and queues it again unchanged.
#[test]
fn the_care_form_begins_with_what_this_tank_has() {
    use ActionKind::*;
    let settings = [
        Feed,
        Heater,
        Ambient,
        Photoperiod,
        LightIntensity,
        FilterFlow,
        Aeration,
    ];
    let opening = |tank: &Tank| settings.map(|kind| kind.opening(&tank.planned_equipment()));
    let pane = (GlassPane::Front, GlassPart::Whole);
    for (id, expected) in [
        (
            "sulawesi_tank",
            ["0.004", "28", "28", "6", "0.7", "10", "0.35"],
        ),
        (
            "medium_planted",
            ["0.02", "25", "24", "10", "0.7", "10", "0.4"],
        ),
    ] {
        let mut tank = tank(id);
        assert_eq!(opening(&tank), expected, "{id}");
        let before = tank.planned_equipment();
        for (kind, text) in settings.into_iter().zip(expected) {
            let care = kind.build(text, "", before.air_on(), pane).unwrap();
            tank.queue(care).unwrap();
        }
        assert_eq!(
            tank.planned_equipment(),
            before,
            "{id} changed by its own settings"
        );
        let set = ["0.5", "26.5432109876", "19", "0", "0.333", "3.3333", "0.25"];
        for (kind, text) in settings.into_iter().zip(set) {
            tank.queue(kind.build(text, "", true, pane).unwrap())
                .unwrap();
        }
        let shown = [
            expected[0],
            "26.5432109876",
            "19",
            "0",
            "0.333",
            "3.3333",
            "0.25",
        ];
        assert_eq!(opening(&tank), shown, "{id} with care that waits");
        tank.step_hour().unwrap();
        let mut file: serde_json::Value = serde_json::from_str(&tank.save().unwrap()).unwrap();
        let loaded = Tank::load(&file.to_string()).unwrap();
        assert_eq!(opening(&loaded), shown, "{id} after the hour and a reload");
        // More than any care can set.
        file["state"]["hardware"]["filter"]["flow_lph"] = 100_000.0.into();
        assert_eq!(
            FilterFlow.opening(Tank::load(&file.to_string()).unwrap().equipment()),
            "10"
        );
    }
}

#[test]
fn a_new_tank_starts_with_its_setup_water_and_a_loaded_one_with_the_default() {
    for (scenario, pick, setup_water) in [
        ("nano_cycle", None, "soft_acidic"),
        ("nano_cycle", Some("hard_shrimp"), "hard_shrimp"),
        ("medium_planted", None, "moderate"),
    ] {
        let mut options = startup_defaults_for_scenario(scenario).unwrap();
        if let Some(pick) = pick {
            options.source_water_profile_id = Some(pick.into());
        }
        let mut tank = Tank::start(scenario, SimSeed(15), options).unwrap();
        for side in Comparison::fork(&tank).sides() {
            assert_eq!(side.tank().opening_source(), setup_water);
        }
        let source = tank.opening_source().to_owned();
        tank.queue_quick(QuickAction::WaterChange, &source).unwrap();
        let change = PlayerAction::WaterChangePercent {
            percent: 25.0,
            source_profile_id: setup_water.into(),
        };
        assert_eq!(tank.queued_actions(), [change]);
        tank.step_hour().unwrap();

        let mut save: serde_json::Value = serde_json::from_str(&tank.save().unwrap()).unwrap();
        let opens_with = |save: &serde_json::Value| {
            let tank = Tank::load(&save.to_string()).unwrap();
            tank.opening_source().to_owned()
        };
        assert_eq!(opens_with(&save), "moderate");
        let catalog = &mut save["state"]["source_water_catalog"];
        catalog.as_object_mut().unwrap().remove("moderate");
        assert_eq!(opens_with(&save), "bee_ro", "the first one left");
        save["state"]["source_water_catalog"] = serde_json::json!({});
        assert_eq!(opens_with(&save), "", "an edited save without water");
    }
}

#[test]
fn light_returns_to_the_tanks_own_schedule() {
    let mut tank = tank("medium_planted");
    assert!(tank.equipment().light_on());
    assert_eq!(tap(&mut tank, QuickAction::Light), [photoperiod(0.0)]);
    // Settings from Tank care are remembered too, even when they never ran alone.
    queue(&mut tank, &[photoperiod(11.5), light(0.33), light(0.0)]);
    tank.step_hour().unwrap();
    assert!(!tank.equipment().light_on(), "zero intensity is off");
    assert_eq!(tap(&mut tank, QuickAction::Light), [light(0.33)]);
    queue(&mut tank, &[photoperiod(0.0), light(0.0)]);
    tank.step_hour().unwrap();
    // A fork keeps the memory.
    let mut fork = tank.fork();
    assert_eq!(
        tap(&mut fork, QuickAction::Light),
        [photoperiod(11.5), light(0.33)]
    );
    fork.step_hour().unwrap();
    let hardware = &fork.state().hardware.light;
    assert_eq!(
        (hardware.photoperiod_hours, hardware.intensity_index),
        (11.5, 0.33)
    );
}

/// Save and load the tank, then run an hour, as a player might.
fn reload_and_step(tank: &Tank) -> Tank {
    let mut tank = Tank::load(&tank.save().unwrap()).unwrap();
    tank.step_hour().unwrap();
    tank
}

#[test]
fn a_second_light_tap_keeps_a_custom_schedule_and_zero_intensity() {
    let mut tank = tank("nano_cycle");
    queue(&mut tank, &[photoperiod(6.0), light(0.0)]);
    tank.step_hour().unwrap();
    let untouched = tank.save().unwrap();

    assert_eq!(tap(&mut tank, QuickAction::Light), [light(0.70)]);
    assert_eq!(
        status(&tank),
        "Light: night (6h/d), readings follow · Air: off"
    );
    untap(&mut tank, QuickAction::Light);
    assert_eq!(status(&tank), "Light: off · Air: off");
    assert_eq!(tank.save().unwrap(), untouched);

    let mut tank = reload_and_step(&tank);
    let hardware = &tank.state().hardware.light;
    assert_eq!(
        (hardware.photoperiod_hours, hardware.intensity_index),
        (6.0, 0.0)
    );
    // The hour is the one a tank that was never tapped runs.
    let mut never_tapped = Tank::load(&untouched).unwrap();
    never_tapped.step_hour().unwrap();
    assert_eq!(tank.save().unwrap(), never_tapped.save().unwrap());
    assert_eq!(tap(&mut tank, QuickAction::Light), [light(0.70)]);
}

#[test]
fn a_second_air_tap_keeps_a_saved_zero_intensity() {
    let mut tank = tank("nano_cycle");
    queue(&mut tank, &[air(false, 0.0)]);
    tank.step_hour().unwrap();
    assert_eq!(tap(&mut tank, QuickAction::Air), [air(true, 0.40)]);
    untap(&mut tank, QuickAction::Air);
    assert!(tank.queued_actions().is_empty());
    let tank = reload_and_step(&tank);
    let aeration = &tank.state().hardware.aeration;
    assert_eq!((aeration.enabled, aeration.intensity), (false, 0.0));
}

#[test]
fn a_second_tap_removes_only_its_own_actions() {
    use QuickAction::{Air, Feed, Light};
    let feed = PlayerAction::Feed { grams: 0.02 };
    let mut tank = tank("nano_cycle");
    queue(&mut tank, &[photoperiod(0.0), light(0.0)]);
    assert_eq!(
        tap(&mut tank, Light),
        [photoperiod(6.0), light(0.70)],
        "on returns to the running schedule"
    );
    tap(&mut tank, Feed);
    tap(&mut tank, Air);
    tap(&mut tank, Feed);
    // A copy can still take the taps back.
    for tank in [&mut tank.fork(), &mut tank] {
        untap(tank, Light);
        let kept = [
            photoperiod(0.0),
            light(0.0),
            feed.clone(),
            air(true, 0.40),
            feed.clone(),
        ];
        assert_eq!(tank.queued_actions(), kept);
        untap(tank, Air);
        assert_eq!(
            tank.queued_actions(),
            [photoperiod(0.0), light(0.0), feed.clone(), feed.clone()]
        );
        // The third tap switches it on again.
        assert_eq!(tap(tank, Air), [air(true, 0.40)]);
    }

    // Once Tank care or the clock moves on, a tap toggles what is there now.
    queue(&mut tank, &[air(true, 0.9)]);
    assert_eq!(tap(&mut tank, Air), [air(false, 0.9)]);
    tank.step_hour().unwrap();
    assert_eq!(tap(&mut tank, Air), [air(true, 0.9)]);
}

#[test]
fn a_light_at_zero_intensity_is_off_in_the_drawing_too() {
    let mut tank = tank("medium_planted");
    tank.schedule(12).unwrap();
    tank.advance_slice(|| true).unwrap();
    assert!(Scene::new(&tank).lights_on, "noon");
    queue(&mut tank, &[light(0.0)]);
    tank.step_hour().unwrap();
    assert_eq!(tank.state().hardware.light.photoperiod_hours, 10.0);
    assert!(!Scene::new(&tank).lights_on);
    assert_eq!(status(&tank), "Light: off · Air: off");
}

#[test]
fn air_returns_to_its_last_intensity_even_after_a_reload() {
    // Aeration that never ran has no intensity to return to.
    let mut still = tank("nano_cycle");
    assert_eq!(tap(&mut still, QuickAction::Air), [air(true, 0.40)]);

    let mut tank = tank("warm_room");
    assert_eq!(tap(&mut tank, QuickAction::Air), [air(false, 0.35)]);
    tank.step_hour().unwrap();
    assert!(!tank.equipment().air_on());
    let mut tank = Tank::load(&tank.save().unwrap()).unwrap();
    assert_eq!(tap(&mut tank, QuickAction::Air), [air(true, 0.35)]);
    tank.queue(air(true, 0.0)).unwrap();
    assert_eq!(QuickAction::Air.label(&tank.planned_equipment()), "Air on");
}

#[test]
fn a_dark_tank_loads_with_the_default_schedule() {
    let mut tank = tank("nano_cycle");
    queue(&mut tank, &[photoperiod(0.0), light(0.0)]);
    tank.step_hour().unwrap();
    let mut tank = Tank::load(&tank.save().unwrap()).unwrap();
    assert_eq!(
        tap(&mut tank, QuickAction::Light),
        [photoperiod(8.0), light(0.70)]
    );
}

#[test]
fn status_tells_night_from_off() {
    let mut tank = tank("medium_planted");
    assert_eq!(status(&tank), "Light: night (10h/d) · Air: off");
    tank.schedule(12).unwrap();
    tank.advance_slice(|| true).unwrap();
    assert_eq!(status(&tank), "Light: on · Air: off");
    tap(&mut tank, QuickAction::Light);
    tap(&mut tank, QuickAction::Air);
    assert_eq!(
        status(&tank),
        "Light: off, readings follow · Air: on, readings follow"
    );
    tank.step_hour().unwrap();
    assert_eq!(status(&tank), "Light: off · Air: on");
}

#[test]
fn a_saved_tank_without_a_working_light_cannot_switch_it_on() {
    let mut save: serde_json::Value =
        serde_json::from_str(&tank("nano_cycle").save().unwrap()).unwrap();
    save["state"]["hardware"]["light"]["enabled"] = false.into();
    let tank = Tank::load(&save.to_string()).unwrap();
    let plan = tank.planned_equipment();
    assert!(!plan.light_on());
    assert_eq!(
        plan.opening_hour(),
        8,
        "a new tank without light opens then"
    );
    assert!(!QuickAction::Light.available(&plan));
    assert!(QuickAction::Air.available(&plan));
}

#[test]
fn a_second_tap_on_a_pane_takes_back_that_pane_only() {
    use QuickAction::{Feed, Glass, Light};
    let mut tank = tank("medium_planted");
    let clean = |pane| PlayerAction::CleanGlass {
        pane,
        fraction: 1.0,
        part: GlassPart::Whole,
    };
    let whole = |pane| Glass(pane, GlassPart::Whole);
    let (front, all) = (whole(GlassPane::Front), whole(GlassPane::All));
    assert_eq!(tap(&mut tank, front), [clean(GlassPane::Front)]);
    tap(&mut tank, Feed);
    tap(&mut tank, Light);
    assert_eq!(tap(&mut tank, all), [clean(GlassPane::All)]);
    untap(&mut tank, front);
    untap(&mut tank, Light);
    let left = [PlayerAction::Feed { grams: 0.02 }, clean(GlassPane::All)];
    assert_eq!(tank.queued_actions(), left);
    let shown = Scene::with_care(&tank, &left, 0.0).glass;
    assert_eq!(shown, ["clean"; 4]);
    tank.step_hour().unwrap();
    assert_eq!(Scene::new(&tank).glass, shown);
    // The hour is over: a new tap wipes again.
    assert_eq!(tap(&mut tank, all), [clean(GlassPane::All)]);
}

/// Another flow takes the place of one that waits, and the same again leaves the filter as it was.
#[test]
fn a_flow_of_the_filter_waits_once_and_can_be_taken_back() {
    let mut tank = tank("medium_planted");
    let flow = |turnovers_per_hour| PlayerAction::ChangeFilterFlow { turnovers_per_hour };
    let [gentle, normal, strong] = Flow::ALL.map(QuickAction::Flow);
    let shown = |tank: &Tank| tank.planned_equipment().flow();
    let lph = |tank: &Tank| tank.state().hardware.filter.flow_lph;
    let usual = lph(&tank);
    for id in ["nano_cycle", "bee_tank", "sulawesi_tank", "warm_room"] {
        assert_eq!(shown(&self::tank(id)), Some(Flow::Normal), "{id}");
    }
    assert_eq!(shown(&tank), Some(Flow::Normal));
    let feed = PlayerAction::Feed { grams: 0.1 };
    tank.queue(feed.clone()).unwrap();
    assert_eq!(tap(&mut tank, gentle), [flow(2.0)]);
    tank.queue_quick(strong, "").unwrap();
    assert_eq!(tank.queued_actions(), [feed.clone(), flow(15.0)]);
    assert_eq!(shown(&tank), Some(Flow::Strong));
    untap(&mut tank, strong);
    assert_eq!(tank.queued_actions(), [feed]);
    assert_eq!(shown(&tank), Some(Flow::Normal));

    tap(&mut tank, gentle);
    let mut tank = reload_and_step(&tank);
    assert!((lph(&tank) / usual - 0.2).abs() < 1e-9);
    assert_eq!(shown(&tank), Some(Flow::Gentle));
    tap(&mut tank, normal);
    tank.step_hour().unwrap();
    assert!((lph(&tank) / usual - 1.0).abs() < 1e-9);

    // A flow between them is none of them, and stays until one is tapped.
    queue(&mut tank, &[flow(4.0)]);
    let mut tank = reload_and_step(&tank);
    assert_eq!(shown(&tank), None);
    tap(&mut tank, gentle);
    assert_eq!(shown(&tank), Some(Flow::Gentle));
    untap(&mut tank, gentle);
    tank.step_hour().unwrap();
    assert!((lph(&tank) / usual - 0.4).abs() < 1e-9);

    // One filter goes only so far, and the page says what the engine does: ten volumes an hour of a tank as large.
    let mut save: serde_json::Value = serde_json::from_str(&tank.save().unwrap()).unwrap();
    for side in ["length_cm", "width_cm", "height_cm", "fill_height_cm"] {
        save["state"]["geometry"][side] = 1000.0.into();
    }
    let mut huge = Tank::load(&save.to_string()).unwrap();
    tap(&mut huge, strong);
    let planned = shown(&huge);
    huge.step_hour().unwrap();
    assert_eq!((planned, lph(&huge)), (shown(&huge), 1.0e7));

    // Without a filter there is nothing to turn.
    let mut options = startup_defaults_for_scenario("medium_planted").unwrap();
    options.filter_enabled = Some(false);
    let mut bare = Tank::start("medium_planted", SimSeed(15), options).unwrap();
    assert!(!strong.available(&bare.planned_equipment()));
    queue(&mut bare, &[flow(15.0)]);
    bare.step_hour().unwrap();
    assert_eq!((lph(&bare), shown(&bare)), (0.0, None));
}

#[test]
fn care_that_waits_in_a_save_can_be_taken_back_like_a_tap() {
    let mut tank = tank("nano_cycle");
    let part = GlassPart::UpperHalf;
    let taps = [
        QuickAction::Light,
        QuickAction::Air,
        QuickAction::Glass(GlassPane::Left, part),
        QuickAction::Flow(Flow::Gentle),
    ];
    queue(&mut tank, &[photoperiod(0.0), light(0.0)]);
    tank.step_hour().unwrap();
    let feed = PlayerAction::Feed { grams: 0.1 };
    tank.queue(feed.clone()).unwrap();
    // The light comes on by two settings. The first may as well come from the Care tab, so it stays.
    let on = tap(&mut tank, taps[0]);
    assert_eq!(on.len(), 2);
    taps[1..]
        .iter()
        .for_each(|&quick| drop(tap(&mut tank, quick)));
    let waiting = tank.queued_actions();
    let mut tank = Tank::load(&tank.save().unwrap()).unwrap();
    assert_eq!(tank.queued_actions(), waiting);
    taps.iter().for_each(|&quick| untap(&mut tank, quick));
    assert_eq!(tank.queued_actions(), [feed, on[0].clone()]);

    // A newer setting is no tap, and the next tap answers it.
    queue(&mut tank, &[photoperiod(9.0), light(0.5), light(0.3)]);
    let mut tank = Tank::load(&tank.save().unwrap()).unwrap();
    assert_eq!(tap(&mut tank, QuickAction::Light), [photoperiod(0.0)]);

    // Nor is one that switches the air with a strength of its own, which the next tap keeps.
    for on in [false, true] {
        tank.queue(air(!on, 0.6)).unwrap();
        tank.step_hour().unwrap();
        tank.queue(air(on, 0.3)).unwrap();
        tank = Tank::load(&tank.save().unwrap()).unwrap();
        assert_eq!(tap(&mut tank, QuickAction::Air), [air(!on, 0.3)]);
    }
}
