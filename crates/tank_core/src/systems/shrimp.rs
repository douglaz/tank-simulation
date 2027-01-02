use super::consumer::{hourly_share, route_food, FoodPartition, FoodRouting, Scarce};
use crate::systems::chemistry::{compute_nh3_mg_n_per_l, resolve_carbonate_state};
use crate::types::glass::{algae_surfaces, store_algae};
use crate::types::growing::{AgeGroup, Fed, Frailty, Molting, Span, FEMALES, MAX_STAGE_DAYS};
use crate::types::habitat::hard_areas_cm2;
use crate::types::{
    algae_detrital_mass_g, carriers_among, find_habitat, AnimalState, EggCohort, EventCause,
    EventKind, EventSeverity, HabitatKind, OrganicMass, ShrimpRuntimeParams, StageCohort,
    TankState, Toll, ADULT_SHRIMP_BIOMASS_G,
};
/// Crumbs worth less than this are eaten as if they were worth this, which keeps the division finite.
const LEAST_WORTH: f64 = 1e-9;
/// Share of all crumbs that the colony finds in a night. A choice.
const MOST_OF_CRUMBS_A_NIGHT: f64 = 0.2;
/// Periphyton within reach at which shrimp feed at half their full rate, g of biomass per m².
///
/// The snail *Potamopyrgus antipodarum* assimilates at half its full rate at 0.98 g AFDM/m² (Broekhuizen et
/// al. 2002, <https://doi.org/10.1023/A:1021011225513>). Half of ash-free matter taken as carbon,
/// that is 0.49 g C/m², which 2.2 g of the modeled biomass hold.
const GRAZING_HALF_SATURATION_G_PER_M2: f64 = 2.2;
/// Periphyton that lies too close to the surface to be scraped off, g of biomass per m².
///
/// Snails (*Bithynia*) took river biofilm from 1.4 to 0.18 g AFDM/m² within two and a half weeks
/// (Paule et al. 2009, <https://doi.org/10.1051/limn/09007>). As above that is 0.4 g.
const GRAZING_RESIDUE_G_PER_M2: f64 = 0.4;
/// Share of the film under the water's surface that a grown shrimp reaches as it hangs there. A choice, range 0.05 to
/// 0.45, the last being that of leaves: keepers see it now and then, and no source has counted it.
const HANGING_REACH: f64 = 0.16;
/// Days over which a full or an empty gut tells in what the body keeps, so that food on every other day
/// grows as much as half of it every day. A choice: the stores of a shrimp last it for some days.
const DAYS_OF_HUNGER: f64 = 3.0;
/// Condition below which shrimp die of it. Hunger alone does not lower it further, since a body that goes for
/// upkeep has its own chance to die.
const DEADLY_CONDITION: f64 = 0.5;
/// Share of the food given by hand that leaves the gut in an hour, whatever the clock says. Half is gone in 3 hours.
///
/// *Neocaridina palmata* egested 59% of plastic beads within 4 hours, and 18% of fragments (Klein et al. 2021,
/// doi:10.1007/s11356-021-15068-x), and freshwater prawns empty their guts in 8 to 24. Range 0.05 to 0.3. That a shrimp
/// breathes a meal out as fast as it leaves the gut is a choice.
const GIVEN_SHARE_PER_HOUR: f64 = 0.2;
/// With no more carbon than this left the meal ends: what a grown shrimp assimilates in 2.4 minutes.
const LAST_BITE_MG_C: f64 = 1e-3;
const DEATH_DETRITUS_FRACTION_TOLERANCE: f64 = 1e-9;
const DETERMINISTIC_CARRY_LIMIT: f64 = 1.0;
const PARTIAL_HATCH_DIAGNOSTIC_THRESHOLD: f64 = 0.8;
const HATCH_SEVERE_CAUSE_FACTOR_THRESHOLD: f64 = 0.6;
const HATCH_TEMPERATURE_CAUSE_FACTOR_THRESHOLD: f64 = 0.5;
const HATCH_LIMITING_FACTOR_REPORT_THRESHOLD: f64 = 0.95;
const HATCH_LIMITING_FACTOR_GROUP_EPSILON: f64 = 0.05;

/// Effective nitrite hazard (mg N/L) above which hourly nitrite stress accumulates.
pub const NITRITE_STRESS_HAZARD_MG_N_PER_L: f64 = 0.5;
/// Dissolved oxygen (mg/L) below which hourly low-oxygen stress accumulates.
pub const LOW_DO_STRESS_MG_PER_L: f64 = 5.0;
/// Water temperature (°C) above which hourly heat stress accumulates.
pub const HEAT_STRESS_ONSET_C: f64 = 30.0;
/// Degrees Celsius below the species' optimal minimum at which cold stress begins.
pub const COLD_STRESS_MARGIN_C: f64 = 4.0;

#[derive(Debug, Clone, Copy)]
struct MoltConditionBreakdown {
    modifier: f64,
    reserve_factor: f64,
    reserve_per_shrimp_g: f64,
    reserve_target_g: f64,
}

