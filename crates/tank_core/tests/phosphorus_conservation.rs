//! Phase A observes the partial inventory. Uptake and release need not cancel.
use tank_core::{
    budget_helpers::{step_and_inspect, Element::Phosphorus},
    *,
};

fn planted() -> TankState {
    tank_scenarios::seeded_state(SimSeed(7315), "medium_planted").unwrap()
}

#[test]
fn phosphorus_structural_coverage() {
    let mut s = planted();
    s.water.phosphate_mg_p_total = 1.25;
    s.substrate_layers[0].nutrient_store_mg_p_total = 2.0;
    s.substrate_layers[1].nutrient_store_mg_p_total = 3.5;
    s.detritus.fine_detritus.p_mg = 100.0;
    let snapshot = BudgetSnapshot::from_state(&s);
    assert_eq!(
        snapshot.phosphorus_components.map(|p| p.amount_mg),
        [1.25, 5.5]
    );
    assert_eq!(snapshot.totals.phosphorus_mg, 6.75);
    assert_eq!(total_phosphorus_mg(&s), 6.75);
}

#[test]
fn replacement_records_both_phosphate_flows() -> Result<(), SimError> {
    let mut s = planted();
    s.water.phosphate_mg_p_total = 8.0;
    s.source_water_catalog
        .get_mut("moderate")
        .unwrap()
        .phosphate_mg_p_per_l = 0.25;
    let expected_in = s.water_volume_l() * 0.25 * 0.25;
    let mut e = Engine::from_parts(
        s,
        vec![PlayerAction::WaterChangePercent {
            percent: 25.0,
            source_profile_id: "moderate".into(),
        }],
    );
    let b = step_and_inspect(&mut e, 1)?.budget;
    let flow = b
        .system_delta_in_tick(0, "action:water_change", Phosphorus)
        .unwrap();
    assert_eq!((flow.in_mg, flow.out_mg), (expected_in, 2.0));
    assert_eq!(
        b.ticks()[0].entries[0].recording_kind,
        BudgetRecordingKind::Explicit
    );
    assert!((b.net_delta(Phosphorus) - b.gross_flow(Phosphorus).net_mg()).abs() < 1e-12);
    Ok(())
}
