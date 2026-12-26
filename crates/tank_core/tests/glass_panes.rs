//! What grows on each pane is kept apart, and a keeper can clean one of them.

use std::collections::BTreeMap;

use tank_core::{
    find_habitat, systems, Engine, EventKind, GlassPane, HabitatKind, PlayerAction, SaveFile,
    SimError, SimSeed, SimulationEngine, TankState,
};

type Pools = BTreeMap<HabitatKind, f64>;

fn stocked(hardscape_cm2: f64) -> TankState {
    let mut state = tank_scenarios::seeded_state(SimSeed(9), "medium_planted").unwrap();
    state.geometry.hardscape_area_cm2 = hardscape_cm2;
    state.refresh_habitat_registry();
    state
}

fn hard(pools: &Pools) -> f64 {
    pools
        .iter()
        .filter(|(kind, _)| kind.is_hard())
        .map(|(_, g)| g)
        .sum()
}

/// The same tank with all its glass and hardscape as one surface.
fn undivided(state: &TankState) -> TankState {
    let mut one = state.clone();
    let area = |kind| {
        find_habitat(&state.habitat_registry, kind)
            .unwrap()
            .colonizable_area_cm2
    };
    one.habitat_registry
        .retain(|entry| !entry.kind.is_hard() || entry.kind == HabitatKind::BackGlass);
    for entry in &mut one.habitat_registry {
        if entry.kind == HabitatKind::BackGlass {
            entry.colonizable_area_cm2 = HabitatKind::HARD.map(area).iter().sum();
        }
    }
    for pools in [
        &mut one.algae.periphyton_by_habitat,
        &mut one.microbe.decomposer_by_habitat,
    ] {
        let grown = hard(pools);
        pools.retain(|kind, _| !kind.is_hard());
        pools.insert(HabitatKind::BackGlass, grown);
    }
    one
}

#[test]
fn dividing_a_surface_changes_nothing() {
    // Thin and thick growth, plenty of nutrients and too few, without rock, with little and much.
    for (hardscape, grown_g, phosphate_mg) in [
        (0.0, 0.5, 10.0),
        (20.0, 1e-5, 10.0),
        (3000.0, 2.0, 10.0),
        (3000.0, 2.0, 0.002),
    ] {
        let mut divided = stocked(hardscape);
        divided.algae.set_periphyton_total(grown_g);
        divided.microbe.set_decomposer_total(grown_g);
        divided.water.phosphate_mg_p_total = phosphate_mg;
        divided.water.ammonia_total_mg_n_total = 0.01;
        divided.water.dissolved_organic_carbon_mg_c_total = 50.0;
        let mut one = undivided(&divided);
        for state in [&mut divided, &mut one] {
            for _ in 0..5 {
                systems::algae_growth::step_daily_algae(state);
                for _ in 0..24 {
                    systems::nitrogen_cycle::step_nitrogen_cycle(state);
                }
                systems::microfauna::step_daily_microfauna(state);
                systems::shrimp::step_daily_shrimp(state);
            }
        }
        let read = |state: &TankState| {
            let (algae, microbe) = (&state.algae, &state.microbe);
            [
                hard(&algae.periphyton_by_habitat),
                hard(&microbe.decomposer_by_habitat),
                algae.periphyton_biomass_g,
                microbe.decomposer_biomass_g,
                state.water.ammonia_total_mg_n_total,
                state.water.nitrate_mg_n_total,
                state.water.phosphate_mg_p_total,
                state.water.dissolved_organic_carbon_mg_c_total,
                state.water.alkalinity_meq_total,
                state.detritus.fine_detritus.p_mg,
            ]
        };
        for (i, (a, b)) in read(&divided).into_iter().zip(read(&one)).enumerate() {
            assert!((a - b).abs() <= 1e-10 * b.abs() + 1e-14, "{i}: {a} {b}");
        }
        for pools in [
            &divided.algae.periphyton_by_habitat,
            &divided.microbe.decomposer_by_habitat,
        ] {
            let thick = |kind| {
                pools[&kind]
                    / find_habitat(&divided.habitat_registry, kind)
                        .unwrap()
                        .colonizable_area_cm2
            };
            let all = HabitatKind::HARD.map(thick);
            assert!(all.iter().all(|x| (x / all[0] - 1.0).abs() < 1e-9));
        }
    }
}

/// Grams per m² of `pools` on `kind`.
fn thick(state: &TankState, pools: &Pools, kind: HabitatKind) -> f64 {
    let habitat = find_habitat(&state.habitat_registry, kind).unwrap();
    pools[&kind] / habitat.colonizable_area_cm2 * 10_000.0
}

