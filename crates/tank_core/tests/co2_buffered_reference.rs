//! Compare the hourly CO₂ step with gas exchange that resolves carbonate
//! speciation throughout the hour. See `docs/REALISM_M11.md`.

use tank_core::{
    systems::chemistry::{
        co2_sat_mg_c_per_l, compute_co2_kla, resolve_carbonate_state, solve_carbonate_equilibrium,
        step_hourly_chemistry_with_budget, CARBONATE_PH_MAX,
    },
    SimSeed, TankState,
};

const TEMPERATURE_C: f64 = 25.0;
const REFERENCE_STEPS: u32 = 512;

/// Label, alkalinity (meq/L) and DIC (mg C/L).
const WATERS: [(&str, f64, f64); 4] = [
    ("soft, elevated", 0.5, 12.0),
    ("hard, elevated", 4.0, 54.0),
    ("soft, depleted", 0.5, 5.9),
    ("hard, depleted", 4.0, 46.5),
];

/// `kLa` (1/h) and the largest relative error of the hourly transfer.
const STEP_ERROR_BOUNDS: [(f64, f64); 6] = [
    (0.1, 0.06),
    (0.3, 0.17),
    (0.5, 0.29),
    (1.0, 0.60),
    (2.0, 0.50),
    (5.0, 0.80),
];

/// Alkalinity (meq/L), DIC (mg C/L), `kLa` (1/h), then the transfer in one hour
/// (mg C/L) without a metabolic source and with [`METABOLIC_SOURCE`].
///
/// These come from 40-digit quadrature, not a time stepper. At fixed alkalinity
/// DIC and CO₂ are explicit functions of `H = [H⁺]`, so the equation separates
/// into `∫ (dDIC/dH) / (kLa (Csat − CO₂(H)) + F) dH = 1 h`, solved for the final
/// `H`. All three cases pass through pH 8 or higher, where buffering matters.
const QUADRATURE_TRANSFERS: [(f64, f64, f64, f64, f64); 3] = [
    (0.5, 5.9, 1.0, 0.203_043_952_225, 0.141_919_555_381),
    (4.0, 46.5, 5.0, 0.568_518_463_278, 0.511_044_098_507),
    (4.0, 54.0, 5.0, -6.143_089_071_528, -6.277_655_599_941),
];
const METABOLIC_SOURCE: f64 = 0.2;

/// The same columns for water that starts at the pH 9 limit. The first two rows
/// stay there, where the equation is linear in DIC. The last two leave it during
/// the hour and continue with the quadrature.
const LIMITED_TRANSFERS: [(f64, f64, f64, f64, f64); 4] = [
    (4.0, 40.0, 1.0, 0.189_616_295_138, 0.189_402_495_670),
    (4.0, 45.0, 5.0, 0.890_834_672_621, 0.889_531_936_893),
    (4.0, 46.0, 5.0, 0.760_402_473_008, 0.719_734_916_178),
    (0.5, 5.7, 2.0, 0.432_827_698_186, 0.340_031_243_054),
];

/// Tank with only gas exchange acting on DIC, at an exact CO₂ `kLa`.
fn exchange_state(alkalinity: f64, dic: f64, k_la: f64) -> TankState {
    let mut state = TankState::new(SimSeed(1));
    let volume_l = state.water_volume_l();
    state.water.temperature_c = TEMPERATURE_C;
    state.water.alkalinity_meq_total = alkalinity * volume_l;
    state.water.dissolved_inorganic_carbon_mg_c_total = dic * volume_l;
    resolve_carbonate_state(&mut state.water, volume_l);
    state.hardware.aeration.enabled = false;
    state.hardware.filter.enabled = false;
    let process = &mut state.process_params;
    process.respiration_dic_rate_mg_c_per_g_per_hour = 0.0;
    process.photosynthesis_dic_rate_mg_c_per_g_per_hour = 0.0;
    process.reaeration_kla_base = 1.0;
    state.process_params.reaeration_kla_base = k_la / compute_co2_kla(&state);
    state
}

