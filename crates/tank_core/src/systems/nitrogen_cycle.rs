use crate::types::biology::decomposer_habitat_affinity;
use crate::types::glass::{scale_to_mean, Layer};
use crate::types::habitat::{hard_areas_cm2, HabitatMap};
use crate::types::{
    concentration_from_total, find_habitat, live_biomass_carbon_mg, live_biomass_nitrogen_mg,
    HabitatKind, ProcessParams, TankState, DENITRIFICATION_ALK_MEQ_PER_MG_N,
    MICROBE_P_MG_PER_G_BIOMASS,
};

const SMALL_NEGATIVE_ROUNDING_TOLERANCE_MG: f64 = 1e-9;
const SMALL_NEGATIVE_ROUNDING_TOLERANCE_MEQ: f64 = 1e-9;

/// Stoichiometric DOC consumed per mg N denitrified.
///
/// From simplified denitrification: 5 CH₂O + 4 NO₃⁻ → 2 N₂ + 5 CO₂ + 7 H₂O
/// Carbon consumed = 5 mol C / 4 mol N × (12 g/mol C) / (14.007 g/mol N)
/// ≈ 1.0714 mg C per mg N.
const DENITRIFICATION_DOC_MG_C_PER_MG_N: f64 = 5.0 / 4.0 * 12.0 / 14.007;

/// Result of one hourly nitrogen cycle step, carrying coupling values
/// that downstream systems (DO, chemistry) need.
#[derive(Debug, Clone, Copy, Default)]
pub struct NitrogenCycleOutput {
    /// Combined AOB, comammox and NOB debit against dissolved oxygen.
    pub oxygen_consumed_mg: f64,
    /// Signed negative remainder discarded by the nitrification DO floors.
    pub do_floor_debt_mg: f64,
    /// Total mg N that reached nitrate this tick (NOB + comammox pathway).
    ///
    /// This excludes AOB TAN -> NO₂ oxidation that remains buffered in the
    /// nitrite pool at tick end. Use `tan_oxidized_mg` for the nitrogen basis
    /// that drives alkalinity consumption.
    pub nitrate_produced_mg_n: f64,
    /// Total mg N oxidized from TAN this tick (AOB + comammox pathway).
    ///
    /// This is the stoichiometric nitrogen basis for nitrification alkalinity
    /// depletion and stays correct even when nitrite accumulates transiently.
    pub tan_oxidized_mg: f64,
    /// Total alkalinity consumed by TAN oxidation and assimilation this tick (meq).
    ///
    /// Only AOB and comammox consume alkalinity (TAN oxidation step).
    /// NOB (NO₂⁻ → NO₃⁻) does not consume additional alkalinity.
    pub alkalinity_consumed_meq: f64,
    /// Total alkalinity produced by ammonification, nitrite assimilation and denitrification (meq).
    pub alkalinity_produced_meq: f64,
    /// mg N removed by denitrification as N₂ gas (permanent export).
    pub denitrification_n2_export_mg_n: f64,
    /// mg C (DOC) consumed by denitrification this tick.
    pub denitrification_doc_consumed_mg_c: f64,
    /// mg N oxidized by AOB (TAN → NO₂⁻) this tick.
    pub aob_n_oxidized_mg: f64,
    /// mg N oxidized by NOB (NO₂⁻ → NO₃⁻) this tick.
    pub nob_n_oxidized_mg: f64,
    /// mg N oxidized by comammox (TAN → NO₃⁻) this tick.
    pub comammox_n_oxidized_mg: f64,
}

