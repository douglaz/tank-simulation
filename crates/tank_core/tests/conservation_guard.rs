use tank_core::{engine::enforce_tracked_tick_budget_guard as guard, *};

fn active_tick() -> TickBudgetRecord {
    let mut state = tank_scenarios::seeded_state(SimSeed(700), "medium_planted").unwrap();
    state.environment.hour_of_day = 23;
    state.animal.adult.count = 8;
    state.water.ammonia_total_mg_n_total = 10.0;
    state.water.dissolved_oxygen_mg_total = 100.0;
    let mut engine = Engine::from_parts(
        state,
        vec![
            PlayerAction::Feed { grams: 0.2 },
            PlayerAction::WaterChangePercent {
                percent: 20.0,
                source_profile_id: "moderate".into(),
            },
        ],
    );
    engine.enable_budget_tracking();
    engine.step_hours(1).unwrap();
    engine.budget_ledger().unwrap().ticks[0].clone()
}

#[test]
fn guard_trips_on_injected_n_c_and_o_leaks() {
    let original = active_tick();
    assert_ne!(original.net_delta.oxygen.net_mg(), 0.0);
    assert_ne!(original.net_delta.phosphorus.net_mg(), 0.0);
    guard(&original).unwrap();
    for element in ["nitrogen", "carbon", "oxygen"] {
        for leak in [-0.002, 0.002, f64::NAN] {
            let mut tick = original.clone();
            // Change inventory without recording an external transfer.
            match element {
                "nitrogen" => tick.after.nitrogen_mg += leak,
                "carbon" => tick.after.carbon_mg += leak,
                _ => tick.after.oxygen_mg += leak,
            }
            tick.net_delta = BudgetDelta::between(tick.before, tick.after);
            let Err(SimError::BudgetImbalance {
                element: failed,
                delta_mg,
                tick_index,
                day,
                hour,
            }) = guard(&tick)
            else {
                panic!("undetected {element} leak of {leak} mg");
            };
            assert_eq!(
                (failed, tick_index, day, hour),
                (element, tick.tick_index, tick.day, tick.hour)
            );
            assert!(if leak.is_nan() {
                delta_mg.is_nan()
            } else {
                (delta_mg - leak).abs() < 1e-9
            });
        }
    }
}

#[test]
fn missing_gross_oxygen_or_snapshot_substitution_fails() {
    let original = active_tick();
    for label in [
        "action:water_change",
        "system:dissolved_oxygen",
        "system:nitrogen_cycle",
        "system:daily_microfauna",
        "system:daily_shrimp",
    ] {
        let mut tick = original.clone();
        let index = tick.entries.iter().position(|e| e.label == label).unwrap();
        let flow = tick.entries[index].delta.oxygen;
        assert!(
            flow.out_mg > 1e-6,
            "{label} needs an active fixture: {flow:?}"
        );
        tick.entries[index].delta.oxygen.out_mg = 0.0;
        assert!(matches!(
            guard(&tick),
            Err(SimError::BudgetImbalance {
                element: "oxygen",
                ..
            })
        ));
        tick.entries[index].delta.oxygen = ElementBudget::from_delta(flow.net_mg());
        tick.entries[index].recording_kind = BudgetRecordingKind::Snapshot;
        assert!(matches!(
            guard(&tick),
            Err(SimError::BudgetImbalance {
                element: "oxygen",
                ..
            })
        ));
    }
}