/// A year on a pinch of food a day and a weekly water change: glass algae, g/m², every 30 days.
fn year_on_the_glass(shrimp: u32, lamp: f64) -> Vec<f64> {
    let mut state = stocked(0.0);
    state.animal.adult.count = shrimp;
    state.hardware.light.intensity_index = lamp;
    let mut engine = Engine::from_parts(state, vec![]);
    let mut glass = Vec::new();
    for day in 1..=360 {
        let feed = PlayerAction::Feed { grams: 0.02 };
        engine.apply_action(feed).unwrap();
        if day % 7 == 0 {
            let change = PlayerAction::WaterChangePercent {
                percent: 25.0,
                source_profile_id: "moderate".into(),
            };
            engine.apply_action(change).unwrap();
        }
        engine.step_hours(24).unwrap();
        if day % 30 == 0 {
            let state = engine.full_state();
            let pools = &state.algae.periphyton_by_habitat;
            glass.push(thick(state, pools, HabitatKind::FrontGlass));
        }
    }
    glass
}

#[test]
fn shrimp_keep_the_glass_down_to_a_tenth_to_a_half_and_never_bare() {
    // Moulton et al. (2012), doi:10.1071/MF12063: 2 to 10 times as much periphyton without shrimp.
    let ungrazed = year_on_the_glass(0, 0.7);
    let grazed = year_on_the_glass(10, 0.7);
    let dim = year_on_the_glass(10, 0.35);
    // The page draws 6 g/m² as fully green.
    assert!(ungrazed[2] > 1.5, "green within three months: {ungrazed:?}");
    for day_90_on in 2..12 {
        let share = grazed[day_90_on] / ungrazed[day_90_on];
        assert!((0.1..0.5).contains(&share), "{grazed:?} {ungrazed:?}");
    }
    // Light tells while the glass greens. Later the shrimp hold it near what they cannot scrape off.
    assert!(dim[0] < 0.8 * grazed[0], "{dim:?} {grazed:?}");
}

#[test]
fn a_cleaned_pane_films_over_within_six_weeks() {
    // Ash-free mass on glass slides peaked on day 42 at 23 °C (Casartelli et al. 2016).
    let mut state = stocked(0.0);
    state.microbe.set_decomposer_total(1.0);
    let mut engine = Engine::from_parts(state, vec![]);
    let (pane, fraction) = (GlassPane::Front, 1.0);
    engine.step_hours(60 * 24).unwrap();
    engine
        .apply_action(PlayerAction::CleanGlass { pane, fraction })
        .unwrap();
    let mut share = |days: u32| {
        engine.step_hours(days * 24).unwrap();
        let state = engine.full_state();
        let film = [HabitatKind::FrontGlass, HabitatKind::BackGlass]
            .map(|kind| thick(state, &state.microbe.decomposer_by_habitat, kind));
        film[0] / film[1]
    };
    let [week, six_weeks] = [share(7), share(35)];
    assert!((0.2..0.7).contains(&week), "{week}");
    assert!(six_weeks > 0.9, "{six_weeks}");
}

#[test]
fn cleaning_takes_from_that_pane_only_and_keeps_every_element() {
    let mut state = stocked(1500.0);
    state.algae.set_periphyton_total(2.0);
    state.microbe.set_decomposer_total(2.0);
    use HabitatKind::{BackGlass, FrontGlass, LeftGlass, RightGlass};
    for (pane, wiped) in [
        (GlassPane::Front, &[FrontGlass][..]),
        (GlassPane::Back, &[BackGlass]),
        (GlassPane::Left, &[LeftGlass]),
        (GlassPane::Right, &[RightGlass]),
        (
            GlassPane::All,
            &[FrontGlass, BackGlass, LeftGlass, RightGlass],
        ),
    ] {
        let mut left_alone = Engine::from_parts(state.clone(), vec![]);
        let mut cleaned = left_alone.clone();
        cleaned.enable_budget_tracking();
        let fraction = 0.75;
        cleaned
            .apply_action(PlayerAction::CleanGlass { pane, fraction })
            .unwrap();
        for engine in [&mut left_alone, &mut cleaned] {
            engine.step_hours(1).unwrap();
        }
        let ledger = cleaned.budget_ledger().unwrap();
        let entry = ledger.ticks[0]
            .entries
            .iter()
            .find(|entry| entry.label == "action:clean_glass")
            .unwrap();
        for element in [
            entry.delta.nitrogen,
            entry.delta.carbon,
            entry.delta.phosphorus,
        ] {
            assert!(element.net_mg().abs() < 1e-9, "{pane}: {element:?}");
        }
        let (a, b) = (cleaned.full_state(), left_alone.full_state());
        let mut scraped_p_mg = 0.0;
        for (now, untouched, p_mg_per_g) in [
            (
                &a.algae.periphyton_by_habitat,
                &b.algae.periphyton_by_habitat,
                tank_core::ALGAE_P_MG_PER_G_BIOMASS,
            ),
            (
                &a.microbe.decomposer_by_habitat,
                &b.microbe.decomposer_by_habitat,
                tank_core::MICROBE_P_MG_PER_G_BIOMASS,
            ),
        ] {
            for (kind, &grown) in untouched {
                let left = if wiped.contains(kind) {
                    1.0 - fraction
                } else {
                    1.0
                };
                // What the scrapings feed settles on every surface, a few µg an hour.
                assert!(
                    (now[kind] - grown * left).abs() <= 2e-3 * grown + 1e-5,
                    "{pane}, {kind:?}: {} of {grown}",
                    now[kind]
                );
                scraped_p_mg += (grown - now[kind]) * p_mg_per_g;
            }
        }
        let settled = a.detritus.fine_detritus.p_mg - b.detritus.fine_detritus.p_mg;
        assert!(scraped_p_mg > 0.5 && settled > 0.8 * scraped_p_mg);
        assert_eq!(
            a.event_log.last().map(|event| &event.kind),
            Some(&EventKind::GlassCleaned)
        );
    }
}

