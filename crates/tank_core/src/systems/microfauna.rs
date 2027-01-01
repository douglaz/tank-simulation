use super::consumer::{hourly_share, route_food, swallow, FoodPartition, FoodRouting};
use crate::types::{AlgaeState, HabitatKind, OrganicMass, TankState};

/// Stoichiometric O2:C for organic matter oxidation (32/12 ≈ 2.67).
pub(crate) const MICROFAUNA_O2_PER_MG_C_RESPIRED: f64 = 2.67;
pub(crate) const MICROFAUNA_DETRITUS_DAILY_FRACTION: f64 = 0.01;

/// Daily microfauna turnover: updates population_index and grazing_pressure_index
/// from detritus/periphyton resource availability and shrimp grazing pressure.
///
/// Microfauna effects:
/// - Modestly improves mineralization efficiency (applied in nitrogen_cycle)
/// - Consumes some periphyton/bacterial resource
/// - Declines under heavy shrimp grazing
///
/// Feces leave at once. [`digest_microfauna`] routes the rest over the day, here all of it.
pub fn step_daily_microfauna(state: &mut TankState) {
    feed_microfauna(state, 1.0);
    digest_microfauna(state, 1.0);
}

pub(crate) fn step_hourly_microfauna(state: &mut TankState) -> FoodRouting {
    digest_microfauna(state, hourly_share(state.environment.hour_of_day))
}

/// A daily meal, of which `first_share` is digested before the oxygen can change.
pub(crate) fn feed_microfauna(state: &mut TankState, first_share: f64) {
    let volume_l = state.water_volume_l();
    if volume_l <= f64::EPSILON {
        return;
    }

    let pp = &state.process_params;

    // Resource availability (detritus + periphyton as food for microfauna)
    // Reference densities are generous so microfauna don't over-respond to
    // short-term feeding pulses.
    let detritus_density = state.detritus.fine_detritus_g_total() / volume_l;
    let detritus_resource = (detritus_density / 2.0).clamp(0.0, 1.0);
    let periphyton_density = state.algae.periphyton_biomass_g / volume_l;
    let periphyton_resource = (periphyton_density / 1.0).clamp(0.0, 1.0);
    let resource_availability =
        (0.5 * detritus_resource + 0.5 * periphyton_resource).clamp(0.0, 1.0);

    // Shrimp grazing pressure on microfauna
    let total_shrimp = state.animal.crowding_units(&state.shrimp_params);
    let shrimp_density = total_shrimp / volume_l;
    let shrimp_pressure =
        (shrimp_density / pp.microfauna_shrimp_pressure_threshold.max(0.01)).clamp(0.0, 1.0);

    // Population target: grows with resources, declines with shrimp pressure
    let growth_target = resource_availability * (1.0 - 0.6 * shrimp_pressure);
    let smoothing = pp.microfauna_population_smoothing;
    let population_before = state.microfauna.population_index;
    let candidate_population =
        (population_before + smoothing * (growth_target - population_before)).clamp(0.0, 1.0);

    // Microfauna graze accessible surface biofilm first. Filter-internal biofilm
    // remains partially protected, which keeps habitat differentiation visible
    // without introducing species-level grazer state.
    let consumption_fraction = pp.microfauna_periphyton_consumption * candidate_population;
    let requested_periphyton = state.algae.periphyton_biomass_g * consumption_fraction;
    let substrate_surface_access =
        0.6 + 0.4 * state.avg_substrate_index(|layer| layer.grazing_surface_index);
    let periphyton_consumed =
        remove_periphyton_by_accessibility(&mut state.algae, requested_periphyton, |kind| {
            microfauna_periphyton_accessibility(substrate_surface_access, kind)
        });

    // Microfauna also process some fine detritus (modest). What they do not assimilate of it stays what it was.
    let share = MICROFAUNA_DETRITUS_DAILY_FRACTION
        * candidate_population
        * state.process_params.microfauna_assimilation_efficiency;
    state.microfauna.digesting += state.detritus.take_crumbs([share; 3]).total();
    swallow(
        &mut state.detritus.fine_detritus,
        &mut state.microfauna.digesting,
        OrganicMass::algae(periphyton_consumed),
        state.process_params.microfauna_assimilation_efficiency,
    );

    // Food-supported population increases require respiration, as far as the oxygen at hand covers
    // the first part of the digestion. Resource-driven declines proceed without it.
    let first_o2_mg = state.microfauna.digesting.c_mg
        * first_share
        * state
            .process_params
            .microfauna_respiration_fraction_of_assimilated
        * MICROFAUNA_O2_PER_MG_C_RESPIRED;
    let oxygen_support = if first_o2_mg > 0.0 {
        (state.water.dissolved_oxygen_mg_total / first_o2_mg).clamp(0.0, 1.0)
    } else {
        1.0
    };
    state.microfauna.population_index = if candidate_population > population_before {
        population_before + (candidate_population - population_before) * oxygen_support
    } else {
        candidate_population
    };
    state.microfauna.grazing_pressure_index =
        (state.microfauna.population_index * resource_availability.sqrt()).clamp(0.0, 1.0);
}

