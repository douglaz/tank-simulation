//! What grows on each pane is kept apart, and a keeper can clean one of them.

use tank_core::{
    find_habitat, systems, Engine, EventKind, GlassCells, GlassPane, GlassPart, HabitatKind,
    HabitatMap, PlayerAction, SaveFile, SimError, SimSeed, SimulationEngine, TankState, GLASS_ROWS,
};

type Pools = HabitatMap;

fn stocked(hardscape_cm2: f64) -> TankState {
    let mut state = tank_scenarios::seeded_state(SimSeed(9), "medium_planted").unwrap();
    state.geometry.hardscape_area_cm2 = hardscape_cm2;
    state.refresh_habitat_registry();
    state
}

fn wipe(pane: GlassPane, part: GlassPart, fraction: f64) -> PlayerAction {
    PlayerAction::CleanGlass {
        pane,
        fraction,
        part,
    }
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
        let soft = pools.iter().filter(|(kind, _)| !kind.is_hard());
        *pools = soft.map(|(kind, grams)| (*kind, *grams)).collect();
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
    let change = PlayerAction::WaterChangePercent {
        percent: 25.0,
        source_profile_id: "moderate".into(),
    };
    for day in 1..=360 {
        let feed = PlayerAction::Feed { grams: 0.02 };
        engine.apply_action(feed).unwrap();
        if day % 7 == 0 {
            engine.apply_action(change.clone()).unwrap();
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
    assert!(
        ungrazed[3] > 1.5,
        "a quarter green in four months: {ungrazed:?}"
    );
    for day_90_on in 2..12 {
        let share = grazed[day_90_on] / ungrazed[day_90_on];
        assert!((0.1..0.5).contains(&share), "{grazed:?} {ungrazed:?}");
    }
    // Light tells while the glass greens. Later the shrimp hold it near what they cannot scrape off.
    assert!(dim[0] < 0.8 * grazed[0], "{dim:?} {grazed:?}");
}

#[test]
fn a_cleaned_pane_films_over_within_six_weeks() {
    // Ash-free mass on glass slides peaked on day 42 of a rainy season (Casartelli et al. 2016).
    let mut state = stocked(0.0);
    state.microbe.set_decomposer_total(1.0);
    let mut engine = Engine::from_parts(state, vec![]);
    let (pane, fraction) = (GlassPane::Front, 1.0);
    engine.step_hours(60 * 24).unwrap();
    engine
        .apply_action(wipe(pane, GlassPart::Whole, fraction))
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
    // The breath of the soil opens a deep bed without O₂ in this hour, where the first film would settle.
    state.substrate_layers[0].organic_matter = Default::default();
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
            .apply_action(wipe(pane, GlassPart::Whole, fraction))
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
            for (kind, &grown) in untouched.iter() {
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
        .apply_action(wipe(GlassPane::All, GlassPart::Whole, 1.0))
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
    let clean = |fraction| wipe(GlassPane::Right, GlassPart::Whole, fraction);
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

/// A tank whose panes are thick with algae and biofilm.
fn overgrown() -> TankState {
    let mut state = stocked(500.0);
    state.algae.set_periphyton_total(4.0);
    state.microbe.set_decomposer_total(2.0);
    state
}

/// The engine after `care` and `hours`.
fn after(state: &TankState, care: &[PlayerAction], hours: u32) -> Engine {
    let mut engine = Engine::from_parts(state.clone(), vec![]);
    for action in care {
        engine.apply_action(action.clone()).unwrap();
    }
    engine.step_hours(hours).unwrap();
    engine
}

/// Algae and biofilm in g/m² on one cell of the front pane.
fn at(state: &TankState, column: usize, row: usize) -> [f64; 2] {
    let front = HabitatKind::FrontGlass;
    let patch = state.glass_patches.get(&front).and_then(|patches| {
        let mut patches = patches.iter();
        patches.find(|patch| patch.cells().has(column, row))
    });
    let [algae, biofilm] = patch.map_or([1.0; 2], |patch| [patch.algae, patch.biofilm]);
    [
        algae * thick(state, &state.algae.periphyton_by_habitat, front),
        biofilm * thick(state, &state.microbe.decomposer_by_habitat, front),
    ]
}

/// The figures were first taken before panes could be cleaned in part, at 4d06787, and held until then.
/// An engine change that is meant to move results takes new ones, last when young shrimp came to
/// grow by the warmth of the water.
#[test]
fn a_tank_that_is_never_wiped_in_part_runs_as_before() {
    let mut state = stocked(500.0);
    state.animal.adult.count = 20;
    let mut engine = Engine::from_parts(state, vec![]);
    for day in 0..90 {
        engine
            .apply_action(PlayerAction::Feed { grams: 0.02 })
            .unwrap();
        if day == 45 {
            engine
                .apply_action(wipe(GlassPane::Front, GlassPart::Whole, 1.0))
                .unwrap();
        }
        engine.step_hours(24).unwrap();
    }
    let state = engine.full_state();
    let front = HabitatKind::FrontGlass;
    assert_eq!(
        [
            state.algae.periphyton_by_habitat[&front],
            state.microbe.decomposer_by_habitat[&front],
            state.water.nitrate_mg_n_total,
            state.water.ph,
        ],
        [
            0.005629945607051651,
            0.030769845468186872,
            467.2559900333319,
            7.69431110957597,
        ]
    );
}

/// Everything that is counted in both states agrees to `within` of it.
fn same(a: &TankState, b: &TankState, within: f64) {
    let read = |state: &TankState| {
        let mut all = vec![
            state.water.nitrate_mg_n_total,
            state.water.phosphate_mg_p_total,
            state.detritus.fine_detritus.p_mg,
        ];
        all.extend(state.algae.periphyton_by_habitat.values());
        all.extend(state.microbe.decomposer_by_habitat.values());
        all.extend((0..GLASS_ROWS).flat_map(|row| at(state, row, row)));
        all
    };
    for (i, (a, b)) in read(a).into_iter().zip(read(b)).enumerate() {
        assert!((a - b).abs() <= within * b.abs() + 1e-12, "{i}: {a} {b}");
    }
}

/// The bend of growth, grazing and crowding with thickness: a pane in two patches fares as two
/// panes would. The left pane is as large as each half and is wiped as a whole.
#[test]
fn a_wiped_half_fares_as_a_wiped_pane_of_its_size() {
    let mut state = overgrown();
    state.geometry.width_cm = state.geometry.length_cm / 2.0;
    state.refresh_habitat_registry();
    state.animal.adult.count = 20;
    let care = [
        wipe(GlassPane::Front, GlassPart::UpperHalf, 1.0),
        wipe(GlassPane::Left, GlassPart::Whole, 1.0),
    ];
    let mut engine = after(&state, &care, 1);
    for day in 0..60 {
        let state = engine.full_state();
        let pools = [
            &state.algae.periphyton_by_habitat,
            &state.microbe.decomposer_by_habitat,
        ];
        for (row, pane) in [(0, HabitatKind::LeftGlass), (19, HabitatKind::RightGlass)] {
            for (half, pools) in at(state, 5, row).into_iter().zip(pools) {
                let pane = thick(state, pools, pane);
                let off = (half - pane).abs();
                assert!(off <= 0.01 * pane + 1e-6, "{day} {row}: {half} {pane}");
            }
        }
        engine.step_hours(24).unwrap();
    }
}

#[test]
fn wiping_every_cell_is_wiping_the_pane_in_any_order_and_only_once() {
    let state = overgrown();
    let front = |part| wipe(GlassPane::Front, part, 1.0);
    let (upper, lower) = (GlassPart::UpperHalf, GlassPart::LowerHalf);
    let middle = GlassPart::Middle.cells();
    assert!(middle.share() == 0.25 && middle.has(8, 5) && middle.has(23, 14));
    assert!(!GlassCells::ALL.has(32, 0) && !GlassCells::ALL.has(0, 20));
    let whole = after(&state, &[front(GlassPart::Whole)], 24 * 20);
    let halves = after(&state, &[front(upper), front(lower)], 24 * 20);
    assert!(halves.full_state().glass_patches.is_empty());
    same(halves.full_state(), whole.full_state(), 1e-9);

    let rubbed = GlassPart::Cells(GlassCells([0xff0; GLASS_ROWS]));
    let once = after(&state, &[front(upper), front(rubbed)], 24 * 20);
    let turned = after(
        &state,
        &[front(rubbed), front(upper), front(rubbed)],
        24 * 20,
    );
    assert!(!once.full_state().glass_patches.is_empty());
    same(turned.full_state(), once.full_state(), 1e-9);

    let mut wiped = state.clone();
    assert!(wiped.clean_glass(GlassPane::Front, &rubbed, 1.0) > 0.0);
    assert!(wiped.clean_glass(GlassPane::Front, &rubbed, 1.0) < 1e-12);

    // Care may name any cells any number of times in an hour. Eight strokes that cross in every way
    // divide the pane into 256 parts, and it still ends in few patches, which a wipe over all evens.
    let crossing = |bit: usize| {
        GlassCells(std::array::from_fn(|row| {
            (0..32).fold(0, |cells, column| {
                cells | u32::from((row * 32 + column) >> bit & 1 == 1) << column
            })
        }))
    };
    let mut crossed = state;
    for bit in 0..8 {
        crossed.clean_glass(GlassPane::Front, &GlassPart::Cells(crossing(bit)), 0.3);
        let patches = &crossed.glass_patches[&HabitatKind::FrontGlass];
        assert!(patches.len() <= 12, "{}", patches.len());
    }
    crossed.clean_glass(GlassPane::Front, &GlassPart::Whole, 1.0);
    for (one, other) in at(&crossed, 5, 5).into_iter().zip(at(&crossed, 20, 15)) {
        assert!((one - other).abs() < 1e-12, "{one} {other}");
    }
}

#[test]
fn a_year_of_daily_rubbing_keeps_every_element_and_a_small_save() {
    let mut state = overgrown();
    state.animal.adult.count = 10;
    let mut engine = Engine::from_parts(state, vec![]);
    for day in 0..365 {
        let cells = GlassCells(std::array::from_fn(|row| {
            0x3ff_u32.rotate_left(day * 7) * u32::from((row as u32 + day) % 20 < 9)
        }));
        for action in [
            PlayerAction::Feed { grams: 0.02 },
            wipe(GlassPane::Front, GlassPart::Cells(cells), 1.0),
        ] {
            engine.apply_action(action).unwrap();
        }
        // A debug build refuses an hour in which N, P or C is made or lost.
        engine.step_hours(24).unwrap();
    }
    let patches = &engine.full_state().glass_patches[&HabitatKind::FrontGlass];
    assert!((3..=6).contains(&patches.len()), "{}", patches.len());
    let size = |state: TankState| SaveFile::new(state, vec![]).to_json_pretty().unwrap().len();
    let mut even = engine.full_state().clone();
    even.glass_patches.clear();
    let grown = size(engine.full_state().clone()) - size(even);
    assert!(grown < 5_000, "{grown} bytes");

    engine.step_hours(24 * 365).unwrap();
    assert!(engine.full_state().glass_patches.is_empty(), "even again");
}

#[test]
fn a_save_keeps_a_part_clean_and_refuses_patches_that_do_not_fit() {
    let mut care = vec![wipe(GlassPane::Front, GlassPart::Middle, 1.0)];
    let mut engine = after(&overgrown(), &care, 30);
    care = vec![wipe(GlassPane::Back, GlassPart::LowerHalf, 0.5)];
    engine.apply_action(care[0].clone()).unwrap();
    let json = SaveFile::from_engine(&engine).unwrap().to_json().unwrap();
    let mut loaded = SaveFile::load_engine_json(&json).unwrap();
    for engine in [&mut engine, &mut loaded] {
        engine.step_hours(24 * 5).unwrap();
    }
    assert_eq!(loaded.full_state(), engine.full_state());

    let good: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert!(SaveFile::from_value(good.clone()).is_ok());
    let front = "/state/glass_patches/FrontGlass";
    let first = good.pointer(&format!("{front}/0")).unwrap().clone();
    let twice = serde_json::json!({
        "cells": vec![u32::MAX; 20], "algae": 0.5, "biofilm": 0.5,
    });
    let empty = serde_json::json!(vec![0_u32; 20]);
    for (path, bad) in [
        ("", serde_json::json!([])),
        ("", vec![first.clone(); 2].into()),
        ("", vec![twice; 2].into()),
        ("", vec![first; 700].into()),
        ("/0/cells", empty.clone()),
        ("/0/cells", serde_json::json!(vec![1_u32; 19])),
        ("/0/cells/3", serde_json::json!(4_294_967_296_u64)),
        ("/0/algae", serde_json::json!(-1.0)),
        ("/0/algae", serde_json::json!(1e300)),
        ("/1/biofilm", serde_json::json!(5.0)),
    ] {
        let mut save = good.clone();
        *save.pointer_mut(&format!("{front}{path}")).unwrap() = bad;
        assert!(SaveFile::from_value(save).is_err(), "{path}");
    }
    let mut save = good.clone();
    let patches = save.pointer_mut(front).unwrap().take();
    save["state"]["glass_patches"] = serde_json::json!({ "Hardscape": patches });
    assert!(SaveFile::from_value(save).is_err());
    let part = GlassPart::Cells(GlassCells::NONE);
    let refused = engine.apply_action(wipe(GlassPane::Front, part, 1.0));
    assert_eq!(refused, Err(SimError::EmptyGlassPart));
}