#[test]
fn a_scraped_pane_grows_over_again() {
    let state = stocked(0.0);
    let mut engine = Engine::from_parts(state, vec![]);
    let film = |engine: &Engine| {
        let state = engine.full_state();
        state.algae.periphyton_by_habitat[&HabitatKind::LeftGlass]
            + state.microbe.decomposer_by_habitat[&HabitatKind::LeftGlass]
    };
    engine
        .apply_action(PlayerAction::CleanGlass {
            pane: GlassPane::All,
            fraction: 1.0,
        })
        .unwrap();
    engine.step_hours(1).unwrap();
    let bare = film(&engine);
    assert!(bare > 0.0);
    engine.step_hours(24 * 30).unwrap();
    assert!(film(&engine) > 2.0 * bare, "{bare} to {}", film(&engine));
}

#[test]
fn older_saves_divide_their_glass_by_area() {
    let mut old: serde_json::Value =
        serde_json::from_str(include_str!("fixtures/schema19.json")).unwrap();
    // 60 x 30 cm, filled to 32 cm: 5760 cm² of glass, here with a fifth of that in stones.
    old["state"]["geometry"]["hardscape_area_cm2"] = 1152.0.into();
    let was = |pools: &str| {
        old.pointer(pools).unwrap()["GlassHardscape"]
            .as_f64()
            .unwrap()
    };
    let [algae, decomposers] = [
        was("/state/algae/periphyton_by_habitat"),
        was("/state/microbe/decomposer_by_habitat"),
    ];
    let state = SaveFile::from_value(old.clone()).unwrap().state;
    for (pools, was) in [
        (&state.algae.periphyton_by_habitat, algae),
        (&state.microbe.decomposer_by_habitat, decomposers),
    ] {
        for (kind, cm2) in HabitatKind::HARD
            .into_iter()
            .zip([1920.0, 1920.0, 960.0, 960.0, 1152.0])
        {
            assert!((pools[&kind] - was * cm2 / 6912.0).abs() < 1e-12);
        }
    }
    old["state"]["algae"]["periphyton_by_habitat"]["GlassHardscape"] = 2e6.into();
    assert!(matches!(
        SaveFile::from_value(old.clone()),
        Err(SimError::InvariantViolation { value: 2e6, .. })
    ));
    old["state"]["algae"]["periphyton_by_habitat"]["GlassHardscape"] = 1.0.into();
    old["state"]["algae"]["periphyton_by_habitat"]["BackGlass"] = 2e6.into();
    let refused = SaveFile::from_value(old).unwrap_err().to_string();
    assert!(
        refused.contains("both GlassHardscape and BackGlass"),
        "{refused}"
    );
}

#[test]
fn a_save_keeps_one_pane_clean_and_bad_care_is_refused() {
    let mut engine = Engine::from_parts(stocked(500.0), vec![]);
    let clean = |fraction| PlayerAction::CleanGlass {
        pane: GlassPane::Right,
        fraction,
    };
    for value in [-0.1, 1.1] {
        assert_eq!(
            engine.apply_action(clean(value)),
            Err(SimError::FractionOutOfRange {
                field: "fraction",
                value
            })
        );
    }
    assert!(engine.apply_action(clean(f64::NAN)).is_err());
    assert!(serde_json::from_str::<PlayerAction>(
        r#"{"CleanGlass":{"pane":"Bottom","fraction":1.0}}"#
    )
    .is_err());
    engine.apply_action(clean(1.0)).unwrap();
    engine.step_hours(1).unwrap();
    let pools = &engine.full_state().algae.periphyton_by_habitat;
    assert!(pools[&HabitatKind::RightGlass] < 0.5 * pools[&HabitatKind::LeftGlass]);
    let json = SaveFile::from_engine(&engine).unwrap().to_json().unwrap();
    let loaded = SaveFile::load_engine_json(&json).unwrap();
    assert_eq!(&loaded.full_state().algae.periphyton_by_habitat, pools);
}