/// Route `share` of what is being digested through the consumer routing contract.
///
/// Destinations:
/// - what the oxygen does not cover → fine_detritus_g_total (as organic matter grams)
/// - excreted N → ammonia_total_mg_n_total (TAN)
/// - excreted C → dissolved_organic_carbon_mg_c_total (DOC)
/// - respired C → dissolved_inorganic_carbon_mg_c_total (DIC)
/// - respired → O2 demand (dissolved_oxygen_mg_total)
/// - retained → microfauna.reserve_g() (organic matter grams)
fn digest_microfauna(state: &mut TankState, share: f64) -> FoodRouting {
    let params = &state.process_params;
    let partition = FoodPartition {
        assimilation: 1.0,
        respiration: params.microfauna_respiration_fraction_of_assimilated,
        excretion: params.microfauna_excretion_fraction_of_assimilated,
        growth: params.microfauna_growth_fraction_of_assimilated,
        o2_per_mg_c: MICROFAUNA_O2_PER_MG_C_RESPIRED,
        scarce: None,
    };
    let routing = route_food(
        &mut state.water,
        &mut state.detritus.fine_detritus,
        state.microfauna.digesting.take_fraction(share),
        partition,
    );
    state.microfauna.reserve += routing.retained;
    routing
}

pub(crate) fn microfauna_periphyton_accessibility(
    substrate_surface_access: f64,
    kind: HabitatKind,
) -> f64 {
    match kind {
        HabitatKind::FrontGlass
        | HabitatKind::BackGlass
        | HabitatKind::LeftGlass
        | HabitatKind::RightGlass
        | HabitatKind::Hardscape => 1.0,
        HabitatKind::SubstrateSurface => substrate_surface_access.clamp(0.0, 1.0),
        HabitatKind::PlantSurfaces => 0.7,
        HabitatKind::FilterMedia => 0.15,
        HabitatKind::SubstrateDeep => 0.0,
    }
}

/// Remove periphyton from habitat pools using per-habitat accessibility caps.
///
/// `accessibility(kind)` is interpreted as the fraction of a habitat's current
/// biomass that grazers can realistically reach this tick. The function returns
/// the biomass actually removed so downstream routing can stay mass-conservative
/// when some habitats are partially or fully inaccessible.
pub(crate) fn remove_periphyton_by_accessibility<F>(
    algae: &mut AlgaeState,
    amount_g: f64,
    accessibility: F,
) -> f64
where
    F: Fn(HabitatKind) -> f64,
{
    let total = algae.periphyton_biomass_g;
    if total <= f64::EPSILON || amount_g <= f64::EPSILON {
        return 0.0;
    }

    let accessible_by_habitat: Vec<(HabitatKind, f64)> = algae
        .periphyton_by_habitat
        .iter()
        .filter_map(|(kind, biomass)| {
            let accessible = biomass.max(0.0) * accessibility(*kind).clamp(0.0, 1.0);
            (accessible > f64::EPSILON).then_some((*kind, accessible))
        })
        .collect();
    let total_accessible: f64 = accessible_by_habitat
        .iter()
        .map(|(_, accessible)| *accessible)
        .sum();
    if total_accessible <= f64::EPSILON {
        return 0.0;
    }

    let actual_removed = amount_g.min(total_accessible);
    for (kind, accessible) in accessible_by_habitat {
        let current = algae
            .periphyton_by_habitat
            .get(&kind)
            .copied()
            .unwrap_or(0.0);
        let removal = actual_removed * accessible / total_accessible;
        algae
            .periphyton_by_habitat
            .insert(kind, (current - removal).max(0.0));
    }
    algae.sync_periphyton_total();
    actual_removed
}
