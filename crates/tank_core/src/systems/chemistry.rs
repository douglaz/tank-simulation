use super::plant_growth::{bicarbonate_ph_taper, BICARBONATE_PH_COMPENSATION};
use super::shared_carbon::{Background, Plan};
use crate::types::{BudgetDelta, ElementBudget, TankState, WaterState};
use tracing::debug;

// ---------------------------------------------------------------------------
// CO2 gas exchange constants (Henry's law)
// ---------------------------------------------------------------------------
//
// These coefficients stay code-resident instead of preset-layer `param_meta`
// because every source-water preset shares the same carbonate solver. Canonical
// developer-facing provenance lives in the doc comments below and in
// `docs/PROVENANCE_STATUS.md` until a code-constant metadata registry exists.

/// CO2 in the air of a lived-in room, ppm.
///
/// People breathe out more than leaks let go, so a home holds more than the 420 ppm outside. The value is
/// the middle of 564 ppm, the median of new homes in California (Offermann 2009), and 783 ppm, the median
/// of bedrooms in the second French survey of homes. See `docs/REALISM_M28.md`.
///
/// Confidence: literature for the range, expert for one value that holds day and night.
const ROOM_CO2_PPM: f64 = 675.0;

/// Henry's law constant for CO2 at 25°C in mol/(L·atm).
///
/// Source: representative freshwater CO2 solubility tables summarized in
/// Stumm & Morgan, *Aquatic Chemistry*, 3rd ed.
/// Confidence: literature for the 25°C anchor value.
const KH_CO2_25C_MOL_PER_L_ATM: f64 = 3.4e-2;

/// Temperature correction coefficient for Henry's law (dimensionless, K).
///
/// Derived from a first-pass `-ΔH_sol / R` van 't Hoff fit for CO2
/// dissolution across the 15-35°C aquarium target range. Dissolution is
/// exothermic (`ΔH_sol < 0`), so this value is positive: warmer water holds
/// less CO2.
///
/// Confidence: expert. Good enough for the freshwater target envelope, but not
/// yet treated as a standalone literature anchor for broader temperature or
/// salinity regimes.
const KH_TEMP_FACTOR_K: f64 = 2400.0;

/// Reference temperature for the Henry's law constant (25°C in K).
const KH_REFERENCE_T_K: f64 = 298.15;

/// K_LA ratio: CO2 transfer coefficient relative to O2.
///
/// Derived from the square root of the diffusion coefficient ratio:
/// (D_CO2 / D_O2)^0.5 ≈ 0.91
const KLA_CO2_TO_O2_RATIO: f64 = 0.91;

/// Equilibrium dissolved CO2 concentration (mg C/L) at a given temperature,
/// computed from Henry's law with the CO2 of a room.
///
/// At 25°C this returns ≈ 0.275 mg C/L (≈ 1.0 mg CO2/L).
pub fn co2_sat_mg_c_per_l(temperature_c: f64) -> f64 {
    let t_k = temperature_c + 273.15;
    // Temperature-corrected Henry's law constant (van 't Hoff).
    let kh =
        KH_CO2_25C_MOL_PER_L_ATM * (KH_TEMP_FACTOR_K * (1.0 / t_k - 1.0 / KH_REFERENCE_T_K)).exp();
    let pco2_atm = ROOM_CO2_PPM * 1e-6;
    let co2_mol_per_l = kh * pco2_atm;
    // Convert mol CO2/L → mg C/L (molar mass of C = 12 g/mol = 12 000 mg/mol).
    co2_mol_per_l * 12_000.0
}

/// Raw volumetric gas-transfer coefficient K_LA for CO2 (h⁻¹).
///
/// Derived from the O2 K_LA by scaling with the square-root diffusion-
/// coefficient ratio `(D_CO2 / D_O2)^0.5 ≈ 0.91`.
///
/// No Euler stability cap is applied here — callers that feed the value
/// into an explicit Euler step must cap it themselves.
pub fn compute_co2_kla(state: &TankState) -> f64 {
    let k_la_o2 = crate::systems::dissolved_oxygen::compute_o2_kla(state);
    k_la_o2 * KLA_CO2_TO_O2_RATIO
}

// ---------------------------------------------------------------------------
// Carbonate equilibrium constants
// ---------------------------------------------------------------------------

/// Temperature-corrected first dissociation constant pKa1 (Harned & Davis, 1943).
///
/// Source: the Harned & Davis freshwater carbonate relation documented in
/// `docs/carbonate_state_contract.md`.
/// Confidence: literature.
/// Storage note: code-resident because this is a solver-wide equilibrium
/// relation rather than a per-preset tuning value.
///
/// Accurate across the 15-35°C freshwater aquarium target range.
fn pka1(temperature_c: f64) -> f64 {
    let t_k = temperature_c + 273.15;
    3404.71 / t_k + 0.032786 * t_k - 14.8435
}

/// Fixed second dissociation constant pKa2 (first-pass approximation).
///
/// Source: 25°C freshwater carbonate tables, with the first-pass usage and
/// upgrade path documented in `docs/carbonate_state_contract.md`.
/// Confidence: expert. The 10.33 anchor is literature-consistent at 25°C, but
/// holding it fixed across 15–35°C is an intentional simplification.
/// At pH 9.0 the carbonate/bicarbonate ratio has about +25% to −16%
/// relative error versus temperature-corrected pKa2 (see contract).
const PKA2: f64 = 10.33;