#[derive(Debug, Clone, Copy)]
struct FailedMoltDiagnostics {
    min_condition_factor: f64,
    min_condition_index: f64,
    min_reserve_factor: f64,
    poor_condition_involved: bool,
    reserve_limited: bool,
    min_reserve_per_shrimp_g: f64,
    reserve_target_g: f64,
    min_success_score: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct NitriteStressDiagnostics {
    pub nitrite_mg_l: f64,
    pub chloride_mg_l: f64,
    pub effective_hazard_mg_l: f64,
    pub hourly_stress_increment: f64,
}

#[derive(Debug, Clone, Copy)]
struct MortalityProbabilities {
    /// The part of each that is there in the best water too.
    usual: f64,
    adult: f64,
    sub_adult: f64,
    juvenile: f64,
}

#[derive(Debug, Clone, Copy)]
struct HatchOutcomeFactors {
    oxygen: f64,
    temperature: f64,
    stability: f64,
    minerals: f64,
    tan: f64,
    nitrite: f64,
    water_chemistry: f64,
}

#[derive(Default)]
pub(crate) struct DailyShrimpOutput {
    pub readiness_target: Option<f64>,
    pub hatch: Option<HatchOutput>,
    /// The dead of 5 mm and more, and those below.
    pub dead: [Toll; 2],
}

pub(crate) struct HatchOutput {
    pub probability: f64,
    /// Eggs of the mean clutch that was due.
    pub clutch_size: u32,
    pub juveniles_hatched: u32,
    pub larvae_hatched: u32,
}

// ── Hourly ──────────────────────────────────────────────────────────────────

/// Computes the effective nitrite hazard after chloride protection.
///
/// Chloride competes with nitrite for uptake at crustacean gill sites.
/// High chloride relative to nitrite reduces the effective toxic dose.
///
/// Formula: `effective = [NO2] / (1 + chloride_protection_factor × [Cl] / [NO2])`
///
/// Properties:
/// - Returns 0.0 when nitrite is zero regardless of chloride.
/// - Returns raw nitrite when chloride is zero (no protection).
/// - Monotonically decreasing in chloride for fixed nitrite > 0.
///
/// Confidence: medium. Directionally well-supported by freshwater crustacean
/// literature; scalar calibrated so Cl:NO2 > 10:1 yields < 20% hazard.
pub fn compute_effective_nitrite_hazard(
    nitrite_mg_l: f64,
    chloride_mg_l: f64,
    chloride_protection_factor: f64,
) -> f64 {
    if nitrite_mg_l <= 0.0 {
        return 0.0;
    }
    if chloride_protection_factor <= 0.0 || chloride_mg_l <= 0.0 {
        return nitrite_mg_l;
    }
    let cl_no2_ratio = chloride_mg_l / nitrite_mg_l;
    nitrite_mg_l / (1.0 + chloride_protection_factor * cl_no2_ratio)
}

fn compute_hourly_nitrite_stress_increment(effective_nitrite_mg_l: f64) -> f64 {
    if effective_nitrite_mg_l > NITRITE_STRESS_HAZARD_MG_N_PER_L {
        (effective_nitrite_mg_l - NITRITE_STRESS_HAZARD_MG_N_PER_L) * 0.5 / 24.0
    } else {
        0.0
    }
}

pub(crate) fn compute_nitrite_stress_diagnostics(
    nitrite_mg_l: f64,
    chloride_mg_l: f64,
    chloride_protection_factor: f64,
) -> NitriteStressDiagnostics {
    let effective_hazard_mg_l =
        compute_effective_nitrite_hazard(nitrite_mg_l, chloride_mg_l, chloride_protection_factor);
    NitriteStressDiagnostics {
        nitrite_mg_l: nitrite_mg_l.max(0.0),
        chloride_mg_l: chloride_mg_l.max(0.0),
        effective_hazard_mg_l,
        hourly_stress_increment: compute_hourly_nitrite_stress_increment(effective_hazard_mg_l),
    }
}

/// Relative baseline floor for osmotic mismatch denominators. At low ionic
/// strength the absolute scales (`osmotic_shock_*_scale_*`) prevent tiny
/// fluctuations from blowing up; at high ionic strength a relative 40% shift
/// sets the full-shock scale so moderate percentage dilution from very hard
/// water does not score like a total remineralization shock.
const OSMOTIC_RELATIVE_SCALE_FLOOR: f64 = 0.40;

/// Normalized ionic mismatch and acute osmotic stress index for freshwater
/// shrimp acclimated to `(acclimated_gh_d, acclimated_kh_d, acclimated_tds_mg_per_l)`.
///
/// Returns `(raw_mismatch, excess_above_deadband, osmotic_stress_index)`.
/// Distinct from steady-state GH/KH suitability (Prati et al. 2026) and from
/// daily `stability_tracker`: a sudden ionic shift into or out of the optimal
/// GH band produces acute osmotic shock until internal acclimation catches up
/// (Freire et al. 2008; Augusto et al. 2007).
pub fn compute_osmotic_shock(
    gh_d: f64,
    kh_d: f64,
    tds_mg_per_l: f64,
    acclimated_gh_d: f64,
    acclimated_kh_d: f64,
    acclimated_tds_mg_per_l: f64,
    params: &ShrimpRuntimeParams,
) -> (f64, f64, f64) {
    let mismatch = |current: f64, acclimated: f64, scale: f64| {
        (current - acclimated).abs() / scale.max(OSMOTIC_RELATIVE_SCALE_FLOOR * acclimated)
    };
    let gh_term = mismatch(
        gh_d,
        acclimated_gh_d,
        params.osmotic_shock_gh_scale_d.max(0.01),
    );
    let kh_term = mismatch(
        kh_d,
        acclimated_kh_d,
        params.osmotic_shock_kh_scale_d.max(0.01),
    );
    let tds_term = mismatch(
        tds_mg_per_l,
        acclimated_tds_mg_per_l,
        params.osmotic_shock_tds_scale_mg_per_l.max(1.0),
    );
    let raw_mismatch = gh_term.max(kh_term).max(tds_term).max(0.0);
    let deadband = params.osmotic_shock_deadband.clamp(0.0, 0.95);
    let excess = (raw_mismatch - deadband).max(0.0);
    let stress_index = (excess / (1.0 - deadband).max(0.05)).clamp(0.0, 1.0);
    (raw_mismatch, excess, stress_index)
}

/// Accumulates NH3, nitrite, low-DO, heat, instability, and acute osmotic
/// shock stress each hour, and relaxes shrimp ionic acclimation baselines
/// exponentially toward current water.
/// Runs after chemistry/DO updates, before hourly event emission.
pub fn step_hourly_shrimp_stress(state: &mut TankState) {
    if state.animal.total_count() == 0 {
        state.reseed_shrimp_acclimation();
        return;
    }

    let params = &state.shrimp_params;
    let chemistry = state.concentrations();
    let volume_l = chemistry.volume_l();
    if volume_l <= f64::EPSILON {
        return;
    }

    let tan_mg_l = chemistry.tan_mg_n_per_l();
    let nh3_mg_l = compute_nh3_mg_n_per_l(tan_mg_l, state.water.ph, state.water.temperature_c);
    let nitrite_mg_l = chemistry.nitrite_mg_n_per_l();
    let chloride_mg_l = chemistry.chloride_mg_per_l();
    let do_mg_l = chemistry.do_mg_per_l();
    let (gh_d, kh_d, tds_mg_per_l) = state.water.osmotic_ionic_baselines(volume_l);
    let temp = state.water.temperature_c;
    state.animal.daily_water_mismatch = (state.animal.daily_water_mismatch
        + water_mismatch(state.water.ph, kh_d, params) / 24.0)
        .min(1.0);

    // NH3 stress (stronger than TAN alone once unionized ammonia clears the
    // species-specific threshold).
    if nh3_mg_l > params.nh3_stress_threshold_mg_n_per_l {
        state.animal.hourly_nh3_stress_accum += (nh3_mg_l - params.nh3_stress_threshold_mg_n_per_l)
            * params.nh3_stress_response_scale
            / 24.0;
    }

    // Nitrite stress with chloride protection
    let nitrite_diagnostics = compute_nitrite_stress_diagnostics(
        nitrite_mg_l,
        chloride_mg_l,
        params.chloride_protection_factor,
    );
    if nitrite_diagnostics.hourly_stress_increment > 0.0 {
        state.animal.hourly_nitrite_stress_accum += nitrite_diagnostics.hourly_stress_increment;
    }

    // Low DO stress
    if do_mg_l < LOW_DO_STRESS_MG_PER_L {
        state.animal.hourly_low_do_stress_accum += (LOW_DO_STRESS_MG_PER_L - do_mg_l) * 0.3 / 24.0;
    }

    // A small direct heat cost at 32 °C and a steep rise above it. Reproductive
    // suppression and condition already respond separately to warm water.
    let heat_excess_c = (temp - HEAT_STRESS_ONSET_C).max(0.0);
    state.animal.hourly_heat_stress_accum = (state.animal.hourly_heat_stress_accum
        + heat_excess_c.powi(3) * 0.0015 / 24.0)
        .min(crate::bounds::MAX_HOURLY_HEAT_STRESS);
    state.animal.hourly_cold_stress_accum += cold_stress_per_day(temp, params) / 24.0;

    // Instability stress from stability tracker
    state.animal.hourly_instability_stress_accum +=
        state.stability_tracker.instability_index * 0.05 / 24.0;

    // Acute osmotic shock from mismatch between current water and acclimated
    // ionic baselines, followed by exact hourly exponential relaxation.
    let (_, osmotic_excess, osmotic_stress_index) = compute_osmotic_shock(
        gh_d,
        kh_d,
        tds_mg_per_l,
        state.animal.acclimated_gh_d,
        state.animal.acclimated_kh_d,
        state.animal.acclimated_tds_mg_per_l,
        params,
    );
    state.animal.osmotic_stress_index = osmotic_stress_index;
    if osmotic_excess > 0.0 {
        state.animal.hourly_osmotic_stress_accum = (state.animal.hourly_osmotic_stress_accum
            + osmotic_excess * params.osmotic_stress_response_scale / 24.0)
            .min(100.0);
    }
    let tau_hours = params.osmotic_acclimation_tau_days.max(0.1) * 24.0;
    let relax_alpha = -(-1.0 / tau_hours).exp_m1();
    let relax = |baseline: &mut f64, target: f64| *baseline += relax_alpha * (target - *baseline);
    relax(&mut state.animal.acclimated_gh_d, gh_d);
    relax(&mut state.animal.acclimated_kh_d, kh_d);
    relax(&mut state.animal.acclimated_tds_mg_per_l, tds_mg_per_l);
}

// ── Daily ───────────────────────────────────────────────────────────────────

/// Full daily shrimp lifecycle: feeding -> condition -> molt stress ->
/// molt cycle -> reproductive readiness -> spawning -> egg dropping ->
/// egg development/hatching -> juvenile recruitment (two-stage) ->
/// mortality -> events. The meal is digested at once here, and over the next day in the engine.
/// It needs the 24 hourly steps of the day before it: only they move the 24 hours of `given_by_hour` on, so without them
/// whoever once ate its fill of given food stays full.
pub fn step_daily_shrimp(state: &mut TankState) {
    daily_shrimp(state, |state| {
        digest_shrimp(state, [1.0; 2]);
        refresh_carbonate_state(state);
    });
}

pub(crate) fn step_daily_shrimp_with_budget(state: &mut TankState) -> DailyShrimpOutput {
    daily_shrimp(state, |_| {})
}

pub(crate) fn step_hourly_shrimp_digestion(state: &mut TankState) -> FoodRouting {
    plan_diet(state);
    eat_given_food(state);
    let given = if state.animal.digesting_given.c_mg > LAST_BITE_MG_C {
        GIVEN_SHARE_PER_HOUR
    } else {
        1.0
    };
    digest_shrimp(state, [hourly_share(state.environment.hour_of_day), given])
}

fn daily_shrimp(
    state: &mut TankState,
    after_meal: impl FnOnce(&mut TankState),
) -> DailyShrimpOutput {
    expire_freshwater_larvae(state);
    state.animal.shed_last_night = [0; 3];
    state.detritus.fine_detritus += state.animal.shells_fall_apart();
    if state.animal.total_count() == 0 && state.animal.berried_females_count == 0 {
        state.animal.spawn_progress_accum = 0.0;
        reset_hourly_accumulators(state);
        return DailyShrimpOutput::default();
    }

    let volume_l = state.water_volume_l();
    if volume_l <= f64::EPSILON {
        reset_hourly_accumulators(state);
        return DailyShrimpOutput::default();
    }

    let params = &state.shrimp_params;
    state.animal.juvenile_pace = params.juvenile_pace(state.water.temperature_c);
    // The meal goes by the appetite of the day that ends, before what they ate in it makes them larger.
    plan_diet(state);
    share_out(state);
    let eaten_g = shrimp_feeding(state);
    after_meal(state);
    update_condition(state);
    update_molt_stress(state);
    let mut tolls = [Toll::default(); 2];
    molt_cycle(state, &mut tolls);
    let readiness_target = update_reproductive_readiness(state);
    spawning(state, eaten_g);
    egg_dropping(state);
    let hatch = egg_development(state);
    // Where the meal was digested at once, it has filled the stores by now.
    share_out(state);
    juvenile_to_subadult(state);
    subadult_to_adult(state);
    mortality(state, &mut tolls);
    plan_diet(state);
    emit_molt_stress_warning(state);

    reset_hourly_accumulators(state);
    DailyShrimpOutput {
        readiness_target: Some(readiness_target),
        hatch,
        dead: tolls,
    }
}

/// Updates the stability tracker at the end of each daily cycle.
pub fn update_stability_tracker(state: &mut TankState) {
    let chemistry = state.concentrations();
    let gh_d = chemistry.gh_d();
    let do_mg_l = chemistry.do_mg_per_l();
    let params = &state.shrimp_params;

    let tracker = &mut state.stability_tracker;

    let temp_swing = (state.water.temperature_c - tracker.prev_temp_c).abs();
    let ph_swing = (state.water.ph - tracker.prev_ph).abs();
    let gh_swing = (gh_d - tracker.prev_gh_d).abs();
    let do_swing = (do_mg_l - tracker.prev_do_mg_l).abs();
    tracker.last_temp_swing_c = temp_swing;

    // Use the dominant normalized swing rather than summing components, so a
    // single moderate chemistry nudge does not saturate the instability index
    // just because another channel moved slightly on the same day.
    let raw_instability = (temp_swing / params.instability_temp_swing_c.max(0.01))
        .max(ph_swing / params.instability_ph_swing.max(0.01))
        .max(gh_swing / params.instability_gh_swing_d.max(0.01))
        .max(do_swing / params.instability_do_swing_mg_l.max(0.01))
        .clamp(0.0, 1.0);

    let rise_smoothing = params.instability_rise_smoothing.clamp(0.0, 1.0);
    let decay_smoothing = params.instability_decay_smoothing.clamp(0.0, 1.0);

    // Rises quickly, decays slowly
    if raw_instability > tracker.instability_index {
        tracker.instability_index += rise_smoothing * (raw_instability - tracker.instability_index);
    } else {
        tracker.instability_index +=
            decay_smoothing * (raw_instability - tracker.instability_index);
    }
    tracker.instability_index = tracker.instability_index.clamp(0.0, 1.0);

    tracker.prev_temp_c = state.water.temperature_c;
    tracker.prev_ph = state.water.ph;
    tracker.prev_gh_d = gh_d;
    tracker.prev_do_mg_l = do_mg_l;
}

// ── Private helpers ─────────────────────────────────────────────────────────

fn shrimp_grazing_access_factor(state: &TankState) -> f64 {
    0.5 + (0.5 * state.avg_substrate_index(|layer| layer.grazing_surface_index))
}

fn shrimp_periphyton_accessibility(substrate_surface_access: f64, kind: HabitatKind) -> f64 {
    match kind {
        HabitatKind::FrontGlass
        | HabitatKind::BackGlass
        | HabitatKind::LeftGlass
        | HabitatKind::RightGlass
        | HabitatKind::Hardscape => 1.0,
        HabitatKind::SubstrateSurface => substrate_surface_access.clamp(0.0, 1.0),
        HabitatKind::PlantSurfaces => 0.45,
        HabitatKind::FilterMedia => 0.05,
        HabitatKind::SubstrateDeep => 0.0,
    }
}

/// Share of the film under the water's surface that the colony reaches, by what each shrimp eats. The weight to be held
/// goes with the cube of the length and the grip with its square, so a small one hangs more easily.
fn hanging_reach(state: &TankState) -> f64 {
    let adult_g = state.shrimp_params.adult_mass_g;
    let of_one = |mass_g: f64| (HANGING_REACH * (adult_g / mass_g).cbrt()).min(1.0);
    state.animal.diet.mean(of_one)
}

/// Take up to `demand_g` of periphyton, or as much organic matter of the film under the water's surface.
///
/// Shrimp spend their time where food is: each surface gets the share of it that it has of the food
/// within reach, above what they cannot scrape off. What an hour there yields saturates with how
/// thick the food lies (Holling type II), and a day takes at most half of it. An overgrown surface
/// feeds them at nearly their full rate; a thin film is seldom visited, slow to feed on and never
/// scraped bare. The film on the water lies on nothing that it could cling to, so all of it is loose.
fn graze_surfaces(
    state: &mut TankState,
    demand_g: f64,
    substrate_surface_access: f64,
) -> OrganicMass {
    // Food within reach on each surface, in g, and the surface in m².
    let mut surfaces = algae_surfaces(
        &state.algae.periphyton_by_habitat,
        &state.glass_patches,
        &state.habitat_registry,
    );
    let mut grazed = Vec::with_capacity(surfaces.len());
    let film_as_algae = OrganicMass::microbe(1.0).dry_mass_g() / algae_detrital_mass_g(1.0);
    let film_g = state.microbe.surface_film_biomass_g * film_as_algae * hanging_reach(state);
    let mut total_g = film_g;
    for surface in &mut surfaces {
        let loose_g = (surface.algae_g - GRAZING_RESIDUE_G_PER_M2 * surface.area_m2).max(0.0);
        let food_g =
            loose_g * shrimp_periphyton_accessibility(substrate_surface_access, surface.kind);
        if food_g > 0.0 {
            grazed.push((surface, food_g));
            total_g += food_g;
        }
    }
    let take_g = |food_g: f64, area_m2: f64| {
        let gain = food_g / (food_g + GRAZING_HALF_SATURATION_G_PER_M2 * area_m2);
        (demand_g * food_g / total_g * gain).min(food_g * 0.5)
    };
    let mut eaten_g = 0.0;
    for (surface, food_g) in grazed {
        let taken_g = take_g(food_g, surface.area_m2);
        surface.algae_g -= taken_g;
        eaten_g += taken_g;
    }
    store_algae(
        &mut state.algae.periphyton_by_habitat,
        &mut state.glass_patches,
        &surfaces,
    );
    state.algae.sync_periphyton_total();
    let mut eaten = OrganicMass::algae(eaten_g);
    if film_g > 0.0 {
        let taken_g = take_g(film_g, state.geometry.surface_area_cm2() / 1e4) / film_as_algae;
        state.microbe.surface_film_biomass_g -= taken_g;
        eaten += OrganicMass::microbe(taken_g);
    }
    eaten
}

/// What the colony eats in a day at full appetite, in g of organic matter as in `given_by_hour`, as it is planned.
fn planned_route_g(state: &TankState) -> f64 {
    let units = state.animal.diet.full() * state.shrimp_params.metabolic_scale();
    food_route_g(state, units)
}

fn food_route_g(state: &TankState, feeding_units: f64) -> f64 {
    algae_detrital_mass_g(
        feeding_units
            * state
                .process_params
                .shrimp_periphyton_grazing_g_per_shrimp_per_day,
    )
}

/// Food that was given draws shrimp from the whole tank, so they eat it where it lies until they have had the
/// food of a day within the last 24 hours, whatever the clock says. What they ate at this hour a day ago no longer
/// fills them. Within the hour is a choice: what they leave crumbles and dissolves.
fn eat_given_food(state: &mut TankState) {
    let hour = usize::from(state.environment.hour_of_day);
    state.animal.given_by_hour[hour] = 0.0;
    let lies_g = state.detritus.particulate_organics_g_total();
    if lies_g <= 0.0 || state.animal.total_count() == 0 {
        return;
    }
    let wanted_g = planned_route_g(state) - state.animal.given_last_day_g();
    let eaten = state
        .detritus
        .particulate_organics
        .take_fraction((wanted_g / lies_g).clamp(0.0, 1.0));
    state.animal.given_by_hour[hour] = eaten.dry_mass_g();
    let assimilated = eaten.scale(state.process_params.shrimp_assimilation_efficiency);
    state.animal.digesting_given += assimilated;
    state.detritus.add_food(eaten - assimilated);
}

/// The daily meal of algae, film and crumbs, of what the food given since the last one has left of the
/// appetite. Return what they ate in this day, given and found.
fn shrimp_feeding(state: &mut TankState) -> f64 {
    let appetite_g = planned_route_g(state);
    // At midnight the last 24 hours are the day that ends.
    let given_g = state.animal.given_last_day_g();
    if appetite_g <= f64::EPSILON {
        state.animal.fed = Fed::default();
        return given_g;
    }
    let food_demand_route_g = (appetite_g * shrimp_grazing_access_factor(state))
        .min(appetite_g - given_g)
        .max(0.0);
    let food_demand_biomass_g = food_demand_route_g / algae_detrital_mass_g(1.0);

    let substrate_surface_access =
        0.4 + 0.6 * state.avg_substrate_index(|layer| layer.grazing_surface_index);
    let grazed = graze_surfaces(state, food_demand_biomass_g, substrate_surface_access);
    let grazed_route_g = grazed.dry_mass_g();

    // Crumbs and shells fill what is left of the appetite. Poor ones fill it less, so shrimp eat more of them, as far as
    // their gut lets them. They pick at empty shells, their own and those of others, as they do at crumbs.
    let need_g = (food_demand_route_g - grazed_route_g).max(0.0);
    let shells_g = state.animal.shell_matter().dry_mass_g();
    let loose_g = state.detritus.fine_detritus_g_total() + shells_g;
    let params = &state.process_params;
    // The food of a day of a grown one, here in N + C, is the unit of the diet.
    let unit_g = food_route_g(state, state.shrimp_params.metabolic_scale());
    state.animal.fed.most = params.shrimp_most_food_mg_per_day / 1000.0
        * growth_pace(state.water.temperature_c, &state.shrimp_params)
        / food_route_g(state, 1.0);
    let fraction = if loose_g > 0.0 {
        let worth = (state.detritus.crumbs().worth_g(params) + shells_g) / loose_g;
        let worth = worth.max(LEAST_WORTH);
        let most = state.animal.fed.most;
        let wanted = (state.animal.diet).wanted([given_g, grazed_route_g], unit_g, worth, most);
        (need_g.min(wanted) / worth / loose_g).min(MOST_OF_CRUMBS_A_NIGHT)
    } else {
        0.0
    };
    let crumbs = state.detritus.take_crumbs([fraction; 3]);
    let fresh = grazed + state.animal.take_shells(fraction);

    let foraged_g = (fresh + crumbs.total()).dry_mass_g();
    let worth_g = fresh.dry_mass_g() + crumbs.worth_g(params);
    let fed = &mut state.animal.fed;
    for (mean, today_g) in [(&mut fed.given, given_g), (&mut fed.found, worth_g)] {
        *mean += ((today_g / appetite_g).clamp(0.0, 1.0) - *mean) / DAYS_OF_HUNGER;
    }
    if foraged_g > 0.0 {
        fed.worth += ((worth_g / foraged_g).clamp(0.0, 1.0) - fed.worth) / DAYS_OF_HUNGER;
    }
    let assimilated = state.detritus.leave_feces(&crumbs, fresh, params);
    state.animal.digesting += assimilated;
    plan_diet(state);
    given_g + foraged_g
}

/// Route a share of the meal of midnight, and one of the food given by hand, through the consumer routing contract:
///
/// ```text
/// assimilated = respired + excreted + retained
/// ```
///
/// Destinations:
/// - what the oxygen does not cover -> fine_detritus_g_total (as organic matter grams)
/// - excreted N -> ammonia_total_mg_n_total (TAN)
/// - excreted C -> dissolved_organic_carbon_mg_c_total (DOC)
/// - respired C -> dissolved_inorganic_carbon_mg_c_total (DIC)
/// - respired -> O2 demand (dissolved_oxygen_mg_total)
/// - retained -> per-stage reserve_g (organic matter grams, by what each stage keeps of its food)
fn digest_shrimp(state: &mut TankState, [share, given]: [f64; 2]) -> FoodRouting {
    if state.animal.total_count() == 0 {
        // Only a file can hold a meal that nobody is left to digest.
        state.detritus.fine_detritus += state.animal.meal();
        state.animal.digesting = OrganicMass::default();
        state.animal.digesting_given = OrganicMass::default();
        return FoodRouting::default();
    }
    plan_diet(state);
    let params = &state.process_params;
    // Upkeep excretes as in a grown shrimp, whatever the stage. What is neither kept nor excreted is
    // breathed out.
    let [upkeep, kept] = state.animal.diet.shares();
    let excretion = params.shrimp_excretion_fraction_of_assimilated * upkeep;
    let growth = (kept / (state.animal.fed.given + state.animal.fed.found).max(f64::MIN_POSITIVE))
        .min(1.0 - excretion);
    let partition = FoodPartition {
        assimilation: 1.0,
        respiration: 1.0 - excretion - growth,
        excretion,
        growth,
        o2_per_mg_c: params.shrimp_o2_per_mg_c_respired,
        scarce: Some(Scarce {
            body: OrganicMass::shrimp(1.0, &state.shrimp_params),
            kept: params.shrimp_scarce_nutrient_kept,
        }),
    };
    let routing = route_food(
        &mut state.water,
        &mut state.detritus.fine_detritus,
        state.animal.digesting.take_fraction(share)
            + state.animal.digesting_given.take_fraction(given),
        partition,
    );
    state.animal.keep(routing.retained);
    routing
}

fn plan_diet(state: &mut TankState) {
    let share = state.process_params.shrimp_growth_fraction_of_assimilated;
    state.animal.plan_diet(&state.shrimp_params, share);
}

fn share_out(state: &mut TankState) {
    let share = state.process_params.shrimp_growth_fraction_of_assimilated;
    state.animal.share_out(&state.shrimp_params, share);
}

fn update_condition(state: &mut TankState) {
    let chemistry = state.concentrations();
    let tan_mg_l = chemistry.tan_mg_n_per_l();
    let nh3_mg_l = compute_nh3_mg_n_per_l(tan_mg_l, state.water.ph, state.water.temperature_c);
    let nitrite_mg_l = chemistry.nitrite_mg_n_per_l();
    let chloride_mg_l = chemistry.chloride_mg_per_l();
    let do_mg_l = chemistry.do_mg_per_l();
    let temp = state.water.temperature_c;
    let gh_d = chemistry.gh_d();
    let params = &state.shrimp_params;

    // Each stage by its own food, against what it can reach of its appetite.
    let within_reach = shrimp_grazing_access_factor(state);
    let food_factors = state.animal.satiation(params).map(|share| {
        DEADLY_CONDITION + (1.0 - DEADLY_CONDITION) * (share / within_reach).clamp(0.0, 1.0)
    });
    let do_factor = (do_mg_l / params.condition_do_reference_mg_l.max(0.01)).clamp(0.0, 1.0);
    let nh3_factor = (1.0 - nh3_mg_l * params.condition_nh3_sensitivity).clamp(0.0, 1.0);
    let nitrite_diagnostics = compute_nitrite_stress_diagnostics(
        nitrite_mg_l,
        chloride_mg_l,
        params.chloride_protection_factor,
    );
    let nitrite_factor = (1.0
        - nitrite_diagnostics.effective_hazard_mg_l * params.condition_nitrite_sensitivity)
        .clamp(0.0, 1.0);
    let temp_factor = temp_condition_factor(temp, params);
    let gh_factor = gh_mineral_factor(gh_d, params);
    let instability_factor = (1.0 - state.stability_tracker.instability_index).clamp(0.0, 1.0);

    let stress_penalty = state.animal.hourly_nh3_stress_accum
        + state.animal.hourly_nitrite_stress_accum
        + state.animal.hourly_low_do_stress_accum
        + state.animal.hourly_heat_stress_accum
        + state.animal.hourly_cold_stress_accum
        + state.animal.hourly_instability_stress_accum
        + state.animal.hourly_osmotic_stress_accum
        + state.animal.daily_water_mismatch;

    let water_factor = combine_stressors(&[
        do_factor,
        nh3_factor,
        nitrite_factor,
        temp_factor,
        gh_factor,
        instability_factor,
        1.0 - state.animal.daily_water_mismatch,
    ]);
    let penalty = stress_penalty * params.condition_hourly_stress_penalty_weight;

    // A body lasts as long as its mass against its metabolic rate, so a large
    // species wastes, recovers and dies of hunger more slowly than a small one.
    let smoothing = (state.process_params.shrimp_condition_smoothing
        * params.metabolic_scale_per_gram())
    .min(1.0);

    let animal = &mut state.animal;
    for (stage, food_factor) in [
        &mut animal.adult,
        &mut animal.sub_adult,
        &mut animal.juvenile,
    ]
    .into_iter()
    .zip(food_factors)
    {
        let target = (food_factor.min(water_factor) - penalty).clamp(0.0, 1.0);
        let condition = &mut stage.condition_index;
        *condition = (*condition + smoothing * (target - *condition)).clamp(0.0, 1.0);
    }
}

fn update_molt_stress(state: &mut TankState) {
    let chemistry = state.concentrations();
    let gh_d = chemistry.gh_d();
    let ca_mg_per_l = chemistry.calcium_mg_per_l();
    let mg_mg_per_l = chemistry.magnesium_mg_per_l();
    let params = &state.shrimp_params;
    let gh_min_d = params.gh_min_d.max(0.01);
    let ca_min_mg_per_l = params.ca_min_mg_per_l.max(0.01);
    let mg_min_mg_per_l = params.mg_min_mg_per_l.max(0.01);

    let gh_stress = if gh_d < params.gh_min_d {
        (params.gh_min_d - gh_d) / gh_min_d
    } else {
        0.0
    };
    let ca_stress = if params.ca_min_mg_per_l > 0.0 && ca_mg_per_l < params.ca_min_mg_per_l {
        (params.ca_min_mg_per_l - ca_mg_per_l) / ca_min_mg_per_l
    } else {
        0.0
    };
    let mg_stress = if params.mg_min_mg_per_l > 0.0 && mg_mg_per_l < params.mg_min_mg_per_l {
        (params.mg_min_mg_per_l - mg_mg_per_l) / mg_min_mg_per_l
    } else {
        0.0
    };
    let mineral_stress = (params.molt_stress_mineral_gh_weight * gh_stress
        + params.molt_stress_mineral_ca_weight * ca_stress
        + params.molt_stress_mineral_mg_weight * mg_stress)
        .clamp(0.0, 1.0);

    let instability_stress = state.stability_tracker.instability_index;
    let condition_stress = (params.molt_stress_condition_midpoint
        - state.animal.population_condition_index())
    .max(0.0);
    let thermal_stress = if state.water.temperature_c > params.optimal_temp_max_c {
        ((state.water.temperature_c - params.optimal_temp_max_c)
            / params.temp_condition_high_divisor_c.max(0.01))
        .clamp(0.0, params.molt_stress_thermal_cap)
    } else {
        0.0
    };

    let hourly_pressure = state.animal.hourly_heat_stress_accum
        + state.animal.hourly_cold_stress_accum
        + state.animal.hourly_instability_stress_accum
        + state.animal.hourly_osmotic_stress_accum
        + state.animal.daily_water_mismatch;

    // These pressure weights are sensitivity coefficients rather than a
    // normalized partition. Allowing them to sum above 1.0 lets overlapping
    // moderate stressors saturate the blended pressure sooner; clamp keeps the
    // resulting index bounded.
    let stress_pressure = (mineral_stress * params.molt_stress_pressure_mineral_weight
        + instability_stress * params.molt_stress_pressure_instability_weight
        + condition_stress * params.molt_stress_pressure_condition_weight
        + thermal_stress * params.molt_stress_pressure_thermal_weight
        + hourly_pressure * params.molt_stress_pressure_hourly_weight
        + state.animal.osmotic_stress_index * params.osmotic_molt_risk_weight)
        .clamp(0.0, 1.0);

    // Rises quickly, decays slowly
    if stress_pressure > state.animal.molt_stress_index {
        state.animal.molt_stress_index +=
            params.molt_stress_rise_smoothing * (stress_pressure - state.animal.molt_stress_index);
    } else {
        state.animal.molt_stress_index +=
            params.molt_stress_decay_smoothing * (stress_pressure - state.animal.molt_stress_index);
    }
    state.animal.molt_stress_index = state.animal.molt_stress_index.clamp(0.0, 1.0);
}

/// Every shrimp sheds its shell when its own time has come. Whether that succeeds follows from the water and from
/// the condition of its stage. A shell that does not come off, or does not harden, may kill.
fn molt_cycle(state: &mut TankState, tolls: &mut [Toll; 2]) {
    let params = state.shrimp_params.clone();
    let chemistry = state.concentrations();
    let gh_d = chemistry.gh_d();
    let ca_mg_per_l = chemistry.calcium_mg_per_l();
    let mg_mg_per_l = chemistry.magnesium_mg_per_l();
    let pace = growth_pace(state.water.temperature_c, &params);
    let molting = state.animal.molt(&params, pace);

    let mineral_factor = molt_mineral_modifier(gh_d, ca_mg_per_l, mg_mg_per_l, &params);
    let critical_gh_deficit =
        params.gh_min_d > 0.0 && (gh_d / params.gh_min_d.max(0.01)) < params.critical_molt_gh_ratio;
    let acute_thermal_stress =
        state.animal.hourly_heat_stress_accum + state.animal.hourly_cold_stress_accum;
    let acute_cold = cold_stress_per_day(state.water.temperature_c, &params);
    let thermal_factor = 1.0 - acute_thermal_stress.max(acute_cold).clamp(0.0, 1.0);
    let instability_factor = (1.0 - state.stability_tracker.instability_index).clamp(0.0, 1.0);
    let osmotic_factor = (1.0
        - params.osmotic_molt_risk_weight * state.animal.osmotic_stress_index.clamp(0.0, 1.0))
    .clamp(0.1, 1.0);
    let water_factor = mineral_factor
        * instability_factor
        * thermal_factor
        * osmotic_factor
        * (1.0 - 0.6 * state.animal.daily_water_mismatch);

    // How much of its stage shed and how much failed at it, summed over the stages. All of one that shed once in the
    // days of the profile add up to one.
    let [mut shed, mut failed] = [0.0; 2];
    let mut failed_count = 0;
    let mut injured = [vec![], vec![], vec![]];
    let mut diagnostics = FailedMoltDiagnostics {
        min_condition_factor: 1.0,
        min_condition_index: 1.0,
        min_reserve_factor: 1.0,
        poor_condition_involved: false,
        reserve_limited: false,
        min_reserve_per_shrimp_g: f64::INFINITY,
        reserve_target_g: 0.0,
        min_success_score: 1.0,
    };
    let animal = &state.animal;
    let stages = [
        (&animal.adult, params.mature_mass_g),
        (&animal.sub_adult, params.sub_adult_mass_g),
        (&animal.juvenile, params.juvenile_mass_g),
    ];
    for (((stage, mass_g), (molting, shells)), injured) in
        stages.into_iter().zip(&molting).zip(&mut injured)
    {
        let count = shells.count;
        if count == 0 {
            continue;
        }
        let intervals = |brood: &Molting| f64::from(brood.count) * brood.interval;
        let part = molting.iter().map(intervals).sum::<f64>() / f64::from(stage.count);
        let condition = molt_condition_breakdown(
            stage.condition_index,
            stage.reserve_g(),
            stage.count,
            mass_g,
            &params,
        );
        let success_score = (water_factor * condition.modifier).clamp(0.0, 1.0);
        if !critical_gh_deficit && success_score >= params.molt_success_threshold {
            shed += part;
            continue;
        }
        failed += part;
        failed_count += count;
        // A low score can be nonfatal, while a critical mineral deficit can prevent hardening even at full condition.
        let severity = if critical_gh_deficit {
            1.0
        } else {
            // A noncritical failure requires a positive threshold above the score.
            1.0 - success_score / params.molt_success_threshold
        };
        // The small shed more often than the profile says of their stage. The chance to die of it is that of the days
        // since the last time, so that it stays the same over the weeks.
        injured.extend(molting.iter().map(|brood| Frailty {
            injured: severity * params.failed_molt_mortality_scale * brood.interval,
            hatchling: brood.hatchlings,
            heads: brood.count,
            ..Frailty::default()
        }));
        diagnostics.min_success_score = diagnostics.min_success_score.min(success_score);
        diagnostics.poor_condition_involved |=
            condition.modifier < params.molt_failure_poor_condition_threshold;
        if condition.modifier < diagnostics.min_condition_factor {
            diagnostics.min_condition_factor = condition.modifier;
            diagnostics.min_condition_index = stage.condition_index;
            diagnostics.min_reserve_factor = condition.reserve_factor;
        }
        if condition.reserve_factor < 1.0 - f64::EPSILON
            && condition.reserve_per_shrimp_g < diagnostics.min_reserve_per_shrimp_g
        {
            diagnostics.reserve_limited = true;
            diagnostics.min_reserve_per_shrimp_g = condition.reserve_per_shrimp_g;
            diagnostics.reserve_target_g = condition.reserve_target_g;
        }
    }

    let animal = &mut state.animal;
    if shed + failed > 0.0 {
        animal.last_molt_success = failed_count == 0;
        animal.failed_molt_accum = (animal.failed_molt_accum
            + params.failed_molt_accum_increase_per_failed_stage * failed
            - params.failed_molt_accum_recovery_per_successful_stage * shed)
            .clamp(0.0, 1.0);
    }
    let mut dead = [0; 3];
    if failed_count > 0 {
        emit_molt_failure(
            state,
            failed_count,
            gh_d,
            ca_mg_per_l,
            mg_mg_per_l,
            diagnostics,
        );
        let everyone = MortalityProbabilities {
            usual: 0.0,
            adult: 0.0,
            sub_adult: 0.0,
            juvenile: 0.0,
        };
        // Those that carry eggs do not shed.
        let free = state.animal.adult.count - state.animal.berried_females_count;
        dead = apply_mortality(state, everyone, injured, free, tolls);
    }
    let shells = molting.map(|(_, shells)| shells);
    state.animal.shed_last_night = std::array::from_fn(|i| shells[i].count - dead[i]);
    for ((stage, dead), mut shells) in state.animal.stages_mut().into_iter().zip(dead).zip(shells) {
        if shells.count == 0 {
            continue;
        }
        // Whoever dies of it is still in its shell, which rots with the body.
        let of_dead = f64::from(dead) / f64::from(shells.count);
        state.detritus.fine_detritus += shells.shed.take_fraction(of_dead);
        shells.count -= dead;
        let OrganicMass { n_mg, c_mg, p_mg } = shells.shed;
        if n_mg + c_mg + p_mg > 0.0 {
            stage.shells.push(shells);
        }
    }

    // Hold a stress floor while a failed molt is outstanding. The previous
    // value already includes that floor, so adding it again each day would
    // drive stress up without any new molt injury.
    let failed_molt_floor = state.animal.failed_molt_accum * params.failed_molt_stress_blend;
    state.animal.molt_stress_index = state.animal.molt_stress_index.max(failed_molt_floor);
}

fn update_reproductive_readiness(state: &mut TankState) -> f64 {
    let target = reproductive_readiness_target(state);
    let smoothing = state
        .shrimp_params
        .reproductive_readiness_smoothing
        .clamp(0.0, 1.0);

    state.animal.reproductive_readiness_index +=
        smoothing * (target - state.animal.reproductive_readiness_index);
    state.animal.reproductive_readiness_index =
        state.animal.reproductive_readiness_index.clamp(0.0, 1.0);
    target
}

fn spawning(state: &mut TankState, eaten_g: f64) {
    if state.animal.adult.count == 0 {
        state.animal.spawn_progress_accum = 0.0;
        return;
    }

    let eligible = ((FEMALES * state.animal.adult.count as f64)
        - state.animal.berried_females_count as f64)
        .max(0.0) as u32;

    if eligible == 0 {
        state.animal.spawn_progress_accum = 0.0;
        return;
    }

    // Those who were ready before the heat came wait too, where a source says that none carries eggs in it.
    let params = &state.shrimp_params;
    let temp_c = state.water.temperature_c;
    if params.no_hatch_from_c.is_some() && temp_c >= params.high_temp_repro_penalty_full_c {
        return;
    }

    // A female mates and lays within hours of shedding her shell. One that got out of it badly and lived does too: what
    // made it go badly has held up her readiness already.
    let shed = state.animal.shed_last_night[0];
    let volume_l = state.water_volume_l();
    let density_per_l = if volume_l > f64::EPSILON {
        state.animal.crowding_units(params) / volume_l
    } else {
        0.0
    };
    let density_factor =
        density_repro_factor(state.animal.crowding_units(params), volume_l, params);
    // Readiness is smoothed over multiple days, but crowding caps laying at
    // once: it holds back who becomes ready, and below how many stay so.
    let spawn_readiness = state
        .animal
        .reproductive_readiness_index
        .min(density_factor);
    // Condition can remain high on reserves during a day without intake.
    // Accumulated spawning progress can resume once shrimp feed again.
    if eaten_g == 0.0 {
        return;
    }
    // How often a female lays follows what she eats beyond her upkeep. The clutch itself comes out of her store.
    let pace = params.base_spawn_rate * state.animal.plenty(params);
    let spawn_rate = (pace * spawn_readiness).clamp(0.0, 1.0);
    // Females are half of the adults and hold half of what these have grown since maturity. It must pay for the eggs that
    // they carry already, which stay part of it, and for the new ones. Those who lack it wait.
    let carried = state.animal.eggs_carried();
    let mut theirs = state.animal.adult.reserve.scale(FEMALES);
    let eggs = state.animal.clutch(params);
    let wanted = carried.saturating_add(eligible.saturating_mul(eggs));
    let paid = fund_biomass(&mut theirs, params.juvenile_mass_g, params, wanted)
        .saturating_sub(carried)
        .checked_div(eggs)
        .unwrap_or(eligible);
    // Those who are ready wait for their molt, and none is ready twice.
    let waiting = &mut state.animal.spawn_progress_accum;
    *waiting =
        (*waiting + f64::from(eligible) * spawn_rate).min(f64::from(eligible) * density_factor);
    let due = (waiting.round() as u32).min(paid);
    // Those that carry do not shed, so all females among those that did are free to lay while there are such. Half are
    // females, and of an odd one nobody knows.
    let sure = shed / 2;
    let odd = due > sure && shed % 2 == 1 && state.rng.next_f64() < FEMALES;
    let new_berried = due.min(sure + u32::from(odd));
    *waiting -= f64::from(new_berried);
    let ripened_c = params.high_temp_repro_shoulder.map(|_| temp_c);

    if new_berried > 0 {
        state.animal.berried_females_count += new_berried;
        // Create a new cohort for this batch of berried females
        state.animal.egg_cohorts.push(EggCohort {
            count: new_berried,
            progress_days: 0.0,
            eggs,
            ripened_c,
        });

        let mut causes = vec![EventCause::RoutineAction];
        let density_detail = if density_factor < 1.0 - f64::EPSILON {
            causes.push(EventCause::HighDensity);
            format!(
                ", density {:.2}/L (factor {:.2})",
                density_per_l, density_factor
            )
        } else {
            String::new()
        };
        let readiness_detail = if density_factor < 1.0 - f64::EPSILON {
            format!(
                "effective readiness {:.2} (baseline {:.2}{density_detail})",
                spawn_readiness, state.animal.reproductive_readiness_index
            )
        } else {
            format!("readiness {:.2}", state.animal.reproductive_readiness_index)
        };

        let females = if new_berried == 1 {
            "female"
        } else {
            "females"
        };
        crate::systems::events::emit_once_per_day_pub(
            state,
            EventSeverity::Info,
            EventKind::ShrimpBerried,
            causes,
            format!("{new_berried} {females} became berried after a molt ({readiness_detail})"),
        );
    }
}

/// Eggs that do not hatch were paid for all the same. They rot.
fn lose_clutches(state: &mut TankState, lost: &[EggCohort]) {
    let params = &state.shrimp_params;
    for cohort in lost {
        let clutch_g = f64::from(cohort.eggs) * params.juvenile_mass_g;
        let reserve = &mut state.animal.adult.reserve;
        let paid = f64::from(fund_biomass(reserve, clutch_g, params, cohort.count));
        (state.detritus).add_bodies(OrganicMass::shrimp(paid * clutch_g, params));
    }
}

/// Egg dropping: berried females may lose their clutch when the
/// environment is unstable (temperature swings, chemistry swings).
///
/// The stability tracker is updated *before* the daily shrimp pipeline, so
/// `instability_index` already reflects today's chemistry/temperature swings.
/// `last_temp_swing_c` preserves the unsmoothed thermal shock so a first-day
/// 4 C jump can still drop eggs even if the smoothed instability index has not
/// risen above the broader instability threshold yet.
fn egg_dropping(state: &mut TankState) {
    if state.animal.egg_cohorts.is_empty() || state.animal.berried_females_count == 0 {
        return;
    }

    let params = &state.shrimp_params;
    let instability = state.stability_tracker.instability_index;
    let temp_swing_c = state.stability_tracker.last_temp_swing_c;

    let instability_pressure = egg_drop_instability_pressure(instability, params);
    let temp_swing_pressure = egg_drop_temp_swing_pressure(temp_swing_c, params);
    let drop_prob = instability_pressure
        .max(temp_swing_pressure)
        .clamp(0.0, params.egg_drop_max_probability.clamp(0.0, 1.0));

    if drop_prob <= f64::EPSILON {
        return;
    }

    let (mut total_dropped, mut lost) = (0u32, vec![]);
    for cohort in &mut state.animal.egg_cohorts {
        let mut dropped = 0u32;
        for _ in 0..cohort.count {
            if state.rng.next_f64() < drop_prob {
                dropped += 1;
            }
        }
        dropped = dropped.min(cohort.count);
        cohort.count -= dropped;
        total_dropped += dropped;
        lost.push(EggCohort {
            count: dropped,
            ..*cohort
        });
    }

    // Remove empty cohorts
    state.animal.egg_cohorts.retain(|c| c.count > 0);

    if total_dropped > 0 {
        state.animal.berried_females_count = state
            .animal
            .berried_females_count
            .saturating_sub(total_dropped);

        let mut details = Vec::new();
        if instability_pressure > 0.0 {
            details.push(format!(
                "instability {instability:.2}>{:.2}",
                params.egg_drop_instability_threshold
            ));
        }
        if temp_swing_pressure > 0.0 {
            details.push(format!(
                "temp swing {temp_swing_c:.1}>{:.1} C/day",
                params.egg_drop_temp_swing_c
            ));
        }

        let causes = vec![EventCause::ChemistryInstability];
        let females = if total_dropped == 1 {
            "female"
        } else {
            "females"
        };

        crate::systems::events::emit_once_per_day_pub(
            state,
            EventSeverity::Warning,
            EventKind::EggDropping,
            causes,
            format!(
                "{total_dropped} berried {females} dropped eggs \
                 ({}; p={drop_prob:.2})",
                details.join(", "),
            ),
        );
        lose_clutches(state, &lost);
    }

    state.animal.sync_egg_progress_from_cohorts();
}

fn egg_development(state: &mut TankState) -> Option<HatchOutput> {
    if state.animal.egg_cohorts.is_empty() {
        // Legacy path: if berried females exist without cohorts (e.g. from old save),
        // migrate them into a single cohort using the current egg_progress_days.
        if state.animal.berried_females_count > 0 {
            state.animal.egg_cohorts.push(EggCohort {
                count: state.animal.berried_females_count,
                progress_days: state.animal.egg_progress_days,
                eggs: state.animal.clutch(&state.shrimp_params),
                ripened_c: None,
            });
        } else {
            return None;
        }
    }

    let chemistry = state.concentrations();
    let do_mg_l = chemistry.do_mg_per_l();
    let tan_mg_n_per_l = chemistry.tan_mg_n_per_l();
    let nitrite_mg_n_per_l = chemistry.nitrite_mg_n_per_l();
    let temp = state.water.temperature_c;
    let params = state.shrimp_params.clone();

    let f_oxygen = (do_mg_l / params.egg_oxygen_reference_mg_l.max(0.01)).clamp(0.0, 1.0);
    let last_c = params
        .no_hatch_from_c
        .unwrap_or(params.high_temp_repro_penalty_full_c);
    let factor_at = |temp_c| (temp_repro_factor(temp_c, last_c, &params), temp_c);
    // Of a clutch that knows where it ripened, heat was over and done with when it was laid. Cold holds it back as it
    // hatches.
    let temperature_of = |cohort: &EggCohort| match cohort.ripened_c {
        Some(ripened_c) => {
            let laid = factor_at(ripened_c.max(params.optimal_temp_min_c));
            let now = factor_at(temp.min(params.optimal_temp_max_c));
            if laid.0 < now.0 {
                laid
            } else {
                now
            }
        }
        None => factor_at(temp),
    };
    let f_stability = (1.0 - state.stability_tracker.instability_index).clamp(0.0, 1.0);
    let f_tan = tan_repro_factor(tan_mg_n_per_l, &params);
    let f_no2 = no2_repro_factor(nitrite_mg_n_per_l, &params);

    let gh_d = chemistry.gh_d();
    // Hatch success still depends on today's GH directly because incubation does
    // not flow through the smoothed reproductive-readiness EMA used for spawning.
    let f_mineral = gh_mineral_factor(gh_d, &params);

    let hatch_factors = HatchOutcomeFactors {
        oxygen: f_oxygen,
        temperature: 1.0,
        stability: f_stability,
        minerals: f_mineral,
        tan: f_tan,
        nitrite: f_no2,
        water_chemistry: chemistry_hatch_support(state.animal.daily_water_mismatch),
    };
    // Rate, factors and temperature of the worst clutch, of those that hatched and of those that did not.
    let mut worst: [Option<(f64, HatchOutcomeFactors, f64)>; 2] = [None; 2];

    let egg_duration = params.egg_duration_days as f64;
    let pace = params.egg_pace(temp);
    let mut laid_too_warm = 0u32;
    let mut total_successful = 0u32;
    let mut total_failed = 0u32;
    let mut total_resource_limited = 0u32;
    let mut total_capacity_limited = 0u32;
    let mut resolved_berried = 0u32;
    let (mut hatched, mut resolved_eggs, mut lost) = (0u32, 0u32, vec![]);

    // Resolve in cohort order, leaving space for every funded clutch.
    let mut cohorts = std::mem::take(&mut state.animal.egg_cohorts);
    let mut room = if params.saltwater_development {
        // Larvae of these species never join the colony.
        u32::MAX
    } else {
        crate::MAX_SHRIMP.saturating_sub(state.animal.total_count())
    };
    // Price all ready cohorts against the same reserve and round the debit
    // once, so a subnormal cost cannot round away between cohorts.
    let mut available_reserve = state.animal.adult.reserve;
    let mut paid_eggs = fund_biomass(
        &mut available_reserve,
        params.juvenile_mass_g,
        &params,
        room,
    );
    cohorts.retain_mut(|cohort| {
        cohort.progress_days += pace;
        if cohort.progress_days >= egg_duration {
            resolved_berried += cohort.count;
            let (temperature, temp_c) = temperature_of(cohort);
            let factors = HatchOutcomeFactors {
                temperature,
                ..hatch_factors
            };
            let hatch_rate = hatch_success(&params, factors);
            if temperature == 0.0 && cohort.ripened_c.is_some() {
                laid_too_warm += cohort.count;
            }

            resolved_eggs = resolved_eggs.saturating_add(cohort.count.saturating_mul(cohort.eggs));

            let clutches_of = |eggs: u32| eggs.checked_div(cohort.eggs).unwrap_or(0);
            // What is left over from other days hatches none where none can.
            let successful_clutches = if cohort.eggs == 0 || hatch_rate == 0.0 {
                0
            } else {
                deterministic_transfer_count(
                    cohort.count,
                    hatch_rate,
                    &mut state.animal.hatch_success_carry,
                )
            };
            let failed_clutches = cohort.count.saturating_sub(successful_clutches);
            let clutches_with_room = successful_clutches.min(clutches_of(room));
            let funded_successful = clutches_of(paid_eggs).min(clutches_with_room);
            let hatchlings = funded_successful * cohort.eggs;
            paid_eggs -= hatchlings;
            room -= hatchlings;
            hatched += hatchlings;
            let unhatched = cohort.count - funded_successful;
            for (worst, count) in worst.iter_mut().zip([funded_successful, unhatched]) {
                let milder = |(rate, factors, _): (f64, HatchOutcomeFactors, f64)| {
                    (hatch_rate, temperature) < (rate, factors.temperature)
                };
                if count > 0 && worst.is_none_or(milder) {
                    *worst = Some((hatch_rate, factors, temp_c));
                }
            }
            lost.push(EggCohort {
                count: unhatched,
                ..*cohort
            });

            total_successful += funded_successful;
            total_failed += failed_clutches;
            total_capacity_limited += successful_clutches - clutches_with_room;
            total_resource_limited += clutches_with_room - funded_successful;
            false
        } else {
            true
        }
    });
    state.animal.egg_cohorts = cohorts;

    // The reserve paid for all that hatched, whatever a later clutch lacked.
    let [of_hatched, of_lost] =
        [(worst[0], false), (worst[1], total_resource_limited > 0)].map(|(worst, short)| {
            let (rate, factors, temp_c) = worst?;
            Some((rate, hatch_outcome_causes(factors, temp_c, short, &params)))
        });

    if let Some((hatch_rate, hatch_causes)) = of_hatched {
        fund_biomass(
            &mut state.animal.adult.reserve,
            params.juvenile_mass_g,
            &params,
            hatched,
        );
        if params.saltwater_development {
            // More than the state can count die at once instead of the next night.
            let room = crate::MAX_SHRIMP.saturating_sub(state.animal.saltwater_larvae_count());
            let kept = hatched.min(room);
            state.animal.saltwater_larvae[0] = kept;
            let wet_mass_g = f64::from(hatched - kept) * params.juvenile_mass_g;
            (state.detritus).add_bodies(OrganicMass::shrimp(wet_mass_g, &params));
        } else {
            state.detritus.fine_detritus += state.animal.juvenile.receive_entrants(
                hatched,
                OrganicMass::default(),
                state.animal.adult.condition_index,
            );
            state.animal.juvenile.ages.push(AgeGroup {
                count: hatched,
                ..AgeGroup::default()
            });
        }

        let stage = match (params.saltwater_development, hatched) {
            (true, 1) => "larva",
            (true, _) => "larvae",
            (false, 1) => "hatchling",
            (false, _) => "hatchlings",
        };
        let clutches = clutch_word(total_successful);
        let hatch_summary =
            if hatch_rate < PARTIAL_HATCH_DIAGNOSTIC_THRESHOLD && !hatch_causes.is_empty() {
                format!(
                    "{total_successful} {clutches} hatched into {hatched} {stage} \
                 (hatch rate {hatch_rate:.2}; limited by {})",
                    hatch_cause_summary(&hatch_causes)
                )
            } else {
                format!("{total_successful} {clutches} hatched into {hatched} {stage}")
            };
        let hatch_event_causes =
            if hatch_rate < PARTIAL_HATCH_DIAGNOSTIC_THRESHOLD && !hatch_causes.is_empty() {
                hatch_causes.clone()
            } else {
                vec![EventCause::RoutineAction]
            };

        crate::systems::events::emit_once_per_day_pub(
            state,
            EventSeverity::Info,
            EventKind::ShrimpHatched,
            hatch_event_causes,
            hatch_summary,
        );
    }

    // Only resolved clutches leave berried_females_count
    state.animal.berried_females_count = state
        .animal
        .berried_females_count
        .saturating_sub(resolved_berried);

    let total_unhatched = total_failed + total_resource_limited + total_capacity_limited;
    if let Some((_, mut causes)) = of_lost {
        lose_clutches(state, &lost);
        if total_capacity_limited > 0 {
            push_unique_cause(&mut causes, EventCause::HighDensity);
        }
        if causes.is_empty() {
            causes.push(EventCause::MarginalFailure);
        }
        let severity = if causes
            .iter()
            .all(|cause| matches!(cause, EventCause::HighDensity | EventCause::MarginalFailure))
        {
            EventSeverity::Info
        } else {
            EventSeverity::Warning
        };
        let clutches = clutch_word(total_unhatched);

        crate::systems::events::emit_once_per_day_pub(
            state,
            severity,
            EventKind::EggFailure,
            causes,
            format!(
                "{total_unhatched} {clutches} failed to hatch{}",
                if laid_too_warm > 0 {
                    format!(", {laid_too_warm} laid in water too warm for any to hatch")
                } else if worst[1].is_some_and(|(_, factors, _)| factors.temperature == 0.0) {
                    ": none does in water this warm".into()
                } else {
                    String::new()
                }
            ),
        );
    }

    // Update egg_progress_days from remaining cohorts for display/snapshot
    state.animal.sync_egg_progress_from_cohorts();
    (resolved_berried > 0).then(|| HatchOutput {
        probability: worst
            .iter()
            .flatten()
            .fold(1.0, |least, (rate, ..)| rate.min(least)),
        clutch_size: resolved_eggs / resolved_berried,
        juveniles_hatched: if params.saltwater_development {
            0
        } else {
            hatched
        },
        larvae_hatched: if params.saltwater_development {
            hatched
        } else {
            0
        },
    })
}

fn clutch_word(count: u32) -> &'static str {
    if count == 1 {
        "clutch"
    } else {
        "clutches"
    }
}

