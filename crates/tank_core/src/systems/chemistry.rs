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
    step_hourly_chemistry_with_exposure(state, u8::from(light_on).into());
}

pub(crate) fn step_hourly_chemistry_with_exposure(state: &mut TankState, light_fraction: f64) {
    apply_hourly_chemistry(state, light_fraction);
}

pub fn step_hourly_chemistry_with_budget(state: &mut TankState, light_on: bool) -> BudgetDelta {
    hourly_chemistry_budget(state, u8::from(light_on).into()).0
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
) -> (BudgetDelta, Option<CarbonateBoundaryResidual>) {
    let Some((carbon, eq)) = apply_hourly_chemistry(state, light_fraction) else {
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

fn apply_hourly_chemistry(
    state: &mut TankState,
    light_fraction: f64,
) -> Option<(ElementBudget, CarbonateEquilibrium)> {
    let volume_l = state.water_volume_l();
    if volume_l <= f64::EPSILON {
        return None;
    }

    // The hourly DIC fluxes are explicit sources and sinks in the carbon budget.
    let respiration_dic_mg = state
        .process_params
        .respiration_dic_rate_mg_c_per_g_per_hour
        * respiring_biomass_g(state);
    let photosynthesis_dic_mg = if light_fraction > 0.0 {
        state
            .process_params
            .photosynthesis_dic_rate_mg_c_per_g_per_hour
            * photosynthetic_biomass_g(state)
            * state.hardware.light.intensity_index
            * light_fraction
    } else {
        0.0
    };

    // A capped Euler flux moves molecular CO2 toward atmospheric equilibrium
    // before the carbonate solver redistributes DIC.
    let co2_current_mg_c_per_l = tracked_molecular_co2_mg_c(state) / volume_l;
    let co2_eq_mg_c_per_l = co2_sat_mg_c_per_l(state.water.temperature_c);
    let k_la_co2 = compute_co2_kla(state);
    let co2_exchange_dic_mg =
        k_la_co2.min(1.0) * (co2_eq_mg_c_per_l - co2_current_mg_c_per_l) * volume_l;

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

/// Whole-tank molecular CO₂(aq) and bicarbonate (HCO₃⁻) carbon pools derived
/// from the tracked DIC inventory, expressed in mg C, together with the
/// solved equilibrium pH.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct ProducerCarbonBudget {
    pub co2_aq_mg_c: f64,
    pub hco3_mg_c: f64,
    pub equilibrium_ph: f64,
    /// Carbon that producers may still take before pH stands at the end of the bicarbonate taper.
    headroom_mg_c: f64,
    /// Carbon that a milliequivalent of alkalinity holds at that pH.
    end_mg_c_per_meq: f64,
    /// Carbon wanted by the producers that have not had their turn in this hour.
    wanted_mg_c: f64,
}

impl Default for ProducerCarbonBudget {
    fn default() -> Self {
        Self {
            co2_aq_mg_c: 0.0,
            hco3_mg_c: 0.0,
            equilibrium_ph: 7.0,
            headroom_mg_c: 0.0,
            end_mg_c_per_meq: 0.0,
            wanted_mg_c: 0.0,
        }
    }
}

impl ProducerCarbonBudget {
    /// Carbon available to a producer with the given effective bicarbonate
    /// utilization efficiency (0 = strict CO₂(aq) user, 1 = full HCO₃⁻ access).
    pub(crate) fn accessible_mg_c(self, effective_bicarbonate_efficiency: f64) -> f64 {
        let eff = effective_bicarbonate_efficiency.clamp(0.0, 1.0);
        (self.co2_aq_mg_c.max(0.0) + eff * self.hco3_mg_c.max(0.0)).max(0.0)
    }

    /// Carbon that a growth would take, if it had the hour for itself.
    pub(super) fn attainable_mg_c(self, bicarbonate_efficiency: f64, demand_mg_c: f64) -> f64 {
        demand_mg_c.min(self.accessible_mg_c(bicarbonate_efficiency))
    }

    /// Name what all producers of the hour would take, before the first of them draws.
    pub(crate) fn expect(&mut self, wanted_mg_c: f64) {
        self.wanted_mg_c = wanted_mg_c;
    }

    /// A producer that waited wants another amount, now that others have drawn.
    pub(super) fn replace_expected(&mut self, before_mg_c: f64, now_mg_c: f64) {
        self.wanted_mg_c = (self.wanted_mg_c - before_mg_c).max(0.0) + now_mg_c;
    }

    /// Share of a growth that the carbon allows, if the whole of it takes `demand_mg_c` and adds
    /// `charge_meq` of alkalinity with its nitrogen. It ends with what the producer can reach, or where
    /// the producers of the hour together bring pH to the end of the taper: what is left until there
    /// is shared by what each wants. The end is met in one step, since carbon and alkalinity both
    /// change in proportion to growth, and since a milliequivalent holds a fixed amount of carbon at a
    /// given pH.
    pub(super) fn claim(
        &mut self,
        bicarbonate_efficiency: f64,
        demand_mg_c: f64,
        charge_meq: f64,
    ) -> f64 {
        let attainable = self.attainable_mg_c(bicarbonate_efficiency, demand_mg_c);
        if attainable <= 0.0 {
            return 0.0;
        }
        let of_the_rest = attainable / self.wanted_mg_c.max(attainable);
        self.wanted_mg_c -= attainable;
        // How far a mg of this carbon, with its nitrogen, goes towards the end.
        let approach = 1.0 + self.end_mg_c_per_meq * charge_meq / demand_mg_c;
        let fair = if approach > 0.0 {
            self.headroom_mg_c.max(0.0) * of_the_rest / approach
        } else {
            f64::INFINITY
        };
        attainable.min(fair) / demand_mg_c
    }
}

/// Molecular CO₂(aq) and bicarbonate (HCO₃⁻) in the tracked DIC pool,
/// expressed as whole-tank mg C, along with the resolved equilibrium pH.
pub(crate) fn tracked_carbon_pools_mg_c(state: &TankState) -> ProducerCarbonBudget {
    let dic = state.water.dissolved_inorganic_carbon_mg_c_total;
    let volume_l = state.water_volume_l();
    if volume_l <= f64::EPSILON || dic <= 0.0 {
        return ProducerCarbonBudget::default();
    }
    let temperature_c = state.water.temperature_c;
    let eq = solve_carbonate_equilibrium(
        dic,
        state.water.alkalinity_meq_total,
        temperature_c,
        volume_l,
    );
    // At the pH ceiling the display species are projected from alkalinity.
    // Use only the CO₂ and HCO₃⁻ fractions of the carbon actually tracked in
    // the water so producer draws can never exceed tracked DIC.
    let ka1 = 10.0_f64.powf(-pka1(temperature_c));
    let ka2 = 10.0_f64.powf(-PKA2);
    let (co2_mmol_per_l, hco3_mmol_per_l, _) =
        carbonate_species_for_ph(dic / (12_000.0 * volume_l), eq.ph, ka1, ka2);
    // DIC / alkalinity at the end of the taper, from the quadratic of the solver.
    let h = 10.0_f64.powf(-super::plant_growth::BICARBONATE_PH_COMPENSATION);
    let end_mg_c_per_meq = 12.0 * (h * h + ka1 * h + ka1 * ka2) / (ka1 * h + 2.0 * ka1 * ka2);
    ProducerCarbonBudget {
        co2_aq_mg_c: (co2_mmol_per_l * 12.0 * volume_l).max(0.0),
        hco3_mg_c: (hco3_mmol_per_l * 12.0 * volume_l).max(0.0),
        equilibrium_ph: eq.ph,
        headroom_mg_c: dic - end_mg_c_per_meq * state.water.alkalinity_meq_total,
        end_mg_c_per_meq,
        wanted_mg_c: 0.0,
    }
}

/// Molecular CO₂ in the tracked DIC pool, expressed as whole-tank mg C.
pub fn tracked_molecular_co2_mg_c(state: &TankState) -> f64 {
    tracked_carbon_pools_mg_c(state).co2_aq_mg_c
}

/// Debits inorganic carbon assimilated by plants or algae from free CO₂(aq)
/// first, then from bicarbonate (HCO₃⁻) when the producer's bicarbonate access
/// covers the remainder.
///
/// Both CO₂ fixation (`CO₂ + H₂O → CH₂O + O₂`) and electroneutral HCO₃⁻
/// fixation (`HCO₃⁻ + H₂O → CH₂O + O₂ + OH⁻`, Brewer & Goldman 1976) reduce
/// DIC by 1 mol C per mol fixed while conserving total alkalinity (`ΔAlk = 0`). Only the nitrogen taken
/// with the carbon changes alkalinity, by `charge_meq`.
pub(super) fn consume_producer_carbon(
    state: &mut TankState,
    budget: &mut ProducerCarbonBudget,
    used_mg: f64,
    charge_meq: f64,
) {
    let used_mg = used_mg.max(0.0);
    let co2_used = used_mg.min(budget.co2_aq_mg_c.max(0.0));
    let hco3_used = (used_mg - co2_used).min(budget.hco3_mg_c.max(0.0));
    budget.co2_aq_mg_c = (budget.co2_aq_mg_c - co2_used).max(0.0);
    budget.hco3_mg_c = (budget.hco3_mg_c - hco3_used).max(0.0);
    budget.headroom_mg_c -= used_mg + budget.end_mg_c_per_meq * charge_meq;
    state.water.alkalinity_meq_total = (state.water.alkalinity_meq_total + charge_meq).max(0.0);
    state.water.dissolved_inorganic_carbon_mg_c_total =
        (state.water.dissolved_inorganic_carbon_mg_c_total - used_mg).max(0.0);
}

#[cfg(test)]
mod cancellation_tests {
    use super::*;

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

#[cfg(test)]
mod shared_limit_tests {
    use super::*;
    use crate::systems::{
        algae_growth::{step_hourly_algae, Pace},
        plant_growth::{step_hourly_plants, Canopy, BICARBONATE_PH_COMPENSATION},
    };
    use crate::SimSeed;

    /// An hour with the light of a day on a tank full of plants and algae: carbon taken by each, and pH after.
    fn hour(alkalinity: f64, nitrate: f64, plants_first: bool) -> ([f64; 2], f64) {
        let mut state = TankState::new(SimSeed(42));
        let volume_l = state.water_volume_l();
        let water = &mut state.water;
        water.dissolved_inorganic_carbon_mg_c_total = 20.0 * volume_l;
        water.alkalinity_meq_total = alkalinity * volume_l;
        water.ammonia_total_mg_n_total = 40.0 - nitrate;
        water.nitrate_mg_n_total = nitrate;
        water.phosphate_mg_p_total = 20.0;
        state
            .plant_guilds
            .iter_mut()
            .for_each(|plant| plant.biomass_g = 10.0);
        state.algae.set_periphyton_total(2.0);
        state.algae.suspended_biomass_g = 1.0;

        let canopy = Canopy::of(&state, 1.0);
        let pace = Pace::of(&state, 1.0);
        let mut carbon = tracked_carbon_pools_mg_c(&state);
        carbon.expect(
            canopy.carbon_wanted_mg_c(&state, &carbon) + pace.carbon_wanted_mg_c(&state, &carbon),
        );
        let start = state.water.dissolved_inorganic_carbon_mg_c_total;
        let plants = |state: &mut TankState, carbon: &mut ProducerCarbonBudget| {
            step_hourly_plants(state, &canopy, false, carbon, |_, _| {});
            state.water.dissolved_inorganic_carbon_mg_c_total
        };
        let between = if plants_first {
            let between = plants(&mut state, &mut carbon);
            carbon.expect(pace.carbon_wanted_mg_c(&state, &carbon));
            step_hourly_algae(&mut state, pace, false, &mut carbon);
            between
        } else {
            step_hourly_algae(&mut state, pace, false, &mut carbon);
            let between = state.water.dissolved_inorganic_carbon_mg_c_total;
            carbon.expect(canopy.carbon_wanted_mg_c(&state, &carbon));
            plants(&mut state, &mut carbon);
            between
        };
        let end = state.water.dissolved_inorganic_carbon_mg_c_total;
        let (first, second) = (start - between, between - end);
        let taken = if plants_first {
            [first, second]
        } else {
            [second, first]
        };
        (taken, state.water.ph)
    }

    #[test]
    fn producers_together_stop_at_the_end_of_the_taper_whichever_runs_first() {
        for (alkalinity, nitrate) in [(1.6, 40.0), (1.68, 40.0), (1.68, 0.0)] {
            let [(a, ph_a), (b, ph_b)] = [true, false].map(|f| hour(alkalinity, nitrate, f));
            for ph in [ph_a, ph_b] {
                let short = BICARBONATE_PH_COMPENSATION - ph;
                assert!(
                    (-1e-9..1e-3).contains(&short),
                    "{alkalinity}, {nitrate}: pH {ph}"
                );
            }
            for (a, b) in a.into_iter().zip(b) {
                assert!(a > 1.0 && (a / b - 1.0).abs() < 1e-3, "{a} or {b} mg C");
            }
        }
    }

    #[test]
    fn attached_algae_take_all_that_drifting_ones_leave_until_the_end() {
        let mut state = TankState::new(SimSeed(42));
        // A stone smaller than the 10 cm² that spores settle on shares them with the panes.
        state.geometry.hardscape_area_cm2 = 1.0;
        state.refresh_habitat_registry();
        let volume_l = state.water_volume_l();
        state.water.dissolved_inorganic_carbon_mg_c_total = 20.0 * volume_l;
        state.water.alkalinity_meq_total = 1.70 * volume_l;
        state.water.nitrate_mg_n_total = 2000.0;
        state.water.phosphate_mg_p_total = 400.0;
        let stone = crate::types::HabitatKind::Hardscape;
        state.algae.periphyton_by_habitat.insert(stone, 0.0);
        state.algae.set_periphyton_total(0.1);
        state.algae.suspended_biomass_g = 0.02;
        let pace = Pace::of(&state, 1.0);
        let mut carbon = tracked_carbon_pools_mg_c(&state);
        carbon.expect(pace.carbon_wanted_mg_c(&state, &carbon));
        step_hourly_algae(&mut state, pace, false, &mut carbon);
        assert!(carbon.headroom_mg_c.abs() < 1e-9, "{carbon:?}");
        assert!(carbon.wanted_mg_c.abs() < 1e-9, "{carbon:?}");
    }
}
