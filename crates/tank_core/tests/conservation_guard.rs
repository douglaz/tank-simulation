use tank_core::{engine::enforce_tracked_tick_budget_guard as guard, *};

fn active_tick() -> TickBudgetRecord {
    let mut state = tank_scenarios::seeded_state(SimSeed(700), "medium_planted").unwrap();
    state.environment.hour_of_day = 23;
    state.animal.adult.count = 8;
    state.animal.digesting = OrganicMass::algae(0.1);
    state.microfauna.digesting = OrganicMass::algae(0.1);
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
fn guard_trips_on_injected_n_c_o_and_p_leaks() {
    let original = active_tick();
    assert_ne!(original.net_delta.oxygen.net_mg(), 0.0);
    assert_ne!(original.net_delta.phosphorus.net_mg(), 0.0);
    guard(&original).unwrap();
    for element in ["nitrogen", "carbon", "oxygen", "phosphorus"] {
        for leak in [-0.002, 0.002, f64::NAN] {
            let mut tick = original.clone();
            // Change inventory without recording an external transfer.
            match element {
                "nitrogen" => tick.after.nitrogen_mg += leak,
                "carbon" => tick.after.carbon_mg += leak,
                "phosphorus" => tick.after.phosphorus_mg += leak,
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
fn snapshot_action_delta_cannot_explain_a_phosphorus_leak() {
    let mut tick = active_tick();
    let feed = tick
        .entries
        .iter_mut()
        .find(|entry| entry.label == "action:feed")
        .unwrap();
    feed.recording_kind = BudgetRecordingKind::Snapshot;
    feed.delta.phosphorus.in_mg -= 0.01;
    tick.after.phosphorus_mg -= 0.01;
    tick.net_delta = BudgetDelta::between(tick.before, tick.after);
    assert!(matches!(
        guard(&tick),
        Err(SimError::BudgetImbalance {
            element: "phosphorus",
            ..
        })
    ));
}

#[test]
fn missing_gross_oxygen_or_snapshot_substitution_fails() {
    let original = active_tick();
    for label in [
        "action:water_change",
        "system:dissolved_oxygen",
        "system:nitrogen_cycle",
        "system:hourly_microfauna",
        "system:hourly_shrimp",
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

#[test]
fn small_snapshot_changes_cannot_explain_a_tick_oxygen_leak() {
    let mut tick = active_tick();
    let unrecorded_mg = 0.75e-6;
    tick.entries.extend(
        ["system:temperature", "system:hourly_events"].map(|label| BudgetEntry {
            label: label.into(),
            delta: BudgetDelta {
                oxygen: ElementBudget::from_delta(unrecorded_mg),
                ..BudgetDelta::default()
            },
            recording_kind: BudgetRecordingKind::Snapshot,
            metrics: vec![],
        }),
    );
    tick.after.oxygen_mg += 2.0 * unrecorded_mg;
    tick.net_delta = BudgetDelta::between(tick.before, tick.after);
    assert!(matches!(
        guard(&tick),
        Err(SimError::BudgetImbalance {
            element: "oxygen",
            ..
        })
    ));
}

#[test]
fn ledger_retention_is_opt_in_after_construction_and_resume() -> Result<(), SimError> {
    let state = TankState::new(SimSeed(701));
    for mut engine in [
        Engine::new(SimSeed(701)),
        Engine::from_parts(state.clone(), vec![]),
        SaveFile::new(state, vec![]).into_engine()?,
    ] {
        engine.step_hours(48)?;
        assert!(engine.budget_ledger().is_none());
        engine.enable_budget_tracking();
        engine.step_hours(2)?;
        assert_eq!(engine.budget_ledger().unwrap().ticks.len(), 2);
    }
    Ok(())
}

#[test]
fn do_floor_records_debt_diagnostic() -> Result<(), SimError> {
    let mut state = TankState::new(SimSeed(702));
    state.water.dissolved_oxygen_mg_total = -3.125;
    let mut zero = state.clone();
    zero.water.dissolved_oxygen_mg_total = 0.0;
    let mut reference = Engine::from_parts(zero, vec![]);
    reference.enable_budget_tracking();
    reference.step_hours(2)?;
    for mut e in [
        Engine::from_parts(state.clone(), vec![]),
        SaveFile::new(state.clone(), vec![]).into_engine()?,
    ] {
        e.enable_budget_tracking();
        e.step_hours(0)?;
        e.step_hours(2)?;
        let ticks = &e.budget_ledger().unwrap().ticks;
        let debts: Vec<_> = ticks
            .iter()
            .flat_map(|t| &t.entries)
            .flat_map(|e| &e.metrics)
            .filter(|m| m.label == "clamp:do_floor_debt")
            .collect();
        assert_eq!(debts.len(), 1);
        assert_eq!(
            (debts[0].value, debts[0].unit),
            (-3.125, BudgetMetricUnit::Milligrams)
        );
        for (a, b) in ticks.iter().zip(&reference.budget_ledger().unwrap().ticks) {
            assert_eq!(a.net_delta, b.net_delta);
            for (x, y) in a.entries.iter().zip(&b.entries) {
                assert_eq!(x.delta, y.delta);
            }
        }
    }
    Ok(())
}

#[test]
fn invalid_routing_inputs_fail_before_inventory_changes() {
    for (field, value) in [
        ("feed_n_to_c_ratio", -0.5),
        ("o2_per_mg_n_nitrified", -1.0),
        ("aob_decay_rate_per_hour", 1.5),
        ("nob_decay_rate_per_hour", 1.5),
        ("comammox_decay_rate_per_hour", 1.5),
        ("microfauna_growth_fraction_of_assimilated", 0.8),
        ("microfauna_assimilation_efficiency", 1.5),
    ] {
        let mut save =
            serde_json::to_value(SaveFile::new(TankState::new(SimSeed(703)), vec![])).unwrap();
        save["state"]["process_params"][field] = value.into();
        assert!(
            matches!(
                SaveFile::from_value(save.clone()),
                Err(SimError::InvariantViolation { .. })
            ),
            "{field}"
        );
        let bad = SaveFile::new(
            serde_json::from_value(save["state"].take()).unwrap(),
            vec![],
        );
        let mut engine = Engine::from_parts(bad.state.clone(), vec![]);
        assert!(
            matches!(
                engine.step_hours(1),
                Err(SimError::InvariantViolation { .. })
            ),
            "{field}"
        );
        assert_eq!(engine.full_state(), &bad.state);
        assert!(
            matches!(bad.into_engine(), Err(SimError::InvariantViolation { .. })),
            "{field}"
        );
    }
}