fn expire_freshwater_larvae(state: &mut TankState) {
    let [today, expired] = state.animal.saltwater_larvae;
    state.animal.saltwater_larvae = [0, today];
    if expired > 0 {
        let wet_mass_g = f64::from(expired) * state.shrimp_params.juvenile_mass_g;
        (state.detritus).add_bodies(OrganicMass::shrimp(wet_mass_g, &state.shrimp_params));
        let (stage, need) = if expired == 1 {
            ("larva", "It needs")
        } else {
            ("larvae", "They need")
        };
        crate::systems::events::emit_once_per_day_pub(
            state,
            EventSeverity::Info,
            EventKind::ShrimpLarvaeDied,
            vec![EventCause::SaltwaterRequired],
            format!("{expired} {stage} died in freshwater. {need} saltwater to develop."),
        );
    }
}

/// Adult condition governs readiness to spawn. Thresholds keep their historic
/// serialized names, while extant eggs use their own environmental factors.
fn adult_readiness_factor(adult_condition: f64, params: &ShrimpRuntimeParams) -> f64 {
    let min_cond = params.min_clutch_condition;
    let full_cond = params
        .full_clutch_condition_threshold
        .max(min_cond + f64::EPSILON);

    if adult_condition >= full_cond {
        1.0
    } else if adult_condition >= min_cond {
        // Linear taper from full readiness support to 0.5 at the minimum.
        0.5 + 0.5 * (adult_condition - min_cond) / (full_cond - min_cond).max(f64::EPSILON)
    } else {
        0.5 * adult_condition / min_cond
    }
}

