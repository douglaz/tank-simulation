use super::*;
use crate::systems::consumer::{route_food, FoodPartition, Scarce};
use crate::{OrganicMass, WaterState, MICROBE_N_TO_C_RATIO};
use proptest::prelude::*;

fn stock(max: f64) -> impl Strategy<Value = f64> {
    prop_oneof![
        Just(0.0),
        Just(f64::from_bits(1)),
        Just(f64::EPSILON),
        Just(max),
        0.0..max,
        0.0..100.0
    ]
}

fn fraction() -> impl Strategy<Value = f64> {
    prop_oneof![Just(0.0), Just(1.0), Just(f64::EPSILON), 0.0..1.0]
}

fn check(values: &[f64]) {
    for x in values {
        assert!(x.is_finite() && *x >= 0.0, "invalid pool or flux {x}");
    }
}

fn balance(before: f64, after: f64) {
    check(&[before, after]);
    let tolerance = 1e-6 + 32.0 * f64::EPSILON * before;
    assert!((before - after).abs() <= tolerance, "{before} -> {after}");
}

fn totals(s: &TankState) -> [f64; 3] {
    [
        crate::total_nitrogen_mg(s),
        crate::total_carbon_mg(s),
        crate::total_phosphorus_mg(s),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig {
        rng_seed: proptest::test_runner::RngSeed::Fixed(1010),
        ..ProptestConfig::default()
    })]

    #[test]
    fn substep_balance(
        pools in proptest::array::uniform9(stock(1e15)),
        biomass in proptest::array::uniform6(stock(1e6)),
        rates in proptest::array::uniform6(fraction()),
    ) {
        let mut s = TankState::seeded_example(crate::SimSeed(10));
        let w = &mut s.water;
        [w.ammonia_total_mg_n_total, w.nitrite_mg_n_total, w.nitrate_mg_n_total,
         w.dissolved_organic_nitrogen_mg_n_total, w.dissolved_organic_carbon_mg_c_total,
         w.phosphate_mg_p_total, w.dissolved_inorganic_carbon_mg_c_total,
         w.dissolved_oxygen_mg_total, w.alkalinity_meq_total] = pools;
        s.microbe.set_decomposer_total(biomass[0]);
        s.microbe.ammonia_oxidizer_biomass_g = biomass[1];
        s.microbe.comammox_biomass_g = biomass[2];
        s.microbe.nitrite_oxidizer_biomass_g = biomass[3];
        s.microbe.denitrifier_activity_index = 1.0;
        let mut pp = s.process_params.clone();
        s.detritus.particulate_organics = OrganicMass::feed(biomass[4], &pp);
        s.detritus.fine_detritus = OrganicMass::feed(biomass[5], &pp);
        pp.decomposer_vmax_per_hour = rates[2];
        pp.decomposer_growth_yield = rates[3];
        pp.aob_vmax_mg_n_per_g_per_hour = 10_000.0*rates[4];
        pp.nob_vmax_mg_n_per_g_per_hour = 10_000.0*rates[5];
        let mut output = NitrogenCycleOutput::default();
        let volume = s.water_volume_l();
        let before = totals(&s);
        nitrogen_substep(&mut s, &pp, volume, 0.25, rates[0], [rates[1]; 3], &mut output);
        for (a,b) in before.into_iter().zip(totals(&s)) { balance(a,b); }
        for component in crate::nitrogen_budget_components(&s).into_iter()
            .chain(crate::carbon_budget_components(&s)).chain(crate::phosphorus_budget_components(&s)) {
            check(&[component.amount_mg]);
        }
        prop_assert_eq!(s.microbe.decomposer_biomass_g, s.microbe.decomposer_by_habitat.values().sum::<f64>());
        for &mass in s.microbe.decomposer_by_habitat.values() { check(&[mass]); }
        check(&[s.water.dissolved_oxygen_mg_total,
            s.water.alkalinity_meq_total, s.detritus.dissolved_feed_residue_g_total,
            output.oxygen_consumed_mg, output.alkalinity_consumed_meq, output.alkalinity_produced_meq,
            output.denitrification_n2_export_mg_n, output.denitrification_doc_consumed_mg_c]);
        balance(pools[7], s.water.dissolved_oxygen_mg_total + output.oxygen_consumed_mg);
        balance(pools[8] + output.alkalinity_produced_meq, s.water.alkalinity_meq_total + output.alkalinity_consumed_meq);
    }

    #[test]
    fn five_budgets(
        [n,c,p,o,alk] in proptest::array::uniform5(stock(1e15)),
        potential in stock(1e10), y in fraction(), logistic in fraction(), rate in fraction(),
    ) {
        let r = MICROBE_N_TO_C_RATIO;
        let k = rate * 10.0;
        let top = potential.min(n).min(o/3.43).min(if k > 0.0 {alk/k} else {f64::MAX});
        let mut v = resolve_nitrifier_step(top,n,c,p,y*0.1,logistic,r);
        let charge = v.limit_tan_charge(alk,k,r);
        let (x,g) = (v.oxidized_n_mg,v.growth_g);
        let used = live_biomass_nitrogen_mg(g,r);
        check(&[x,g,charge]);
        balance(charge,x*k + used/crate::MG_N_PER_MEQ_AMMONIA);
        for (spent, available) in [(x,top),(x+used,n),(live_biomass_carbon_mg(g,r),c),
            (g*MICROBE_P_MG_PER_G_BIOMASS,p),(x*3.43,o),(charge,alk)] {
            prop_assert!(spent <= available*(1.0+16.0*f64::EPSILON) + f64::MIN_POSITIVE);
        }
    }

    #[test]
    fn food_destinations(
        [n_mg,c_mg,p_mg] in proptest::array::uniform3(stock(1e9)),
        oxygen in stock(1e15), assimilation in fraction(), respiration in fraction(), split in fraction(),
        kept in fraction(), offset in prop_oneof![Just(0.0), Just(-1e-9), Just(1e-9), -1e-9..=1e-9]
    ) {
        let food = OrganicMass { n_mg,c_mg,p_mg };
        let mut fine = OrganicMass::default();
        let mut w = WaterState {
            dissolved_oxygen_mg_total: oxygen, ammonia_total_mg_n_total: 0.0,
            dissolved_organic_carbon_mg_c_total: 0.0, dissolved_inorganic_carbon_mg_c_total: 0.0,
            phosphate_mg_p_total: 0.0, ..WaterState::default()
        };
        let excretion = (1.0-respiration)*split;
        let released = respiration + excretion;
        let mut growth = (1.0 - released + offset).clamp(0.0, 1.0);
        // Rounding the sum can put a boundary sample just outside validation.
        // Move it inward by one ulp at 1.0 without discarding the case.
        let deviation = released + growth - 1.0;
        if deviation.abs() > 1e-9 {
            growth = (growth - deviation.signum() * f64::EPSILON).clamp(0.0, 1.0);
        }
        let error = released + growth - 1.0;
        // Validation adds the shares in this same order.
        prop_assert!((-1e-9..=1e-9).contains(&error));
        let r = route_food(&mut w,&mut fine,food,FoodPartition {
            assimilation, respiration, excretion, growth, o2_per_mg_c: 2.67,
            scarce: Some(Scarce { body: OrganicMass { n_mg: 40.0, c_mg: 172.0, p_mg: 2.0 }, kept }),
        });
        check(&[w.ammonia_total_mg_n_total, w.dissolved_organic_carbon_mg_c_total,
            w.dissolved_inorganic_carbon_mg_c_total,w.phosphate_mg_p_total,w.alkalinity_meq_total,
            w.dissolved_oxygen_mg_total,r.oxygen_consumed_mg,r.oxygen_demand_mg,r.oxygen_support]);
        prop_assert!(r.oxygen_support <= 1.0);
        for m in [fine,r.retained] { prop_assert!(m.is_finite() && !m.has_negative()); }
        balance(oxygen, w.dissolved_oxygen_mg_total+r.oxygen_consumed_mg);
        let c_routed = fine.c_mg+r.retained.c_mg+w.dissolved_organic_carbon_mg_c_total+w.dissolved_inorganic_carbon_mg_c_total;
        let used = c_mg * assimilation * r.oxygen_support;
        let rounding = 32.0 * f64::EPSILON * c_mg + f64::MIN_POSITIVE;
        prop_assert!((c_routed - c_mg - used * error).abs() <= rounding);
        balance(n_mg, fine.n_mg+r.retained.n_mg+w.ammonia_total_mg_n_total);
        balance(p_mg, fine.p_mg+r.retained.p_mg+w.phosphate_mg_p_total);
    }
}