/// Storage bounds for the simplified freshwater carbonate solver.
/// At the upper limit carbonate remains a small fraction of the species.
pub const CARBONATE_PH_MIN: f64 = 5.5;
pub const CARBONATE_PH_MAX: f64 = 9.0;

const DIAGNOSTIC_PH_MIN: f64 = 4.0;
const DIAGNOSTIC_PH_MAX: f64 = 10.0;
const NEGLIGIBLE_DIC_MOL_PER_L: f64 = 1e-12;
const NEGLIGIBLE_ALK_EQ_PER_L: f64 = 1e-9;

/// Molar mass of HCO3- in mg/mmol, used to project solved bicarbonate
/// back to the cached `bicarbonate_mg_total` field.
const HCO3_MG_PER_MMOL: f64 = 61.0;

/// Bicarbonate is limited by DIC in the inventory projection and by
/// alkalinity at the pH ceiling.
pub(crate) fn bicarbonate_mass_upper_bound_mg(water: &WaterState) -> f64 {
    let dic_mmol_total = water.dissolved_inorganic_carbon_mg_c_total / 12.0;
    dic_mmol_total.max(water.alkalinity_meq_total) * HCO3_MG_PER_MMOL
}

// ---------------------------------------------------------------------------
// Solver output
// ---------------------------------------------------------------------------