/// Juvenile -> sub-adult stage transition.
fn juvenile_to_subadult(state: &mut TankState) {
    let params = &state.shrimp_params;
    let animal = &mut state.animal;
    let (broods, displaced) = grow_up(
        &mut animal.juvenile,
        &mut animal.sub_adult,
        params,
        params.juvenile_span(),
        params.juvenile_maturation_condition_threshold,
        growth_pace(state.water.temperature_c, params) * animal.juvenile_pace,
    );
    animal.sub_adult.ages.extend(broods);
    state.detritus.fine_detritus += displaced;
}

/// Sub-adult -> adult stage transition.
fn subadult_to_adult(state: &mut TankState) {
    let params = &state.shrimp_params;
    let animal = &mut state.animal;
    animal.adult.fit_ages();
    for group in &mut animal.adult.ages {
        group.days = (group.days + 1.0).min(MAX_STAGE_DAYS);
    }
    let (broods, displaced) = grow_up(
        &mut animal.sub_adult,
        &mut animal.adult,
        params,
        params.sub_adult_span(),
        params.subadult_maturation_condition_threshold,
        growth_pace(state.water.temperature_c, params),
    );
    animal.adult.ages.extend(broods);
    state.detritus.fine_detritus += displaced;
}

/// Move those to the next stage that have lived the days of theirs and stored the body that they gain. They
/// take what they have beyond it along. Return their broods, and a reserve that an empty next stage still held.
fn grow_up(
    from: &mut StageCohort,
    to: &mut StageCohort,
    params: &ShrimpRuntimeParams,
    span: Span,
    condition_threshold: f64,
    pace: f64,
) -> (Vec<AgeGroup>, OrganicMass) {
    // A stage in poor condition stands still.
    let pace = if from.condition_index >= condition_threshold {
        pace
    } else {
        0.0
    };
    let ready = from.age(pace, span);
    let grown = fund_biomass(&mut from.reserve, span.gained_g(), params, ready);
    if grown == 0 {
        return Default::default();
    }
    let (broods, store) = from.take_grown(grown, span);
    (
        broods,
        to.receive_entrants(grown, store, from.condition_index),
    )
}

/// Take adults out with their eggs, what they have in store and what is in their guts, and return that. Clutches and
/// broods of all ages lose the same share.
pub(crate) fn remove_adults(state: &mut TankState, count: u32) -> OrganicMass {
    plan_diet(state);
    let adults = state.animal.adult.count;
    let (mut seen, mut gone) = (0, 0);
    let eggs = state.animal.take_carriers(|clutches| {
        seen += clutches;
        let before = std::mem::replace(&mut gone, carriers_among(seen, count, adults));
        gone - before
    });
    let share = state.animal.adult.take_out(count);
    let params = &state.shrimp_params;
    let store = take_adult_store(&mut state.animal, params, share, eggs);
    store + state.animal.take_meal([count, 0, 0])
}

/// Take out what adults that left had in store: what pays for the `eggs` of those that carried any, whose clutches
/// are out already, and the `share` of all in the rest.
fn take_adult_store(
    animal: &mut AnimalState,
    params: &ShrimpRuntimeParams,
    share: f64,
    eggs: u32,
) -> OrganicMass {
    if share == 0.0 && eggs == 0 {
        return OrganicMass::default();
    }
    let carried = animal.eggs_carried().saturating_add(eggs);
    let adult = &mut animal.adult;
    let mut rest = adult.reserve;
    fund_biomass(&mut rest, params.juvenile_mass_g, params, carried);
    let of_eggs = f64::from(eggs) / f64::from(carried.max(1));
    let (eggs, eggs_gone) = (adult.reserve - rest).split(of_eggs);
    let (rest, rest_gone) = rest.split(share);
    adult.reserve = eggs + rest;
    adult.share_out(adult.reserve.shrimp_body_g(params), &[]);
    eggs_gone + rest_gone
}

/// The chance of a hatchling to be lost in a night where many grown ones walk.
///
/// The colony counts as grown shrimp of its mass, and what each clears grows with the surface of its body. Hatchlings and
/// grown are spread evenly over all that they can walk on, and only those on leaves and moss are safe. These are choices.
fn lost_in_a_crowd(state: &TankState) -> f64 {
    let wet = state.water_depth_above_substrate_cm() / state.geometry.fill_height_cm;
    let [front, back, left, right, hardscape] = hard_areas_cm2(&state.habitat_registry);
    let open_cm2 =
        state.geometry.footprint_area_cm2() + wet * (front + back + left + right) + hardscape;
    let leaves_cm2 = find_habitat(&state.habitat_registry, HabitatKind::PlantSurfaces)
        .map_or(0.0, |leaves| leaves.colonizable_area_cm2);
    let params = &state.shrimp_params;
    let grown = state.animal.wet_biomass_g(params) / params.adult_mass_g;
    let cleared_cm2 = params.hatchling_loss_cm2_per_day
        * (params.adult_mass_g / ADULT_SHRIMP_BIOMASS_G).powf(2.0 / 3.0);
    cleared_cm2 * grown * open_cm2 / (open_cm2 + leaves_cm2).powi(2)
}

fn mortality(state: &mut TankState, tolls: &mut [Toll; 2]) {
    plan_diet(state);
    let params = &state.shrimp_params;
    let base = state.process_params.shrimp_base_mortality_per_day * params.mortality_factor();
    let frailty = state.animal.frailty(params, base, lost_in_a_crowd(state));
    let probabilities = compute_mortality_probabilities(state);
    let [adult, sub_adult, juvenile] = apply_mortality(state, probabilities, frailty, 0, tolls);
    if adult + sub_adult + juvenile > 0 {
        let lost: Toll = tolls.iter().copied().sum();
        let mut causes = vec![EventCause::RoutineMortality];
        if lost.hunger > 0 {
            causes.push(EventCause::Starvation);
        }
        let severity = if lost.avoidable() == 0 {
            EventSeverity::Info
        } else {
            EventSeverity::Warning
        };
        crate::systems::events::emit_once_per_day_pub(
            state,
            severity,
            EventKind::ShrimpDied,
            causes,
            format!("Shrimp died: {adult} adult, {sub_adult} sub-adult, {juvenile} young"),
        );
    }
}

/// Return the dead of each stage, and add them to the `tolls` of those of 5 mm and more and of those below. Of each only
/// the part of its chance that the draw fell into took it. The first `free` adults to die carry no eggs.
fn apply_mortality(
    state: &mut TankState,
    probabilities: MortalityProbabilities,
    [of_adults, of_sub_adults, of_juveniles]: [Vec<Frailty>; 3],
    free: u32,
    tolls: &mut [Toll; 2],
) -> [u32; 3] {
    plan_diet(state);
    let mut dies = |probability: f64, frailty: Frailty| {
        let Frailty { small, old, .. } = frailty;
        let fed = probability + small + old + frailty.injured;
        let draw = state.rng.next_f64();
        let dead = draw < (fed + frailty.hungry).min(0.5);
        if dead {
            let toll = &mut tolls[usize::from(frailty.hatchling)];
            *if draw >= fed {
                &mut toll.hunger
            } else if draw >= probabilities.usual + small + old {
                &mut toll.harm
            } else {
                &mut toll.usual
            } += 1;
        }
        dead
    };
    let adults = state.animal.adult.count;
    let mut deaths = |stage: &mut StageCohort, frailty: Vec<Frailty>, probability: f64| {
        stage.draw_deaths(&frailty, |frailty| dies(probability, frailty))
    };
    let animal = &mut state.animal;
    let (adult, share) = deaths(&mut animal.adult, of_adults, probabilities.adult);
    let (sub_adult, of_store) = deaths(
        &mut animal.sub_adult,
        of_sub_adults,
        probabilities.sub_adult,
    );
    let mut store = animal.sub_adult.reserve.take_fraction(of_store);
    let (juvenile, of_store) = deaths(&mut animal.juvenile, of_juveniles, probabilities.juvenile);
    store += animal.juvenile.reserve.take_fraction(of_store);
    if adult > 0 {
        // Any of the others may be those that carry eggs.
        let [mut left, mut gone] = [adults, adult].map(|all| f64::from(all.saturating_sub(free)));
        let eggs = animal.take_carriers(|clutches| {
            let dead = (0..clutches).filter(|_| {
                let dies = state.rng.next_f64() * left < gone;
                left -= 1.0;
                gone -= f64::from(u8::from(dies));
                dies
            });
            dead.count() as u32
        });
        store += take_adult_store(animal, &state.shrimp_params, share, eggs);
    }
    let dead = [adult, sub_adult, juvenile];
    route_dead_shrimp_to_detritus(state, dead, store);
    dead
}

fn compute_mortality_probabilities(state: &TankState) -> MortalityProbabilities {
    let base_rate =
        state.process_params.shrimp_base_mortality_per_day * state.shrimp_params.mortality_factor();
    let stress_scale = state.process_params.shrimp_stress_mortality_scale;

    let stress_total = state.animal.hourly_nh3_stress_accum
        + state.animal.hourly_nitrite_stress_accum
        + state.animal.hourly_low_do_stress_accum
        + state.animal.hourly_heat_stress_accum
        + state.animal.hourly_cold_stress_accum
        + state.animal.hourly_osmotic_stress_accum
        + (state.animal.molt_stress_index - state.shrimp_params.molt_stress_mortality_threshold)
            .max(0.0);
    let probability = |stage: &StageCohort, sensitivity: f64| {
        let wasted = (DEADLY_CONDITION - stage.condition_index).max(0.0)
            * state.shrimp_params.metabolic_scale_per_gram();
        (base_rate + (stress_total + wasted) * stress_scale * sensitivity).clamp(0.0, 0.5)
    };

    MortalityProbabilities {
        usual: base_rate,
        adult: probability(&state.animal.adult, 1.0),
        sub_adult: probability(
            &state.animal.sub_adult,
            state.shrimp_params.sub_adult_sensitivity,
        ),
        juvenile: probability(
            &state.animal.juvenile,
            state.shrimp_params.juvenile_sensitivity,
        ),
    }
}

