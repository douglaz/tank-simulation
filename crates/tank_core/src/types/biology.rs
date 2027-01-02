use serde::{Deserialize, Serialize};

use super::growing::{AgeGroup, Diet, Fed, Shells};
use super::OrganicMass;
use crate::invariants::MAX_ORGANIC_GRAMS;
use crate::types::habitat::{HabitatKind, HabitatMap};
use crate::types::substrate::SubstrateLayerState;

/// A cohort of berried females that became berried on the same day.
/// Separate cohorts ensure that only completed clutches resolve,
/// preserving the clutch-resolution invariant.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EggCohort {
    pub count: u32,
    /// Days of development, of which `egg_duration_days` make a hatchling.
    pub progress_days: f64,
    /// Eggs that each of them laid. They stay as many until they hatch, however the adults grow or change.
    pub eggs: u32,
    /// Water temperature on the night of laying, for a species whose eggs heat spoils before they are laid.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ripened_c: Option<f64>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum PlantGuild {
    FastStem,
    RootFeedingRosette,
    /// Without roots, on stones and wood. Feeds from the water alone.
    Moss,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PlantGuildState {
    pub guild: PlantGuild,
    pub biomass_g: f64,
    /// Nitrogen and phosphorus of a gram of its tissue, mg. Between [`super::LEAST_PLANT_TISSUE`] and
    /// [`super::FULL_PLANT_TISSUE`].
    pub tissue_mg_per_g: [f64; 2],
    pub health_index: f64,
    pub crowding_index: f64,
    pub habitat_index: f64,
    /// Omitted when the guild-specific uptake bias applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub water_column_uptake_bias: Option<f64>,
    /// Omitted when the guild-specific uptake bias applies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub substrate_uptake_bias: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AlgaeState {
    pub suspended_biomass_g: f64,
    /// Total periphyton biomass (grams). Kept in sync as the sum of
    /// `periphyton_by_habitat` values by [`AlgaeState::sync_periphyton_total`].
    pub periphyton_biomass_g: f64,
    pub nuisance_index: f64,
    /// Per-habitat periphyton biomass pools (grams).
    /// Habitats with meaningful periphyton: the panes, Hardscape, PlantSurfaces,
    /// SubstrateSurface. FilterMedia carries minimal periphyton (dark).
    /// SubstrateDeep carries none (no light).
    pub periphyton_by_habitat: HabitatMap,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MicrobeState {
    /// Total decomposer biomass (grams). Kept in sync as the sum of
    /// `decomposer_by_habitat` values by [`MicrobeState::sync_decomposer_total`].
    pub decomposer_biomass_g: f64,
    pub ammonia_oxidizer_biomass_g: f64,
    pub nitrite_oxidizer_biomass_g: f64,
    pub comammox_biomass_g: f64,
    pub maturity_index: f64,
    /// Per-habitat decomposer biomass pools (grams).
    /// Decomposers thrive in FilterMedia (high flow/O2), SubstrateSurface
    /// (detritus processing), SubstrateDeep (anaerobic/suboxic).
    /// The panes, Hardscape and PlantSurfaces carry modest decomposer biofilm.
    pub decomposer_by_habitat: HabitatMap,
    /// Denitrifier community activity index (0.0–1.0).
    /// Represents the maturation of the anaerobic microbial community in
    /// suboxic substrate zones. Starts near zero in fresh substrate and
    /// ramps up over weeks as the denitrifier community establishes.
    /// Updated daily alongside biofilter maturity.
    pub denitrifier_activity_index: f64,
    /// Microbes of the film on the water's surface (grams). They are not among the decomposers above.
    pub surface_film_biomass_g: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MicrofaunaState {
    pub population_index: f64,
    pub grazing_pressure_index: f64,
    /// Retained organic matter from consumer routing.
    /// Microfauna are index-based so this lightweight reserve pool serves as
    /// the explicit "retained" destination required by the routing contract.
    pub reserve: OrganicMass,
    /// What is left of the last daily meal, digested and breathed out until the next one.
    pub digesting: OrganicMass,
}

/// Per-stage cohort with its own count, reserve, condition, and ages.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StageCohort {
    pub count: u32,
    /// Assimilated organic reserve for this stage.
    pub reserve: OrganicMass,
    /// Condition index for this stage, in [0, 1].
    pub condition_index: f64,
    /// The broods of a young stage, the oldest first. Those that no group holds have just come.
    pub ages: Vec<AgeGroup>,
    /// Empty shells that shrimp of this stage shed.
    pub shells: Vec<Shells>,
}

pub const DEFAULT_STAGE_CONDITION_INDEX: f64 = 0.8;

impl Default for StageCohort {
    fn default() -> Self {
        Self {
            count: 0,
            reserve: OrganicMass::default(),
            condition_index: DEFAULT_STAGE_CONDITION_INDEX,
            ages: Vec::new(),
            shells: Vec::new(),
        }
    }
}

impl MicrofaunaState {
    pub fn reserve_g(&self) -> f64 {
        self.reserve.dry_mass_g()
    }
}

impl StageCohort {
    pub fn reserve_g(&self) -> f64 {
        self.reserve.dry_mass_g()
    }

    /// Adds entrants to a stage cohort.
    ///
    /// Empty stages are re-seeded from the incoming animals so stale reserve,
    /// condition, or maturation state cannot leak into newly recruited shrimp.
    /// Return any displaced reserve for routing to fine detritus.
    #[must_use]
    pub fn receive_entrants(
        &mut self,
        incoming_count: u32,
        incoming_reserve: OrganicMass,
        incoming_condition_index: f64,
    ) -> OrganicMass {
        if incoming_count == 0 {
            return OrganicMass::default();
        }

        let incoming_condition_index = incoming_condition_index.clamp(0.0, 1.0);
        let previous_count = self.count;
        if previous_count == 0 {
            self.count = incoming_count;
            let displaced = std::mem::replace(&mut self.reserve, incoming_reserve);
            self.condition_index = incoming_condition_index;
            self.ages.clear();
            return displaced;
        }

        let total_count = previous_count.saturating_add(incoming_count);
        self.count = total_count;
        self.reserve += incoming_reserve;
        self.condition_index = ((f64::from(previous_count) * self.condition_index)
            + (f64::from(incoming_count) * incoming_condition_index))
            / f64::from(total_count);
        OrganicMass::default()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnimalState {
    /// Adult stage cohort.
    pub adult: StageCohort,
    /// Sub-adult stage cohort (intermediate between juvenile and adult).
    pub sub_adult: StageCohort,
    /// Juvenile stage cohort.
    pub juvenile: StageCohort,
    /// What is left of the last daily meal of all stages, digested and breathed out until the next
    /// one. Each animal holds a share by its appetite, here and of the food that was given.
    pub digesting: OrganicMass,
    /// What is left of the food given by hand, of which each hour digests the same share.
    pub digesting_given: OrganicMass,
    pub fed: Fed,
    /// How much faster juveniles grow in the water of the last midnight than in the days of their profile.
    #[serde(default = "no_faster", skip_serializing_if = "is_no_faster")]
    pub juvenile_pace: f64,
    #[serde(skip)]
    pub diet: Diet,
    /// Subset bookkeeping only: these shrimp are already included in
    /// `adult.count` and therefore do not represent an extra biomass pool.
    pub berried_females_count: u32,
    pub molt_stress_index: f64,
    pub reproductive_readiness_index: f64,
    pub egg_progress_days: f64,
    /// Per-cohort egg tracking for clutch-resolution invariant.
    pub egg_cohorts: Vec<EggCohort>,
    /// Hidden hourly stress accumulators, reset after daily processing.
    pub hourly_nh3_stress_accum: f64,
    pub hourly_nitrite_stress_accum: f64,
    pub hourly_low_do_stress_accum: f64,
    pub hourly_heat_stress_accum: f64,
    pub hourly_cold_stress_accum: f64,
    pub hourly_instability_stress_accum: f64,
    /// Hourly acute osmotic shock accumulator, reset after daily processing.
    pub hourly_osmotic_stress_accum: f64,
    /// Sum of hourly pH and KH mismatch divided by 24.
    pub daily_water_mismatch: f64,
    /// Salt-dependent larvae hatched today and yesterday, in that order.
    pub saltwater_larvae: [u32; 2],
    /// Current normalized acute osmotic stress index in [0, 1], derived hourly
    /// from mismatch between current water and shrimp ionic acclimation state.
    pub osmotic_stress_index: f64,
    /// Shrimp acclimated general hardness baseline (°dGH). Relaxes exponentially
    /// toward ambient GH over `osmotic_acclimation_tau_days`.
    pub acclimated_gh_d: f64,
    /// Shrimp acclimated carbonate hardness baseline (°dKH). Relaxes
    /// exponentially toward ambient KH over `osmotic_acclimation_tau_days`.
    pub acclimated_kh_d: f64,
    /// Shrimp acclimated 7-ion estimated TDS baseline (mg/L). Relaxes
    /// exponentially toward ambient estimated TDS over `osmotic_acclimation_tau_days`.
    pub acclimated_tds_mg_per_l: f64,
    /// Given food that the colony ate in each hour of the last day, by the hour of the clock, in g of organic
    /// matter. An hour gives way to the same one of the next day.
    pub given_by_hour: [f64; 24],
    /// Females that are ready to lay and wait for their next molt, with what rounding left over, which may be below zero.
    pub spawn_progress_accum: f64,
    /// Signed rounding carry for deterministic clutch-resolution counts.
    pub hatch_success_carry: f64,
    /// Failed molt accumulator, in [0, 1].
    pub failed_molt_accum: f64,
    /// Whether all molts of the last night with any succeeded.
    pub last_molt_success: bool,
    /// How many adults, sub-adults and juveniles shed their shell last midnight and lived.
    pub shed_last_night: [u32; 3],
}

/// How feeding demand and the reserve for a molt grow with adult body mass
/// from one species to another.
///
/// Glazier (2005), doi:10.1017/S1464793105006834, Table 1: metabolic rate grows with body
/// mass to the power 0.718 ± 0.056 (95% limits), the mean within 29 decapod species.
pub(crate) const METABOLIC_MASS_EXPONENT: f64 = 0.72;

pub const DEFAULT_SHRIMP_BODY_NITROGEN_MG_PER_G_WET_MASS: f64 = 27.586206896551722;
pub const DEFAULT_SHRIMP_BODY_CARBON_MG_PER_G_WET_MASS: f64 = 172.41379310344828;

/// Species-specific shrimp parameters materialized from ShrimpPreset.
/// Stored in TankState for deterministic save/load.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ShrimpRuntimeParams {
    pub species_id: String,
    pub species_name: String,
    /// Body toward which adults grow.
    pub adult_mass_g: f64,
    /// Body at which a sub-adult is grown up.
    pub mature_mass_g: f64,
    pub sub_adult_mass_g: f64,
    pub juvenile_mass_g: f64,
    pub optimal_temp_min_c: f64,
    pub optimal_temp_max_c: f64,
    pub gh_min_d: f64,
    pub gh_max_d: f64,
    pub ph_min: f64,
    pub ph_max: f64,
    pub kh_min_d: f64,
    pub kh_max_d: f64,
    pub saltwater_development: bool,
    pub base_mortality_factor: f64,
    pub base_spawn_rate: f64,
    /// Days from laying to hatching, at the first temperature of `egg_days_at_c` if there is one.
    pub egg_duration_days: u32,
    /// Three temperatures, the coldest first, and the days that eggs took to hatch there. Omitted, they take as long
    /// in any water.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub egg_days_at_c: Option<[[f64; 2]; 3]>,
    pub hatch_success_base: f64,
    pub juvenile_sensitivity: f64,
    pub high_temp_repro_penalty_start_c: f64,
    /// Where hardly any breeding is left, and the last temperature at which warmth holds no molt back.
    pub high_temp_repro_penalty_full_c: f64,
    /// Share of laying and hatching that is left at `high_temp_repro_penalty_start_c`. With it heat spoils eggs by the
    /// water in which they were laid. Omitted, it is a half, and the water in which they hatch counts.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub high_temp_repro_shoulder: Option<f64>,
    /// Temperature from which no egg hatches, for a species of which a source tells it. No eggs are laid then from
    /// `high_temp_repro_penalty_full_c` on. Omitted, a twentieth of both is left in any warmth.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_hatch_from_c: Option<f64>,
    /// Width of the cold-side reproduction ramp below `optimal_temp_min_c`
    /// before the fixed minimum temperature factor is reached.
    pub low_temp_repro_ramp_width_c: f64,
    /// Species/body-composition nitrogen content used for mortality routing and
    /// closed-system shrimp biomass accounting.
    ///
    /// Default preserves the phase-1 tracked wet-mass composition that earlier
    /// releases derived implicitly from the generic detrital `feed_n_to_c_ratio`.
    pub body_nitrogen_mg_per_g_wet_mass: f64,
    /// Species/body-composition carbon content used for mortality routing and
    /// closed-system shrimp biomass accounting.
    ///
    /// Default preserves the phase-1 tracked wet-mass composition that earlier
    /// releases derived implicitly from the generic detrital `feed_n_to_c_ratio`.
    pub body_carbon_mg_per_g_wet_mass: f64,
    /// Elemental phosphorus in mg per gram of wet shrimp tissue.
    pub body_phosphorus_mg_per_g_wet_mass: f64,
    /// Base days for juvenile -> sub-adult transition at optimal conditions, and at the first temperature of
    /// `juvenile_days_at_c` if there is one.
    pub juvenile_to_subadult_days: f64,
    /// Three temperatures, the coldest first, and the days that fed juveniles took to grow into sub-adults there.
    /// Omitted, they grow as fast in any water.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub juvenile_days_at_c: Option<[[f64; 2]; 3]>,
    /// Base days for sub-adult -> adult transition at optimal conditions.
    pub subadult_to_adult_days: f64,
    /// Minimum condition for juvenile maturation to proceed.
    pub juvenile_maturation_condition_threshold: f64,
    /// Minimum condition for sub-adult maturation to proceed.
    pub subadult_maturation_condition_threshold: f64,
    /// Base inter-molt period at optimal conditions (days).
    pub base_molt_interval_days: f64,
    /// Maximum immediate mortality probability for a stage after a failed molt.
    pub failed_molt_mortality_scale: f64,
    /// Failed-molt accumulator increase applied for each stage that fails
    /// a molt on a resolved day.
    pub failed_molt_accum_increase_per_failed_stage: f64,
    /// Failed-molt accumulator recovery applied for each stage that succeeds
    /// on a fully successful resolved day.
    pub failed_molt_accum_recovery_per_successful_stage: f64,
    /// Fraction of `failed_molt_accum` blended back into `molt_stress_index`
    /// after the explicit daily molt resolution pass.
    pub failed_molt_stress_blend: f64,
    /// Stress sensitivity multiplier for sub-adult mortality.
    pub sub_adult_sensitivity: f64,
    /// Juveniles per successful, fully funded clutch.
    pub base_clutch_size: u32,
    /// Adult condition that gives half support to today's readiness target.
    /// The stored name is retained for save and preset compatibility.
    pub min_clutch_condition: f64,
    /// Minimum calcium concentration (mg/L) for full molt mineral support.
    pub ca_min_mg_per_l: f64,
    /// Minimum magnesium concentration (mg/L) for full molt mineral support.
    pub mg_min_mg_per_l: f64,
    /// Reserve target as a fraction of organic body mass required for full
    /// molt support.
    pub molt_reserve_fraction: f64,
    /// Lower bound applied to reserve support so reserve shortfall degrades,
    /// but does not zero out, the blended molt condition score.
    pub molt_reserve_factor_floor: f64,
    /// Blend weight for condition index in the molt condition modifier.
    pub molt_condition_weight: f64,
    /// Blend weight for reserve support in the molt condition modifier.
    pub molt_reserve_weight: f64,
    /// Minimum blended molt-condition modifier that should emit a
    /// `PoorCondition` diagnostic on molt failure.
    pub molt_failure_poor_condition_threshold: f64,
    /// Minimum instability index that should emit a
    /// `ChemistryInstability` diagnostic on molt failure/stress events.
    pub molt_failure_instability_threshold: f64,
    /// Degrees Celsius below `optimal_temp_min_c` required to reach the cold
    /// floor in `temp_condition_factor`.
    pub temp_condition_low_divisor_c: f64,
    /// Degrees Celsius above `optimal_temp_max_c` over which heat would take all condition in
    /// `temp_condition_factor`. Half of them lead to the condition that kills. The daily thermal
    /// contribution to `molt_stress_index` goes by the same degrees.
    pub temp_condition_high_divisor_c: f64,
    /// Minimum temperature-support factor allowed by `temp_condition_factor`
    /// once the cold/hot penalty ramps have fully saturated.
    pub temp_condition_min_factor: f64,
    /// Molt-stress index threshold above which a `MoltStressWarning` event
    /// should fire.
    pub molt_stress_warning_threshold: f64,
    /// Molt-stress index threshold above which molt stress contributes to the
    /// generic mortality stress total.
    pub molt_stress_mortality_threshold: f64,
    /// Relative GH contribution within the mineral-stress blend used to update
    /// `molt_stress_index`.
    pub molt_stress_mineral_gh_weight: f64,
    /// Relative calcium contribution within the mineral-stress blend used to
    /// update `molt_stress_index`.
    pub molt_stress_mineral_ca_weight: f64,
    /// Relative magnesium contribution within the mineral-stress blend used to
    /// update `molt_stress_index`.
    pub molt_stress_mineral_mg_weight: f64,
    /// Weight of mineral stress in the overall molt-stress pressure blend.
    pub molt_stress_pressure_mineral_weight: f64,
    /// Weight of chemistry instability in the overall molt-stress pressure
    /// blend.
    pub molt_stress_pressure_instability_weight: f64,
    /// Weight of low condition in the overall molt-stress pressure blend.
    pub molt_stress_pressure_condition_weight: f64,
    /// Population condition index below which low condition contributes to the
    /// daily `molt_stress_index` pressure blend.
    pub molt_stress_condition_midpoint: f64,
    /// Weight of thermal stress in the overall molt-stress pressure blend.
    pub molt_stress_pressure_thermal_weight: f64,
    /// Upper clamp applied to the thermal component before it is blended into
    /// daily `molt_stress_index` pressure.
    pub molt_stress_thermal_cap: f64,
    /// Weight of short-horizon hourly stress accumulation in the overall
    /// molt-stress pressure blend.
    pub molt_stress_pressure_hourly_weight: f64,
    /// EMA smoothing factor applied when `molt_stress_index` is rising toward
    /// today's pressure.
    pub molt_stress_rise_smoothing: f64,
    /// EMA smoothing factor applied when `molt_stress_index` is decaying toward
    /// today's pressure.
    pub molt_stress_decay_smoothing: f64,
    /// Degrees GH above `gh_max_d` required to apply the full high-mineral
    /// penalty in `molt_mineral_modifier` and the shared reproduction GH
    /// penalty curve.
    pub molt_gh_excess_penalty_divisor: f64,
    /// Floor applied to the low-GH branch after the quadratic deficit curve,
    /// to Ca/Mg sub-factors inside `molt_mineral_modifier`, and to the shared
    /// reproduction GH penalty curve so mineral shortfalls degrade outcomes
    /// without forcing a hard zero.
    pub molt_mineral_factor_floor: f64,
    /// Base inter-molt period for juveniles (days). Shorter than adults.
    pub juvenile_molt_interval_days: f64,
    /// Base inter-molt period for sub-adults (days).
    pub sub_adult_molt_interval_days: f64,
    /// Minimum overall molt score required for a molt to succeed.
    pub molt_success_threshold: f64,
    /// Ratio of `gh_min_d` below which molt attempts fail regardless of the
    /// blended success score.
    pub critical_molt_gh_ratio: f64,
    /// Species-specific factor governing how strongly chloride inhibits nitrite
    /// uptake at the gills. Higher values mean stronger protection per unit of
    /// Cl:NO2 ratio. Used in the effective nitrite hazard formula:
    ///   effective_hazard = [NO2] / (1 + chloride_protection_factor * [Cl] / [NO2])
    ///
    /// Confidence: medium. Directionally well-supported by freshwater crustacean
    /// literature (Cl- competes with NO2- at gill uptake sites); the scalar is
    /// calibrated so that Cl:NO2 > 10:1 yields < 20% of unprotected hazard.
    pub chloride_protection_factor: f64,
    /// Unionized ammonia threshold (mg N/L NH3) above which hourly NH3 stress
    /// begins accumulating.
    pub nh3_stress_threshold_mg_n_per_l: f64,
    /// Scaling applied to NH3 excess above
    /// `nh3_stress_threshold_mg_n_per_l` when routing hourly NH3 stress into
    /// mortality and molt-stress channels.
    pub nh3_stress_response_scale: f64,
    /// Dissolved-oxygen reference (mg/L) used to normalize the daily
    /// condition-support factor.
    pub condition_do_reference_mg_l: f64,
    /// Linear NH3 sensitivity applied inside the daily condition-support
    /// factor: `1 - nh3_mg_l * sensitivity`.
    pub condition_nh3_sensitivity: f64,
    /// Linear effective-nitrite sensitivity applied inside the daily
    /// condition-support factor: `1 - effective_hazard_mg_l * sensitivity`.
    pub condition_nitrite_sensitivity: f64,
    /// Weight applied to the accumulated hourly stress sum before it is
    /// subtracted from the daily condition-support product.
    pub condition_hourly_stress_penalty_weight: f64,

    // ── Reproduction suppression parameters ────────────────────────────────
    /// Density (shrimp per litre) below which per-capita reproduction is
    /// unaffected. Above this, breeding rate declines monotonically.
    pub density_repro_threshold_per_l: f64,
    /// Density (shrimp per litre) at which the density factor reaches 50%
    /// of its unpenalised value (half-suppression point).
    pub density_repro_half_suppression_per_l: f64,
    /// Surface that a grown shrimp of 120 mg clears of hatchlings in a night, in cm². One of another mass clears as much
    /// more or less as the surface of its body has.
    pub hatchling_loss_cm2_per_day: f64,
    /// TAN concentration (mg N/L) above which reproduction is suppressed.
    pub tan_repro_threshold_mg_n_per_l: f64,
    /// TAN concentration (mg N/L) at which the reproduction TAN curve reaches
    /// its fixed minimum factor. The default preserves the legacy
    /// `excess / (threshold * 2.0)` decline span after suppression begins.
    pub tan_repro_full_suppression_mg_n_per_l: f64,
    /// NO2 concentration (mg N/L) above which reproduction is suppressed.
    pub no2_repro_threshold_mg_n_per_l: f64,
    /// NO2 concentration (mg N/L) at which the reproduction nitrite curve
    /// reaches its fixed minimum factor. The default preserves the legacy
    /// `excess / (threshold * 2.0)` decline span after suppression begins.
    pub no2_repro_full_suppression_mg_n_per_l: f64,
    /// Temperature swing (°C per day) that begins to trigger egg dropping
    /// in berried females.
    pub egg_drop_temp_swing_c: f64,
    /// Instability index threshold above which egg dropping can occur.
    pub egg_drop_instability_threshold: f64,
    /// Maximum daily egg-drop probability even under severe instability.
    pub egg_drop_max_probability: f64,
    /// Dissolved-oxygen reference used to normalize hatch success during egg
    /// development.
    pub egg_oxygen_reference_mg_l: f64,
    /// EMA smoothing factor applied when reproductive readiness moves toward
    /// today's target.
    pub reproductive_readiness_smoothing: f64,
    /// Adult condition threshold for full support of today's readiness target.
    /// It tapers toward half support at `min_clutch_condition`.
    /// The stored name is retained for save and preset compatibility.
    pub full_clutch_condition_threshold: f64,
    /// Temperature swing (°C per day) that contributes a full unit of
    /// instability pressure.
    pub instability_temp_swing_c: f64,
    /// pH swing per day that contributes a full unit of instability pressure.
    pub instability_ph_swing: f64,
    /// GH swing (°dGH per day) that contributes a full unit of instability pressure.
    pub instability_gh_swing_d: f64,
    /// Dissolved oxygen swing (mg/L per day) that contributes a full unit of
    /// instability pressure.
    pub instability_do_swing_mg_l: f64,
    /// Smoothing applied when instability is rising.
    pub instability_rise_smoothing: f64,
    /// Smoothing applied when instability is decaying.
    pub instability_decay_smoothing: f64,

    // ── Osmotic shock and ionic acclimation parameters ─────────────────────
    /// Exponential ionic acclimation time constant (days). Governs how fast
    /// shrimp internal osmotic baselines relax toward ambient water GH, KH,
    /// and estimated TDS after a water chemistry shift.
    pub osmotic_acclimation_tau_days: f64,
    /// General hardness mismatch (°dGH) corresponding to unit normalized
    /// osmotic mismatch before deadband subtraction.
    pub osmotic_shock_gh_scale_d: f64,
    /// Carbonate hardness mismatch (°dKH) corresponding to unit normalized
    /// osmotic mismatch before deadband subtraction.
    pub osmotic_shock_kh_scale_d: f64,
    /// Estimated 7-ion TDS mismatch (mg/L) corresponding to unit normalized
    /// osmotic mismatch before deadband subtraction.
    pub osmotic_shock_tds_scale_mg_per_l: f64,
    /// Normalized ionic mismatch threshold below which routine water drift
    /// produces zero acute osmotic shock.
    pub osmotic_shock_deadband: f64,
    /// Daily stress units accumulated per unit excess normalized osmotic
    /// mismatch above `osmotic_shock_deadband`.
    pub osmotic_stress_response_scale: f64,
    /// Weight in [0, 1] coupling acute `osmotic_stress_index` into molt-stress
    /// pressure and molt-success failure risk.
    pub osmotic_molt_risk_weight: f64,
}

/// Tracks recent chemistry swings for shrimp stress calculations.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StabilityTracker {
    pub prev_temp_c: f64,
    pub prev_ph: f64,
    pub prev_gh_d: f64,
    pub prev_do_mg_l: f64,
    pub last_temp_swing_c: f64,
    pub instability_index: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DetritusState {
    pub particulate_organics: OrganicMass,
    /// All crumbs, whatever they came from.
    pub fine_detritus: OrganicMass,
    /// What is known of their origin. The rest is litter that nobody ate yet.
    pub origins: CrumbOrigins,
    pub dissolved_feed_residue_g_total: f64,
}

/// Parts of the crumbs, all of them counted in `fine_detritus`.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq)]
pub struct CrumbOrigins {
    /// Food that was given, and what shrimp left of it.
    pub food: OrganicMass,
    /// Dead shrimp, dead larvae and eggs that were lost.
    pub bodies: OrganicMass,
    /// What shrimp left of all else that they ate.
    pub feces: OrganicMass,
    /// What a gram of these feces is worth, as a part of what a gram of food given is.
    pub feces_worth: f64,
}

/// Crumbs taken from a tank, by origin.
pub(crate) struct Crumbs {
    of: CrumbOrigins,
    litter: OrganicMass,
}

impl Crumbs {
    pub fn total(&self) -> OrganicMass {
        self.of.food + self.of.bodies + self.of.feces + self.litter
    }

    /// What they are worth, in g of food given.
    pub fn worth_g(&self, params: &super::ProcessParams) -> f64 {
        (self.of.food + self.of.bodies).dry_mass_g()
            + self.litter.dry_mass_g() * params.litter_worth
            + self.of.feces.dry_mass_g() * self.of.feces_worth
    }
}

impl DetritusState {
    /// All crumbs by origin.
    pub(crate) fn crumbs(&self) -> Crumbs {
        let all = self.fine_detritus;
        let mut of = self.origins;
        // No part is more than the whole, by rounding or because somebody took crumbs away by hand.
        let known = of.food + of.bodies + of.feces;
        let fits = [
            (all.n_mg, known.n_mg),
            (all.c_mg, known.c_mg),
            (all.p_mg, known.p_mg),
        ]
        .into_iter()
        .filter(|(all, known)| known > all)
        .map(|(all, known)| all / known)
        .fold(1.0, f64::min);
        if fits < 1.0 {
            for part in [&mut of.food, &mut of.bodies, &mut of.feces] {
                *part = part.scale(fits);
            }
        }
        let rest = all - (of.food + of.bodies + of.feces);
        let litter = OrganicMass {
            n_mg: rest.n_mg.max(0.0),
            c_mg: rest.c_mg.max(0.0),
            p_mg: rest.p_mg.max(0.0),
        };
        Crumbs { of, litter }
    }

    /// Take a share of what was food given, of bodies and of all else.
    pub(crate) fn take_crumbs(&mut self, [food, bodies, rest]: [f64; 3]) -> Crumbs {
        let mut left = self.crumbs();
        let taken = Crumbs {
            of: CrumbOrigins {
                food: left.of.food.take_fraction(food),
                bodies: left.of.bodies.take_fraction(bodies),
                feces: left.of.feces.take_fraction(rest),
                feces_worth: left.of.feces_worth,
            },
            litter: left.litter.take_fraction(rest),
        };
        self.fine_detritus = left.total();
        self.origins = left.of;
        taken
    }

    pub(crate) fn add_food(&mut self, crumbs: OrganicMass) {
        self.fine_detritus += crumbs;
        self.origins.food += crumbs;
    }

    pub(crate) fn add_bodies(&mut self, dead: OrganicMass) {
        self.fine_detritus += dead;
        self.origins.bodies += dead;
    }

    fn add_feces(&mut self, feces: OrganicMass, worth: f64) {
        let (new_g, old_g) = (feces.dry_mass_g(), self.origins.feces.dry_mass_g());
        if new_g > 0.0 {
            let worth_g = worth * new_g + self.origins.feces_worth * old_g;
            self.origins.feces_worth = (worth_g / (new_g + old_g)).min(1.0);
        }
        self.fine_detritus += feces;
        self.origins.feces += feces;
    }

    /// Shrimp have eaten these crumbs, and `fresh` that is worth as much as food given. Return what they assimilate. They
    /// get less out of poor food, and what they leave of it lies here again.
    pub(crate) fn leave_feces(
        &mut self,
        eaten: &Crumbs,
        fresh: OrganicMass,
        params: &super::ProcessParams,
    ) -> OrganicMass {
        let share = params.shrimp_assimilation_efficiency;
        let mut gut = eaten.of.food.scale(share);
        self.add_food(eaten.of.food - gut);
        for (food, worth) in [
            (fresh + eaten.of.bodies, 1.0),
            (eaten.litter, params.litter_worth),
            (eaten.of.feces, eaten.of.feces_worth),
        ] {
            let assimilated = food.scale(share * worth);
            gut += assimilated;
            self.add_feces(food - assimilated, worth * params.feces_worth);
        }
        gut
    }

    pub fn particulate_organics_g_total(&self) -> f64 {
        self.particulate_organics.dry_mass_g()
    }
    pub fn fine_detritus_g_total(&self) -> f64 {
        self.fine_detritus.dry_mass_g()
    }
}

impl Default for PlantGuildState {
    fn default() -> Self {
        Self {
            guild: PlantGuild::FastStem,
            biomass_g: 5.0,
            tissue_mg_per_g: super::FULL_PLANT_TISSUE,
            health_index: 0.8,
            crowding_index: 0.1,
            habitat_index: 0.8,
            water_column_uptake_bias: Some(0.9),
            substrate_uptake_bias: Some(0.2),
        }
    }
}

impl AlgaeState {
    /// Recalculate `periphyton_biomass_g` as the sum of per-habitat pools.
    pub fn sync_periphyton_total(&mut self) {
        self.periphyton_biomass_g = self.periphyton_by_habitat.values().sum();
    }

    /// Set the total periphyton and redistribute to habitat pools proportionally.
    /// Use this instead of writing `periphyton_biomass_g` directly when habitat
    /// pools are already populated, to keep the two in sync.
    pub fn set_periphyton_total(&mut self, total_g: f64) {
        let old_sum: f64 = self.periphyton_by_habitat.values().sum();
        if old_sum > f64::EPSILON && total_g >= 0.0 {
            let scale = total_g / old_sum;
            for biomass in self.periphyton_by_habitat.values_mut() {
                *biomass *= scale;
            }
        } else if total_g > f64::EPSILON && !self.periphyton_by_habitat.is_empty() {
            // Map is zeroed out; distribute uniformly across existing keys.
            share_equally(&mut self.periphyton_by_habitat, total_g);
        }
        self.periphyton_biomass_g = total_g;
    }

    // Preserve the periphyton extinction threshold during redistribution.
    fn active_periphyton_g(&self) -> f64 {
        if self.periphyton_biomass_g <= f64::EPSILON {
            0.0
        } else {
            self.periphyton_biomass_g
        }
    }

    /// Distribute the lumped periphyton biomass into habitat pools using
    /// light-exposure-weighted fractions from the habitat registry.
    /// Called when per-habitat pools are empty.
    pub fn distribute_periphyton_to_habitats(&mut self, registry: &[super::habitat::HabitatEntry]) {
        let total = self.active_periphyton_g();
        self.periphyton_by_habitat = normalize_biomass_by_weight(
            total,
            &HabitatMap::default(),
            registry,
            periphyton_habitat_affinity,
        );
    }

    /// Reconcile persisted per-habitat pools with the current habitat registry.
    ///
    /// This keeps biomass tied to currently available habitats after hardware,
    /// plants, or substrate change. Biomass stranded on removed habitats is
    /// redistributed across the remaining valid habitats without changing the
    /// aggregate total.
    pub fn normalize_periphyton_habitats(&mut self, registry: &[super::habitat::HabitatEntry]) {
        self.periphyton_by_habitat = normalize_biomass_by_weight(
            self.active_periphyton_g(),
            &self.periphyton_by_habitat,
            registry,
            periphyton_habitat_affinity,
        );
        self.sync_periphyton_total();
    }
}

impl MicrobeState {
    /// Recalculate `decomposer_biomass_g` as the sum of per-habitat pools.
    pub fn sync_decomposer_total(&mut self) {
        self.decomposer_biomass_g = self.decomposer_by_habitat.values().sum();
    }

    /// Set the total decomposer biomass and rescale active habitat pools.
    /// Use this instead of writing `decomposer_biomass_g` directly.
    pub fn set_decomposer_total(&mut self, total_g: f64) {
        let old_sum: f64 = self.decomposer_by_habitat.values().sum();
        if old_sum > f64::EPSILON && total_g >= 0.0 {
            let scale = total_g / old_sum;
            for biomass in self.decomposer_by_habitat.values_mut() {
                *biomass *= scale;
            }
        } else if total_g >= 0.0 && !self.decomposer_by_habitat.is_empty() {
            share_equally(&mut self.decomposer_by_habitat, total_g);
        }
        // Keep the caller's total for ordinary stocks. Registry refresh uses
        // it as the target when rescaling the rounded habitat shares.
        if total_g > 0.0 && (total_g <= f64::EPSILON || self.decomposer_by_habitat.is_empty()) {
            self.finish_decomposer_allocation(total_g);
        } else {
            self.decomposer_biomass_g = total_g;
        }
    }

    fn finish_decomposer_allocation(&mut self, total_g: f64) {
        // Subnormal shares round to whole units of the smallest positive
        // number, so their sum can miss the stock by several units. Adding
        // and subtracting them is exact. Trim the shares to the stock and
        // give the first pool whatever is left.
        if total_g > 0.0 && total_g < f64::MIN_POSITIVE {
            let mut unallocated = total_g;
            for biomass in self.decomposer_by_habitat.values_mut() {
                *biomass = biomass.min(unallocated);
                unallocated -= *biomass;
            }
            if let Some(biomass) = self.decomposer_by_habitat.values_mut().next() {
                *biomass += unallocated;
            }
        }
        self.sync_decomposer_total();
        // If no habitat clears the affinity cutoff, keep the stock on glass.
        // If every rounded share underflows, keep it in the first eligible pool.
        if total_g > 0.0 && self.decomposer_biomass_g == 0.0 {
            let kind = self
                .decomposer_by_habitat
                .keys()
                .next()
                .copied()
                .unwrap_or(HabitatKind::BackGlass);
            self.decomposer_by_habitat.insert(kind, total_g);
            self.decomposer_biomass_g = total_g;
        }
    }

    /// Distribute the lumped decomposer biomass into habitat pools using
    /// flow+oxygen-weighted fractions from the habitat registry.
    /// Called when per-habitat pools are empty.
    pub fn distribute_decomposer_to_habitats(&mut self, registry: &[super::habitat::HabitatEntry]) {
        let total = self.decomposer_biomass_g;
        self.decomposer_by_habitat = normalize_biomass_by_weight(
            total,
            &HabitatMap::default(),
            registry,
            decomposer_habitat_affinity,
        );
        self.finish_decomposer_allocation(total);
    }

    /// Reconcile persisted per-habitat pools with the current habitat registry.
    ///
    /// This removes biomass from habitats that no longer exist and
    /// redistributes it across eligible habitats. Glass holds the stock if
    /// no habitat clears the affinity cutoff.
    pub fn normalize_decomposer_habitats(&mut self, registry: &[super::habitat::HabitatEntry]) {
        self.decomposer_by_habitat = normalize_biomass_by_weight(
            self.decomposer_biomass_g,
            &self.decomposer_by_habitat,
            registry,
            decomposer_habitat_affinity,
        );
        self.finish_decomposer_allocation(self.decomposer_biomass_g);
    }
}

/// Lay what grows on the panes and the hardscape over `areas`, in the order of
/// [`HabitatKind::HARD`], as thick on each. A stock out of range stays as it is, for the checks to find.
pub(super) fn spread_evenly(pools: &mut HabitatMap, areas: &[f64]) {
    let total_g: f64 = HabitatKind::HARD
        .iter()
        .filter_map(|kind| pools.get(kind))
        .sum();
    let area: f64 = areas.iter().sum();
    let sound = HabitatKind::HARD
        .iter()
        .filter_map(|kind| pools.get(kind))
        .all(|biomass| (0.0..=MAX_ORGANIC_GRAMS).contains(biomass));
    if sound && total_g > 0.0 && area > 0.0 {
        for (kind, share) in HabitatKind::HARD.into_iter().zip(areas) {
            pools.insert(kind, total_g * (share / area));
        }
    }
}

/// Give every habitat in `pools` the same amount, with the panes and the hardscape as one.
fn share_equally(pools: &mut HabitatMap, total_g: f64) {
    let hard = pools.keys().filter(|kind| kind.is_hard()).count();
    let share = total_g / (pools.len() - hard + usize::from(hard > 0)) as f64;
    for (kind, biomass) in pools.iter_mut() {
        *biomass = share / if kind.is_hard() { hard as f64 } else { 1.0 };
    }
}

/// Ecological affinity weight for periphyton colonization of a habitat.
/// Periphyton is light-driven: high affinity on lit surfaces, near-zero
/// in dark habitats. Area is factored in separately.
fn periphyton_habitat_affinity(entry: &super::habitat::HabitatEntry) -> f64 {
    if entry.kind == HabitatKind::SubstrateDeep {
        return 0.0;
    }

    // Light is the primary driver; a small baseline (0.01) allows trace
    // colonization even in dim habitats like FilterMedia.
    (entry.light_exposure + 0.01) * entry.colonizable_area_cm2
}

/// Ecological affinity weight for decomposer colonization of a habitat.
/// Decomposers are flow- and oxygen-driven: they thrive on filter media
/// and substrate surfaces where organic matter accumulates.
pub(crate) fn decomposer_habitat_affinity(entry: &super::habitat::HabitatEntry) -> f64 {
    // Weighted combination: flow and oxygen promote aerobic decomposers.
    // SubstrateDeep gets a baseline for anaerobic decomposers even at low O2.
    let o2_factor = entry.oxygen_exposure + 0.05;
    let flow_factor = entry.flow_exposure + 0.05;
    (o2_factor * 0.6 + flow_factor * 0.4) * entry.colonizable_area_cm2
}

/// Share a stock out over the habitats that suit it: as `current` has it, or by `affinity` if that has none.
fn normalize_biomass_by_weight(
    total_g: f64,
    current: &HabitatMap,
    registry: &[super::habitat::HabitatEntry],
    affinity: fn(&super::habitat::HabitatEntry) -> f64,
) -> HabitatMap {
    let available = || {
        registry.iter().filter_map(|entry| {
            let weight = affinity(entry).max(0.0);
            let biomass = current.get(&entry.kind).copied().unwrap_or(0.0).max(0.0);
            (weight > f64::EPSILON).then_some((entry.kind, weight, biomass))
        })
    };
    if total_g <= 0.0 {
        return available().map(|(kind, _, _)| (kind, 0.0)).collect();
    }

    let retained_sum: f64 = available().map(|(_, _, biomass)| biomass).sum();
    if retained_sum > f64::EPSILON || (retained_sum > 0.0 && total_g <= f64::EPSILON) {
        let scale = total_g / retained_sum;
        return available()
            .map(|(kind, _, biomass)| (kind, biomass * scale))
            .collect();
    }

    let total_weight: f64 = available().map(|(_, weight, _)| weight).sum();
    available()
        .map(|(kind, weight, _)| (kind, total_g * weight / total_weight))
        .collect()
}

impl Default for AlgaeState {
    fn default() -> Self {
        // Default habitat distribution for 0.2 g total periphyton:
        // mostly on glass (lit), some on substrate surface, trace elsewhere.
        // The first registry spreads what is on glass over the panes.
        let periphyton_by_habitat = HabitatMap::from([
            (HabitatKind::BackGlass, 0.10),
            (HabitatKind::SubstrateSurface, 0.06),
            (HabitatKind::PlantSurfaces, 0.03),
            (HabitatKind::FilterMedia, 0.01),
        ]);
        Self {
            suspended_biomass_g: 0.0,
            periphyton_biomass_g: 0.2,
            nuisance_index: 0.1,
            periphyton_by_habitat,
        }
    }
}

impl Default for MicrobeState {
    fn default() -> Self {
        // Default habitat distribution for 0.1 g total decomposers:
        // concentrated on filter media and substrate.
        let decomposer_by_habitat = HabitatMap::from([
            (HabitatKind::FilterMedia, 0.04),
            (HabitatKind::SubstrateSurface, 0.03),
            (HabitatKind::SubstrateDeep, 0.015),
            (HabitatKind::BackGlass, 0.01),
            (HabitatKind::PlantSurfaces, 0.005),
        ]);
        Self {
            decomposer_biomass_g: 0.1,
            ammonia_oxidizer_biomass_g: 0.05,
            nitrite_oxidizer_biomass_g: 0.05,
            comammox_biomass_g: 0.01,
            maturity_index: 0.1,
            decomposer_by_habitat,
            denitrifier_activity_index: 0.0,
            surface_film_biomass_g: 0.0,
        }
    }
}

impl Default for MicrofaunaState {
    fn default() -> Self {
        Self {
            population_index: 0.2,
            grazing_pressure_index: 0.2,
            reserve: OrganicMass::default(),
            digesting: OrganicMass::default(),
        }
    }
}

impl Default for AnimalState {
    fn default() -> Self {
        Self {
            adult: StageCohort::default(),
            sub_adult: StageCohort::default(),
            juvenile: StageCohort::default(),
            digesting: OrganicMass::default(),
            digesting_given: OrganicMass::default(),
            fed: Fed::default(),
            juvenile_pace: no_faster(),
            diet: Diet::default(),
            berried_females_count: 0,
            molt_stress_index: 0.1,
            reproductive_readiness_index: 0.4,
            egg_progress_days: 0.0,
            egg_cohorts: Vec::new(),
            hourly_nh3_stress_accum: 0.0,
            hourly_nitrite_stress_accum: 0.0,
            hourly_low_do_stress_accum: 0.0,
            hourly_heat_stress_accum: 0.0,
            hourly_cold_stress_accum: 0.0,
            hourly_instability_stress_accum: 0.0,
            hourly_osmotic_stress_accum: 0.0,
            daily_water_mismatch: 0.0,
            saltwater_larvae: [0; 2],
            osmotic_stress_index: 0.0,
            acclimated_gh_d: 7.0,
            acclimated_kh_d: 4.0,
            acclimated_tds_mg_per_l: 150.0,
            given_by_hour: [0.0; 24],
            spawn_progress_accum: 0.0,
            hatch_success_carry: 0.0,
            failed_molt_accum: 0.0,
            last_molt_success: true,
            shed_last_night: [0; 3],
        }
    }
}

/// Every shrimp the simulation has a profile for. A save of any other is rejected.
pub const SHRIMP_SPECIES_IDS: &[&str] = &[
    "neocaridina_davidi",
    "caridina_logemanni",
    "caridina_mariae",
    "caridina_conghuensis",
    "caridina_trifasciata",
    "caridina_venusta",
    "caridina_serrata",
    "caridina_cantonensis",
    "caridina_sp_raccoon_tiger",
    "caridina_rubropunctata",
    "caridina_haivanensis",
    "caridina_dennerli",
    "caridina_striata",
    "caridina_woltereckae",
    "caridina_spongicola",
    "caridina_glaubrechti",
    "caridina_ensifera",
    "caridina_spinata",
    "caridina_loehae",
    "caridina_holthuisi",
    "caridina_profundicola",
    "caridina_caerulea",
    "caridina_multidentata",
    "caridina_gracilirostris",
    "caridina_cf_babaulti",
    "caridina_cf_serratirostris",
    "caridina_typus",
    "caridina_parvidentata",
    "caridina_thambipillai",
];

pub(super) fn default_shrimp_species_id() -> String {
    "neocaridina_davidi".into()
}

pub(super) fn default_shrimp_species_name() -> String {
    "Neocaridina davidi".into()
}

fn default_adult_mass_g() -> f64 {
    super::ADULT_SHRIMP_BIOMASS_G
}

fn default_mature_mass_g() -> f64 {
    super::MATURE_SHRIMP_BIOMASS_G
}

fn default_sub_adult_mass_g() -> f64 {
    super::SUB_ADULT_SHRIMP_BIOMASS_G
}

fn default_juvenile_mass_g() -> f64 {
    super::JUVENILE_SHRIMP_BIOMASS_G
}

impl Default for ShrimpRuntimeParams {
    fn default() -> Self {
        Self {
            species_id: default_shrimp_species_id(),
            species_name: default_shrimp_species_name(),
            adult_mass_g: default_adult_mass_g(),
            mature_mass_g: default_mature_mass_g(),
            sub_adult_mass_g: default_sub_adult_mass_g(),
            juvenile_mass_g: default_juvenile_mass_g(),
            optimal_temp_min_c: 22.0,
            optimal_temp_max_c: 26.0,
            gh_min_d: 5.0,
            gh_max_d: 10.0,
            ph_min: 0.0,
            ph_max: 14.0,
            kh_min_d: 0.0,
            kh_max_d: f64::MAX,
            saltwater_development: false,
            base_mortality_factor: 1.0,
            base_spawn_rate: 0.15,
            egg_duration_days: 21,
            egg_days_at_c: Some([[24.0, 20.84], [28.0, 14.62], [32.0, 12.4]]),
            hatch_success_base: 0.7,
            juvenile_sensitivity: 1.5,
            high_temp_repro_penalty_start_c: 28.0,
            high_temp_repro_penalty_full_c: 33.0,
            high_temp_repro_shoulder: Some(1.0),
            no_hatch_from_c: Some(32.0),
            low_temp_repro_ramp_width_c: default_low_temp_repro_ramp_width_c(),
            body_nitrogen_mg_per_g_wet_mass: default_shrimp_body_nitrogen_mg_per_g_wet_mass(),
            body_carbon_mg_per_g_wet_mass: default_shrimp_body_carbon_mg_per_g_wet_mass(),
            body_phosphorus_mg_per_g_wet_mass: 2.0,
            juvenile_to_subadult_days: default_juvenile_to_subadult_days(),
            juvenile_days_at_c: None,
            subadult_to_adult_days: default_subadult_to_adult_days(),
            juvenile_maturation_condition_threshold:
                default_juvenile_maturation_condition_threshold(),
            subadult_maturation_condition_threshold:
                default_subadult_maturation_condition_threshold(),
            base_molt_interval_days: default_base_molt_interval_days(),
            failed_molt_mortality_scale: default_failed_molt_mortality_scale(),
            failed_molt_accum_increase_per_failed_stage:
                default_failed_molt_accum_increase_per_failed_stage(),
            failed_molt_accum_recovery_per_successful_stage:
                default_failed_molt_accum_recovery_per_successful_stage(),
            failed_molt_stress_blend: default_failed_molt_stress_blend(),
            sub_adult_sensitivity: default_sub_adult_sensitivity(),
            base_clutch_size: default_base_clutch_size(),
            min_clutch_condition: default_min_clutch_condition(),
            ca_min_mg_per_l: default_ca_min_mg_per_l(),
            mg_min_mg_per_l: default_mg_min_mg_per_l(),
            molt_reserve_fraction: default_molt_reserve_fraction(),
            molt_reserve_factor_floor: default_molt_reserve_factor_floor(),
            molt_condition_weight: default_molt_condition_weight(),
            molt_reserve_weight: default_molt_reserve_weight(),
            molt_failure_poor_condition_threshold: default_molt_failure_poor_condition_threshold(),
            molt_failure_instability_threshold: default_molt_failure_instability_threshold(),
            temp_condition_low_divisor_c: default_temp_condition_low_divisor_c(),
            temp_condition_high_divisor_c: default_temp_condition_high_divisor_c(),
            temp_condition_min_factor: default_temp_condition_min_factor(),
            molt_stress_warning_threshold: default_molt_stress_warning_threshold(),
            molt_stress_mortality_threshold: default_molt_stress_mortality_threshold(),
            molt_stress_mineral_gh_weight: default_molt_stress_mineral_gh_weight(),
            molt_stress_mineral_ca_weight: default_molt_stress_mineral_ca_weight(),
            molt_stress_mineral_mg_weight: default_molt_stress_mineral_mg_weight(),
            molt_stress_pressure_mineral_weight: default_molt_stress_pressure_mineral_weight(),
            molt_stress_pressure_instability_weight:
                default_molt_stress_pressure_instability_weight(),
            molt_stress_pressure_condition_weight: default_molt_stress_pressure_condition_weight(),
            molt_stress_condition_midpoint: default_molt_stress_condition_midpoint(),
            molt_stress_pressure_thermal_weight: default_molt_stress_pressure_thermal_weight(),
            molt_stress_thermal_cap: default_molt_stress_thermal_cap(),
            molt_stress_pressure_hourly_weight: default_molt_stress_pressure_hourly_weight(),
            molt_stress_rise_smoothing: default_molt_stress_rise_smoothing(),
            molt_stress_decay_smoothing: default_molt_stress_decay_smoothing(),
            molt_gh_excess_penalty_divisor: default_molt_gh_excess_penalty_divisor(),
            molt_mineral_factor_floor: default_molt_mineral_factor_floor(),
            juvenile_molt_interval_days: default_juvenile_molt_interval_days(),
            sub_adult_molt_interval_days: default_sub_adult_molt_interval_days(),
            molt_success_threshold: default_molt_success_threshold(),
            critical_molt_gh_ratio: default_critical_molt_gh_ratio(),
            chloride_protection_factor: default_chloride_protection_factor(),
            nh3_stress_threshold_mg_n_per_l: default_nh3_stress_threshold_mg_n_per_l(),
            nh3_stress_response_scale: default_nh3_stress_response_scale(),
            condition_do_reference_mg_l: default_condition_do_reference_mg_l(),
            condition_nh3_sensitivity: default_condition_nh3_sensitivity(),
            condition_nitrite_sensitivity: default_condition_nitrite_sensitivity(),
            condition_hourly_stress_penalty_weight: default_condition_hourly_stress_penalty_weight(
            ),
            density_repro_threshold_per_l: default_density_repro_threshold_per_l(),
            density_repro_half_suppression_per_l: default_density_repro_half_suppression_per_l(),
            hatchling_loss_cm2_per_day: 8.0,
            tan_repro_threshold_mg_n_per_l: default_tan_repro_threshold_mg_n_per_l(),
            tan_repro_full_suppression_mg_n_per_l: default_tan_repro_full_suppression_mg_n_per_l(),
            no2_repro_threshold_mg_n_per_l: default_no2_repro_threshold_mg_n_per_l(),
            no2_repro_full_suppression_mg_n_per_l: default_no2_repro_full_suppression_mg_n_per_l(),
            egg_drop_temp_swing_c: default_egg_drop_temp_swing_c(),
            egg_drop_instability_threshold: default_egg_drop_instability_threshold(),
            egg_drop_max_probability: default_egg_drop_max_probability(),
            egg_oxygen_reference_mg_l: default_egg_oxygen_reference_mg_l(),
            reproductive_readiness_smoothing: default_reproductive_readiness_smoothing(),
            full_clutch_condition_threshold: default_full_clutch_condition_threshold(),
            instability_temp_swing_c: default_instability_temp_swing_c(),
            instability_ph_swing: default_instability_ph_swing(),
            instability_gh_swing_d: default_instability_gh_swing_d(),
            instability_do_swing_mg_l: default_instability_do_swing_mg_l(),
            instability_rise_smoothing: default_instability_rise_smoothing(),
            instability_decay_smoothing: default_instability_decay_smoothing(),
            osmotic_acclimation_tau_days: default_osmotic_acclimation_tau_days(),
            osmotic_shock_gh_scale_d: default_osmotic_shock_gh_scale_d(),
            osmotic_shock_kh_scale_d: default_osmotic_shock_kh_scale_d(),
            osmotic_shock_tds_scale_mg_per_l: default_osmotic_shock_tds_scale_mg_per_l(),
            osmotic_shock_deadband: default_osmotic_shock_deadband(),
            osmotic_stress_response_scale: default_osmotic_stress_response_scale(),
            osmotic_molt_risk_weight: default_osmotic_molt_risk_weight(),
        }
    }
}

impl ShrimpRuntimeParams {
    fn relative_mass(&self) -> f64 {
        self.adult_mass_g / super::ADULT_SHRIMP_BIOMASS_G
    }

    /// Metabolic rate of an adult, as a multiple of an adult Neocaridina's.
    pub fn metabolic_scale(&self) -> f64 {
        self.relative_mass().powf(METABOLIC_MASS_EXPONENT)
    }

    /// Metabolic rate per gram, as a multiple of Neocaridina's. Small species burn more.
    pub(crate) fn metabolic_scale_per_gram(&self) -> f64 {
        self.relative_mass().powf(METABOLIC_MASS_EXPONENT - 1.0)
    }

    /// The pH and KH to show as wanted. The Neocaridina profile leaves both
    /// unbounded because the model gives them no effect on it. Each one left
    /// so shows the usual keeping range.
    pub fn wanted_ph_and_kh(&self) -> [[f64; 2]; 2] {
        let mut wanted = [[self.ph_min, self.ph_max], [self.kh_min_d, self.kh_max_d]];
        if wanted[0] == [0.0, 14.0] {
            wanted[0] = [6.5, 7.8];
        }
        if wanted[1] == [0.0, f64::MAX] {
            wanted[1] = [2.0, 6.0];
        }
        wanted
    }

    /// Plain-language reasons why the current water lies outside this profile.
    pub fn suitability(&self, temp_c: f64, gh_d: f64, kh_d: f64, ph: f64) -> Vec<String> {
        [
            (
                "Temperature",
                temp_c,
                self.optimal_temp_min_c,
                self.optimal_temp_max_c,
                " °C",
            ),
            ("GH", gh_d, self.gh_min_d, self.gh_max_d, ""),
            ("KH", kh_d, self.kh_min_d, self.kh_max_d, ""),
            ("pH", ph, self.ph_min, self.ph_max, ""),
        ]
        .into_iter()
        .filter_map(|(label, value, min, max, unit)| {
            let relation = if value < min {
                "below"
            } else if value > max {
                "above"
            } else {
                return None;
            };
            Some(format!(
                "{label} {value:.1}{unit} is {relation} the {min}–{max}{unit} that suits {}",
                self.species_name
            ))
        })
        .collect()
    }

    /// Splits the legacy total maturation period into juvenile and sub-adult
    /// stage durations while preserving the default 30:20 ratio.
    pub fn split_legacy_total_maturation_days(total_days: f64) -> (f64, f64) {
        let juvenile_ratio = default_juvenile_to_subadult_days()
            / (default_juvenile_to_subadult_days() + default_subadult_to_adult_days());
        let juvenile_to_subadult_days = total_days * juvenile_ratio;
        let subadult_to_adult_days = total_days - juvenile_to_subadult_days;
        (juvenile_to_subadult_days, subadult_to_adult_days)
    }

    pub fn apply_legacy_total_maturation_days(&mut self, total_days: f64) {
        let (juvenile_to_subadult_days, subadult_to_adult_days) =
            Self::split_legacy_total_maturation_days(total_days);
        self.juvenile_to_subadult_days = juvenile_to_subadult_days;
        self.subadult_to_adult_days = subadult_to_adult_days;
    }
}

fn default_shrimp_body_nitrogen_mg_per_g_wet_mass() -> f64 {
    DEFAULT_SHRIMP_BODY_NITROGEN_MG_PER_G_WET_MASS
}

fn default_shrimp_body_carbon_mg_per_g_wet_mass() -> f64 {
    DEFAULT_SHRIMP_BODY_CARBON_MG_PER_G_WET_MASS
}

fn no_faster() -> f64 {
    1.0
}

fn is_no_faster(pace: &f64) -> bool {
    *pace == no_faster()
}

fn default_juvenile_to_subadult_days() -> f64 {
    30.0
}

fn default_subadult_to_adult_days() -> f64 {
    20.0
}

fn default_juvenile_maturation_condition_threshold() -> f64 {
    0.3
}

fn default_subadult_maturation_condition_threshold() -> f64 {
    0.4
}

fn default_base_molt_interval_days() -> f64 {
    28.0
}

fn default_failed_molt_mortality_scale() -> f64 {
    0.15
}

fn default_failed_molt_accum_increase_per_failed_stage() -> f64 {
    0.3
}

fn default_failed_molt_accum_recovery_per_successful_stage() -> f64 {
    0.35
}

fn default_failed_molt_stress_blend() -> f64 {
    0.5
}

fn default_sub_adult_sensitivity() -> f64 {
    1.2
}

fn default_low_temp_repro_ramp_width_c() -> f64 {
    4.0
}

fn default_base_clutch_size() -> u32 {
    25
}

fn default_min_clutch_condition() -> f64 {
    0.3
}

fn default_ca_min_mg_per_l() -> f64 {
    20.0
}

fn default_mg_min_mg_per_l() -> f64 {
    5.0
}

fn default_molt_reserve_fraction() -> f64 {
    0.1
}

fn default_molt_reserve_factor_floor() -> f64 {
    0.4
}

fn default_molt_condition_weight() -> f64 {
    0.75
}

fn default_molt_reserve_weight() -> f64 {
    0.25
}

fn default_molt_failure_poor_condition_threshold() -> f64 {
    0.65
}

fn default_molt_failure_instability_threshold() -> f64 {
    0.3
}

fn default_temp_condition_low_divisor_c() -> f64 {
    10.0
}

fn default_temp_condition_high_divisor_c() -> f64 {
    16.4
}

fn default_temp_condition_min_factor() -> f64 {
    0.2
}

fn default_molt_stress_warning_threshold() -> f64 {
    0.6
}

fn default_molt_stress_mortality_threshold() -> f64 {
    0.5
}

fn default_molt_stress_mineral_gh_weight() -> f64 {
    0.5
}

fn default_molt_stress_mineral_ca_weight() -> f64 {
    0.3
}

fn default_molt_stress_mineral_mg_weight() -> f64 {
    0.2
}

fn default_molt_stress_pressure_mineral_weight() -> f64 {
    0.3
}

fn default_molt_stress_pressure_instability_weight() -> f64 {
    0.3
}

fn default_molt_stress_pressure_condition_weight() -> f64 {
    0.2
}

fn default_molt_stress_condition_midpoint() -> f64 {
    0.5
}

fn default_molt_stress_pressure_thermal_weight() -> f64 {
    0.2
}

fn default_molt_stress_thermal_cap() -> f64 {
    0.5
}

fn default_molt_stress_pressure_hourly_weight() -> f64 {
    0.3
}

fn default_molt_stress_rise_smoothing() -> f64 {
    0.2
}

fn default_molt_stress_decay_smoothing() -> f64 {
    0.05
}

fn default_molt_gh_excess_penalty_divisor() -> f64 {
    10.0
}

fn default_molt_mineral_factor_floor() -> f64 {
    0.3
}

fn default_juvenile_molt_interval_days() -> f64 {
    14.0
}

fn default_sub_adult_molt_interval_days() -> f64 {
    21.0
}

fn default_molt_success_threshold() -> f64 {
    0.55
}

fn default_critical_molt_gh_ratio() -> f64 {
    0.3
}

fn default_chloride_protection_factor() -> f64 {
    0.5
}

fn default_nh3_stress_threshold_mg_n_per_l() -> f64 {
    0.02
}

fn default_nh3_stress_response_scale() -> f64 {
    2.0
}

fn default_condition_do_reference_mg_l() -> f64 {
    6.0
}

fn default_condition_nh3_sensitivity() -> f64 {
    3.0
}

fn default_condition_nitrite_sensitivity() -> f64 {
    0.5
}

fn default_condition_hourly_stress_penalty_weight() -> f64 {
    0.5
}

fn default_density_repro_threshold_per_l() -> f64 {
    10.0
}

fn default_density_repro_half_suppression_per_l() -> f64 {
    20.0
}

fn default_tan_repro_threshold_mg_n_per_l() -> f64 {
    1.0
}

fn default_tan_repro_full_suppression_mg_n_per_l() -> f64 {
    // Preserve the pre-parameterization `excess / (threshold * 2.0)` curve.
    3.0
}

fn default_no2_repro_threshold_mg_n_per_l() -> f64 {
    0.5
}

fn default_no2_repro_full_suppression_mg_n_per_l() -> f64 {
    // Preserve the pre-parameterization `excess / (threshold * 2.0)` curve.
    1.5
}

fn default_egg_drop_temp_swing_c() -> f64 {
    2.0
}

fn default_egg_drop_instability_threshold() -> f64 {
    0.5
}

fn default_egg_drop_max_probability() -> f64 {
    0.6
}

fn default_egg_oxygen_reference_mg_l() -> f64 {
    6.0
}

fn default_reproductive_readiness_smoothing() -> f64 {
    0.1
}

fn default_full_clutch_condition_threshold() -> f64 {
    0.7
}

fn default_instability_temp_swing_c() -> f64 {
    3.0
}

fn default_instability_ph_swing() -> f64 {
    1.0
}

fn default_instability_gh_swing_d() -> f64 {
    3.0
}

fn default_instability_do_swing_mg_l() -> f64 {
    3.0
}

fn default_instability_rise_smoothing() -> f64 {
    0.3
}

fn default_instability_decay_smoothing() -> f64 {
    0.1
}

fn default_osmotic_acclimation_tau_days() -> f64 {
    4.0
}

fn default_osmotic_shock_gh_scale_d() -> f64 {
    2.5
}

fn default_osmotic_shock_kh_scale_d() -> f64 {
    2.0
}

fn default_osmotic_shock_tds_scale_mg_per_l() -> f64 {
    120.0
}

fn default_osmotic_shock_deadband() -> f64 {
    0.15
}

fn default_osmotic_stress_response_scale() -> f64 {
    0.8
}

fn default_osmotic_molt_risk_weight() -> f64 {
    0.6
}

impl Default for StabilityTracker {
    fn default() -> Self {
        Self {
            prev_temp_c: 25.0,
            prev_ph: 7.0,
            prev_gh_d: 7.0,
            prev_do_mg_l: 8.0,
            last_temp_swing_c: 0.0,
            instability_index: 0.0,
        }
    }
}

impl StabilityTracker {
    /// Re-seed baselines from actual water state so the first stability update
    /// does not register a false chemistry swing.
    pub fn seed_from_water(&mut self, water: &super::WaterState, volume_l: f64) {
        self.prev_temp_c = water.temperature_c;
        self.prev_ph = water.ph;
        self.prev_gh_d = water.gh_d(volume_l);
        self.prev_do_mg_l = water.do_mg_per_l(volume_l);
        self.last_temp_swing_c = 0.0;
        self.instability_index = 0.0;
    }
}

impl Default for DetritusState {
    fn default() -> Self {
        Self {
            particulate_organics: OrganicMass::default(),
            fine_detritus: OrganicMass::default(),
            origins: CrumbOrigins::default(),
            dissolved_feed_residue_g_total: 0.0,
        }
    }
}

impl PlantGuildState {
    pub fn water_column_uptake_bias(&self) -> f64 {
        self.water_column_uptake_bias.unwrap_or(match self.guild {
            PlantGuild::FastStem => 0.9,
            PlantGuild::RootFeedingRosette => 0.3,
            PlantGuild::Moss => 1.0,
        })
    }

    pub fn substrate_uptake_bias(&self) -> f64 {
        self.substrate_uptake_bias.unwrap_or(match self.guild {
            PlantGuild::FastStem => 0.2,
            PlantGuild::RootFeedingRosette => 0.9,
            PlantGuild::Moss => 0.0,
        })
    }
}

impl AnimalState {
    /// Sync shrimp ionic acclimation baselines to the supplied water state and
    /// clear acute osmotic shock accumulators.
    pub fn seed_acclimation_from_water(&mut self, water: &super::WaterState, volume_l: f64) {
        (
            self.acclimated_gh_d,
            self.acclimated_kh_d,
            self.acclimated_tds_mg_per_l,
        ) = water.osmotic_ionic_baselines(volume_l);
        self.osmotic_stress_index = 0.0;
        self.hourly_osmotic_stress_accum = 0.0;
    }

    /// So many grown shrimp.
    pub fn with_adults(count: u32, params: &ShrimpRuntimeParams) -> Self {
        let mut animal = Self::default();
        // Nobody was there before to leave a reserve.
        let _ = animal.stock(count, params);
        animal
    }

    /// Total shrimp across all stages.
    pub fn total_count(&self) -> u32 {
        self.adult
            .count
            .saturating_add(self.sub_adult.count)
            .saturating_add(self.juvenile.count)
    }

    /// Living mass. All weigh what they hatched with or grew up to, and what they have stored since. What each adult
    /// has beyond the full body neither breathes nor takes room.
    pub fn wet_biomass_g(&self, params: &ShrimpRuntimeParams) -> f64 {
        self.adult
            .bodies_g(params.mature_mass_g, params.adult_mass_g, params)
            + f64::from(self.sub_adult.count) * params.sub_adult_mass_g
            + f64::from(self.juvenile.count) * params.juvenile_mass_g
            + f64::from(self.saltwater_larvae_count()) * params.juvenile_mass_g
            + self.sub_adult.reserve.shrimp_body_g(params)
            + self.juvenile.reserve.shrimp_body_g(params)
    }

    pub fn saltwater_larvae_count(&self) -> u32 {
        self.saltwater_larvae[0].saturating_add(self.saltwater_larvae[1])
    }

    /// Crowding units for reproduction and resource competition: the living mass in adult Neocaridina.
    pub(crate) fn crowding_units(&self, params: &ShrimpRuntimeParams) -> f64 {
        self.wet_biomass_g(params) / super::ADULT_SHRIMP_BIOMASS_G
    }

    /// Total organic reserve across all stages (grams).
    pub fn total_reserve_g(&self) -> f64 {
        self.total_reserve().dry_mass_g()
    }

    pub fn total_reserve(&self) -> OrganicMass {
        self.adult.reserve + self.sub_adult.reserve + self.juvenile.reserve
    }

    /// Population-weighted condition index across all stages.
    pub fn population_condition_index(&self) -> f64 {
        let total = self.total_count();
        if total == 0 {
            return 0.0;
        }
        let weighted = f64::from(self.adult.count) * self.adult.condition_index
            + f64::from(self.sub_adult.count) * self.sub_adult.condition_index
            + f64::from(self.juvenile.count) * self.juvenile.condition_index;
        weighted / f64::from(total)
    }

    pub fn set_population_condition_index(&mut self, value: f64) {
        let clamped = value.clamp(0.0, 1.0);
        self.adult.condition_index = clamped;
        self.sub_adult.condition_index = clamped;
        self.juvenile.condition_index = clamped;
    }

    pub fn egg_cohort_count_total(&self) -> u32 {
        self.egg_cohorts
            .iter()
            .fold(0u32, |total, cohort| total.saturating_add(cohort.count))
    }

    /// Eggs that a female lays. She carries as many as her body has room for, and a full-grown one the number of the
    /// profile.
    ///
    /// Small, medium and large *Neocaridina davidi* carried about 22, 43 and 53 (Budi and others 2020,
    /// <https://journals.tubitak.gov.tr/veterinary/vol44/iss2/38>).
    pub fn clutch(&self, params: &ShrimpRuntimeParams) -> u32 {
        let store_g = self.adult.reserve.shrimp_body_g(params);
        let body_g = params.mature_mass_g + store_g / f64::from(self.adult.count.max(1));
        let eggs = f64::from(params.base_clutch_size) * (body_g / params.adult_mass_g).min(1.0);
        // There is no clutch without an egg.
        (eggs.round() as u32).max(params.base_clutch_size.min(1))
    }

    /// The most that `spawn_progress_accum` may hold: every female, and one in any tank.
    pub(crate) fn most_waiting(&self) -> f64 {
        (super::growing::FEMALES * f64::from(self.adult.count)).max(1.0)
    }

    /// Eggs that all females together carry.
    pub(crate) fn eggs_carried(&self) -> u32 {
        self.egg_cohorts.iter().fold(0, |eggs, cohort| {
            eggs.saturating_add(cohort.count.saturating_mul(cohort.eggs))
        })
    }

    /// Ask how many females of each cohort leave, and take them out with their eggs. Return how many
    /// eggs that are.
    pub(crate) fn take_carriers(&mut self, mut leaving: impl FnMut(u32) -> u32) -> u32 {
        let (mut gone, mut eggs) = (0, 0u32);
        for cohort in &mut self.egg_cohorts {
            let leave = leaving(cohort.count);
            cohort.count -= leave;
            gone += leave;
            eggs = eggs.saturating_add(leave.saturating_mul(cohort.eggs));
        }
        if gone > 0 {
            self.berried_females_count = self.berried_females_count.saturating_sub(gone);
            self.egg_cohorts.retain(|cohort| cohort.count > 0);
            self.sync_egg_progress_from_cohorts();
            // If all egg cohorts were removed, clear the hatch carry so a
            // future clutch does not inherit stale fractional progress.
            if self.egg_cohorts.is_empty() {
                self.hatch_success_carry = 0.0;
            }
        }
        eggs
    }

    /// Derives `egg_progress_days` from the most-advanced cohort for display.
    pub fn sync_egg_progress_from_cohorts(&mut self) {
        self.egg_progress_days = self
            .egg_cohorts
            .iter()
            .map(|c| c.progress_days)
            .fold(0.0_f64, f64::max);
    }
}

/// How many of `carrying` females are among the `leaving` of `adults` that a keeper takes out: their share of
/// all, to the nearest whole one.
pub fn carriers_among(carrying: u32, leaving: u32, adults: u32) -> u32 {
    let [carrying, leaving, adults] = [carrying, leaving, adults.max(1)].map(u128::from);
    ((2 * carrying * leaving + adults) / (2 * adults)) as u32
}

/// Legacy aggregate colonizable-area helper for algae/periphyton code paths.
///
/// This intentionally excludes `geometry.hardscape_area_cm2`; downstream
/// habitatization work in `tanksim-6e5.5.3` should migrate callers to the
/// habitat registry instead of extending this flattened total.
pub fn total_colonizable_area_cm2(
    substrate_layers: &[SubstrateLayerState],
    wall_area_cm2: f64,
) -> f64 {
    wall_area_cm2
        + substrate_layers
            .iter()
            .map(|layer| layer.colonizable_area_cm2)
            .sum::<f64>()
}
