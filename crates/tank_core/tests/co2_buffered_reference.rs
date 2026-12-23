//! Compare the hourly CO₂ step with gas exchange that resolves carbonate
//! speciation throughout the hour. See `docs/REALISM_M11.md`.

use tank_core::{
    systems::chemistry::{
        co2_sat_mg_c_per_l, compute_co2_kla, resolve_carbonate_state, solve_carbonate_equilibrium,
        step_hourly_chemistry_with_budget,
    },
    SimSeed, TankState,
};

const TEMPERATURE_C: f64 = 25.0;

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

fn molecular_co2(dic: f64, alkalinity: f64) -> f64 {
    solve_carbonate_equilibrium(dic, alkalinity, TEMPERATURE_C, 1.0).co2_aq_mmol_per_l * 12.0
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
                let coarse = reference_exchange(alkalinity, dic, k_la, metabolic, 128);
                let fine = reference_exchange(alkalinity, dic, k_la, metabolic, 256);
                assert!(
                    (coarse - fine).abs() < 1e-8,
                    "{label} at {k_la}/h with {metabolic}: {coarse} vs {fine}"
                );
            }
            let exchanged = reference_exchange(alkalinity, dic, k_la, 0.0, 256);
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
            let reference = reference_exchange(alkalinity, dic, k_la, 0.0, 128);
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