/// Molecular CO₂ (mg C/L) as a share of tracked DIC. Below pH 9 the solved
/// species add up to DIC. At the pH 9 limit the solver projects them from
/// alkalinity instead, which is more carbon than the water holds, so only
/// their proportions apply. The two forms meet where the limit starts.
/// Water without DIC holds no CO₂, and without alkalinity it has no species
/// to take proportions of.
fn molecular_co2(dic: f64, alkalinity: f64) -> f64 {
    if dic <= 0.0 {
        return 0.0;
    }
    let eq = solve_carbonate_equilibrium(dic, alkalinity, TEMPERATURE_C, 1.0);
    dic * eq.co2_aq_mmol_per_l / (eq.co2_aq_mmol_per_l + eq.hco3_mmol_per_l + eq.co3_mmol_per_l)
}

/// Integrate dDIC/dt = kLa (Csat − CO₂(DIC, Alk)) + metabolic for one hour
/// with fourth-order Runge–Kutta. Returns the exchanged mass in mg C/L.
fn reference_exchange(alkalinity: f64, dic: f64, k_la: f64, metabolic: f64, steps: u32) -> f64 {
    let saturation = co2_sat_mg_c_per_l(TEMPERATURE_C);
    let rate = |dic: f64| k_la * (saturation - molecular_co2(dic, alkalinity)) + metabolic;
    let dt = f64::from(steps).recip();
    let mut current = dic;
    for _ in 0..steps {
        let a = rate(current);
        let b = rate(current + 0.5 * dt * a);
        let c = rate(current + 0.5 * dt * b);
        let d = rate(current + dt * c);
        current += dt * (a + 2.0 * (b + c) + d) / 6.0;
    }
    current - dic - metabolic
}

#[test]
fn refined_reference_converges_and_never_crosses_equilibrium() {
    for (label, alkalinity, dic) in WATERS {
        let initial_deficit = co2_sat_mg_c_per_l(TEMPERATURE_C) - molecular_co2(dic, alkalinity);
        let mut previous = 0.0;
        for k_la in [0.05, 0.1, 0.3, 0.5, 1.0, 2.0, 5.0] {
            for metabolic in [0.0, 0.2, -0.02] {
                let coarse = reference_exchange(alkalinity, dic, k_la, metabolic, REFERENCE_STEPS);
                let fine = reference_exchange(alkalinity, dic, k_la, metabolic, 1024);
                assert!(
                    (coarse - fine).abs() < 1e-8,
                    "{label} at {k_la}/h with {metabolic}: {coarse} vs {fine}"
                );
            }
            let exchanged = reference_exchange(alkalinity, dic, k_la, 0.0, 1024);
            let deficit =
                co2_sat_mg_c_per_l(TEMPERATURE_C) - molecular_co2(dic + exchanged, alkalinity);
            assert_eq!(exchanged.signum(), initial_deficit.signum(), "{label}");
            assert_eq!(deficit.signum(), initial_deficit.signum(), "{label}");
            assert!(exchanged.abs() > previous, "{label} at {k_la}/h");
            // Carbonate shifts supply CO₂ during the hour, so transfer exceeds
            // relaxation of the molecular pool alone.
            assert!(exchanged.abs() >= -(-k_la).exp_m1() * initial_deficit.abs());
            previous = exchanged.abs();
        }
    }
}

#[test]
fn reference_matches_independent_quadrature() {
    for (alkalinity, dic, k_la, unforced, forced) in QUADRATURE_TRANSFERS {
        let label = format!("alkalinity {alkalinity}, DIC {dic}, {k_la}/h");
        let exchanged =
            |metabolic| reference_exchange(alkalinity, dic, k_la, metabolic, REFERENCE_STEPS);
        for (metabolic, expected) in [(0.0, unforced), (METABOLIC_SOURCE, forced)] {
            let actual = exchanged(metabolic);
            assert!(
                (actual - expected).abs() < 1e-7,
                "{label} with source {metabolic}: {actual} vs {expected}"
            );
        }

        let deficit = co2_sat_mg_c_per_l(TEMPERATURE_C) - molecular_co2(dic, alkalinity);
        let unbuffered = -(-k_la).exp_m1() * deficit;
        assert!(
            (unbuffered / unforced - 1.0).abs() > 0.05,
            "{label}: unbuffered transfer {unbuffered} is too close to {unforced}"
        );

        // Part of the source leaves within the hour. Dropping it from the rate
        // while still subtracting it from the DIC change would give exactly 1.
        let vented = (exchanged(0.0) - exchanged(METABOLIC_SOURCE)) / METABOLIC_SOURCE;
        assert!(
            (0.1..0.9).contains(&vented),
            "{label}: vented share {vented}"
        );
    }
}