impl NitrogenCycleOutput {
    /// Net alkalinity change applied to the water pool this tick.
    pub fn net_alkalinity_delta_meq(&self) -> f64 {
        self.alkalinity_produced_meq - self.alkalinity_consumed_meq
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct NitrifierStepResult {
    oxidized_n_mg: f64,
    growth_g: f64,
}

/// Monod-style environmental factors shared across guilds.
struct EnvFactors {
    f_temp: f64,
    f_ph: f64,
    /// Dirty-filter penalty: 1.0 = clean, lower = clogged/dirty.
    dirty_filter_factor: f64,
    filter_enabled_factor: f64,
    flow_factor: f64,
}

fn safe_rate(v: f64) -> f64 {
    if v.is_finite() {
        v.max(0.0)
    } else {
        0.0
    }
}

fn clamp_post_growth_residual_mg(stock: f64, debit: f64, pool: &'static str) -> f64 {
    let value_mg = stock - debit;
    // Converting the limiting stock to grams and back rounds at each operation.
    let tolerance = SMALL_NEGATIVE_ROUNDING_TOLERANCE_MG.max(8.0 * f64::EPSILON * stock);
    debug_assert!(
        value_mg >= -tolerance,
        "{pool} residual underflowed past floating-point tolerance: {value_mg} mg"
    );
    value_mg.max(0.0)
}

pub(crate) const NITROGEN_SUBSTEPS: usize = 4;

/// Runs the full nitrogen-cycle phase for one hourly tick.
///
/// Order: feed leaching -> detritus breakdown/mineralization -> nitrification + guild growth/decay.
///
/// Returns coupling values for downstream DO and alkalinity systems.
///
/// ## Mass-flow context (see docs/MASS_FLOW.md)
///
/// This function owns the hourly cascade from coarse feed to dissolved
/// inorganic pools:
///
/// 1. Feed leaching: particulate_organics -> fine_detritus
/// 2. Dissolution: fine_detritus -> DOC + DON + P
/// 3. Decomposer mineralization: DOC/DON -> TAN + DIC (with growth)
/// 4. Nitrification: TAN -> NO2 -> NO3 (AOB/NOB/comammox)
///
/// Death/senescence inputs from C7 (shrimp mortality, plant senescence,
/// algae loss) enter fine_detritus_g_total through their respective
/// daily systems.  Once in fine detritus, they follow the same
/// dissolution and mineralization path as feed-derived material, with
/// no separate treatment or double-counting.
///
/// Microbe decay (decomposers + nitrifiers) bypasses fine detritus and
/// routes directly to DOC, DON and phosphate via route_live_biomass_to_dissolved_organics.
pub fn step_nitrogen_cycle(state: &mut TankState) -> NitrogenCycleOutput {
    step_nitrogen_cycle_with_substeps(state, NITROGEN_SUBSTEPS)
}

pub(crate) fn step_nitrogen_cycle_with_substeps(
    state: &mut TankState,
    substeps: usize,
) -> NitrogenCycleOutput {
    let volume_l = state.water_volume_l();
    if volume_l <= f64::EPSILON {
        return NitrogenCycleOutput::default();
    }

    // Subdivide the cascade, keeping temperature, pH and habitat exposure
    // fixed until their next scheduled refresh. Report a single hourly flux.
    let dt_h = 1.0 / substeps as f64;

    let pp = state.process_params.clone();
    // Particle parameters are hourly fractions. Compound the retained
    // fraction after trapping, including the zero and complete transfer limits.
    let fraction = |f: f64| {
        let hourly = safe_rate(f).min(1.0);
        if substeps == 1 {
            hourly
        } else {
            -((-hourly).ln_1p() * dt_h).exp_m1()
        }
    };
    let trapping_factor =
        1.0 - (0.5 * state.avg_substrate_index(|layer| layer.detritus_trapping_index));
    let leach = fraction(pp.feed_leach_rate_per_hour * trapping_factor);
    let dissolve = [
        pp.fine_detritus_dissolution_rate_per_hour,
        pp.body_dissolution_rate_per_hour,
        pp.litter_dissolution_rate_per_hour,
    ]
    .map(fraction);

    let mut output = NitrogenCycleOutput::default();
    for _ in 0..substeps {
        nitrogen_substep(state, &pp, volume_l, dt_h, leach, dissolve, &mut output);
    }
    output
}

fn nitrogen_substep(
    state: &mut TankState,
    pp: &ProcessParams,
    volume_l: f64,
    dt_h: f64,
    leach_rate: f64,
    diss_rates: [f64; 3],
    output: &mut NitrogenCycleOutput,
) {
    let n_to_c = crate::MICROBE_N_TO_C_RATIO;
    let substep_rate = |rate_per_hour| safe_rate(rate_per_hour * dt_h);

    // ---- 1. Feed leaching: particulate -> fine detritus ----
    let leached = state
        .detritus
        .particulate_organics
        .take_fraction(leach_rate);
    state.detritus.add_food(leached);

    // ---- 2. Fine detritus dissolution: fine detritus -> dissolved organic pools ----
    let dissolved = state.detritus.take_crumbs(diss_rates).total();
    let doc_mg = dissolved.c_mg;
    let don_mg = dissolved.n_mg;
    state.water.dissolved_organic_carbon_mg_c_total += doc_mg;
    state.water.dissolved_organic_nitrogen_mg_n_total += don_mg;
    // Organic P mineralizes directly to phosphate when particles dissolve.
    state.water.phosphate_mg_p_total += dissolved.p_mg;
    // Track flow through dissolved_feed_residue (bookkeeping, decremented by mineralization)
    state.detritus.dissolved_feed_residue_g_total += dissolved.dry_mass_g();

    // ---- 3. Decomposer mineralization: DOC/DON -> TAN + DIC ----
    //
    // Habitat-based decomposer activity: each habitat's decomposer biomass
    // contributes to DOC/DON consumption weighted by its local oxygen and
    // flow exposure. Growth and decay are distributed proportionally back
    // to per-habitat pools. The net chemistry effect is identical to the
    // pre-split model when exposure modifiers are uniform.
    //
    // Simplification: decomposer remineralization does not debit dissolved
    // oxygen stoichiometrically.  DO modulates the rate via a Monod factor
    // (f_do_decomp) but is not consumed.  Background BOD in the DO system
    // provides an aggregate respiration demand.  See docs/MASS_FLOW.md §7.
    let decomposer_biomass = state.microbe.decomposer_biomass_g;
    let doc_mg_c_per_l = state.water.doc_mg_c_per_l(volume_l);
    let do_mg_per_l = state.water.do_mg_per_l(volume_l);

    // Shared environmental factors for decomposers.
    let temp = state.water.temperature_c;
    let f_temp_decomp = temperature_factor(temp);
    let decomposer_k_do_mg_per_l = pp.decomposer_k_do_mg_per_l.max(0.01);
    let decomposer_k_doc_mg_c_per_l = pp.decomposer_k_doc_mg_c_per_l.max(0.01);
    let monod_doc = monod_factor(doc_mg_c_per_l, decomposer_k_doc_mg_c_per_l);

    // Microfauna modestly improve mineralization efficiency.
    let microfauna_boost =
        1.0 + pp.microfauna_mineralization_boost * state.microfauna.population_index;
    let decomp_vmax = substep_rate(pp.decomposer_vmax_per_hour) * microfauna_boost;

    // Compute per-habitat effective decomposer activity (biomass × local
    // oxygen modifier). Habitats with higher O2 exposure have more active
    // aerobic decomposers; SubstrateDeep still contributes via its baseline.
    //
    // The habitat weights determine growth/decay distribution only; aggregate
    // DOC consumption uses the bulk-water DO factor to avoid amplifying the
    // total rate when high-O2 habitats (FilterMedia) carry biomass.
    let f_do_decomp = monod_factor(do_mg_per_l, decomposer_k_do_mg_per_l);
    let mut habitat_effective = [0.0; HabitatKind::ALL.len()];
    let mut total_effective_biomass = 0.0_f64;
    for (&kind, &biomass_g) in state.microbe.decomposer_by_habitat.iter() {
        // Per-habitat oxygen modulation: lookup the habitat entry's oxygen
        // exposure and use it to scale the base Monod DO factor.
        let habitat_o2_factor = find_habitat(&state.habitat_registry, kind)
            .map(|h| {
                // Blend bulk-water DO Monod with habitat-specific O2 exposure.
                // Filter media gets near-full DO benefit; SubstrateDeep gets
                // only its (low) oxygen_exposure fraction.
                f_do_decomp * (0.3 + 0.7 * h.oxygen_exposure)
            })
            .unwrap_or(f_do_decomp);

        let effective = biomass_g * habitat_o2_factor;
        total_effective_biomass += effective;
        habitat_effective[kind as usize] = effective;
    }

    // Aggregate DOC consumption uses bulk-water DO factor × total biomass
    // (habitat weights only influence growth/decay distribution below).
    let potential_doc_consumed_mg =
        decomp_vmax * decomposer_biomass * f_do_decomp * 1000.0 * f_temp_decomp * monod_doc;
    let potential_doc_consumed_mg = safe_rate(potential_doc_consumed_mg);

    let growth_yield = if total_effective_biomass > f64::EPSILON {
        pp.decomposer_growth_yield
    } else {
        0.0
    };
    let (decomp_growth, ammonification_alk_meq) =
        take_up_organics(state, potential_doc_consumed_mg, growth_yield);
    let decomp_decay = substep_rate(pp.decomposer_decay_rate_per_hour) * decomposer_biomass;

    // Cells that divide drift with the water and settle on every surface by its area, flow and
    // oxygen, as the first stock of a tank does, so clean glass films over from all the others and
    // not only from what is left on it. Decay is then removed by what each habitat holds, but routed
    // according to the biomass actually removed so low-DO edge cases stay mass-conservative.
    let mut settled = [0.0; HabitatKind::ALL.len()];
    if total_effective_biomass > f64::EPSILON {
        let mut settling = [0.0; HabitatKind::ALL.len()];
        for habitat in &state.habitat_registry {
            if state
                .microbe
                .decomposer_by_habitat
                .contains_key(&habitat.kind)
            {
                settling[habitat.kind as usize] = decomposer_habitat_affinity(habitat).max(0.0);
            }
        }
        let mut total: f64 = settling.iter().sum();
        if total <= f64::EPSILON {
            (settling, total) = (habitat_effective, total_effective_biomass);
        }
        for (&kind, current) in state.microbe.decomposer_by_habitat.iter_mut() {
            settled[kind as usize] = decomp_growth * (settling[kind as usize] / total);
            *current = (*current + settled[kind as usize]).max(0.0);
        }
    }
    // A crowded surface loses more of each gram. On the panes and the hardscape what counts is how
    // thick it lies: each weighs as all of them would, were they as overgrown as this one.
    let areas = hard_areas_cm2(&state.habitat_registry);
    for (kind, area) in HabitatKind::HARD.into_iter().zip(areas) {
        if area > 0.0 {
            habitat_effective[kind as usize] *= areas.iter().sum::<f64>() / area;
        }
    }
    // So does a crowded patch, after the new cells settled on all alike. A pane loses what its
    // patches lose together.
    let mut before = [(0.0, 0.0); HabitatKind::ALL.len()];
    for (&kind, patches) in &mut state.glass_patches {
        let held = state.microbe.decomposer_by_habitat.get(&kind);
        let held = held.copied().unwrap_or(0.0);
        let new = if held > 0.0 {
            settled[kind as usize] / held
        } else {
            0.0
        };
        let mut crowding = 0.0;
        for patch in patches.iter_mut() {
            patch.biofilm = patch.biofilm * (1.0 - new) + new;
            crowding += patch.share() * patch.biofilm * patch.biofilm;
        }
        habitat_effective[kind as usize] *= crowding;
        before[kind as usize] = (held, crowding);
    }
    let actual_decomp_decay = remove_weighted_biomass(
        &mut state.microbe.decomposer_by_habitat,
        decomp_decay,
        &habitat_effective,
    );
    for (&kind, patches) in &mut state.glass_patches {
        let (held, crowding) = before[kind as usize];
        if held > 0.0 && crowding > 0.0 {
            let lost = 1.0 - state.microbe.decomposer_by_habitat[&kind] / held;
            let lost = lost / crowding;
            for patch in patches.iter_mut() {
                patch.biofilm *= (1.0 - lost * patch.biofilm).max(0.0);
            }
            scale_to_mean(patches, Layer::Biofilm);
        }
    }
    route_live_biomass_to_dissolved_organics(state, actual_decomp_decay);
    state.microbe.sync_decomposer_total();

    // ---- 4. Nitrification: TAN -> nitrite -> nitrate (+ comammox TAN -> nitrate) ----
    //
    // Shared DO and alkalinity budgets enforce that combined nitrification
    // can never consume more O2 or alkalinity than available this tick.
    let env = compute_env_factors(state);
    // The maturity index reports occupied capacity. The rate already uses
    // active biomass directly, so a second maturity multiplier would count
    // a small inoculum twice.
    let combined_env = env.dirty_filter_factor * env.filter_enabled_factor;

    let mut do_budget = state.water.dissolved_oxygen_mg_total;
    let mut do_floor_debt_mg = 0.0;
    let mut debit_oxygen = |pool: &mut f64, cost: f64| {
        let remaining = *pool - cost;
        do_floor_debt_mg += remaining.min(0.0);
        *pool = remaining.max(0.0);
    };
    let alk_per_mg_n = safe_rate(pp.alkalinity_meq_per_mg_n_nitrified);
    let mut alk_budget = state.water.alkalinity_meq_total + ammonification_alk_meq;

    // Stoichiometric O2 costs per mg N for each guild step
    let o2_for_aob = 3.43_f64; // TAN -> nitrite
    let o2_for_comammox = pp.o2_per_mg_n_nitrified; // TAN -> nitrate (4.57)
    let o2_for_nob = 1.14_f64; // nitrite -> nitrate
    let aob_k_tan_mg_n_per_l = pp.aob_k_tan_mg_n_per_l.max(0.01);
    let aob_k_do_mg_per_l = pp.aob_k_do_mg_per_l.max(0.01);
    let comammox_k_tan_mg_n_per_l = pp.comammox_k_tan_mg_n_per_l.max(0.01);
    let comammox_k_do_mg_per_l = pp.comammox_k_do_mg_per_l.max(0.01);
    let nob_k_nitrite_mg_n_per_l = pp.nob_k_nitrite_mg_n_per_l.max(0.01);
    let nob_k_do_mg_per_l = pp.nob_k_do_mg_per_l.max(0.01);

    // Shared logistic factor for nitrifier growth bookkeeping.
    // Growth is suppressed as total biomass approaches the habitat-derived
    // carrying capacity (base_density × Σ area × flow × O2 per habitat).
    let capacity_g = compute_biofilter_carrying_capacity(
        &state.habitat_registry,
        pp.nitrifier_base_density_g_per_cm2,
    );
    let total_nitrifier_g = state.microbe.ammonia_oxidizer_biomass_g
        + state.microbe.nitrite_oxidizer_biomass_g
        + state.microbe.comammox_biomass_g;
    let logistic_factor = if capacity_g > f64::EPSILON {
        (1.0 - total_nitrifier_g / capacity_g).clamp(0.0, 1.0)
    } else {
        0.0
    };

    // 4a. AOB: TAN -> nitrite
    let aob_env_factor = combined_env
        * env.f_temp
        * env.f_ph
        * monod_factor(
            concentration_from_total(do_budget, volume_l),
            aob_k_do_mg_per_l,
        );
    let aob_potential = monod_rate(
        substep_rate(pp.aob_vmax_mg_n_per_g_per_hour) * env.flow_factor,
        state.microbe.ammonia_oxidizer_biomass_g,
        aob_env_factor,
        state.water.tan_mg_n_per_l(volume_l),
        aob_k_tan_mg_n_per_l,
    );
    let aob_rate_ceiling = safe_rate(aob_potential)
        .min(state.water.ammonia_total_mg_n_total)
        .min(if o2_for_aob > 0.0 {
            do_budget / o2_for_aob
        } else {
            f64::MAX
        })
        .min(if alk_per_mg_n > 0.0 {
            alk_budget / alk_per_mg_n
        } else {
            f64::MAX
        });
    let mut aob_step = resolve_nitrifier_step(
        aob_rate_ceiling,
        state.water.ammonia_total_mg_n_total,
        state.water.dissolved_inorganic_carbon_mg_c_total,
        state.water.phosphate_mg_p_total,
        pp.aob_growth_yield,
        logistic_factor,
        n_to_c,
    );
    let aob_alk_cost = aob_step.limit_tan_charge(alk_budget, alk_per_mg_n, n_to_c);
    consume_live_growth_inputs_from_pool(
        &mut state.water.ammonia_total_mg_n_total,
        &mut state.water.dissolved_inorganic_carbon_mg_c_total,
        aob_step.growth_g,
        n_to_c,
    );
    consume_microbe_phosphate(&mut state.water.phosphate_mg_p_total, aob_step.growth_g);
    state.water.ammonia_total_mg_n_total =
        (state.water.ammonia_total_mg_n_total - aob_step.oxidized_n_mg).max(0.0);
    state.water.nitrite_mg_n_total += aob_step.oxidized_n_mg;

    // Debit shared budgets for AOB.
    let aob_o2_cost = aob_step.oxidized_n_mg * o2_for_aob;
    do_budget = (do_budget - aob_o2_cost).max(0.0);
    alk_budget = (alk_budget - aob_alk_cost).max(0.0);
    debit_oxygen(&mut state.water.dissolved_oxygen_mg_total, aob_o2_cost);

    // 4b. Comammox: TAN -> nitrate directly (lower vmax)
    let comammox_vmax =
        safe_rate((pp.aob_vmax_mg_n_per_g_per_hour * dt_h) * pp.comammox_vmax_fraction)
            * env.flow_factor;
    let comammox_env_factor = combined_env
        * env.f_temp
        * env.f_ph
        * monod_factor(
            concentration_from_total(do_budget, volume_l),
            comammox_k_do_mg_per_l,
        );
    let comammox_potential = monod_rate(
        comammox_vmax,
        state.microbe.comammox_biomass_g,
        comammox_env_factor,
        state.water.tan_mg_n_per_l(volume_l),
        comammox_k_tan_mg_n_per_l,
    );
    let comammox_rate_ceiling = safe_rate(comammox_potential)
        .min(state.water.ammonia_total_mg_n_total)
        .min(if o2_for_comammox > 0.0 {
            do_budget / o2_for_comammox
        } else {
            f64::MAX
        })
        .min(if alk_per_mg_n > 0.0 {
            alk_budget / alk_per_mg_n
        } else {
            f64::MAX
        });
    let mut comammox_step = resolve_nitrifier_step(
        comammox_rate_ceiling,
        state.water.ammonia_total_mg_n_total,
        state.water.dissolved_inorganic_carbon_mg_c_total,
        state.water.phosphate_mg_p_total,
        pp.comammox_growth_yield,
        logistic_factor,
        n_to_c,
    );
    let comammox_alk_cost = comammox_step.limit_tan_charge(alk_budget, alk_per_mg_n, n_to_c);
    consume_live_growth_inputs_from_pool(
        &mut state.water.ammonia_total_mg_n_total,
        &mut state.water.dissolved_inorganic_carbon_mg_c_total,
        comammox_step.growth_g,
        n_to_c,
    );
    consume_microbe_phosphate(
        &mut state.water.phosphate_mg_p_total,
        comammox_step.growth_g,
    );
    state.water.ammonia_total_mg_n_total =
        (state.water.ammonia_total_mg_n_total - comammox_step.oxidized_n_mg).max(0.0);
    state.water.nitrate_mg_n_total += comammox_step.oxidized_n_mg;

    // Debit shared budgets for comammox.
    let comammox_o2_cost = comammox_step.oxidized_n_mg * o2_for_comammox;
    do_budget = (do_budget - comammox_o2_cost).max(0.0);
    let remaining_alk_budget = alk_budget - comammox_alk_cost;
    debug_assert!(
        remaining_alk_budget >= -SMALL_NEGATIVE_ROUNDING_TOLERANCE_MEQ,
        "running alkalinity budget over-deducted before the pool commit: remaining={remaining_alk_budget} meq, cost={comammox_alk_cost} meq, prior_budget={alk_budget} meq"
    );
    alk_budget = remaining_alk_budget.max(0.0);
    debit_oxygen(&mut state.water.dissolved_oxygen_mg_total, comammox_o2_cost);

    // 4c. NOB: nitrite -> nitrate (uses remaining DO budget only)
    let nob_env_factor = combined_env
        * env.f_temp
        * env.f_ph
        * monod_factor(
            concentration_from_total(do_budget, volume_l),
            nob_k_do_mg_per_l,
        );
    let nob_potential = monod_rate(
        substep_rate(pp.nob_vmax_mg_n_per_g_per_hour) * env.flow_factor,
        state.microbe.nitrite_oxidizer_biomass_g,
        nob_env_factor,
        state.water.nitrite_mg_n_per_l(volume_l),
        nob_k_nitrite_mg_n_per_l,
    );
    // NOB (nitrite -> nitrate) does not consume additional alkalinity beyond
    // what AOB already consumed for the TAN -> nitrite step.  Only DO limits NOB.
    let nob_rate_ceiling = safe_rate(nob_potential)
        .min(state.water.nitrite_mg_n_total)
        .min(if o2_for_nob > 0.0 {
            do_budget / o2_for_nob
        } else {
            f64::MAX
        });
    let nob_step = resolve_nitrifier_step(
        nob_rate_ceiling,
        state.water.nitrite_mg_n_total,
        state.water.dissolved_inorganic_carbon_mg_c_total,
        state.water.phosphate_mg_p_total,
        pp.nob_growth_yield,
        logistic_factor,
        n_to_c,
    );
    consume_live_growth_inputs_from_pool(
        &mut state.water.nitrite_mg_n_total,
        &mut state.water.dissolved_inorganic_carbon_mg_c_total,
        nob_step.growth_g,
        n_to_c,
    );
    consume_microbe_phosphate(&mut state.water.phosphate_mg_p_total, nob_step.growth_g);
    state.water.nitrite_mg_n_total =
        (state.water.nitrite_mg_n_total - nob_step.oxidized_n_mg).max(0.0);
    state.water.nitrate_mg_n_total += nob_step.oxidized_n_mg;
    let nob_o2_cost = nob_step.oxidized_n_mg * o2_for_nob;
    debit_oxygen(&mut state.water.dissolved_oxygen_mg_total, nob_o2_cost);

    // Keep both nitrate production and TAN oxidation explicit. Nitrate
    // production can lag TAN oxidation when nitrite accumulates, but the
    // alkalinity charge belongs to the TAN-oxidation leg overall.
    let nitrate_produced_mg_n = nob_step.oxidized_n_mg + comammox_step.oxidized_n_mg;
    let tan_oxidized_mg = aob_step.oxidized_n_mg + comammox_step.oxidized_n_mg;

    let aob_decay =
        substep_rate(pp.aob_decay_rate_per_hour) * state.microbe.ammonia_oxidizer_biomass_g;
    route_live_biomass_to_dissolved_organics(state, aob_decay);
    state.microbe.ammonia_oxidizer_biomass_g =
        (state.microbe.ammonia_oxidizer_biomass_g + aob_step.growth_g - aob_decay).max(0.0);

    let nob_decay =
        substep_rate(pp.nob_decay_rate_per_hour) * state.microbe.nitrite_oxidizer_biomass_g;
    route_live_biomass_to_dissolved_organics(state, nob_decay);
    state.microbe.nitrite_oxidizer_biomass_g =
        (state.microbe.nitrite_oxidizer_biomass_g + nob_step.growth_g - nob_decay).max(0.0);

    let comammox_decay =
        substep_rate(pp.comammox_decay_rate_per_hour) * state.microbe.comammox_biomass_g;
    route_live_biomass_to_dissolved_organics(state, comammox_decay);
    state.microbe.comammox_biomass_g =
        (state.microbe.comammox_biomass_g + comammox_step.growth_g - comammox_decay).max(0.0);

    // ---- 5. Denitrification: NO₃⁻ → N₂ in suboxic substrate zone ----
    //
    // Simplified denitrification occurs in the suboxic pore water where O₂ is
    // depleted. The rate depends on NO₃ and DOC concentrations (estimated from
    // water-column values via a pore-water mixing factor), the denitrifier
    // activity index (matures over weeks), and the suboxic pore volume.
    //
    // Stoichiometry: 5 CH₂O + 4 NO₃⁻ + 4 H⁺ → 2 N₂↑ + 5 CO₂ + 7 H₂O
    //   N removed as N₂ gas (permanent export)
    //   DOC consumed: DENITRIFICATION_DOC_MG_C_PER_MG_N per mg N
    //   DIC produced: same amount (carbon is conserved, changes form)
    //   Alkalinity produced: DENITRIFICATION_ALK_MEQ_PER_MG_N per mg N
    let suboxic_pore_volume_l = state.substrate_suboxic_pore_volume_cm3() / 1000.0;

    let (
        denitrification_n2_export_mg_n,
        denitrification_doc_consumed_mg_c,
        denitrification_alk_meq,
    ) = if suboxic_pore_volume_l > f64::EPSILON {
        let mixing_factor = safe_rate(pp.denitrification_pore_water_mixing_factor).min(1.0);
        let no3_pore_mg_n_per_l = state.water.nitrate_mg_n_per_l(volume_l) * mixing_factor;
        let doc_pore_mg_c_per_l = state.water.doc_mg_c_per_l(volume_l) * mixing_factor;

        let k_no3 = pp.denitrification_k_no3_mg_n_per_l.max(0.01);
        let k_doc = pp.denitrification_k_doc_mg_c_per_l.max(0.01);

        let monod_no3 = monod_factor(no3_pore_mg_n_per_l, k_no3);
        let monod_doc_denit = monod_factor(doc_pore_mg_c_per_l, k_doc);

        let activity = state.microbe.denitrifier_activity_index.clamp(0.0, 1.0);
        let denitrification_vmax = substep_rate(pp.denitrification_vmax_mg_n_per_l_per_hour);

        // rate = vmax × activity × monod(NO₃) × monod(DOC) × volume × f_temp
        let potential_mg_n = denitrification_vmax
            * activity
            * monod_no3
            * monod_doc_denit
            * suboxic_pore_volume_l
            * temperature_factor(temp);

        // Clamp to available NO₃ and stoichiometrically available DOC.
        let potential_mg_n = safe_rate(potential_mg_n);
        let no3_limited = potential_mg_n.min(state.water.nitrate_mg_n_total);
        let doc_limited = if DENITRIFICATION_DOC_MG_C_PER_MG_N > f64::EPSILON {
            state.water.dissolved_organic_carbon_mg_c_total / DENITRIFICATION_DOC_MG_C_PER_MG_N
        } else {
            f64::MAX
        };
        let actual_mg_n = no3_limited.min(doc_limited).max(0.0);
        let actual_doc_mg_c = actual_mg_n * DENITRIFICATION_DOC_MG_C_PER_MG_N;

        if actual_mg_n > f64::EPSILON {
            // Remove NO₃ (converted to N₂ gas — permanent export).
            state.water.nitrate_mg_n_total =
                (state.water.nitrate_mg_n_total - actual_mg_n).max(0.0);
            // Remove DOC consumed as electron donor.
            state.water.dissolved_organic_carbon_mg_c_total =
                (state.water.dissolved_organic_carbon_mg_c_total - actual_doc_mg_c).max(0.0);
            // Produce DIC: organic C is oxidized to CO₂ which enters
            // the DIC pool. Carbon is conserved (DOC → DIC).
            state.water.dissolved_inorganic_carbon_mg_c_total += actual_doc_mg_c;
            // Track cumulative N₂ export for budget diagnostics.
            state.cumulative_n2_export_mg_n += actual_mg_n;

            let alk_produced = actual_mg_n * DENITRIFICATION_ALK_MEQ_PER_MG_N;
            (actual_mg_n, actual_doc_mg_c, alk_produced)
        } else {
            (0.0, 0.0, 0.0)
        }
    } else {
        (0.0, 0.0, 0.0)
    };

    // ---- 6. Alkalinity accounting ----
    // Commit the remaining alkalinity after ammonification and nitrification.
    // Denitrification contributes the final credit.
    let nitrite_assimilation_alk_meq =
        live_biomass_nitrogen_mg(nob_step.growth_g, n_to_c) / crate::MG_N_PER_MEQ_AMMONIA;
    let alkalinity_consumed_meq = aob_alk_cost + comammox_alk_cost;
    let alkalinity_produced_meq =
        denitrification_alk_meq + ammonification_alk_meq + nitrite_assimilation_alk_meq;
    state.water.alkalinity_meq_total =
        alk_budget + denitrification_alk_meq + nitrite_assimilation_alk_meq;
    // The subsequent chemistry step is responsible for re-running the carbonate
    // solver after this alkalinity mutation. Until then, `water.ph` and
    // `bicarbonate_mg_total` remain stale cached projections, so any new system
    // inserted between nitrification and chemistry must not read them.

    // Nitrifier growth consumes DIC for assimilatory uptake, while the broader
    // chemistry model still omits a more detailed inorganic-carbon coupling.

    output.do_floor_debt_mg += do_floor_debt_mg;
    output.oxygen_consumed_mg += aob_o2_cost + comammox_o2_cost + nob_o2_cost;
    output.nitrate_produced_mg_n += nitrate_produced_mg_n;
    output.tan_oxidized_mg += tan_oxidized_mg;
    output.alkalinity_consumed_meq += alkalinity_consumed_meq;
    output.alkalinity_produced_meq += alkalinity_produced_meq;
    output.denitrification_n2_export_mg_n += denitrification_n2_export_mg_n;
    output.denitrification_doc_consumed_mg_c += denitrification_doc_consumed_mg_c;
    output.aob_n_oxidized_mg += aob_step.oxidized_n_mg;
    output.nob_n_oxidized_mg += nob_step.oxidized_n_mg;
    output.comammox_n_oxidized_mg += comammox_step.oxidized_n_mg;
}

/// Let microbes take up to `doc_mg` of the dissolved organic carbon, with the nitrogen that goes with it, and build cells
/// from it. The rest is mineralized. Return the growth in g and the alkalinity, in meq, that is still to be added.
#[inline]
pub(crate) fn take_up_organics(
    state: &mut TankState,
    doc_mg: f64,
    growth_yield: f64,
) -> (f64, f64) {
    let n_to_c = crate::MICROBE_N_TO_C_RATIO;
    let doc_total = state.water.dissolved_organic_carbon_mg_c_total;
    let don_total = state.water.dissolved_organic_nitrogen_mg_n_total;
    // Clamp: cannot consume more DOC than exists.
    let doc_consumed_mg = doc_mg.min(doc_total);
    // Proportional DON consumed.
    let don_consumed_mg = if doc_total > f64::EPSILON {
        doc_consumed_mg * (don_total / doc_total)
    } else {
        0.0
    };
    let don_consumed_mg = don_consumed_mg.min(don_total);

    state.water.dissolved_organic_carbon_mg_c_total -= doc_consumed_mg;
    state.water.dissolved_organic_nitrogen_mg_n_total -= don_consumed_mg;
    // Track residue pool depletion.
    let residue_consumed_g = (doc_consumed_mg + don_consumed_mg) / 1000.0;
    state.detritus.dissolved_feed_residue_g_total =
        (state.detritus.dissolved_feed_residue_g_total - residue_consumed_g).max(0.0);

    let growth_potential_g = safe_rate(growth_yield) * doc_consumed_mg / 1000.0;
    let growth_g =
        constrained_live_growth_g(growth_potential_g, don_consumed_mg, doc_consumed_mg, n_to_c)
            .min(state.water.phosphate_mg_p_total / MICROBE_P_MG_PER_G_BIOMASS);
    consume_microbe_phosphate(&mut state.water.phosphate_mg_p_total, growth_g);
    let mineralized_tan_mg_n = clamp_post_growth_residual_mg(
        don_consumed_mg,
        live_biomass_nitrogen_mg(growth_g, n_to_c),
        "decomposer DON remineralization",
    );
    state.water.ammonia_total_mg_n_total += mineralized_tan_mg_n;
    state.water.dissolved_inorganic_carbon_mg_c_total += clamp_post_growth_residual_mg(
        doc_consumed_mg,
        live_biomass_carbon_mg(growth_g, n_to_c),
        "decomposer DOC remineralization",
    );
    // Organic N mineralizes to NH₃, which takes a proton to form NH₄⁺.
    (growth_g, mineralized_tan_mg_n / crate::MG_N_PER_MEQ_AMMONIA)
}

fn constrained_live_growth_g(
    potential_growth_g: f64,
    available_nitrogen_mg: f64,
    available_carbon_mg: f64,
    n_to_c_ratio: f64,
) -> f64 {
    if potential_growth_g <= f64::EPSILON {
        return 0.0;
    }

    let required_n = live_biomass_nitrogen_mg(potential_growth_g, n_to_c_ratio);
    let required_c = live_biomass_carbon_mg(potential_growth_g, n_to_c_ratio);
    let n_scale = if required_n > f64::EPSILON {
        available_nitrogen_mg / required_n
    } else {
        1.0
    };
    let c_scale = if required_c > f64::EPSILON {
        available_carbon_mg / required_c
    } else {
        1.0
    };

    potential_growth_g * n_scale.min(c_scale).clamp(0.0, 1.0)
}

fn carbon_limited_live_growth_g(
    potential_growth_g: f64,
    available_carbon_mg: f64,
    n_to_c_ratio: f64,
) -> f64 {
    if potential_growth_g <= f64::EPSILON {
        return 0.0;
    }

    let required_c = live_biomass_carbon_mg(potential_growth_g, n_to_c_ratio);
    let c_scale = if required_c > f64::EPSILON {
        available_carbon_mg.max(0.0) / required_c
    } else {
        1.0
    };

    potential_growth_g * c_scale.clamp(0.0, 1.0)
}

impl NitrifierStepResult {
    /// Scale TAN oxidation and its coupled biomass growth to the same charge budget.
    fn limit_tan_charge(
        &mut self,
        available_meq: f64,
        oxidation_meq_per_mg: f64,
        n_to_c: f64,
    ) -> f64 {
        let cost = self.oxidized_n_mg * oxidation_meq_per_mg
            + live_biomass_nitrogen_mg(self.growth_g, n_to_c) / crate::MG_N_PER_MEQ_AMMONIA;
        if cost > available_meq {
            let fraction = available_meq / cost;
            self.oxidized_n_mg *= fraction;
            self.growth_g *= fraction;
            available_meq
        } else {
            cost
        }
    }
}

fn resolve_nitrifier_step(
    oxidation_ceiling_mg_n: f64,
    source_n_mg: f64,
    available_carbon_mg: f64,
    available_phosphorus_mg: f64,
    growth_yield_g_per_mg_n: f64,
    logistic_factor: f64,
    n_to_c_ratio: f64,
) -> NitrifierStepResult {
    let oxidation_ceiling_mg_n = safe_rate(oxidation_ceiling_mg_n).min(source_n_mg.max(0.0));
    if oxidation_ceiling_mg_n <= f64::EPSILON {
        return NitrifierStepResult::default();
    }

    let growth_yield_g_per_mg_n = safe_rate(growth_yield_g_per_mg_n) * logistic_factor;
    if growth_yield_g_per_mg_n <= f64::EPSILON {
        return NitrifierStepResult {
            oxidized_n_mg: oxidation_ceiling_mg_n,
            growth_g: 0.0,
        };
    }

    let nutrient_limited_growth = |oxidized_n_mg: f64| {
        carbon_limited_live_growth_g(
            growth_yield_g_per_mg_n * oxidized_n_mg,
            available_carbon_mg,
            n_to_c_ratio,
        )
        .min(available_phosphorus_mg / MICROBE_P_MG_PER_G_BIOMASS)
    };
    let is_feasible = |oxidized_n_mg: f64| {
        let growth_g = nutrient_limited_growth(oxidized_n_mg);
        oxidized_n_mg + live_biomass_nitrogen_mg(growth_g, n_to_c_ratio) <= source_n_mg
    };

    if is_feasible(oxidation_ceiling_mg_n) {
        return NitrifierStepResult {
            oxidized_n_mg: oxidation_ceiling_mg_n,
            growth_g: nutrient_limited_growth(oxidation_ceiling_mg_n),
        };
    }

    let nitrogen_per_g = live_biomass_nitrogen_mg(1.0, n_to_c_ratio);
    let carbon_per_g = live_biomass_carbon_mg(1.0, n_to_c_ratio);
    let growth_cap_g = (available_carbon_mg / carbon_per_g)
        .min(available_phosphorus_mg / MICROBE_P_MG_PER_G_BIOMASS);
    // Required nitrogen is the smaller of the yield-limited and
    // nutrient-capped linear costs. Either branch can make oxidation feasible.
    let yield_limited = source_n_mg / (1.0 + growth_yield_g_per_mg_n * nitrogen_per_g);
    let nutrient_limited = source_n_mg - live_biomass_nitrogen_mg(growth_cap_g, n_to_c_ratio);
    let negligible_growth = f64::EPSILON / growth_yield_g_per_mg_n;
    let oxidized_n_mg = yield_limited
        .max(nutrient_limited)
        .max(negligible_growth)
        .min(oxidation_ceiling_mg_n);

    // A rounding error at the intersection must never debit extra nitrogen.
    let growth_g = nutrient_limited_growth(oxidized_n_mg)
        .min((source_n_mg - oxidized_n_mg).max(0.0) / nitrogen_per_g);
    NitrifierStepResult {
        oxidized_n_mg,
        growth_g,
    }
}

fn consume_live_growth_inputs_from_pool(
    nitrogen_pool_mg: &mut f64,
    carbon_pool_mg: &mut f64,
    growth_g: f64,
    n_to_c_ratio: f64,
) {
    *nitrogen_pool_mg =
        (*nitrogen_pool_mg - live_biomass_nitrogen_mg(growth_g, n_to_c_ratio)).max(0.0);
    *carbon_pool_mg = (*carbon_pool_mg - live_biomass_carbon_mg(growth_g, n_to_c_ratio)).max(0.0);
}

fn consume_microbe_phosphate(phosphate_mg: &mut f64, growth_g: f64) {
    *phosphate_mg = clamp_post_growth_residual_mg(
        *phosphate_mg,
        growth_g * MICROBE_P_MG_PER_G_BIOMASS,
        "microbial growth phosphate",
    );
}

pub(crate) fn route_live_biomass_to_dissolved_organics(state: &mut TankState, biomass_g: f64) {
    let n_to_c_ratio = crate::MICROBE_N_TO_C_RATIO;
    if biomass_g <= 0.0 {
        return;
    }

    state.water.dissolved_organic_nitrogen_mg_n_total +=
        live_biomass_nitrogen_mg(biomass_g, n_to_c_ratio);
    state.water.dissolved_organic_carbon_mg_c_total +=
        live_biomass_carbon_mg(biomass_g, n_to_c_ratio);
    state.water.phosphate_mg_p_total += biomass_g * MICROBE_P_MG_PER_G_BIOMASS;
}

fn remove_weighted_biomass(
    pools: &mut HabitatMap,
    requested_g: f64,
    weights: &[f64; HabitatKind::ALL.len()],
) -> f64 {
    if requested_g <= f64::EPSILON {
        return 0.0;
    }

    let total_biomass: f64 = pools.values().copied().sum();
    let target = requested_g.min(total_biomass);
    if target <= f64::EPSILON {
        return 0.0;
    }

    let mut removal_by_kind = [0.0; HabitatKind::ALL.len()];
    let mut active = [0.0; HabitatKind::ALL.len()];
    for (&kind, &current) in pools.iter() {
        if current > f64::EPSILON {
            active[kind as usize] = current;
        }
    }

    let mut remaining = target;
    while remaining > f64::EPSILON {
        let has_positive_weight = active
            .iter()
            .zip(weights)
            .any(|(current, weight)| *current > 0.0 && *weight > f64::EPSILON);
        let scores = std::array::from_fn::<_, { HabitatKind::ALL.len() }, _>(|index| {
            if has_positive_weight {
                active[index] * weights[index].max(0.0)
            } else {
                active[index]
            }
        });
        let total_score: f64 = scores.iter().sum();
        if total_score <= f64::EPSILON {
            let total_current: f64 = active.iter().sum();
            if total_current <= f64::EPSILON {
                break;
            }
            for (removal, current) in removal_by_kind.iter_mut().zip(active) {
                *removal += remaining * (current / total_current);
            }
            break;
        }

        let mut saturated_any = false;
        for (index, current) in active.iter_mut().enumerate() {
            let proposed = remaining * scores[index] / total_score;
            if *current > 0.0 && proposed >= *current - f64::EPSILON {
                saturated_any = true;
                remaining = (remaining - *current).max(0.0);
                removal_by_kind[index] += *current;
                *current = 0.0;
            }
        }

        if !saturated_any {
            for (removal, score) in removal_by_kind.iter_mut().zip(scores) {
                *removal += remaining * score / total_score;
            }
            break;
        }
    }

    let mut actual_removed = 0.0;
    for (&kind, current) in pools.iter_mut() {
        // The proportional fallback can omit inactive trace stocks.
        let debit = removal_by_kind[kind as usize].min(*current);
        *current -= debit;
        actual_removed += debit;
    }
    actual_removed
}

/// Temperature factor: peaks around 25-30°C, drops off at extremes.
pub(crate) fn temperature_factor(temp_c: f64) -> f64 {
    // Bell-shaped factor peaking at 28°C with a half-width of ~10°C
    let opt = 28.0;
    let sigma = 10.0;
    let diff = temp_c - opt;
    (-(diff * diff) / (2.0 * sigma * sigma)).exp()
}

/// pH factor: nitrifiers prefer 7-8, reduced at extremes.
fn ph_factor(ph: f64) -> f64 {
    let opt = 7.5;
    let sigma = 1.5;
    let diff = ph - opt;
    (-(diff * diff) / (2.0 * sigma * sigma)).exp()
}

fn compute_env_factors(state: &TankState) -> EnvFactors {
    let f_temp = temperature_factor(state.water.temperature_c);
    let f_ph = ph_factor(state.water.ph);

    // Dirty-filter factor: clogged filters reduce nitrification efficiency.
    // clogging_index of 0 = clean (factor=1), clogging_index of 1 = fully clogged (factor=0.2)
    let dirty_filter_factor = (1.0 - 0.8 * state.filter_state.clogging_index).clamp(0.2, 1.0);
    let filter_enabled_factor = if state.hardware.filter.enabled {
        1.0
    } else {
        0.1
    };
    let volume_l = state.water_volume_l().max(f64::EPSILON);
    let flow_factor = if state.hardware.filter.enabled {
        (state.hardware.filter.flow_lph / volume_l).clamp(0.1, 1.0)
    } else {
        1.0
    };

    EnvFactors {
        f_temp,
        f_ph,
        dirty_filter_factor,
        filter_enabled_factor,
        flow_factor,
    }
}

/// Monod-style rate: vmax * biomass * environmental_factor * S/(K+S).
/// `substrate` and `k_substrate` must use the same units; after the
/// concentration migration, current call sites pass mg/L rather than totals.
fn monod_rate(
    vmax: f64,
    biomass_g: f64,
    environmental_factor: f64,
    substrate: f64,
    k_substrate: f64,
) -> f64 {
    let monod = monod_factor(substrate, k_substrate);
    safe_rate(vmax * biomass_g * environmental_factor * monod)
}

/// Monod factor `S / (K + S)` for substrate and half-saturation values in the
/// same units. Current call sites use concentration terms in mg/L.
pub(crate) fn monod_factor(substrate: f64, k_substrate: f64) -> f64 {
    let substrate = safe_rate(substrate);
    let k_substrate = safe_rate(k_substrate).max(f64::MIN_POSITIVE);
    substrate / (substrate + k_substrate)
}

/// Compute the total nitrifier carrying capacity (g) from the habitat
/// registry.
///
/// Each habitat contributes:
///   area_cm2 × flow_exposure × oxygen_exposure × base_density_g_per_cm2
///
/// The product area × flow × O2 represents the *effective* colonizable area
/// for nitrifiers: high flow delivers substrate (TAN) and the oxygen needed
/// for autotrophic nitrification, so both modifiers act multiplicatively.
///
/// A minimum floor of 0.01 g prevents division-by-zero in the logistic factor
/// when the registry is empty or all areas are zero (e.g. no filter, no
/// substrate, no hardscape).
pub fn compute_biofilter_carrying_capacity(
    habitat_registry: &[crate::types::HabitatEntry],
    base_density_g_per_cm2: f64,
) -> f64 {
    let density = safe_rate(base_density_g_per_cm2);
    let raw: f64 = habitat_registry
        .iter()
        .map(|h| h.colonizable_area_cm2.max(0.0) * h.flow_exposure * h.oxygen_exposure * density)
        .sum();
    raw.max(0.01)
}

/// Daily biofilter maturity update. Called every 24 ticks.
/// Recomputes `filter_state.biofilter_maturity_index` from guild biomass.
pub fn update_daily_biofilter_maturity(state: &mut TankState) -> f64 {
    let prev = state.filter_state.biofilter_maturity_index;

    // Capacity reference derived from habitat registry: same formulation used
    // by the hourly logistic factor so that maturity tracks the same ceiling.
    let capacity_g = compute_biofilter_carrying_capacity(
        &state.habitat_registry,
        state.process_params.nitrifier_base_density_g_per_cm2,
    );
    let total_nitrifier_g = state.microbe.ammonia_oxidizer_biomass_g
        + state.microbe.nitrite_oxidizer_biomass_g
        + state.microbe.comammox_biomass_g;
    let raw_maturity = if capacity_g > f64::EPSILON {
        (total_nitrifier_g / capacity_g).clamp(0.0, 1.0)
    } else {
        0.0
    };

    // Smooth towards raw_maturity
    let alpha = 0.1;
    let new_maturity = (prev + alpha * (raw_maturity - prev)).clamp(0.0, 1.0);
    state.filter_state.biofilter_maturity_index = new_maturity;

    new_maturity - prev
}

/// Daily denitrifier activity maturation update. Called every 24 ticks.
///
/// The denitrifier activity index ramps from 0.0 toward 1.0 over the
/// configured maturation period. The ramp requires a suboxic zone to exist;
/// if the substrate is fully oxic, activity decays back toward zero.
pub fn update_daily_denitrifier_activity(state: &mut TankState) {
    let maturation_days = state
        .process_params
        .denitrification_activity_maturation_days
        .max(1.0);

    let suboxic_pore_volume_cm3 = state.substrate_suboxic_pore_volume_cm3();
    let has_suboxic_zone = suboxic_pore_volume_cm3 > f64::EPSILON;

    let prev = state.microbe.denitrifier_activity_index.clamp(0.0, 1.0);
    let target = if has_suboxic_zone { 1.0 } else { 0.0 };

    // Exponential approach toward target: daily step = 1/maturation_days.
    let daily_rate = 1.0 / maturation_days;
    let new_activity = (prev + daily_rate * (target - prev)).clamp(0.0, 1.0);
    state.microbe.denitrifier_activity_index = new_activity;
}

pub fn update_daily_filter_clogging(state: &mut TankState) -> f64 {
    if !state.hardware.filter.enabled {
        return 0.0;
    }

    let volume_l = state.water_volume_l();
    if volume_l <= f64::EPSILON {
        return 0.0;
    }

    let fine_detritus_g_l = state.drifting_crumbs_g() / volume_l;
    let particulate_detritus_g_l = state.detritus.particulate_organics_g_total() / volume_l;
    let dissolved_residue_g_l = state.detritus.dissolved_feed_residue_g_total / volume_l;
    let detritus_pressure =
        (fine_detritus_g_l + (0.35 * particulate_detritus_g_l) + (0.25 * dissolved_residue_g_l))
            .clamp(0.0, 2.0);
    let shrimp_biomass_g = state.animal.wet_biomass_g(&state.shrimp_params);
    let bioload_pressure = (shrimp_biomass_g / volume_l).clamp(0.0, 1.0);

    let cleanliness_before = state.hardware.filter.cleanliness_index.clamp(0.0, 1.0);
    let cleanliness_decay =
        ((0.03 * detritus_pressure) + (0.004 * bioload_pressure)).clamp(0.0, 0.08);
    state.hardware.filter.cleanliness_index =
        (cleanliness_before - cleanliness_decay).clamp(0.0, 1.0);

    let clogging_delta = (cleanliness_decay * (0.4 + (0.6 * cleanliness_before))).clamp(0.0, 1.0);

    state.filter_state.clogging_index =
        (state.filter_state.clogging_index + clogging_delta).clamp(0.0, 1.0);

    clogging_delta
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nitrifier_spends_available_nitrogen_at_both_growth_limits() {
        use super::{live_biomass_nitrogen_mg, resolve_nitrifier_step, MICROBE_P_MG_PER_G_BIOMASS};

        let n_to_c = crate::MICROBE_N_TO_C_RATIO;
        let n_per_g = live_biomass_nitrogen_mg(1.0, n_to_c);
        for (available_p, expected_oxidation) in [
            (100.0, 2.0 / 3.0),
            (MICROBE_P_MG_PER_G_BIOMASS * (0.3 / n_per_g), 0.7),
        ] {
            let step =
                resolve_nitrifier_step(1.0, 1.0, 100.0, available_p, 0.5 / n_per_g, 1.0, n_to_c);
            assert!((step.oxidized_n_mg - expected_oxidation).abs() <= f64::EPSILON);
            let spent = step.oxidized_n_mg + live_biomass_nitrogen_mg(step.growth_g, n_to_c);
            assert!((spent - 1.0).abs() <= f64::EPSILON);
        }
    }

    #[test]
    fn trace_nitrifier_growth_debits_nitrogen_and_carbon() {
        let growth_g = 1e-16;
        let n_to_c = 0.2;
        let initial_n = 2.0 * live_biomass_nitrogen_mg(growth_g, n_to_c);
        let initial_c = 2.0 * live_biomass_carbon_mg(growth_g, n_to_c);
        let (mut nitrogen, mut carbon) = (initial_n, initial_c);
        consume_live_growth_inputs_from_pool(&mut nitrogen, &mut carbon, growth_g, n_to_c);
        assert_eq!(nitrogen, initial_n / 2.0);
        assert_eq!(carbon, initial_c / 2.0);
    }
    #[test]
    fn trace_decay_returns_all_elements() {
        let mut state = TankState::new(crate::SimSeed(1));
        state.water.dissolved_organic_nitrogen_mg_n_total = 0.0;
        state.water.dissolved_organic_carbon_mg_c_total = 0.0;
        state.water.phosphate_mg_p_total = 0.0;
        let decay = 1e-16;
        route_live_biomass_to_dissolved_organics(&mut state, decay);
        let ratio = crate::MICROBE_N_TO_C_RATIO;
        assert_eq!(
            state.water.dissolved_organic_nitrogen_mg_n_total,
            live_biomass_nitrogen_mg(decay, ratio)
        );
        assert_eq!(
            state.water.dissolved_organic_carbon_mg_c_total,
            live_biomass_carbon_mg(decay, ratio)
        );
        assert_eq!(
            state.water.phosphate_mg_p_total,
            decay * MICROBE_P_MG_PER_G_BIOMASS
        );
    }

    #[test]
    fn weighted_decay_credits_only_available_stock() {
        let e = f64::EPSILON;
        let mut pools = HabitatMap::from([
            (HabitatKind::FilterMedia, 1.5 * e),
            (HabitatKind::FrontGlass, 0.5 * e),
        ]);
        let mut weights = [0.0; HabitatKind::ALL.len()];
        weights[..2].copy_from_slice(&[1.5 * e, 0.5 * e]);
        let removed = remove_weighted_biomass(&mut pools, 2.0 * e, &weights);
        assert_eq!(removed + pools.values().sum::<f64>(), 2.0 * e);
    }

    #[test]
    fn large_growth_caps_allow_roundoff() {
        let mut p = 16_000_000.09;
        let growth = p / MICROBE_P_MG_PER_G_BIOMASS;
        consume_microbe_phosphate(&mut p, growth);
        assert_eq!(p, 0.0);

        let n = 10_000_000.01;
        let ratio = crate::MICROBE_N_TO_C_RATIO;
        let growth = constrained_live_growth_g(450_000.0, n, 450_000_000.0, ratio);
        assert_eq!(
            clamp_post_growth_residual_mg(n, live_biomass_nitrogen_mg(growth, ratio), "DON"),
            0.0
        );
    }
}

#[cfg(test)]
mod properties;
