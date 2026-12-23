use tank_core::{PlayerAction, SimSeed};
use tank_scenarios::startup_defaults_for_scenario;
use tank_web::{model::Tank, quick::QuickAction};

fn tank(scenario: &str) -> Tank {
    let options = startup_defaults_for_scenario(scenario).unwrap();
    Tank::start(scenario, SimSeed(15), options).unwrap()
}

/// Tap `quick` and return what that one tap queued, before running it.
fn tap(tank: &mut Tank, quick: QuickAction) -> Vec<PlayerAction> {
    let before = tank.queued_actions().len();
    tank.queue_quick(quick, "moderate").unwrap();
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

#[test]
fn light_returns_to_the_tanks_own_schedule() {
    let mut tank = tank("medium_planted");
    assert!(tank.equipment().light_on());
    assert_eq!(tap(&mut tank, QuickAction::Light), [photoperiod(0.0)]);
    // A second tap in the same hour undoes the first.
    assert_eq!(
        QuickAction::Light.label(&tank.planned_equipment()),
        "Light on"
    );
    assert_eq!(tap(&mut tank, QuickAction::Light), [photoperiod(10.0)]);

    // Settings from Tank care are remembered too, even when they never ran alone.
    for action in [photoperiod(11.5), light(0.33), light(0.0)] {
        tank.queue(action).unwrap();
    }
    tank.step_hour().unwrap();
    assert!(!tank.equipment().light_on(), "zero intensity is off");
    assert_eq!(tap(&mut tank, QuickAction::Light), [light(0.33)]);
    assert_eq!(tap(&mut tank, QuickAction::Light), [photoperiod(0.0)]);
    tank.queue(light(0.0)).unwrap();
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
    for action in [photoperiod(0.0), light(0.0)] {
        tank.queue(action).unwrap();
    }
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
    let status = |tank: &Tank| {
        tank.equipment()
            .status(&tank.planned_equipment(), tank.snapshot().hour)
    };
    assert_eq!(status(&tank), "Light: night (10h/d) · Air: off");
    tank.schedule(12).unwrap();
    tank.advance_slice(|| true).unwrap();
    assert_eq!(status(&tank), "Light: on · Air: off");
    tap(&mut tank, QuickAction::Light);
    tap(&mut tank, QuickAction::Air);
    assert_eq!(
        status(&tank),
        "Light: on, off next hour · Air: off, on next hour"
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
    assert!(!QuickAction::Light.available(&plan));
    assert!(QuickAction::Air.available(&plan));
}