/// Routes dead shrimp body biomass and reserve into fine_detritus_g_total.
///
/// C7 death/senescence interface for shrimp. Dead body mass and the
/// proportional reserve share enter the same fine_detritus_g_total pool
/// as feed-derived waste, plant senescence, and algae loss. From there,
/// the hourly nitrogen cycle (dissolution -> mineralization) processes
/// it as any other fine detritus, but faster than litter.
/// See docs/MASS_FLOW.md, section 9.
fn route_dead_shrimp_to_detritus(state: &mut TankState, dead: [u32; 3], stores: OrganicMass) {
    if dead == [0; 3] {
        return;
    }

    let detritus_fraction = state.process_params.death_biomass_to_detritus_fraction;
    debug_assert!(
        (detritus_fraction - 1.0).abs() <= DEATH_DETRITUS_FRACTION_TOLERANCE,
        "death_biomass_to_detritus_fraction must remain 1.0 until explicit export accounting exists; got {}",
        detritus_fraction,
    );

    // Route dead body biomass per stage
    let [adults, sub_adults, juveniles] = dead.map(f64::from);
    let dead_biomass_g = (adults * state.shrimp_params.mature_mass_g)
        + (sub_adults * state.shrimp_params.sub_adult_mass_g)
        + (juveniles * state.shrimp_params.juvenile_mass_g);
    let bodies = OrganicMass::shrimp(dead_biomass_g, &state.shrimp_params);
    let meal = state.animal.take_meal(dead);
    state.detritus.add_bodies(bodies + stores + meal);
}

fn deterministic_transfer_count(available: u32, rate: f64, carry: &mut f64) -> u32 {
    let transfer_budget = f64::from(available) * rate.clamp(0.0, 1.0) + *carry;
    let transferred = transfer_budget.round().clamp(0.0, f64::from(available)) as u32;
    *carry = (transfer_budget - f64::from(transferred))
        .clamp(-DETERMINISTIC_CARRY_LIMIT, DETERMINISTIC_CARRY_LIMIT);
    transferred
}

/// Buy whole clutches or stage promotions. Excess of one element cannot
/// substitute for a shortage of the other. Allow roundoff at an exact multiple.
fn fund_biomass(
    reserve: &mut OrganicMass,
    wet_biomass_g: f64,
    params: &ShrimpRuntimeParams,
    requested: u32,
) -> u32 {
    if requested == 0 {
        return 0;
    }

    fn scaled_cost(wet_biomass_g: f64, mg_per_g: f64) -> (f64, f64) {
        let cost_mg = wet_biomass_g * mg_per_g;
        if cost_mg < f64::MIN_POSITIVE {
            // Scale before multiplying so a positive per-unit cost cannot round to zero.
            (
                wet_biomass_g * (mg_per_g / f64::MIN_POSITIVE),
                f64::MIN_POSITIVE,
            )
        } else {
            (cost_mg, 1.0)
        }
    }

    fn affordable(available_mg: f64, cost: f64, mg_per_unit: f64) -> u32 {
        let units = (available_mg / mg_per_unit) / cost;
        (units + 2.0 * f64::EPSILON * units).floor() as u32
    }

    let composition = OrganicMass::shrimp(1.0, params);
    let (n_cost, n_mg_per_unit) = scaled_cost(wet_biomass_g, composition.n_mg);
    let (c_cost, c_mg_per_unit) = scaled_cost(wet_biomass_g, composition.c_mg);
    let (p_cost, p_mg_per_unit) = scaled_cost(wet_biomass_g, composition.p_mg);
    let funded = requested
        .min(affordable(reserve.n_mg, n_cost, n_mg_per_unit))
        .min(affordable(reserve.c_mg, c_cost, c_mg_per_unit))
        .min(affordable(reserve.p_mg, p_cost, p_mg_per_unit));
    reserve.n_mg = (reserve.n_mg - f64::from(funded) * n_cost * n_mg_per_unit).max(0.0);
    reserve.c_mg = (reserve.c_mg - f64::from(funded) * c_cost * c_mg_per_unit).max(0.0);
    reserve.p_mg = (reserve.p_mg - f64::from(funded) * p_cost * p_mg_per_unit).max(0.0);
    funded
}

fn refresh_carbonate_state(state: &mut TankState) {
    let volume_l = state.water_volume_l();
    resolve_carbonate_state(&mut state.water, volume_l);
}

fn emit_molt_failure(
    state: &mut TankState,
    failed_count: u32,
    gh_d: f64,
    ca_mg_per_l: f64,
    mg_mg_per_l: f64,
    failed_diagnostics: FailedMoltDiagnostics,
) {
    let params = &state.shrimp_params;
    let mut causes = Vec::new();
    let mut details = Vec::new();
    let gh_ratio = if params.gh_min_d > 0.0 {
        Some(gh_d / params.gh_min_d.max(0.01))
    } else {
        None
    };
    let critical_gh_failure = gh_ratio.is_some_and(|ratio| ratio < params.critical_molt_gh_ratio);

    if gh_d < params.gh_min_d {
        causes.push(EventCause::LowMinerals);
        details.push(format!("GH {:.1}<{:.1} dGH", gh_d, params.gh_min_d));
    } else if gh_d > params.gh_max_d {
        causes.push(EventCause::HighMinerals);
        details.push(format!("GH {:.1}>{:.1} dGH", gh_d, params.gh_max_d));
    }
    if ca_mg_per_l < params.ca_min_mg_per_l {
        if !causes.contains(&EventCause::LowMinerals) {
            causes.push(EventCause::LowMinerals);
        }
        details.push(format!(
            "Ca {:.1}<{:.1} mg/L",
            ca_mg_per_l, params.ca_min_mg_per_l
        ));
    }
    if mg_mg_per_l < params.mg_min_mg_per_l {
        if !causes.contains(&EventCause::LowMinerals) {
            causes.push(EventCause::LowMinerals);
        }
        details.push(format!(
            "Mg {:.1}<{:.1} mg/L",
            mg_mg_per_l, params.mg_min_mg_per_l
        ));
    }
    if state.stability_tracker.instability_index > params.molt_failure_instability_threshold {
        causes.push(EventCause::ChemistryInstability);
        details.push(format!(
            "instability {:.2}>{:.2}",
            state.stability_tracker.instability_index, params.molt_failure_instability_threshold
        ));
    }
    if let Some((cause, detail)) = temperature_penalty_detail(state.water.temperature_c, params) {
        causes.push(cause);
        details.push(detail);
    }
    if failed_diagnostics.reserve_limited {
        causes.push(EventCause::Starvation);
        details.push(format!(
            "reserve {:.4}<{:.4} g/shrimp",
            failed_diagnostics.min_reserve_per_shrimp_g, failed_diagnostics.reserve_target_g
        ));
    }
    if failed_diagnostics.poor_condition_involved {
        causes.push(EventCause::PoorCondition);
        details.push(format!(
            "condition factor {:.2}<{:.2} (raw {:.2}, reserve factor {:.2})",
            failed_diagnostics.min_condition_factor,
            params.molt_failure_poor_condition_threshold,
            failed_diagnostics.min_condition_index,
            failed_diagnostics.min_reserve_factor
        ));
    }
    if let Some(gh_ratio) = gh_ratio.filter(|_| critical_gh_failure) {
        details.push(format!(
            "critical GH ratio {:.2}<{:.2}",
            gh_ratio, params.critical_molt_gh_ratio
        ));
    } else {
        details.push(format!(
            "score {:.2}<{:.2}",
            failed_diagnostics.min_success_score, params.molt_success_threshold
        ));
    }
    if causes.is_empty() {
        causes.push(EventCause::MarginalFailure);
    }
    // Some shed on most nights. What has made them fail before is told again only after the time in which the young shed.
    let day = state.environment.day;
    let told = causes.iter().filter(|cause| {
        let key = format!("{:?} {cause:?}", EventKind::MoltFailure);
        let last = state.last_event_day.get(&key);
        last.is_some_and(|last| f64::from(day - last) < params.juvenile_molt_interval_days)
    });
    if told.count() == causes.len() {
        return;
    }
    for cause in &causes {
        let key = format!("{:?} {cause:?}", EventKind::MoltFailure);
        state.last_event_day.insert(key, day);
    }

    crate::systems::events::emit_once_per_day_pub(
        state,
        EventSeverity::Warning,
        EventKind::MoltFailure,
        causes,
        format!(
            "{failed_count} shrimp failed to molt: {}",
            details.join(", ")
        ),
    );
}

fn emit_molt_stress_warning(state: &mut TankState) {
    if state.animal.molt_stress_index <= state.shrimp_params.molt_stress_warning_threshold {
        return;
    }

    let mut causes = Vec::new();
    let chemistry = state.concentrations();
    let gh_d = chemistry.gh_d();
    let ca_mg_per_l = chemistry.calcium_mg_per_l();
    let mg_mg_per_l = chemistry.magnesium_mg_per_l();

    if gh_d < state.shrimp_params.gh_min_d
        || ca_mg_per_l < state.shrimp_params.ca_min_mg_per_l
        || mg_mg_per_l < state.shrimp_params.mg_min_mg_per_l
    {
        causes.push(EventCause::LowMinerals);
    } else if gh_d > state.shrimp_params.gh_max_d {
        causes.push(EventCause::HighMinerals);
    }
    if state.stability_tracker.instability_index
        > state.shrimp_params.molt_failure_instability_threshold
    {
        causes.push(EventCause::ChemistryInstability);
    }
    if let Some((cause, _)) =
        temperature_penalty_detail(state.water.temperature_c, &state.shrimp_params)
    {
        causes.push(cause);
    }
    if state.animal.hourly_cold_stress_accum > 0.0 {
        push_unique_cause(&mut causes, EventCause::LowTemperature);
    }
    if causes.is_empty() {
        causes.push(EventCause::PoorCondition);
    }

    let temp_summary = temperature_summary(state.water.temperature_c, &state.shrimp_params);

    crate::systems::events::emit_once_per_day_pub(
        state,
        EventSeverity::Warning,
        EventKind::MoltStressWarning,
        causes,
        format!(
            "Molt stress elevated: {:.2} ({}, GH {:.1} dGH, Ca {:.1} mg/L, Mg {:.1} mg/L)",
            state.animal.molt_stress_index, temp_summary, gh_d, ca_mg_per_l, mg_mg_per_l
        ),
    );
}

fn reset_hourly_accumulators(state: &mut TankState) {
    state.animal.hourly_nh3_stress_accum = 0.0;
    state.animal.hourly_nitrite_stress_accum = 0.0;
    state.animal.hourly_low_do_stress_accum = 0.0;
    state.animal.hourly_heat_stress_accum = 0.0;
    state.animal.hourly_cold_stress_accum = 0.0;
    state.animal.hourly_instability_stress_accum = 0.0;
    state.animal.hourly_osmotic_stress_accum = 0.0;
    state.animal.daily_water_mismatch = 0.0;
}

// ── Factor functions ────────────────────────────────────────────────────────

pub fn water_mismatch(ph: f64, kh_d: f64, params: &ShrimpRuntimeParams) -> f64 {
    let outside = |value: f64, min: f64, max: f64| (min - value).max(value - max).max(0.0);
    let ph_distance = outside(ph, params.ph_min, params.ph_max);
    let kh_distance = outside(kh_d, params.kh_min_d, params.kh_max_d);
    (ph_distance / 2.0 + kh_distance / 6.0).min(1.0)
}

fn chemistry_hatch_support(water_mismatch: f64) -> f64 {
    (1.0 - 2.0 * water_mismatch).max(0.0)
}

fn reproductive_readiness_factors(
    state: &TankState,
    water_mismatch: f64,
) -> [(&'static str, f64); 9] {
    let chemistry = state.concentrations();
    let params = &state.shrimp_params;

    [
        (
            "temperature",
            temp_repro_factor(
                state.water.temperature_c,
                params.high_temp_repro_penalty_full_c,
                params,
            ),
        ),
        (
            "condition",
            adult_readiness_factor(state.animal.adult.condition_index, params),
        ),
        ("minerals", gh_mineral_factor(chemistry.gh_d(), params)),
        (
            "stability",
            (1.0 - state.stability_tracker.instability_index).clamp(0.0, 1.0),
        ),
        (
            "molt_stress",
            (1.0 - state.animal.molt_stress_index).clamp(0.0, 1.0),
        ),
        (
            "density",
            density_repro_factor(
                state.animal.crowding_units(params),
                chemistry.volume_l(),
                params,
            ),
        ),
        ("tan", tan_repro_factor(chemistry.tan_mg_n_per_l(), params)),
        (
            "nitrite",
            no2_repro_factor(chemistry.nitrite_mg_n_per_l(), params),
        ),
        ("pH/KH", chemistry_hatch_support(water_mismatch)),
    ]
}

/// Each factor is already scaled to [0, 1]. The most limiting input caps
/// the response even when every other input is optimal.
fn combine_stressors(factors: &[f64]) -> f64 {
    factors.iter().copied().fold(1.0, f64::min)
}

fn reproductive_readiness_target(state: &TankState) -> f64 {
    let factors = reproductive_readiness_factors(state, state.animal.daily_water_mismatch);
    combine_stressors(&factors.map(|(_, factor)| factor))
}

fn hatch_success(params: &ShrimpRuntimeParams, factors: HatchOutcomeFactors) -> f64 {
    (params.hatch_success_base
        * combine_stressors(&[
            factors.oxygen,
            factors.temperature,
            factors.stability,
            factors.minerals,
            factors.tan,
            factors.nitrite,
            factors.water_chemistry,
        ]))
    .clamp(0.0, 1.0)
}

/// Keep snapshot diagnostics and runtime readiness updates on the same factor set.
/// The day's pH and KH total is cleared when the day closes, so this judges the current water.
pub(crate) fn dominant_repro_suppression_label(state: &TankState) -> &'static str {
    let mismatch = water_mismatch(
        state.water.ph,
        state.concentrations().kh_d(),
        &state.shrimp_params,
    );
    let (label, factor) = reproductive_readiness_factors(state, mismatch)
        .iter()
        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal))
        .copied()
        .expect("reproductive factor list is non-empty");

    if factor < 0.8 {
        label
    } else {
        "none"
    }
}

const LOW_TEMP_REPRO_MIN_FACTOR: f64 = 0.1;
/// What is left at the warm shoulder of a profile that does not say it.
const HIGH_TEMP_REPRO_SHOULDER_FACTOR: f64 = 0.5;
const MIN_REPRO_SUPPRESSION_FACTOR: f64 = 0.05;

/// Temperature factor for laying or hatching, of which hardly any is left at `last_c`, and none if a source says so.
fn temp_repro_factor(temp: f64, last_c: f64, params: &ShrimpRuntimeParams) -> f64 {
    let opt_min = params.optimal_temp_min_c;
    let opt_max = params.optimal_temp_max_c;
    let penalty_start = params.high_temp_repro_penalty_start_c;
    let least = match params.no_hatch_from_c {
        Some(_) => 0.0,
        None => MIN_REPRO_SUPPRESSION_FACTOR,
    };
    let shoulder = params
        .high_temp_repro_shoulder
        .unwrap_or(HIGH_TEMP_REPRO_SHOULDER_FACTOR);
    let cold_ramp_width = params.low_temp_repro_ramp_width_c.max(0.01);

    if temp < opt_min - cold_ramp_width {
        LOW_TEMP_REPRO_MIN_FACTOR
    } else if temp < opt_min {
        LOW_TEMP_REPRO_MIN_FACTOR
            + (1.0 - LOW_TEMP_REPRO_MIN_FACTOR) * (temp - (opt_min - cold_ramp_width))
                / cold_ramp_width
    } else if temp <= opt_max {
        1.0
    } else if temp <= penalty_start {
        let range = (penalty_start - opt_max).max(0.01);
        // Straight lines from 1.0 at the optimal edge to the shoulder, and from there to the least at `last_c`.
        1.0 - (1.0 - shoulder) * (temp - opt_max) / range
    } else if temp <= last_c {
        shoulder - (shoulder - least) * (temp - penalty_start) / (last_c - penalty_start)
    } else {
        least
    }
}

fn cold_stress_per_day(temp_c: f64, params: &ShrimpRuntimeParams) -> f64 {
    (params.optimal_temp_min_c - COLD_STRESS_MARGIN_C - temp_c).max(0.0) * 0.1
}

/// Temperature factor for general condition (broader bell than reproduction).
fn temp_condition_factor(temp: f64, params: &ShrimpRuntimeParams) -> f64 {
    let min_factor = params.temp_condition_min_factor;
    if temp >= params.optimal_temp_min_c && temp <= params.optimal_temp_max_c {
        1.0
    } else if temp < params.optimal_temp_min_c {
        (1.0 - (params.optimal_temp_min_c - temp) / params.temp_condition_low_divisor_c.max(0.01))
            .clamp(min_factor, 1.0)
    } else {
        (1.0 - (temp - params.optimal_temp_max_c) / params.temp_condition_high_divisor_c.max(0.01))
            .clamp(min_factor, 1.0)
    }
}

/// Way to the next molt and to the next stage that a day brings, as a share of that at the best temperature.
///
/// Warm water holds neither back up to the temperature at which the profile leaves hardly any breeding, near the
/// limit of life. The freshwater shrimp *Palaemon paucidens* shed the more often the warmer it was from 16 to 28 °C
/// (Kamiguchi, J. Fac. Sci. Hokkaido Univ. 18, 15), read in an excerpt without figures, so this pace does not rise
/// above one. How much faster juveniles of a species grow in the warmth is `juvenile_days_at_c`.
fn growth_pace(temp: f64, params: &ShrimpRuntimeParams) -> f64 {
    if (params.optimal_temp_max_c..=params.high_temp_repro_penalty_full_c).contains(&temp) {
        return 1.0;
    }
    // A floor of zero stops all molts in water that is far too cold or too warm.
    temp_condition_factor(temp, params).max(params.temp_condition_min_factor)
}