/// Output from the carbonate equilibrium solver.
///
/// All species concentrations are in mmol/L. pH is dimensionless.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CarbonateEquilibrium {
    pub ph: f64,
    pub co2_aq_mmol_per_l: f64,
    pub hco3_mmol_per_l: f64,
    pub co3_mmol_per_l: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CarbonateSolveStatus {
    Stable,
    ZeroDicBufferedLimit,
    NonFiniteNeutralFallback,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct CarbonateSolveOutcome {
    equilibrium: CarbonateEquilibrium,
    status: CarbonateSolveStatus,
}

impl CarbonateSolveOutcome {
    fn stable(equilibrium: CarbonateEquilibrium) -> Self {
        Self {
            equilibrium,
            status: CarbonateSolveStatus::Stable,
        }
    }

    fn zero_dic_buffered_limit(equilibrium: CarbonateEquilibrium) -> Self {
        Self {
            equilibrium,
            status: CarbonateSolveStatus::ZeroDicBufferedLimit,
        }
    }

    fn non_finite_neutral_fallback(equilibrium: CarbonateEquilibrium) -> Self {
        Self {
            equilibrium,
            status: CarbonateSolveStatus::NonFiniteNeutralFallback,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SourceWaterCarbonateValidationError {
    OutOfRangePh(f64),
    NonFiniteNeutralFallback,
}

impl SourceWaterCarbonateValidationError {
    pub fn invalid_value(self) -> f64 {
        match self {
            Self::OutOfRangePh(ph) => ph,
            Self::NonFiniteNeutralFallback => f64::NAN,
        }
    }
}

const NEUTRAL_FALLBACK: CarbonateEquilibrium = CarbonateEquilibrium {
    ph: 7.0,
    co2_aq_mmol_per_l: 0.0,
    hco3_mmol_per_l: 0.0,
    co3_mmol_per_l: 0.0,
};

fn clamp_carbonate_ph(ph: f64) -> (f64, bool) {
    if ph.is_finite() {
        (ph.clamp(CARBONATE_PH_MIN, CARBONATE_PH_MAX), false)
    } else {
        (7.0, true)
    }
}

fn carbonate_species_for_ph(dic_mol_per_l: f64, ph: f64, ka1: f64, ka2: f64) -> (f64, f64, f64) {
    let h = 10.0_f64.powf(-ph);
    let denom = h * h + ka1 * h + ka1 * ka2;
    let co2 = dic_mol_per_l * h * h / denom;
    let hco3 = dic_mol_per_l * ka1 * h / denom;
    let co3 = dic_mol_per_l * ka1 * ka2 / denom;
    (co2 * 1000.0, hco3 * 1000.0, co3 * 1000.0)
}

/// Alkalinity on the analytical carbonate branch at the given pH and DIC.
pub(crate) fn alkalinity_meq_at_ph(water: &WaterState, ph: f64, volume_l: f64) -> f64 {
    let dic_mol_per_l = water.dissolved_inorganic_carbon_mg_c_total / 12_000.0 / volume_l;
    let (_, bicarbonate, carbonate) = carbonate_species_for_ph(
        dic_mol_per_l,
        ph,
        10.0_f64.powf(-pka1(water.temperature_c)),
        10.0_f64.powf(-PKA2),
    );
    (bicarbonate + 2.0 * carbonate) * volume_l
}

/// Return mmol/L at a prescribed pH and carbonate alkalinity (eq/L).
fn carbonate_species_for_alkalinity_ph(
    alk_eq_per_l: f64,
    ph: f64,
    ka1: f64,
    ka2: f64,
) -> (f64, f64, f64) {
    let h = 10.0_f64.powf(-ph);
    let co3_to_hco3 = ka2 / h;
    let hco3 = alk_eq_per_l * 1000.0 / (1.0 + 2.0 * co3_to_hco3);
    (hco3 * (h / ka1), hco3, hco3 * co3_to_hco3)
}

fn carbonate_species_at_resolved_ph(
    dic_mol_per_l: f64,
    alk_eq_per_l: f64,
    ph: f64,
    ka1: f64,
    ka2: f64,
) -> (f64, f64, f64) {
    if ph == CARBONATE_PH_MAX {
        carbonate_species_for_alkalinity_ph(alk_eq_per_l, ph, ka1, ka2)
    } else {
        carbonate_species_for_ph(dic_mol_per_l, ph, ka1, ka2)
    }
}

fn larger_quadratic_root(a: f64, b: f64, c: f64, sqrt_discriminant: f64) -> f64 {
    let numerator = sqrt_discriminant - b;
    // Rationalize the nearly cancelling subtraction. Keep the established
    // evaluation order where cancellation does not dominate the result.
    if b > 0.0 && numerator.abs() <= b * f64::EPSILON.sqrt() {
        -2.0 * c / (sqrt_discriminant + b)
    } else {
        numerator / (2.0 * a)
    }
}

fn acid_only_fallback_ph(dic_mol_per_l: f64, ka1: f64) -> (f64, bool) {
    let c = -ka1 * dic_mol_per_l.max(0.0);
    let discriminant = ka1 * ka1 - 4.0 * c;
    let h = larger_quadratic_root(1.0, ka1, c, discriminant.sqrt());

    if h.is_finite() && h > 0.0 {
        clamp_carbonate_ph(-h.log10())
    } else {
        (7.0, true)
    }
}

fn emit_carbonate_fallback_diagnostic(
    trigger: &'static str,
    fallback_kind: &'static str,
    dic_mol_per_l: f64,
    alk_eq_per_l: f64,
    temperature_c: f64,
    ph: f64,
) {
    debug!(
        target: "tank_core::chemistry",
        carbonate_trigger = trigger,
        carbonate_fallback = fallback_kind,
        dic_mol_per_l,
        alk_eq_per_l,
        temperature_c,
        ph,
        "carbonate solver fallback engaged"
    );
}

fn fallback_acid_dominated(
    dic_mol_per_l: f64,
    alk_eq_per_l: f64,
    temperature_c: f64,
    ka1: f64,
    ka2: f64,
    trigger: &'static str,
) -> CarbonateSolveOutcome {
    let (ph, used_non_finite_fallback) = acid_only_fallback_ph(dic_mol_per_l, ka1);
    let (co2_aq_mmol_per_l, hco3_mmol_per_l, co3_mmol_per_l) =
        carbonate_species_at_resolved_ph(dic_mol_per_l, alk_eq_per_l, ph, ka1, ka2);
    emit_carbonate_fallback_diagnostic(
        trigger,
        "acid_dominated",
        dic_mol_per_l,
        alk_eq_per_l,
        temperature_c,
        ph,
    );

    let equilibrium = CarbonateEquilibrium {
        ph,
        co2_aq_mmol_per_l,
        hco3_mmol_per_l,
        co3_mmol_per_l,
    };

    if used_non_finite_fallback {
        CarbonateSolveOutcome::non_finite_neutral_fallback(equilibrium)
    } else {
        CarbonateSolveOutcome::stable(equilibrium)
    }
}

fn fallback_high_buffer(
    dic_mol_per_l: f64,
    alk_eq_per_l: f64,
    temperature_c: f64,
    ka1: f64,
    ka2: f64,
    trigger: &'static str,
) -> CarbonateSolveOutcome {
    let ph = CARBONATE_PH_MAX;
    let (co2_aq_mmol_per_l, hco3_mmol_per_l, co3_mmol_per_l) =
        carbonate_species_for_alkalinity_ph(alk_eq_per_l, ph, ka1, ka2);
    emit_carbonate_fallback_diagnostic(
        trigger,
        "high_buffer_ceiling",
        dic_mol_per_l,
        alk_eq_per_l,
        temperature_c,
        ph,
    );

    CarbonateSolveOutcome::stable(CarbonateEquilibrium {
        ph,
        co2_aq_mmol_per_l,
        hco3_mmol_per_l,
        co3_mmol_per_l,
    })
}

fn fallback_zero_dic(
    alk_eq_per_l: f64,
    temperature_c: f64,
    ka1: f64,
    ka2: f64,
) -> CarbonateSolveOutcome {
    if alk_eq_per_l <= NEGLIGIBLE_ALK_EQ_PER_L {
        return CarbonateSolveOutcome::stable(NEUTRAL_FALLBACK);
    }

    emit_carbonate_fallback_diagnostic(
        "zero_dic_with_buffer",
        "high_buffer_ceiling",
        0.0,
        alk_eq_per_l,
        temperature_c,
        CARBONATE_PH_MAX,
    );

    let ph = CARBONATE_PH_MAX;
    let (co2_aq_mmol_per_l, hco3_mmol_per_l, co3_mmol_per_l) =
        carbonate_species_for_alkalinity_ph(alk_eq_per_l, ph, ka1, ka2);
    CarbonateSolveOutcome::zero_dic_buffered_limit(CarbonateEquilibrium {
        ph,
        co2_aq_mmol_per_l,
        hco3_mmol_per_l,
        co3_mmol_per_l,
    })
}

fn fallback_outside_quadratic_envelope(
    dic_mol_per_l: f64,
    alk_eq_per_l: f64,
    temperature_c: f64,
    ka1: f64,
    ka2: f64,
) -> CarbonateSolveOutcome {
    if alk_eq_per_l >= dic_mol_per_l {
        fallback_high_buffer(
            dic_mol_per_l,
            alk_eq_per_l,
            temperature_c,
            ka1,
            ka2,
            "outside_quadratic_envelope",
        )
    } else {
        fallback_acid_dominated(
            dic_mol_per_l,
            alk_eq_per_l,
            temperature_c,
            ka1,
            ka2,
            "outside_quadratic_envelope",
        )
    }
}

// ---------------------------------------------------------------------------
// Solver
// ---------------------------------------------------------------------------

/// Solves the freshwater carbonate equilibrium analytically.
///
/// Given total DIC, total alkalinity, temperature, and water volume, computes
/// pH and the three carbonate species concentrations using a closed-form
/// quadratic in \[H+\]. See `docs/carbonate_state_contract.md` for derivation.
///
/// The solver is deterministic, O(1), and uses no iteration.
fn solve_carbonate_equilibrium_outcome(
    dic_mg_c_total: f64,
    alkalinity_meq_total: f64,
    temperature_c: f64,
    volume_l: f64,
) -> CarbonateSolveOutcome {
    if volume_l <= f64::EPSILON {
        return CarbonateSolveOutcome::stable(NEUTRAL_FALLBACK);
    }

    // Convert stored totals to molar concentrations.
    let dic = dic_mg_c_total / 12_000.0 / volume_l;
    let alk = alkalinity_meq_total / 1_000.0 / volume_l;

    let ka1 = 10.0_f64.powf(-pka1(temperature_c));
    let ka2 = 10.0_f64.powf(-PKA2);

    if dic <= NEGLIGIBLE_DIC_MOL_PER_L {
        return fallback_zero_dic(alk, temperature_c, ka1, ka2);
    }

    // Negligible alkalinity: treat the water as carbonic-acid dominated so
    // gameplay surfaces an acid crash instead of snapping back to neutral pH.
    if alk <= NEGLIGIBLE_ALK_EQ_PER_L {
        return fallback_acid_dominated(dic, alk, temperature_c, ka1, ka2, "low_alkalinity");
    }

    // Quadratic in [H+]:  a·H² + b·H + c = 0
    //   a = Alk
    //   b = Ka1·(Alk − DIC)
    //   c = Ka1·Ka2·(Alk − 2·DIC)
    let a = alk;
    let b = ka1 * (alk - dic);
    let c = ka1 * ka2 * (alk - 2.0 * dic);

    let discriminant = b * b - 4.0 * a * c;

    if discriminant < 0.0 {
        return fallback_outside_quadratic_envelope(dic, alk, temperature_c, ka1, ka2);
    }

    let sqrt_d = discriminant.sqrt();
    let h1 = larger_quadratic_root(a, b, c, sqrt_d);
    let h2 = (-b - sqrt_d) / (2.0 * a);

    // Pick the positive root. In the common DIC > Alk regime exactly one
    // root is positive. If both are (unusual), prefer the one inside the
    // diagnostic guard band pH 4.0-10.0.
    let h = if h1 > 0.0 && h2 <= 0.0 {
        h1
    } else if h2 > 0.0 && h1 <= 0.0 {
        h2
    } else if h1 > 0.0 && h2 > 0.0 {
        let ph1 = -h1.log10();
        let ph2 = -h2.log10();
        let in1 = (DIAGNOSTIC_PH_MIN..=DIAGNOSTIC_PH_MAX).contains(&ph1);
        let in2 = (DIAGNOSTIC_PH_MIN..=DIAGNOSTIC_PH_MAX).contains(&ph2);
        match (in1, in2) {
            (true, false) => h1,
            (false, true) => h2,
            _ => h1.max(h2),
        }
    } else {
        // No positive root: fallback.
        return fallback_outside_quadratic_envelope(dic, alk, temperature_c, ka1, ka2);
    };

    // Preserve the analytical solution in range. At the upper boundary
    // project from alkalinity while keeping tracked DIC authoritative.
    // The lower boundary keeps its historic DIC-preserving acid solve.
    let (ph, used_non_finite_fallback) = clamp_carbonate_ph(-h.log10());
    let (co2_aq_mmol_per_l, hco3_mmol_per_l, co3_mmol_per_l) =
        carbonate_species_at_resolved_ph(dic, alk, ph, ka1, ka2);

    let equilibrium = CarbonateEquilibrium {
        ph,
        co2_aq_mmol_per_l,
        hco3_mmol_per_l,
        co3_mmol_per_l,
    };

    if used_non_finite_fallback {
        CarbonateSolveOutcome::non_finite_neutral_fallback(equilibrium)
    } else {
        CarbonateSolveOutcome::stable(equilibrium)
    }
}

pub fn solve_carbonate_equilibrium(
    dic_mg_c_total: f64,
    alkalinity_meq_total: f64,
    temperature_c: f64,
    volume_l: f64,
) -> CarbonateEquilibrium {
    solve_carbonate_equilibrium_outcome(
        dic_mg_c_total,
        alkalinity_meq_total,
        temperature_c,
        volume_l,
    )
    .equilibrium
}

/// Predicts the carbonate equilibrium for source-water inputs expressed per
/// liter. This shares the exact same runtime solver path used for live water.
pub fn preview_source_water_carbonate_equilibrium(
    dic_mg_c_per_l: f64,
    alkalinity_meq_per_l: f64,
    temperature_c: f64,
) -> CarbonateEquilibrium {
    solve_carbonate_equilibrium_outcome(dic_mg_c_per_l, alkalinity_meq_per_l, temperature_c, 1.0)
        .equilibrium
}

/// Validates that a source-water profile resolves inside the calibrated
/// freshwater source-water envelope.
///
/// Clamp-boundary results are rejected so shipped and custom source waters stay
/// away from acid-crash and high-buffer fallback cases, except for the
/// deliberate zero-DIC-with-buffer alkaline limit at `CARBONATE_PH_MAX`.
pub fn validate_source_water_carbonate_profile(
    dic_mg_c_per_l: f64,
    alkalinity_meq_per_l: f64,
    temperature_c: f64,
) -> Result<CarbonateEquilibrium, SourceWaterCarbonateValidationError> {
    let outcome = solve_carbonate_equilibrium_outcome(
        dic_mg_c_per_l,
        alkalinity_meq_per_l,
        temperature_c,
        1.0,
    );
    if matches!(
        outcome.status,
        CarbonateSolveStatus::NonFiniteNeutralFallback
    ) {
        return Err(SourceWaterCarbonateValidationError::NonFiniteNeutralFallback);
    }

    let eq = outcome.equilibrium;
    let allow_zero_dic_buffered_limit =
        matches!(outcome.status, CarbonateSolveStatus::ZeroDicBufferedLimit);

    if eq.ph <= CARBONATE_PH_MIN || (eq.ph >= CARBONATE_PH_MAX && !allow_zero_dic_buffered_limit) {
        Err(SourceWaterCarbonateValidationError::OutOfRangePh(eq.ph))
    } else {
        Ok(eq)
    }
}

/// Ammonium assimilation consumes one equivalent per mole. Oxidized N
/// assimilation returns one. Use the net uptake after any nutrient refunds.
pub(super) fn nitrogen_uptake_alkalinity_meq(tan_mg_n: f64, oxidized_mg_n: f64) -> f64 {
    (oxidized_mg_n - tan_mg_n) / crate::MG_N_PER_MEQ_AMMONIA
}

/// Projects solved bicarbonate concentration (mmol/L) back to the cached
/// `WaterState.bicarbonate_mg_total` field.
pub fn bicarbonate_mg_total_from_mmol_per_l(hco3_mmol_per_l: f64, volume_l: f64) -> f64 {
    hco3_mmol_per_l.max(0.0) * HCO3_MG_PER_MMOL * volume_l.max(0.0)
}

/// Resolves the carbonate equilibrium and updates `WaterState.ph` and
/// `WaterState.bicarbonate_mg_total` from the solver output.
///
/// Call this after any mutation of DIC, alkalinity, or temperature to keep
/// derived caches consistent.
pub fn resolve_carbonate_state(water: &mut WaterState, volume_l: f64) {
    resolve_and_cache(water, volume_l);
}

fn resolve_and_cache(water: &mut WaterState, volume_l: f64) -> CarbonateEquilibrium {
    let eq = solve_carbonate_equilibrium(
        water.dissolved_inorganic_carbon_mg_c_total,
        water.alkalinity_meq_total,
        water.temperature_c,
        volume_l,
    );
    water.ph = eq.ph;
    water.bicarbonate_mg_total = bicarbonate_mg_total_from_mmol_per_l(eq.hco3_mmol_per_l, volume_l);
    eq
}

// ---------------------------------------------------------------------------
// NH3 speciation (unchanged)
// ---------------------------------------------------------------------------

pub fn compute_nh3_mg_n_per_l(tan_mg_n_per_l: f64, ph: f64, temp_c: f64) -> f64 {
    let pka = 0.09018 + 2729.92 / (273.2 + temp_c);
    let fraction_nh3 = 1.0 / (1.0 + 10.0_f64.powf(pka - ph));
    tan_mg_n_per_l * fraction_nh3
}

// ---------------------------------------------------------------------------
// Hourly chemistry step
// ---------------------------------------------------------------------------

pub fn step_hourly_chemistry(state: &mut TankState, light_on: bool) {
    apply_hourly_chemistry(state, u8::from(light_on).into(), None);
}

pub fn step_hourly_chemistry_with_budget(state: &mut TankState, light_on: bool) -> BudgetDelta {
    hourly_chemistry_budget(state, u8::from(light_on).into(), None).0
}

pub(crate) struct CarbonateBoundaryResidual {
    pub alk_meq: f64,
    pub dic_mg_c: f64,
}

/// Return signed species-minus-tracked residuals from the hourly solve that
/// populated the carbonate caches.
pub(crate) fn hourly_chemistry_budget(
    state: &mut TankState,
    light_fraction: f64,
    plan: Option<Plan>,
) -> (BudgetDelta, Option<CarbonateBoundaryResidual>) {
    let Some((carbon, eq)) = apply_hourly_chemistry(state, light_fraction, plan) else {
        return (BudgetDelta::default(), None);
    };
    let residual = (eq.ph == CARBONATE_PH_MIN || eq.ph == CARBONATE_PH_MAX).then(|| {
        let volume_l = state.water_volume_l();
        CarbonateBoundaryResidual {
            alk_meq: (eq.hco3_mmol_per_l + 2.0 * eq.co3_mmol_per_l) * volume_l
                - state.water.alkalinity_meq_total,
            dic_mg_c: (eq.co2_aq_mmol_per_l + eq.hco3_mmol_per_l + eq.co3_mmol_per_l)
                * 12.0
                * volume_l
                - state.water.dissolved_inorganic_carbon_mg_c_total,
        }
    });
    (
        BudgetDelta {
            carbon,
            ..BudgetDelta::default()
        },
        residual,
    )
}

/// Carbon that the tank breathes out in an hour and that growth takes only to repay it, mg C.
fn hourly_metabolism_mg_c(state: &TankState, light_fraction: f64) -> [f64; 2] {
    let params = &state.process_params;
    let respired = params.respiration_dic_rate_mg_c_per_g_per_hour * respiring_biomass_g(state);
    let fixed = if light_fraction > 0.0 {
        params.photosynthesis_dic_rate_mg_c_per_g_per_hour
            * photosynthetic_biomass_g(state)
            * state.hardware.light.intensity_index
            * light_fraction
    } else {
        0.0
    };
    [respired, fixed]
}

/// What the water's own chemistry does to carbon in `hours` of the hour.
pub(crate) fn background(state: &TankState, light_fraction: f64, hours: f64) -> Background {
    let [respired, fixed] = hourly_metabolism_mg_c(state, light_fraction);
    Background {
        respired_mg_c: hours * respired,
        fixed_mg_c: hours * fixed,
        k_la: hours * compute_co2_kla(state),
        saturation_mg_c_per_l: co2_sat_mg_c_per_l(state.water.temperature_c),
    }
}

/// With a `plan` the exchange with the air and the fixed photosynthesis have been worked out together with growth.
pub(crate) fn apply_hourly_chemistry(
    state: &mut TankState,
    light_fraction: f64,
    plan: Option<Plan>,
) -> Option<(ElementBudget, CarbonateEquilibrium)> {
    let volume_l = state.water_volume_l();
    if volume_l <= f64::EPSILON {
        return None;
    }

    // The hourly DIC fluxes are explicit sources and sinks in the carbon budget.
    let [respiration_dic_mg, fixed_mg] = hourly_metabolism_mg_c(state, light_fraction);
    let photosynthesis_dic_mg = plan.map_or(fixed_mg, |plan| plan.fixed_mg_c);

    // Without growth, a capped Euler flux moves molecular CO2 toward its equilibrium with the air
    // before the carbonate solver redistributes DIC.
    let co2_exchange_dic_mg = plan.map(|plan| plan.from_air_mg_c).unwrap_or_else(|| {
        let co2_current_mg_c_per_l = tracked_molecular_co2_mg_c(state) / volume_l;
        let co2_eq_mg_c_per_l = co2_sat_mg_c_per_l(state.water.temperature_c);
        compute_co2_kla(state).min(1.0) * (co2_eq_mg_c_per_l - co2_current_mg_c_per_l) * volume_l
    });

    let dic_before_mg = state.water.dissolved_inorganic_carbon_mg_c_total.max(0.0);
    let carbon_in_mg = respiration_dic_mg.max(0.0) + co2_exchange_dic_mg.max(0.0);
    let carbon_out_requested_mg = photosynthesis_dic_mg.max(0.0) + (-co2_exchange_dic_mg).max(0.0);
    let carbon_out_mg = carbon_out_requested_mg.min(dic_before_mg + carbon_in_mg);

    state.water.dissolved_inorganic_carbon_mg_c_total =
        (dic_before_mg + carbon_in_mg - carbon_out_mg).max(0.0);

    let equilibrium = resolve_and_cache(&mut state.water, volume_l);
    Some((
        ElementBudget {
            in_mg: carbon_in_mg,
            out_mg: carbon_out_mg,
        },
        equilibrium,
    ))
}

pub(crate) fn respiring_biomass_g(state: &TankState) -> f64 {
    let plant_biomass_g: f64 = state.plant_guilds.iter().map(|plant| plant.biomass_g).sum();
    let algae_biomass_g = state.algae.suspended_biomass_g + state.algae.periphyton_biomass_g;
    let microbe_biomass_g = state.microbe.decomposer_biomass_g
        + state.microbe.surface_film_biomass_g
        + state.microbe.ammonia_oxidizer_biomass_g
        + state.microbe.nitrite_oxidizer_biomass_g
        + state.microbe.comammox_biomass_g;
    let shrimp_biomass_g = state.animal.wet_biomass_g(&state.shrimp_params);

    plant_biomass_g + algae_biomass_g + microbe_biomass_g + shrimp_biomass_g
}

pub(crate) fn photosynthetic_biomass_g(state: &TankState) -> f64 {
    let plant_biomass_g: f64 = state.plant_guilds.iter().map(|plant| plant.biomass_g).sum();
    plant_biomass_g + state.algae.periphyton_biomass_g + state.algae.suspended_biomass_g
}

/// Molecular CO₂ in the tracked DIC pool, expressed as whole-tank mg C.
///
/// At the pH ceiling the displayed species are projected from alkalinity. This is the CO₂ fraction of the
/// carbon that the water holds, so that no more than that can leave it.
pub fn tracked_molecular_co2_mg_c(state: &TankState) -> f64 {
    let volume_l = state.water_volume_l();
    if volume_l <= f64::EPSILON {
        return 0.0;
    }
    let dic_mg_c_per_l = state.water.dissolved_inorganic_carbon_mg_c_total / volume_l;
    Buffer::of(state).carbon(dic_mg_c_per_l)[0] * volume_l
}

/// [H⁺] at [`CARBONATE_PH_MIN`], mol/L.
const LARGEST_H: f64 = 3.162_277_660_168_379_5e-6;

/// The carbonate system of a water at its alkalinity and temperature, for many amounts of DIC in a row.
pub(crate) struct Buffer {
    ka1: f64,
    ka1_ka2: f64,
    /// As the carbon that bicarbonate of that alkalinity holds, mg C/L.
    pub(crate) alkalinity: f64,
}

impl Buffer {
    pub(crate) fn of(state: &TankState) -> Self {
        let ka1 = 10.0_f64.powf(-pka1(state.water.temperature_c));
        Self {
            ka1,
            ka1_ka2: ka1 * 10.0_f64.powf(-PKA2),
            alkalinity: 12.0 * state.water.alkalinity_meq_total / state.water_volume_l(),
        }
    }

    /// Moles of DIC that an equivalent of alkalinity holds where producers can take no more, from the
    /// quadratic of the solver.
    pub(crate) fn end_per_alkalinity(&self) -> f64 {
        let h = 10.0_f64.powf(-BICARBONATE_PH_COMPENSATION);
        let bicarbonate = self.ka1 * h;
        (h * h + bicarbonate + self.ka1_ka2) / (bicarbonate + 2.0 * self.ka1_ka2)
    }

    /// Free CO₂, and bicarbonate as far as producers can still use it at that pH, mg C/L.
    pub(crate) fn carbon(&self, dic: f64) -> [f64; 2] {
        // [`solve_carbonate_equilibrium`] in one line, with its limits.
        let acid_only = self.alkalinity <= 12_000.0 * NEGLIGIBLE_ALK_EQ_PER_L;
        let b = self.ka1 * (self.alkalinity - dic);
        let c = self.ka1_ka2 * (self.alkalinity - 2.0 * dic);
        let root = (b * b - 4.0 * self.alkalinity * c).max(0.0).sqrt();
        let h = if acid_only {
            let carbon = dic.max(0.0) / 12_000.0;
            0.5 * ((self.ka1 * (self.ka1 + 4.0 * carbon)).sqrt() - self.ka1)
        } else if b > 0.0 {
            -2.0 * c / (root + b)
        } else {
            (root - b) / (2.0 * self.alkalinity)
        };
        let h = h.clamp(1e-9, LARGEST_H);
        let bicarbonate = self.ka1 * h;
        let per_carbon = dic / (h * h + bicarbonate + self.ka1_ka2);
        let taper = if h > 1e-8 {
            1.0
        } else {
            bicarbonate_ph_taper(-h.log10())
        };
        [per_carbon * h * h, taper * per_carbon * bicarbonate]
    }

    pub(crate) fn headroom(&self, left_mg_c: f64) -> Headroom {
        Headroom {
            left_mg_c,
            end_mg_c_per_meq: 12.0 * self.end_per_alkalinity(),
        }
    }
}

/// What producers may still take before pH stands at the end of the bicarbonate taper, by the plan of the step.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Headroom {
    left_mg_c: f64,
    /// Carbon that a milliequivalent of alkalinity holds at that pH.
    end_mg_c_per_meq: f64,
}

impl Headroom {
    /// Share of a growth that stays short of the end, if the whole of it takes `demand_mg_c` and adds
    /// `charge_meq` of alkalinity with its nitrogen. What producers take has been shared with this in
    /// mind, so it only cuts off what the plan of the step got wrong.
    pub(super) fn claim(&self, demand_mg_c: f64, charge_meq: f64) -> f64 {
        let way = demand_mg_c + self.end_mg_c_per_meq * charge_meq;
        if way <= 0.0 {
            // It leads away from the end, so it fits even where nothing is left.
            return 1.0;
        }
        (self.left_mg_c.max(0.0) / way).min(1.0)
    }
}

/// Take the carbon of a growth from the water, with the nitrogen that changes its alkalinity.
///
/// Both CO₂ fixation (`CO₂ + H₂O → CH₂O + O₂`) and electroneutral HCO₃⁻
/// fixation (`HCO₃⁻ + H₂O → CH₂O + O₂ + OH⁻`, Brewer & Goldman 1976) reduce
/// DIC by 1 mol C per mol fixed while conserving total alkalinity (`ΔAlk = 0`). Only the nitrogen taken
/// with the carbon changes alkalinity, by `charge_meq`.
pub(super) fn consume_producer_carbon(
    state: &mut TankState,
    headroom: &mut Headroom,
    used_mg: f64,
    charge_meq: f64,
) {
    let used_mg = used_mg.max(0.0);
    headroom.left_mg_c -= used_mg + headroom.end_mg_c_per_meq * charge_meq;
    state.water.alkalinity_meq_total = (state.water.alkalinity_meq_total + charge_meq).max(0.0);
    state.water.dissolved_inorganic_carbon_mg_c_total =
        (state.water.dissolved_inorganic_carbon_mg_c_total - used_mg).max(0.0);
}

#[cfg(test)]
mod cancellation_tests {
    use super::*;

    #[test]
    fn without_headroom_only_what_uses_it_up_is_refused() {
        let spent = Headroom {
            left_mg_c: 0.0,
            end_mg_c_per_meq: 12.0,
        };
        // Ammonium takes alkalinity along, and pH falls.
        assert_eq!(spent.claim(1.0, -0.1), 1.0);
        assert_eq!(spent.claim(1.0, 0.0), 0.0);
        assert_eq!(spent.claim(1.0, 0.1), 0.0);
    }

    #[test]
    fn carbonate_quadratic_preserves_a_small_positive_root() {
        let (a, b, c) = (1.0, 1.0, -1.0e-20);
        let discriminant: f64 = b * b - 4.0 * a * c;
        assert_eq!(larger_quadratic_root(a, b, c, discriminant.sqrt()), -c);
        assert_eq!(acid_only_fallback_ph(-c, b), (CARBONATE_PH_MAX, false));
    }
}

#[cfg(test)]
mod properties {
    use super::*;
    use proptest::prelude::*;

    proptest! {
        #![proptest_config(ProptestConfig {
            rng_seed: proptest::test_runner::RngSeed::Fixed(1011),
            ..ProptestConfig::default()
        })]

        #[test]
        fn carbonate_solution(
            carbon in prop_oneof![Just(0.0), Just(1e15), 1e-5..1e6, 1.0..1e15],
            factor in prop_oneof![Just(0.0), Just(1.0), Just(2.0_f64.next_down()),
                Just(2.0), 0.0..2.0, 1.9999..2.0, Just(12.0)],
            volume in prop_oneof![Just(f64::EPSILON.next_up()), Just(1e9), 1.0..500.0],
            temp in prop_oneof![Just(f64::from_bits(1)), Just(100.0_f64.next_down()), 1.0..99.0],
        ) {
            let charge = carbon / 12.0 * factor;
            let eq = solve_carbonate_equilibrium(carbon, charge, temp, volume);
            prop_assert!((CARBONATE_PH_MIN..=CARBONATE_PH_MAX).contains(&eq.ph));
            let species = [eq.co2_aq_mmol_per_l, eq.hco3_mmol_per_l, eq.co3_mmol_per_l];
            prop_assert!(species.iter().all(|x| x.is_finite() && *x >= 0.0));

            let dic = carbon / 12_000.0 / volume;
            let a = charge / 1_000.0 / volume;
            // Producers and the air plan with the quadratic of the buffer.
            if dic > NEGLIGIBLE_DIC_MOL_PER_L && eq.ph < CARBONATE_PH_MAX {
                let ka1 = 10.0_f64.powf(-pka1(temp));
                let ka1_ka2 = ka1 * 10.0_f64.powf(-PKA2);
                let buffer = Buffer { ka1, ka1_ka2, alkalinity: 12_000.0 * a };
                let ratio = buffer.carbon(12_000.0 * dic)[0] / (12.0 * eq.co2_aq_mmol_per_l);
                prop_assert!((ratio - 1.0).abs() < 1e-9, "free CO2 {ratio} of the solver's");
            }
            if dic > NEGLIGIBLE_DIC_MOL_PER_L && a > NEGLIGIBLE_ALK_EQ_PER_L && a < 2.0 * dic {
                let k = 10.0_f64.powf(-pka1(temp));
                let b = k * (a - dic);
                let c = k * 10.0_f64.powf(-PKA2) * (a - 2.0 * dic);
                let h = larger_quadratic_root(a, b, c, (b*b - 4.0*a*c).sqrt());
                prop_assert!(h.is_finite() && h > 0.0);
                let scale = a*h*h + (b*h).abs() + c.abs();
                prop_assert!((a*h*h + b*h + c).abs() <= 3e-8 * scale);
                prop_assert_eq!(eq.ph, (-h.log10()).clamp(CARBONATE_PH_MIN, CARBONATE_PH_MAX));
                if eq.ph < CARBONATE_PH_MAX {
                    let recovered = species.iter().sum::<f64>() * 12.0 * volume;
                    prop_assert!((recovered - carbon).abs() <= 1e-6 + 32.0*f64::EPSILON*carbon);
                }
            }
        }
    }
}