#[test]
fn reference_uses_tracked_carbon_at_the_ph_limit() {
    for (alkalinity, dic, k_la, unforced, forced) in LIMITED_TRANSFERS {
        for (metabolic, expected) in [(0.0, unforced), (METABOLIC_SOURCE, forced)] {
            let actual = reference_exchange(alkalinity, dic, k_la, metabolic, REFERENCE_STEPS);
            assert!(
                (actual - expected).abs() < 1e-7,
                "alkalinity {alkalinity}, DIC {dic}, {k_la}/h with source {metabolic}: \
                 {actual} vs {expected}"
            );
        }
    }
}

#[test]
fn water_without_carbon_holds_no_molecular_co2() {
    let k_la = 0.3;
    let saturation = co2_sat_mg_c_per_l(TEMPERATURE_C);
    for (dic, alkalinity) in [(0.0, 0.0), (0.0, 4.0)] {
        assert_eq!(molecular_co2(dic, alkalinity), 0.0);
        let mut state = exchange_state(alkalinity, dic, k_la);
        step_hourly_chemistry_with_budget(&mut state, false);
        let step = state.water.dissolved_inorganic_carbon_mg_c_total / state.water_volume_l();
        // The engine also starts from zero CO₂, so its step sees the whole deficit.
        assert!((step - k_la * saturation).abs() < 1e-12, "step {step}");
        let reference = reference_exchange(alkalinity, dic, k_la, 0.0, REFERENCE_STEPS);
        assert!(
            reference > 0.0 && reference <= k_la * saturation,
            "alkalinity {alkalinity}: reference {reference}"
        );
    }
}

/// While pH stays at the limit CO₂ barely responds to DIC, so one explicit step
/// is accurate and any difference would come from the CO₂ convention.
#[test]
fn hourly_step_and_reference_agree_at_the_ph_limit() {
    for (alkalinity, dic) in [(4.0, 40.0), (4.0, 20.0), (0.5, 4.0), (8.0, 80.0)] {
        for k_la in [0.1, 0.3, 1.0] {
            let mut state = exchange_state(alkalinity, dic, k_la);
            step_hourly_chemistry_with_budget(&mut state, false);
            assert_eq!(state.water.ph, CARBONATE_PH_MAX);
            let step =
                state.water.dissolved_inorganic_carbon_mg_c_total / state.water_volume_l() - dic;
            let reference = reference_exchange(alkalinity, dic, k_la, 0.0, REFERENCE_STEPS);
            let error = (step / reference - 1.0).abs();
            assert!(
                error < 2e-3,
                "alkalinity {alkalinity}, DIC {dic} at {k_la}/h: relative error {error}"
            );
        }
    }
}

#[test]
fn hourly_exchange_stays_within_the_documented_reference_error() {
    println!("| Water | kLa, 1/h | Hourly step | Molecular exponential | Buffered reference |");
    for (label, alkalinity, dic) in WATERS {
        let deficit = co2_sat_mg_c_per_l(TEMPERATURE_C) - molecular_co2(dic, alkalinity);
        for (k_la, bound) in STEP_ERROR_BOUNDS {
            let mut state = exchange_state(alkalinity, dic, k_la);
            let volume_l = state.water_volume_l();
            let before = state.water.clone();
            let budget = step_hourly_chemistry_with_budget(&mut state, false).carbon;
            let change = state.water.dissolved_inorganic_carbon_mg_c_total
                - before.dissolved_inorganic_carbon_mg_c_total;

            assert_eq!(
                state.water.alkalinity_meq_total, before.alkalinity_meq_total,
                "gas exchange carries no charge"
            );
            assert!((budget.in_mg - budget.out_mg - change).abs() < 1e-9);

            let step = change / volume_l;
            let reference = reference_exchange(alkalinity, dic, k_la, 0.0, REFERENCE_STEPS);
            let exponential = -(-k_la).exp_m1() * deficit;
            println!("| {label} | {k_la} | {step:.4} | {exponential:.4} | {reference:.4} |");
            let error = (step / reference - 1.0).abs();
            assert!(
                error <= bound,
                "{label} at {k_la}/h: relative error {error}"
            );
        }
    }
}