/// Density-dependent per-capita reproduction suppression.
/// Returns 1.0 below the threshold, then declines hyperbolically toward the
/// half-suppression point.
fn density_repro_factor(crowding_units: f64, volume_l: f64, params: &ShrimpRuntimeParams) -> f64 {
    if volume_l <= f64::EPSILON || crowding_units == 0.0 {
        return 1.0;
    }
    let density = crowding_units / volume_l;
    if density <= params.density_repro_threshold_per_l {
        1.0
    } else {
        let excess = density - params.density_repro_threshold_per_l;
        let half = (params.density_repro_half_suppression_per_l
            - params.density_repro_threshold_per_l)
            .max(0.01);
        (1.0 / (1.0 + excess / half)).clamp(0.05, 1.0)
    }
}

fn egg_drop_instability_pressure(instability: f64, params: &ShrimpRuntimeParams) -> f64 {
    if instability > params.egg_drop_instability_threshold {
        ((instability - params.egg_drop_instability_threshold)
            / (1.0 - params.egg_drop_instability_threshold).max(0.01))
        .clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn egg_drop_temp_swing_pressure(temp_swing_c: f64, params: &ShrimpRuntimeParams) -> f64 {
    if temp_swing_c > params.egg_drop_temp_swing_c {
        ((temp_swing_c - params.egg_drop_temp_swing_c) / params.egg_drop_temp_swing_c.max(0.01))
            .clamp(0.0, 1.0)
    } else {
        0.0
    }
}

/// TAN-dependent reproduction suppression.
/// Returns 1.0 below the threshold, then linearly declines.
fn tan_repro_factor(tan_mg_n_per_l: f64, params: &ShrimpRuntimeParams) -> f64 {
    if tan_mg_n_per_l <= params.tan_repro_threshold_mg_n_per_l {
        1.0
    } else {
        let excess = tan_mg_n_per_l - params.tan_repro_threshold_mg_n_per_l;
        let span = (params.tan_repro_full_suppression_mg_n_per_l
            - params.tan_repro_threshold_mg_n_per_l)
            .max(0.01);
        (1.0 - excess / span).clamp(MIN_REPRO_SUPPRESSION_FACTOR, 1.0)
    }
}

/// NO2-dependent reproduction suppression.
/// Returns 1.0 below the threshold, then linearly declines.
fn no2_repro_factor(no2_mg_n_per_l: f64, params: &ShrimpRuntimeParams) -> f64 {
    if no2_mg_n_per_l <= params.no2_repro_threshold_mg_n_per_l {
        1.0
    } else {
        let excess = no2_mg_n_per_l - params.no2_repro_threshold_mg_n_per_l;
        let span = (params.no2_repro_full_suppression_mg_n_per_l
            - params.no2_repro_threshold_mg_n_per_l)
            .max(0.01);
        (1.0 - excess / span).clamp(MIN_REPRO_SUPPRESSION_FACTOR, 1.0)
    }
}

/// GH/mineral factor for spawning and condition.
/// Reuses the shared molt mineral floor/divisor so GH penalties stay aligned
/// across molt and reproduction tuning.
fn gh_mineral_factor(gh_d: f64, params: &ShrimpRuntimeParams) -> f64 {
    let mineral_factor_floor = params.molt_mineral_factor_floor.clamp(0.0, 1.0);
    let gh_excess_penalty_divisor = params.molt_gh_excess_penalty_divisor.max(0.01);

    if gh_d >= params.gh_min_d && gh_d <= params.gh_max_d {
        1.0
    } else if gh_d < params.gh_min_d {
        (gh_d / params.gh_min_d.max(0.01)).clamp(mineral_factor_floor, 1.0)
    } else {
        (1.0 - (gh_d - params.gh_max_d) / gh_excess_penalty_divisor)
            .clamp(mineral_factor_floor, 1.0)
    }
}

fn temperature_penalty_detail(
    temp_c: f64,
    params: &ShrimpRuntimeParams,
) -> Option<(EventCause, String)> {
    if temp_c < params.optimal_temp_min_c {
        Some((
            EventCause::LowTemperature,
            format!("temp {:.1}<{:.1} C", temp_c, params.optimal_temp_min_c),
        ))
    } else if temp_c > params.optimal_temp_max_c {
        Some((
            EventCause::HighTemperature,
            format!("temp {:.1}>{:.1} C", temp_c, params.optimal_temp_max_c),
        ))
    } else {
        None
    }
}

fn temperature_summary(temp_c: f64, params: &ShrimpRuntimeParams) -> String {
    if temp_c < params.optimal_temp_min_c {
        format!(
            "temp {:.1} C below {:.1}-{:.1} C optimal",
            temp_c, params.optimal_temp_min_c, params.optimal_temp_max_c
        )
    } else if temp_c > params.optimal_temp_max_c {
        format!(
            "temp {:.1} C above {:.1}-{:.1} C optimal",
            temp_c, params.optimal_temp_min_c, params.optimal_temp_max_c
        )
    } else {
        format!("temp {:.1} C", temp_c)
    }
}

fn hatch_outcome_causes(
    factors: HatchOutcomeFactors,
    temp_c: f64,
    resource_limited: bool,
    params: &ShrimpRuntimeParams,
) -> Vec<EventCause> {
    let mut causes = Vec::new();

    if factors.oxygen < HATCH_SEVERE_CAUSE_FACTOR_THRESHOLD {
        push_unique_cause(&mut causes, EventCause::LowOxygen);
    }
    if factors.temperature < HATCH_TEMPERATURE_CAUSE_FACTOR_THRESHOLD {
        if let Some((cause, _)) = temperature_penalty_detail(temp_c, params) {
            push_unique_cause(&mut causes, cause);
        }
    }
    if factors.minerals < HATCH_SEVERE_CAUSE_FACTOR_THRESHOLD {
        push_unique_cause(&mut causes, EventCause::LowMinerals);
    }
    if factors.stability < HATCH_SEVERE_CAUSE_FACTOR_THRESHOLD {
        push_unique_cause(&mut causes, EventCause::ChemistryInstability);
    }
    if factors.tan < HATCH_SEVERE_CAUSE_FACTOR_THRESHOLD {
        push_unique_cause(&mut causes, EventCause::HighAmmonia);
    }
    if factors.nitrite < HATCH_SEVERE_CAUSE_FACTOR_THRESHOLD {
        push_unique_cause(&mut causes, EventCause::HighNitrite);
    }
    if factors.water_chemistry < HATCH_SEVERE_CAUSE_FACTOR_THRESHOLD {
        push_unique_cause(&mut causes, EventCause::UnsuitableWater);
    }
    if resource_limited {
        push_unique_cause(&mut causes, EventCause::Starvation);
    }

    if causes.is_empty() {
        for cause in dominant_hatch_limiting_causes(factors, temp_c, params) {
            push_unique_cause(&mut causes, cause);
        }
    }

    causes
}

fn dominant_hatch_limiting_causes(
    factors: HatchOutcomeFactors,
    temp_c: f64,
    params: &ShrimpRuntimeParams,
) -> Vec<EventCause> {
    let mut candidates = Vec::new();

    if factors.oxygen <= HATCH_LIMITING_FACTOR_REPORT_THRESHOLD {
        candidates.push((EventCause::LowOxygen, factors.oxygen));
    }
    if factors.temperature <= HATCH_LIMITING_FACTOR_REPORT_THRESHOLD {
        if let Some((cause, _)) = temperature_penalty_detail(temp_c, params) {
            candidates.push((cause, factors.temperature));
        }
    }
    if factors.stability <= HATCH_LIMITING_FACTOR_REPORT_THRESHOLD {
        candidates.push((EventCause::ChemistryInstability, factors.stability));
    }
    if factors.minerals <= HATCH_LIMITING_FACTOR_REPORT_THRESHOLD {
        candidates.push((EventCause::LowMinerals, factors.minerals));
    }
    if factors.tan <= HATCH_LIMITING_FACTOR_REPORT_THRESHOLD {
        candidates.push((EventCause::HighAmmonia, factors.tan));
    }
    if factors.nitrite <= HATCH_LIMITING_FACTOR_REPORT_THRESHOLD {
        candidates.push((EventCause::HighNitrite, factors.nitrite));
    }

    if factors.water_chemistry <= HATCH_LIMITING_FACTOR_REPORT_THRESHOLD {
        candidates.push((EventCause::UnsuitableWater, factors.water_chemistry));
    }
    let Some(min_factor) = candidates
        .iter()
        .map(|(_, factor)| *factor)
        .min_by(f64::total_cmp)
    else {
        return Vec::new();
    };

    let mut causes = Vec::new();
    for (cause, factor) in candidates {
        if factor <= min_factor + HATCH_LIMITING_FACTOR_GROUP_EPSILON {
            push_unique_cause(&mut causes, cause);
        }
    }

    causes
}

fn push_unique_cause(causes: &mut Vec<EventCause>, cause: EventCause) {
    if !causes.contains(&cause) {
        causes.push(cause);
    }
}

fn hatch_cause_summary(causes: &[EventCause]) -> String {
    causes
        .iter()
        .filter_map(|cause| match cause {
            EventCause::LowOxygen => Some("low oxygen"),
            EventCause::LowTemperature => Some("low temperature"),
            EventCause::HighTemperature => Some("high temperature"),
            EventCause::LowMinerals => Some("low minerals"),
            EventCause::HighMinerals => Some("high minerals"),
            EventCause::ChemistryInstability => Some("instability"),
            EventCause::HighAmmonia => Some("high TAN"),
            EventCause::HighNitrite => Some("high nitrite"),
            EventCause::Starvation => Some("low reserves"),
            EventCause::PoorCondition => Some("poor condition"),
            EventCause::MarginalFailure => Some("marginal conditions"),
            EventCause::UnsuitableWater => Some("pH or KH outside the species range"),
            EventCause::RoutineAction
            | EventCause::SaltwaterRequired
            | EventCause::Overfeeding
            | EventCause::WaterChange
            | EventCause::FilterMaintenance
            | EventCause::BiofilterImmature
            | EventCause::SurfaceExchangeRestricted
            | EventCause::HighNutrients
            | EventCause::PlantCrowding
            | EventCause::SurfaceSaturation
            | EventCause::SubstrateExhausted
            | EventCause::HighDensity
            | EventCause::PlantTrimming
            | EventCause::RoutineMortality => None,
        })
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn molt_mineral_modifier(
    gh_d: f64,
    ca_mg_per_l: f64,
    mg_mg_per_l: f64,
    params: &ShrimpRuntimeParams,
) -> f64 {
    let gh_min_d = params.gh_min_d.max(0.01);
    let ca_min_mg_per_l = params.ca_min_mg_per_l.max(0.01);
    let mg_min_mg_per_l = params.mg_min_mg_per_l.max(0.01);
    let gh_excess_penalty_divisor = params.molt_gh_excess_penalty_divisor.max(0.01);
    let mineral_factor_floor = params.molt_mineral_factor_floor.clamp(0.0, 1.0);
    let gh_factor = if gh_d >= params.gh_min_d && gh_d <= params.gh_max_d {
        1.0
    } else if gh_d < params.gh_min_d {
        let gh_ratio = (gh_d / gh_min_d).clamp(0.0, 1.0);
        // GH is the aggregate mineral-availability signal, so let low GH bite
        // faster than isolated Ca/Mg shortfalls; the shared floor still keeps
        // subcritical deficits from forcing a hard zero on their own.
        (gh_ratio * gh_ratio).max(mineral_factor_floor)
    } else {
        (1.0 - (gh_d - params.gh_max_d) / gh_excess_penalty_divisor)
            .clamp(mineral_factor_floor, 1.0)
    };
    let ca_factor = if params.ca_min_mg_per_l <= 0.0 {
        1.0
    } else {
        (ca_mg_per_l / ca_min_mg_per_l).clamp(mineral_factor_floor, 1.0)
    };
    let mg_factor = if params.mg_min_mg_per_l <= 0.0 {
        1.0
    } else {
        (mg_mg_per_l / mg_min_mg_per_l).clamp(mineral_factor_floor, 1.0)
    };

    (gh_factor * ca_factor.sqrt() * mg_factor.sqrt()).clamp(0.0, 1.0)
}

fn molt_condition_breakdown(
    condition_index: f64,
    reserve_g: f64,
    count: u32,
    wet_biomass_g: f64,
    params: &ShrimpRuntimeParams,
) -> MoltConditionBreakdown {
    if count == 0 {
        return MoltConditionBreakdown {
            modifier: 1.0,
            reserve_factor: 1.0,
            reserve_per_shrimp_g: 0.0,
            reserve_target_g: 0.0,
        };
    }

    let reserve_per_shrimp_g = reserve_g / f64::from(count);
    let reserve_target_g = OrganicMass::shrimp(wet_biomass_g, params).dry_mass_g()
        * params.molt_reserve_fraction
        * params.metabolic_scale_per_gram();
    let reserve_factor = if reserve_target_g > 0.0 {
        (reserve_per_shrimp_g / reserve_target_g).clamp(params.molt_reserve_factor_floor, 1.0)
    } else {
        1.0
    };

    MoltConditionBreakdown {
        modifier: (params.molt_condition_weight * condition_index.clamp(0.0, 1.0)
            + params.molt_reserve_weight * reserve_factor)
            .clamp(0.0, 1.0),
        reserve_factor,
        reserve_per_shrimp_g,
        reserve_target_g,
    }
}

#[cfg(test)]
mod tests {
    use super::{
        compute_effective_nitrite_hazard, compute_mortality_probabilities, compute_nh3_mg_n_per_l,
        digest_shrimp, food_route_g, plan_diet, refresh_carbonate_state, shrimp_feeding,
        shrimp_grazing_access_factor, step_daily_shrimp, step_hourly_shrimp_stress,
        temp_condition_factor, update_condition, update_molt_stress,
    };
    use super::{graze_surfaces, GRAZING_HALF_SATURATION_G_PER_M2, GRAZING_RESIDUE_G_PER_M2};
    use super::{EventCause, EventKind, EventSeverity, DEADLY_CONDITION};
    use crate::types::{find_habitat, HabitatKind};
    use crate::{algae_detrital_mass_g, SimSeed, TankState, WaterState};

    fn assert_close(actual: f64, expected: f64, tolerance: f64) {
        assert!(
            (actual - expected).abs() <= tolerance,
            "expected {expected}, got {actual} (tolerance {tolerance})"
        );
    }

    #[test]
    fn direct_heat_allows_high_survival_at_32_c() {
        let mut state = TankState::new(crate::SimSeed(42));
        state.animal.adult.count = 10;
        state.animal.adult.condition_index = 1.0;
        state.water.temperature_c = 32.0;
        state.water.dissolved_oxygen_mg_total = 8.0 * state.water_volume_l();
        for _ in 0..24 {
            step_hourly_shrimp_stress(&mut state);
        }
        let survival = (1.0 - compute_mortality_probabilities(&state).adult).powi(12);
        assert!(
            (0.94..=1.0).contains(&survival),
            "12-day survival {survival}"
        );

        state.water.temperature_c = 50.0;
        state.animal.hourly_heat_stress_accum = 99.9;
        step_hourly_shrimp_stress(&mut state);
        assert_eq!(
            state.animal.hourly_heat_stress_accum,
            crate::bounds::MAX_HOURLY_HEAT_STRESS
        );
    }

    #[test]
    fn past_molt_failure_does_not_reapply_each_day() {
        let mut state = carbonate_condition_test_state();
        state.animal.adult.count = 1;
        state.animal.failed_molt_accum = 0.3;
        state.animal.molt_stress_index = 0.0;
        for _ in 0..7 {
            super::molt_cycle(&mut state, &mut Default::default());
        }
        assert_eq!(
            state.animal.molt_stress_index,
            0.3 * state.shrimp_params.failed_molt_stress_blend
        );
    }

    #[test]
    fn clutch_failure_reports_number_and_severity() {
        for (count, temperature, severity, cause, words) in [
            (
                1,
                24.0,
                EventSeverity::Info,
                EventCause::MarginalFailure,
                "1 clutch",
            ),
            (
                3,
                34.0,
                EventSeverity::Warning,
                EventCause::HighTemperature,
                "3 clutches",
            ),
        ] {
            let mut state = TankState::new(SimSeed(42));
            let liters = state.water_volume_l();
            state.water.calcium_mg_total = 35.0 * liters;
            state.water.magnesium_mg_total = 8.0 * liters;
            state.water.temperature_c = temperature;
            state.shrimp_params.hatch_success_base = 0.0;
            state.animal.adult.count = count;
            state.animal.berried_females_count = count;
            state.animal.egg_cohorts.push(super::EggCohort {
                count,
                progress_days: 99.0,
                eggs: 25,
                ripened_c: None,
            });
            super::egg_development(&mut state);
            let event = &state.event_log[0];
            assert_eq!(event.kind, EventKind::EggFailure);
            assert_eq!(event.cause_codes, [cause]);
            assert_eq!(event.severity, severity);
            assert!(event
                .summary
                .starts_with(&format!("{words} failed to hatch")));
        }
    }

    #[test]
    fn routine_mortality_reports_actual_deaths_by_stage() {
        let mut state = TankState::new(SimSeed(42));
        state.animal.adult.count = 100;
        state.animal.sub_adult.count = 50;
        state.animal.juvenile.count = 25;
        state.process_params.shrimp_base_mortality_per_day = 0.2;
        let mut stressed = state.clone();
        stressed.animal.hourly_nh3_stress_accum = 10.0;
        super::mortality(&mut stressed, &mut Default::default());
        assert_eq!(stressed.event_log[0].severity, EventSeverity::Warning);
        super::mortality(&mut state, &mut Default::default());

        let adult = 100 - state.animal.adult.count;
        let sub_adult = 50 - state.animal.sub_adult.count;
        let juvenile = 25 - state.animal.juvenile.count;
        assert!(adult > 0 && sub_adult > 0 && juvenile > 0);
        let [event] = state.event_log.as_slice() else {
            panic!("expected one routine mortality event");
        };
        assert_eq!(event.kind, EventKind::ShrimpDied);
        assert_eq!(event.severity, EventSeverity::Info);
        assert_eq!(event.cause_codes, [EventCause::RoutineMortality]);
        assert_eq!(
            event.summary,
            format!("Shrimp died: {adult} adult, {sub_adult} sub-adult, {juvenile} young"),
        );
    }

    #[test]
    fn failed_molt_mortality_is_confined_to_the_resolving_stage_and_day() {
        let mut state = TankState::new(SimSeed(1));
        state.water.calcium_mg_total = 0.0;
        state.water.magnesium_mg_total = 0.0;
        state.animal.adult.count = 100;
        state.animal.juvenile.count = 100;
        let due = super::AgeGroup {
            count: 1,
            molts: 4.999,
            stored_g: 0.01,
            ..super::AgeGroup::default()
        };
        state.animal.adult.ages = vec![due; state.animal.adult.count as usize];
        state.animal.juvenile.ages = vec![super::AgeGroup {
            count: 100,
            ..super::AgeGroup::default()
        }];
        state.animal.adult.reserve = crate::types::OrganicMass::shrimp(1.0, &state.shrimp_params);
        state.animal.set_population_condition_index(1.0);
        state.process_params.shrimp_base_mortality_per_day = 0.0;
        state.shrimp_params.hatchling_loss_cm2_per_day = 0.0;

        super::molt_cycle(&mut state, &mut Default::default());
        let surviving_adults = state.animal.adult.count;
        assert!(surviving_adults < 100);
        // The dead are still in their shells.
        assert_eq!(state.animal.shed_last_night, [surviving_adults, 0, 0]);
        assert_eq!(state.animal.juvenile.count, 100);
        assert!(state.animal.failed_molt_accum > 0.0);

        super::molt_cycle(&mut state, &mut Default::default());
        super::mortality(&mut state, &mut Default::default());
        assert_eq!(state.animal.adult.count, surviving_adults);
        assert_eq!(state.animal.juvenile.count, 100);
    }

    #[test]
    fn failed_molt_injury_uses_relative_shortfall_below_one_percent() {
        let mut adults_after_molt = Vec::new();
        for threshold in [1.0 / 128.0, 1.0 / 64.0] {
            let mut state = carbonate_condition_test_state();
            state.animal.adult.count = 100;
            state.animal.adult.condition_index = 1.0;
            let due = super::AgeGroup {
                count: 1,
                molts: 4.999,
                ..super::AgeGroup::default()
            };
            state.animal.adult.ages = vec![due; state.animal.adult.count as usize];
            state.shrimp_params.molt_reserve_fraction = 0.0;
            state.shrimp_params.molt_success_threshold = threshold;
            state.shrimp_params.failed_molt_mortality_scale = 1.0;
            state.stability_tracker.instability_index = 1.0 - 0.75 * threshold;

            super::molt_cycle(&mut state, &mut Default::default());
            assert!(!state.animal.last_molt_success);
            assert!(state.animal.adult.count < 100);
            adults_after_molt.push(state.animal.adult.count);
        }
        assert_eq!(adults_after_molt[0], adults_after_molt[1]);
    }

    #[test]
    fn positive_molt_reserve_target_counts_even_below_machine_epsilon() {
        let params = crate::ShrimpRuntimeParams {
            body_nitrogen_mg_per_g_wet_mass: 1e-17,
            body_carbon_mg_per_g_wet_mass: 1e-17,
            ..Default::default()
        };
        let empty = super::molt_condition_breakdown(1.0, 0.0, 1, 0.2, &params);
        assert!(empty.reserve_target_g > 0.0 && empty.reserve_target_g < f64::EPSILON);
        assert_eq!(empty.reserve_factor, params.molt_reserve_factor_floor);
        let full = super::molt_condition_breakdown(1.0, empty.reserve_target_g, 1, 0.2, &params);
        assert_eq!(full.reserve_factor, 1.0);
    }

    #[test]
    fn ready_egg_cohorts_share_a_subnormal_reserve() {
        let mut state = carbonate_condition_test_state();
        state.water.ammonia_total_mg_n_total = 0.0;
        state.shrimp_params.base_clutch_size = 5;
        // Full grown.
        state.shrimp_params.mature_mass_g = state.shrimp_params.adult_mass_g;
        state.shrimp_params.hatch_success_base = 1.0;
        let smallest = f64::from_bits(1);
        state.shrimp_params.body_nitrogen_mg_per_g_wet_mass = 250.0 * smallest;
        state.shrimp_params.body_carbon_mg_per_g_wet_mass = 250.0 * smallest;
        state.animal.adult.reserve = crate::OrganicMass {
            n_mg: smallest,
            c_mg: smallest,
            p_mg: 1.0,
        };
        state.animal.berried_females_count = 5;
        state.animal.egg_cohorts = [1, 4]
            .map(|count| crate::EggCohort {
                count,
                progress_days: f64::from(state.shrimp_params.egg_duration_days) - 1.0,
                eggs: 5,
                ripened_c: None,
            })
            .into();

        let hatch = super::egg_development(&mut state).unwrap();
        assert_eq!(hatch.probability, 1.0);
        assert_eq!(state.animal.juvenile.count, 20);
        assert_eq!(state.animal.adult.reserve.n_mg, 0.0);
        assert_eq!(state.animal.adult.reserve.c_mg, 0.0);
    }

    #[test]
    fn reproduction_plausible_under_optimal_and_limiting_inputs() {
        use super::{combine_stressors, hatch_success, HatchOutcomeFactors};
        let params = crate::ShrimpRuntimeParams::default();
        for (inputs, minimum) in [([1.0; 3], 1.0), ([0.8; 3], 0.8), ([0.05, 1.0, 1.0], 0.05)] {
            let [temperature, tan, nitrite] = inputs;
            assert_close(
                combine_stressors(&[temperature, tan, nitrite, 1.0, 1.0, 1.0, 1.0, 1.0]),
                minimum,
                1e-12,
            );
            let factors = HatchOutcomeFactors {
                oxygen: 1.0,
                temperature,
                stability: 1.0,
                minerals: 1.0,
                tan,
                nitrite,
                water_chemistry: 1.0,
            };
            assert_close(hatch_success(&params, factors), 0.7 * minimum, 1e-12);
        }
    }

    fn carbonate_condition_test_state() -> TankState {
        let mut state = TankState::new(SimSeed(10_001));
        state.geometry.length_cm = 40.0;
        state.geometry.width_cm = 30.0;
        state.geometry.height_cm = 35.0;
        state.geometry.fill_height_cm = 30.0;
        state.water = WaterState::default_for_volume_l(state.water_volume_l());
        state.water.temperature_c = 24.0;
        state.environment.ambient_temp_c = 24.0;

        let volume_l = state.water_volume_l();
        state.water.dissolved_oxygen_mg_total = 8.0 * volume_l;
        state.water.ammonia_total_mg_n_total = 2.0 * volume_l;
        state.water.dissolved_inorganic_carbon_mg_c_total = 5.0 * volume_l;
        state.water.alkalinity_meq_total = 0.3 * volume_l;
        state.water.calcium_mg_total = 40.0 * volume_l;
        state.water.magnesium_mg_total = 10.0 * volume_l;
        state.algae.set_periphyton_total(5.0);

        state.animal.adult.count = 10;
        state.animal.adult.condition_index = 0.0;
        state.animal.sub_adult.condition_index = 0.0;
        state.animal.juvenile.condition_index = 0.0;
        state.animal.molt_stress_index = 0.0;
        state.animal.reproductive_readiness_index = 0.0;

        state.process_params.shrimp_condition_smoothing = 1.0;
        state.process_params.shrimp_base_mortality_per_day = 0.0;
        state.process_params.shrimp_stress_mortality_scale = 0.0;
        state.shrimp_params.base_spawn_rate = 0.0;

        refresh_carbonate_state(&mut state);
        state.reseed_stability_tracker();
        state.water.ph = 8.5;
        state
    }

    #[test]
    fn shrimp_feeding_tracks_daily_food_on_routing_mass_basis() {
        let mut state = TankState::new(SimSeed(9999));
        state.algae.set_periphyton_total(5.0);
        state.detritus.fine_detritus = Default::default();
        state.animal.adult.count = 10;

        plan_diet(&mut state);
        let eaten_g = shrimp_feeding(&mut state);

        let grazed_g = 5.0 - state.algae.periphyton_biomass_g;
        assert!(grazed_g > 0.0);
        assert_close(eaten_g, algae_detrital_mass_g(grazed_g), 1e-12);
    }

    #[test]
    fn each_surface_feeds_by_how_thick_it_is_and_keeps_what_lies_close_to_it() {
        let mut state = TankState::new(SimSeed(10_004));
        state.geometry.hardscape_area_cm2 = 500.0;
        state.refresh_habitat_registry();
        let panes = HabitatKind::HARD.map(|kind| {
            let habitat = find_habitat(&state.habitat_registry, kind).unwrap();
            (kind, habitat.colonizable_area_cm2 / 10_000.0)
        });
        // Bare, thinner than what can be scraped off, just above it, at half the gain, overgrown.
        let (residue, half) = (GRAZING_RESIDUE_G_PER_M2, GRAZING_HALF_SATURATION_G_PER_M2);
        let reach = [-residue, -residue / 2.0, half / 20.0, half, 9.0 * half];
        let grazed = |demand_g: f64| {
            let mut state = state.clone();
            let grown = panes.iter().zip(reach);
            state.algae.periphyton_by_habitat = grown
                .map(|(&(kind, area), g)| (kind, (residue + g) * area))
                .collect();
            graze_surfaces(&mut state, demand_g, 1.0);
            let left = panes.map(|(kind, area)| state.algae.periphyton_by_habitat[&kind] / area);
            [0, 1, 2, 3, 4].map(|pane| residue + reach[pane] - left[pane])
        };
        // A little appetite goes where the food is, and finds it by how thick it lies.
        let taken = grazed(1e-6);
        assert_eq!(taken[..2], [0.0, 0.0]);
        // Per area: nine times the food at 0.9 of the full rate instead of half of it.
        assert_close(taken[4] / taken[3], 9.0 * 0.9 / 0.5, 1e-6);
        // Endless appetite takes half of what is in reach.
        for (reach, taken) in reach.iter().zip(grazed(1e6)) {
            assert_close(taken, reach.max(0.0) / 2.0, 1e-9);
        }
    }

    /// The small hang more easily, so of one appetite they find more of the film. They spare the glass for it.
    #[test]
    fn small_shrimp_take_more_of_the_film_than_grown_ones() {
        let taken = |stage: usize| {
            let mut state = TankState::new(SimSeed(1));
            state.animal = crate::AnimalState::default();
            state.animal.stages_mut()[stage].count = 20;
            state.microbe.surface_film_biomass_g = 0.1;
            state.algae.set_periphyton_total(3.0);
            plan_diet(&mut state);
            let algae_g = state.algae.periphyton_biomass_g;
            let eaten = graze_surfaces(&mut state, 0.01, 1.0);
            let film_g = 0.1 - state.microbe.surface_film_biomass_g;
            let expected = crate::OrganicMass::microbe(film_g)
                + crate::OrganicMass::algae(algae_g - state.algae.periphyton_biomass_g);
            assert_close(eaten.c_mg, expected.c_mg, 1e-9);
            assert_close(eaten.p_mg, expected.p_mg, 1e-9);
            film_g
        };
        let [grown, half_grown, young] = [0, 1, 2].map(taken);
        assert!(grown > 0.0 && half_grown > 1.1 * grown && young > 1.5 * half_grown);
    }

    #[test]
    fn shrimp_feeding_caps_total_intake_on_routing_mass_basis() {
        let mut state = TankState::new(SimSeed(10_003));
        let grown_g = 0.4;
        state.algae.set_periphyton_total(grown_g);
        state.detritus.fine_detritus = crate::OrganicMass::from_grams(5.0, 0.16);
        state.animal.adult.count = 10;
        state.animal.juvenile.count = 0;
        state
            .process_params
            .shrimp_periphyton_grazing_g_per_shrimp_per_day = 0.01;
        state.process_params.shrimp_assimilation_efficiency = 1.0 - 1e-12;
        state.process_params.litter_worth = 1.0;
        for layer in &mut state.substrate_layers {
            layer.grazing_surface_index = 1.0;
        }

        let max_daily_intake_route_g =
            food_route_g(&state, state.animal.feeding_units(&state.shrimp_params));

        plan_diet(&mut state);
        let eaten_g = shrimp_feeding(&mut state);

        let periphyton_consumed_biomass_g = grown_g - state.algae.periphyton_biomass_g;
        let periphyton_consumed_route_g = algae_detrital_mass_g(periphyton_consumed_biomass_g);
        let detritus_consumed_route_g = 5.0 - state.detritus.fine_detritus_g_total();

        assert!(periphyton_consumed_biomass_g > 0.0 && detritus_consumed_route_g > 0.0);
        assert_close(
            periphyton_consumed_route_g + detritus_consumed_route_g,
            max_daily_intake_route_g,
            1e-9,
        );
        assert_close(
            eaten_g,
            periphyton_consumed_route_g + detritus_consumed_route_g,
            1e-9,
        );
    }

    #[test]
    fn update_condition_treats_full_accessible_ration_as_satiated() {
        let mut low_access = TankState::new(SimSeed(10_004));
        low_access.geometry.length_cm = 40.0;
        low_access.geometry.width_cm = 30.0;
        low_access.geometry.height_cm = 35.0;
        low_access.geometry.fill_height_cm = 30.0;
        low_access.water = WaterState::default_for_volume_l(low_access.water_volume_l());
        low_access.water.temperature_c = 24.0;
        low_access.environment.ambient_temp_c = 24.0;
        low_access.algae.set_periphyton_total(10.0);
        low_access.animal.adult.count = 10;
        low_access.animal.adult.condition_index = 0.0;
        low_access.process_params.shrimp_condition_smoothing = 1.0;

        let volume_l = low_access.water_volume_l();
        low_access.water.dissolved_oxygen_mg_total = 8.0 * volume_l;
        low_access.water.calcium_mg_total = 40.0 * volume_l;
        low_access.water.magnesium_mg_total = 10.0 * volume_l;

        let mut full_access = low_access.clone();
        for layer in &mut low_access.substrate_layers {
            layer.grazing_surface_index = 0.0;
        }
        for layer in &mut full_access.substrate_layers {
            layer.grazing_surface_index = 1.0;
        }

        refresh_carbonate_state(&mut low_access);
        low_access.reseed_stability_tracker();
        refresh_carbonate_state(&mut full_access);
        full_access.reseed_stability_tracker();

        low_access.animal.fed.found = shrimp_grazing_access_factor(&low_access);
        full_access.animal.fed.found = shrimp_grazing_access_factor(&full_access);
        assert!(full_access.animal.fed.found > low_access.animal.fed.found);

        update_condition(&mut low_access);
        update_condition(&mut full_access);

        assert_close(
            low_access.animal.adult.condition_index,
            full_access.animal.adult.condition_index,
            1e-3,
        );
    }

    #[test]
    fn each_stage_is_in_the_condition_of_its_own_food_and_hunger_is_counted_once() {
        let mut state = TankState::new(SimSeed(10_005));
        state.animal = crate::AnimalState::with_adults(5, &state.shrimp_params);
        state.animal.juvenile.count = 200;
        state.process_params.shrimp_condition_smoothing = 1.0;
        let mut fed = state.clone();
        update_condition(&mut fed);
        // Enough for the adults and not a crumb for the young.
        state.animal.fed.given = 5.0 / state.animal.feeding_units(&state.shrimp_params);
        state.animal.fed.found = 0.0;
        update_condition(&mut state);
        let [hungry, fed] = [state, fed].map(|state| {
            let deaths = compute_mortality_probabilities(&state);
            let of = |stage: &crate::StageCohort| stage.condition_index;
            (
                of(&state.animal.adult),
                of(&state.animal.juvenile),
                deaths.juvenile,
            )
        });
        assert_eq!(hungry.0, fed.0);
        assert!(
            hungry.1 == DEADLY_CONDITION && fed.1 > hungry.1,
            "{hungry:?} {fed:?}"
        );
        assert_eq!(hungry.2, fed.2);
    }

    #[test]
    fn test_condition_environment_reference_and_sensitivities_are_named_parameters() {
        let mut do_strict = carbonate_condition_test_state();
        do_strict.animal.sub_adult.count = 0;
        do_strict.animal.juvenile.count = 0;
        do_strict.animal.adult.condition_index = 1.0;
        do_strict.process_params.shrimp_condition_smoothing = 1.0;
        do_strict.water.dissolved_oxygen_mg_total = 4.0 * do_strict.water_volume_l();
        do_strict.water.ammonia_total_mg_n_total = 0.0;
        do_strict.water.nitrite_mg_n_total = 0.0;
        do_strict.shrimp_params.condition_do_reference_mg_l = 8.0;

        let mut do_relaxed = do_strict.clone();
        do_relaxed.shrimp_params.condition_do_reference_mg_l = 4.0;

        update_condition(&mut do_strict);
        update_condition(&mut do_relaxed);

        assert!(
            do_relaxed.animal.adult.condition_index > do_strict.animal.adult.condition_index,
            "lowering the named DO reference should preserve more condition at the same low oxygen"
        );

        let mut nh3_strict = carbonate_condition_test_state();
        nh3_strict.animal.sub_adult.count = 0;
        nh3_strict.animal.juvenile.count = 0;
        nh3_strict.animal.adult.condition_index = 1.0;
        nh3_strict.process_params.shrimp_condition_smoothing = 1.0;
        nh3_strict.water.dissolved_oxygen_mg_total = 8.0 * nh3_strict.water_volume_l();
        nh3_strict.water.ammonia_total_mg_n_total = 2.0 * nh3_strict.water_volume_l();
        nh3_strict.water.nitrite_mg_n_total = 0.0;
        nh3_strict.shrimp_params.condition_nh3_sensitivity = 6.0;

        let mut nh3_relaxed = nh3_strict.clone();
        nh3_relaxed.shrimp_params.condition_nh3_sensitivity = 1.0;

        update_condition(&mut nh3_strict);
        update_condition(&mut nh3_relaxed);

        assert!(
            nh3_relaxed.animal.adult.condition_index > nh3_strict.animal.adult.condition_index,
            "lowering the named NH3 sensitivity should soften condition loss at the same ammonia load"
        );

        let mut nitrite_strict = carbonate_condition_test_state();
        nitrite_strict.animal.sub_adult.count = 0;
        nitrite_strict.animal.juvenile.count = 0;
        nitrite_strict.animal.adult.condition_index = 1.0;
        nitrite_strict.process_params.shrimp_condition_smoothing = 1.0;
        nitrite_strict.water.dissolved_oxygen_mg_total = 8.0 * nitrite_strict.water_volume_l();
        nitrite_strict.water.ammonia_total_mg_n_total = 0.0;
        nitrite_strict.water.nitrite_mg_n_total = 1.0 * nitrite_strict.water_volume_l();
        nitrite_strict.water.chloride_mg_total = 0.0;
        nitrite_strict.shrimp_params.condition_nitrite_sensitivity = 1.0;

        let mut nitrite_relaxed = nitrite_strict.clone();
        nitrite_relaxed.shrimp_params.condition_nitrite_sensitivity = 0.2;

        update_condition(&mut nitrite_strict);
        update_condition(&mut nitrite_relaxed);

        assert!(
            nitrite_relaxed.animal.adult.condition_index
                > nitrite_strict.animal.adult.condition_index,
            "lowering the named nitrite sensitivity should soften condition loss at the same nitrite hazard"
        );
    }

    #[test]
    fn test_condition_hourly_stress_penalty_weight_is_named_parameter() {
        let mut low_weight = carbonate_condition_test_state();
        low_weight.animal.sub_adult.count = 0;
        low_weight.animal.juvenile.count = 0;
        low_weight.animal.adult.condition_index = 1.0;
        low_weight.process_params.shrimp_condition_smoothing = 1.0;
        low_weight.water.dissolved_oxygen_mg_total = 8.0 * low_weight.water_volume_l();
        low_weight.water.ammonia_total_mg_n_total = 0.0;
        low_weight.water.nitrite_mg_n_total = 0.0;
        low_weight.animal.hourly_nh3_stress_accum = 0.2;
        low_weight.animal.hourly_nitrite_stress_accum = 0.1;
        low_weight.animal.hourly_low_do_stress_accum = 0.15;
        low_weight.animal.hourly_heat_stress_accum = 0.1;
        low_weight.animal.hourly_instability_stress_accum = 0.1;
        low_weight
            .shrimp_params
            .condition_hourly_stress_penalty_weight = 0.1;

        let mut high_weight = low_weight.clone();
        high_weight
            .shrimp_params
            .condition_hourly_stress_penalty_weight = 0.9;

        update_condition(&mut low_weight);
        update_condition(&mut high_weight);

        assert!(
            low_weight.animal.adult.condition_index > high_weight.animal.adult.condition_index,
            "raising the named hourly stress penalty weight should lower condition under the same accumulated stress"
        );
    }

    #[test]
    fn step_daily_shrimp_refreshes_carbonate_before_condition() {
        let mut expected = carbonate_condition_test_state();
        plan_diet(&mut expected);
        shrimp_feeding(&mut expected);
        digest_shrimp(&mut expected, [1.0; 2]);
        refresh_carbonate_state(&mut expected);
        update_condition(&mut expected);

        let mut actual = carbonate_condition_test_state();
        let stale_ph = actual.water.ph;
        step_daily_shrimp(&mut actual);

        assert!(
            (actual.water.ph - stale_ph).abs() > 1e-6,
            "test setup must start from a stale carbonate cache"
        );
        assert_close(actual.water.ph, expected.water.ph, 1e-9);
        assert_close(
            actual.animal.adult.condition_index,
            expected.animal.adult.condition_index,
            1e-9,
        );
    }

    // ── Chloride protection tests ──────────────────────────────────────────

    #[test]
    fn test_chloride_reduces_nitrite_hazard() {
        let cpf = 0.5;
        let no2 = 1.0;

        let hazard_no_cl = compute_effective_nitrite_hazard(no2, 0.0, cpf);
        assert_close(hazard_no_cl, 1.0, 1e-12);

        let hazard_30_cl = compute_effective_nitrite_hazard(no2, 30.0, cpf);
        assert!(
            hazard_30_cl < hazard_no_cl,
            "30 mg/L Cl should reduce hazard: {hazard_30_cl} >= {hazard_no_cl}"
        );

        // Verify monotonic decrease with increasing chloride
        let mut prev_hazard = hazard_no_cl;
        for cl in [5.0, 10.0, 20.0, 30.0, 50.0, 100.0] {
            let h = compute_effective_nitrite_hazard(no2, cl, cpf);
            assert!(
                h < prev_hazard,
                "hazard should decrease monotonically: Cl={cl}, h={h} >= prev={prev_hazard}"
            );
            prev_hazard = h;
        }
    }

    #[test]
    fn test_chloride_protection_ratio() {
        let cpf = 0.5;
        let no2 = 1.0;
        let unprotected = compute_effective_nitrite_hazard(no2, 0.0, cpf);

        // At Cl:NO2 > 10:1, effective hazard < 20% of unprotected
        let cl_10_ratio = compute_effective_nitrite_hazard(no2, 10.0 * no2, cpf);
        assert!(
            cl_10_ratio < 0.20 * unprotected,
            "Cl:NO2=10:1 should give <20% hazard: {cl_10_ratio} vs 20% of {unprotected}"
        );

        // Also check at higher ratios
        let cl_20_ratio = compute_effective_nitrite_hazard(no2, 20.0 * no2, cpf);
        assert!(
            cl_20_ratio < cl_10_ratio,
            "higher ratio should give less hazard"
        );
    }

    #[test]
    fn test_zero_nitrite_zero_hazard() {
        let cpf = 0.5;
        // Zero nitrite regardless of chloride level
        assert_close(compute_effective_nitrite_hazard(0.0, 0.0, cpf), 0.0, 1e-15);
        assert_close(compute_effective_nitrite_hazard(0.0, 50.0, cpf), 0.0, 1e-15);
        assert_close(
            compute_effective_nitrite_hazard(0.0, 200.0, cpf),
            0.0,
            1e-15,
        );
    }

    #[test]
    fn test_protection_factor_is_species_parameter() {
        // Verify that different chloride_protection_factor values produce
        // different effective hazards, proving it's a configurable parameter.
        let no2 = 2.0;
        let cl = 20.0;
        let h_low_cpf = compute_effective_nitrite_hazard(no2, cl, 0.2);
        let h_high_cpf = compute_effective_nitrite_hazard(no2, cl, 0.8);
        assert!(
            h_high_cpf < h_low_cpf,
            "higher cpf should give more protection: cpf=0.8 -> {h_high_cpf}, cpf=0.2 -> {h_low_cpf}"
        );

        // Also verify the parameter is a named field in ShrimpRuntimeParams
        let params = crate::types::ShrimpRuntimeParams::default();
        assert!(
            params.chloride_protection_factor > 0.0,
            "chloride_protection_factor should be a positive species parameter"
        );
    }

    #[test]
    fn test_stress_accounting_integrates_with_existing() {
        // Chloride-modified nitrite stress feeds into hourly_nitrite_stress_accum,
        // not a parallel stress system.
        let mut state = TankState::new(SimSeed(20_001));
        state.geometry.length_cm = 40.0;
        state.geometry.width_cm = 30.0;
        state.geometry.height_cm = 35.0;
        state.geometry.fill_height_cm = 30.0;
        state.water = WaterState::default_for_volume_l(state.water_volume_l());
        state.water.temperature_c = 24.0;
        state.environment.ambient_temp_c = 24.0;
        state.animal.adult.count = 10;

        let volume_l = state.water_volume_l();
        state.water.dissolved_oxygen_mg_total = 8.0 * volume_l;

        // High nitrite, zero chloride — should accumulate stress
        state.water.nitrite_mg_n_total = 3.0 * volume_l;
        state.water.chloride_mg_total = 0.0;

        state.reseed_stability_tracker();
        step_hourly_shrimp_stress(&mut state);

        let stress_no_cl = state.animal.hourly_nitrite_stress_accum;
        assert!(
            stress_no_cl > 0.0,
            "3 mg/L nitrite with no chloride should accumulate stress"
        );

        // Same nitrite, high chloride — should accumulate less stress
        let mut state_cl = state.clone();
        state_cl.animal.hourly_nitrite_stress_accum = 0.0;
        state_cl.water.chloride_mg_total = 100.0 * volume_l;

        step_hourly_shrimp_stress(&mut state_cl);

        let stress_with_cl = state_cl.animal.hourly_nitrite_stress_accum;
        assert!(
            stress_with_cl < stress_no_cl,
            "chloride should reduce nitrite stress: with_cl={stress_with_cl}, no_cl={stress_no_cl}"
        );

        // Stress goes through the same hourly_nitrite_stress_accum field
        // (not a separate accumulator), confirming integration with existing path.
    }

    #[test]
    fn test_high_nitrite_low_chloride_vs_high_chloride() {
        // High nitrite + low chloride → more nitrite stress than high nitrite + high chloride
        let mut low_cl = TankState::new(SimSeed(20_002));
        low_cl.geometry.length_cm = 40.0;
        low_cl.geometry.width_cm = 30.0;
        low_cl.geometry.height_cm = 35.0;
        low_cl.geometry.fill_height_cm = 30.0;
        low_cl.water = WaterState::default_for_volume_l(low_cl.water_volume_l());
        low_cl.water.temperature_c = 24.0;
        low_cl.environment.ambient_temp_c = 24.0;
        low_cl.animal.adult.count = 10;

        let volume_l = low_cl.water_volume_l();
        low_cl.water.dissolved_oxygen_mg_total = 8.0 * volume_l;
        low_cl.water.nitrite_mg_n_total = 5.0 * volume_l; // 5 mg/L — severe
        low_cl.water.chloride_mg_total = 0.0; // no protection

        let mut high_cl = low_cl.clone();
        high_cl.water.chloride_mg_total = 100.0 * volume_l; // 100 mg/L Cl

        low_cl.reseed_stability_tracker();
        high_cl.reseed_stability_tracker();

        // Accumulate stress over 24 hours
        for _ in 0..24 {
            step_hourly_shrimp_stress(&mut low_cl);
            step_hourly_shrimp_stress(&mut high_cl);
        }

        assert!(
            low_cl.animal.hourly_nitrite_stress_accum > high_cl.animal.hourly_nitrite_stress_accum,
            "low chloride should produce more nitrite stress: low_cl={}, high_cl={}",
            low_cl.animal.hourly_nitrite_stress_accum,
            high_cl.animal.hourly_nitrite_stress_accum
        );

        // The low-chloride scenario should produce substantially more stress
        assert!(
            low_cl.animal.hourly_nitrite_stress_accum
                > 3.0 * high_cl.animal.hourly_nitrite_stress_accum,
            "at 100 mg/L Cl and cpf=0.5, protection should be substantial"
        );

        let low_cl_mortality = compute_mortality_probabilities(&low_cl).adult;
        let high_cl_mortality = compute_mortality_probabilities(&high_cl).adult;
        assert!(
            low_cl_mortality > high_cl_mortality,
            "low chloride should produce higher adult mortality probability: \
             low_cl={low_cl_mortality}, high_cl={high_cl_mortality}"
        );
    }

    #[test]
    fn test_temp_condition_parameters_are_named_parameters() {
        let params = crate::types::ShrimpRuntimeParams::default();
        let cold_temp = params.optimal_temp_min_c - 2.0;
        let hot_temp = params.optimal_temp_max_c + 2.0;

        let baseline_cold = temp_condition_factor(cold_temp, &params);
        let baseline_hot = temp_condition_factor(hot_temp, &params);

        let mut relaxed = params.clone();
        relaxed.temp_condition_low_divisor_c = 20.0;
        relaxed.temp_condition_high_divisor_c = 32.0;

        assert!(
            temp_condition_factor(cold_temp, &relaxed) > baseline_cold,
            "widening the named cold divisor should soften low-temperature penalties"
        );
        assert!(
            temp_condition_factor(hot_temp, &relaxed) > baseline_hot,
            "widening the named hot divisor should soften high-temperature penalties"
        );

        let severe_cold = params.optimal_temp_min_c - params.temp_condition_low_divisor_c * 3.0;
        let floor_baseline = temp_condition_factor(severe_cold, &params);

        let mut lowered_floor = params;
        lowered_floor.temp_condition_min_factor = 0.05;

        assert!(
            (floor_baseline - 0.2).abs() < 1e-9,
            "default temperature condition floor should remain at the species-backed value"
        );
        assert!(
            (temp_condition_factor(severe_cold, &lowered_floor) - 0.05).abs() < 1e-9,
            "lowering the named temperature-condition floor should allow deeper thermal suppression"
        );
    }

    #[test]
    fn warm_water_holds_no_molt_back_where_the_species_lives() {
        let params = crate::types::ShrimpRuntimeParams::default();
        let [best, last] = [
            params.optimal_temp_max_c,
            params.high_temp_repro_penalty_full_c,
        ];
        for temp in [best, 0.5 * (best + last), last] {
            assert_eq!(super::growth_pace(temp, &params), 1.0, "{temp} °C");
        }
        for temp in [params.optimal_temp_min_c - 2.0, last + 0.1] {
            let factor = temp_condition_factor(temp, &params);
            assert!(factor < 1.0);
            assert_eq!(super::growth_pace(temp, &params), factor, "{temp} °C");
        }
    }

    #[test]
    fn test_molt_stress_midpoint_and_thermal_cap_are_named_parameters() {
        let mut condition_baseline = carbonate_condition_test_state();
        condition_baseline.animal.adult.condition_index = 0.45;
        condition_baseline.animal.sub_adult.count = 0;
        condition_baseline.animal.juvenile.count = 0;
        condition_baseline.animal.molt_stress_index = 0.0;
        condition_baseline
            .shrimp_params
            .molt_stress_pressure_mineral_weight = 0.0;
        condition_baseline
            .shrimp_params
            .molt_stress_pressure_instability_weight = 0.0;
        condition_baseline
            .shrimp_params
            .molt_stress_pressure_condition_weight = 1.0;
        condition_baseline
            .shrimp_params
            .molt_stress_pressure_thermal_weight = 0.0;
        condition_baseline
            .shrimp_params
            .molt_stress_pressure_hourly_weight = 0.0;
        condition_baseline.shrimp_params.molt_stress_rise_smoothing = 1.0;

        let mut condition_relaxed = condition_baseline.clone();
        condition_relaxed
            .shrimp_params
            .molt_stress_condition_midpoint = 0.4;

        update_molt_stress(&mut condition_baseline);
        update_molt_stress(&mut condition_relaxed);

        assert!(
            condition_baseline.animal.molt_stress_index
                > condition_relaxed.animal.molt_stress_index,
            "lowering the named condition midpoint should reduce condition-driven molt stress"
        );

        let mut thermal_baseline = carbonate_condition_test_state();
        thermal_baseline.animal.adult.condition_index = 1.0;
        thermal_baseline.animal.sub_adult.count = 0;
        thermal_baseline.animal.juvenile.count = 0;
        thermal_baseline.animal.molt_stress_index = 0.0;
        thermal_baseline.water.temperature_c =
            thermal_baseline.shrimp_params.optimal_temp_max_c + 4.0;
        thermal_baseline.environment.ambient_temp_c = thermal_baseline.water.temperature_c;
        thermal_baseline
            .shrimp_params
            .molt_stress_pressure_mineral_weight = 0.0;
        thermal_baseline
            .shrimp_params
            .molt_stress_pressure_instability_weight = 0.0;
        thermal_baseline
            .shrimp_params
            .molt_stress_pressure_condition_weight = 0.0;
        thermal_baseline
            .shrimp_params
            .molt_stress_pressure_thermal_weight = 1.0;
        thermal_baseline
            .shrimp_params
            .molt_stress_pressure_hourly_weight = 0.0;
        thermal_baseline.shrimp_params.molt_stress_rise_smoothing = 1.0;

        let mut thermal_relaxed = thermal_baseline.clone();
        thermal_relaxed.shrimp_params.temp_condition_high_divisor_c = 32.0;
        thermal_relaxed.shrimp_params.molt_stress_thermal_cap = 0.25;

        update_molt_stress(&mut thermal_baseline);
        update_molt_stress(&mut thermal_relaxed);

        assert!(
            thermal_baseline.animal.molt_stress_index > thermal_relaxed.animal.molt_stress_index,
            "relaxing the named thermal divisor/cap should reduce heat-driven molt stress"
        );
    }

    #[test]
    fn test_nh3_stress_threshold_and_scale_are_named_parameters() {
        let mut baseline = carbonate_condition_test_state();
        baseline.animal.hourly_nh3_stress_accum = 0.0;
        let nh3_mg_n_per_l = compute_nh3_mg_n_per_l(
            baseline.concentrations().tan_mg_n_per_l(),
            baseline.water.ph,
            baseline.water.temperature_c,
        );
        assert!(
            nh3_mg_n_per_l > baseline.shrimp_params.nh3_stress_threshold_mg_n_per_l,
            "test setup must exceed the default NH3 stress threshold"
        );

        let mut higher_threshold = baseline.clone();
        higher_threshold
            .shrimp_params
            .nh3_stress_threshold_mg_n_per_l = nh3_mg_n_per_l + 0.01;

        let mut higher_scale = baseline.clone();
        higher_scale.shrimp_params.nh3_stress_response_scale = 4.0;

        step_hourly_shrimp_stress(&mut baseline);
        step_hourly_shrimp_stress(&mut higher_threshold);
        step_hourly_shrimp_stress(&mut higher_scale);

        assert!(
            baseline.animal.hourly_nh3_stress_accum
                > higher_threshold.animal.hourly_nh3_stress_accum,
            "raising the named NH3 threshold should suppress hourly NH3 stress"
        );
        assert!(
            higher_scale.animal.hourly_nh3_stress_accum > baseline.animal.hourly_nh3_stress_accum,
            "raising the named NH3 response scale should increase hourly NH3 stress"
        );
    }

    #[test]
    fn test_molt_stress_mortality_threshold_is_named_parameter() {
        let mut baseline = TankState::new(SimSeed(20_003));
        baseline.animal.adult.count = 10;
        baseline.animal.adult.condition_index = 1.0;
        baseline.animal.molt_stress_index = 0.55;
        baseline.process_params.shrimp_base_mortality_per_day = 0.0;
        baseline.process_params.shrimp_stress_mortality_scale = 1.0;

        let mut lower_threshold = baseline.clone();
        lower_threshold
            .shrimp_params
            .molt_stress_mortality_threshold = 0.3;

        let mut higher_threshold = baseline.clone();
        higher_threshold
            .shrimp_params
            .molt_stress_mortality_threshold = 0.7;

        let baseline_mortality = compute_mortality_probabilities(&baseline).adult;
        let lower_threshold_mortality = compute_mortality_probabilities(&lower_threshold).adult;
        let higher_threshold_mortality = compute_mortality_probabilities(&higher_threshold).adult;

        assert!(
            lower_threshold_mortality > baseline_mortality,
            "lowering the named molt-stress mortality threshold should increase mortality ({lower_threshold_mortality} > {baseline_mortality})"
        );
        assert!(
            baseline_mortality > higher_threshold_mortality,
            "raising the named molt-stress mortality threshold should reduce mortality ({baseline_mortality} > {higher_threshold_mortality})"
        );
    }
}
