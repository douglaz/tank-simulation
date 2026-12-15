//! Independent inventory projection and explicit water exchange.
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
    let expected = 1.25
        + 5.5
        + 100.0
        + 4.0 * s.plant_guilds.iter().map(|p| p.biomass_g).sum::<f64>()
        + 5.0 * (s.algae.suspended_biomass_g + s.algae.periphyton_biomass_g)
        + 7.4
            * (s.microbe.decomposer_biomass_g
                + s.microbe.ammonia_oxidizer_biomass_g
                + s.microbe.nitrite_oxidizer_biomass_g
                + s.microbe.comammox_biomass_g);
    let snapshot = BudgetSnapshot::from_state(&s);
    assert_eq!(snapshot.phosphorus_components.len(), 16);
    assert!((snapshot.totals.phosphorus_mg - expected).abs() < 1e-12);
    assert!((total_phosphorus_mg(&s) - expected).abs() < 1e-12);
}

#[test]
fn replacement_records_both_phosphate_flows() -> Result<(), SimError> {
    let mut s = planted();
    s.water.phosphate_mg_p_total = 8.0;
    s.algae.suspended_biomass_g = 0.8;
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
    assert_eq!((flow.in_mg, flow.out_mg), (expected_in, 3.0));
    assert_eq!(
        b.ticks()[0].entries[0].recording_kind,
        BudgetRecordingKind::Explicit
    );
    assert!((b.net_delta(Phosphorus) - b.gross_flow(Phosphorus).net_mg()).abs() < 1e-12);
    Ok(())
}

#[test]
fn phosphate_starvation_limits_biomass_without_losing_consumed_nc() {
    let mut state = planted();
    state
        .process_params
        .denitrification_vmax_mg_n_per_l_per_hour = 0.0;
    state.process_params.decomposer_decay_rate_per_hour = 0.0;
    state.process_params.aob_decay_rate_per_hour = 0.0;
    state.process_params.nob_decay_rate_per_hour = 0.0;
    state.process_params.comammox_decay_rate_per_hour = 0.0;
    state.water.phosphate_mg_p_total = 0.0;
    state.water.ammonia_total_mg_n_total = 20.0;
    state.water.nitrite_mg_n_total = 20.0;
    state.water.dissolved_organic_carbon_mg_c_total = 50.0;
    state.water.dissolved_organic_nitrogen_mg_n_total = 8.0;
    let mut fed = state.clone();
    fed.water.phosphate_mg_p_total = 10.0;
    for s in [&mut state, &mut fed] {
        let before = BudgetTotals::from_state(s);
        systems::nitrogen_cycle::step_nitrogen_cycle(s);
        let after = BudgetTotals::from_state(s);
        assert!((after.nitrogen_mg - before.nitrogen_mg).abs() < 1e-8);
        assert!((after.carbon_mg - before.carbon_mg).abs() < 1e-8);
        assert!((after.phosphorus_mg - before.phosphorus_mg).abs() < 1e-10);
        assert!(s.water.dissolved_organic_carbon_mg_c_total < 50.0);
    }
    assert!(fed.microbe.decomposer_biomass_g > state.microbe.decomposer_biomass_g);
    assert!(fed.microbe.ammonia_oxidizer_biomass_g > state.microbe.ammonia_oxidizer_biomass_g);
    assert!(fed.water.phosphate_mg_p_total < 10.0);
}

#[test]
fn decomposers_mineralize_consumed_material_when_growth_cannot_be_distributed() {
    let mut s = planted();
    s.microbe.set_decomposer_total(1e-12);
    s.water.dissolved_oxygen_mg_total = 1e-12;
    s.water.dissolved_organic_carbon_mg_c_total = 20.0;
    s.water.dissolved_organic_nitrogen_mg_n_total = 3.0;
    s.water.phosphate_mg_p_total = 1.0;
    s.process_params.decomposer_vmax_per_hour = 1e25;
    s.process_params.decomposer_decay_rate_per_hour = 0.0;
    s.process_params.aob_vmax_mg_n_per_g_per_hour = 0.0;
    s.process_params.nob_vmax_mg_n_per_g_per_hour = 0.0;
    s.process_params.denitrification_vmax_mg_n_per_l_per_hour = 0.0;
    let before = BudgetTotals::from_state(&s);
    systems::nitrogen_cycle::step_nitrogen_cycle(&mut s);
    let after = BudgetTotals::from_state(&s);
    assert!(s.water.dissolved_organic_carbon_mg_c_total < 20.0);
    assert!((after.nitrogen_mg - before.nitrogen_mg).abs() < 1e-8);
    assert!((after.carbon_mg - before.carbon_mg).abs() < 1e-8);
    assert!((after.phosphorus_mg - before.phosphorus_mg).abs() < 1e-10);
}
