//! The film on the water's surface: microbes that take hold where the surface is calm, live on the organics that
//! reach it from the water, and are torn off by moving water.
//!
//! They eat, grow and decay as the decomposers do. What is different is where they sit: organics gather at the
//! surface, so that a few cells there have all that they can take up and many share what arrives. A film has no age
//! and no size of its own. It stands where it grows faster than the water tears it.

use crate::{
    systems::nitrogen_cycle::{
        monod_factor, route_live_biomass_to_dissolved_organics, take_up_organics,
        temperature_factor,
    },
    types::{OrganicMass, TankState},
};

/// How fast the organics of the water below reach a calm surface, in m/h. A choice, range 0.003 to 0.02: oxygen
/// crosses the top of still water at 0.01 to 0.02, and larger molecules are slower.
const ARRIVAL_M_PER_HOUR: f64 = 0.01;
/// Share of a film that each hour tears off where the surface moves at `RIPPLED_CM_PER_S`, which keepers call a
/// ripple. A choice, range 1/24 to 1/2: guides promise a clear surface overnight or within hours.
const TORN_PER_HOUR: f64 = 1.0 / 12.0;
/// Hours that a cell needs to take hold. Water that would tear it off sooner sweeps it along. A choice, range 6 to 72.
const HOURS_TO_HOLD: f64 = 24.0;
/// A choice. Films on a lake turn patchy above a wind of 1.5 m/s, and a wind of 5 m/s ripples all of it. The skin of
/// water drifts at about 3% of the wind, so at 4.5 and 15 cm/s.
const RIPPLED_CM_PER_S: f64 = 15.0;
/// Inner width of the outflow pipe, cm. Pipes of filters for tanks of 10 to 100 L have 0.9 to 1.6.
const OUTFLOW_PIPE_CM: f64 = 1.2;
/// Speed of the surface with an air pump at full strength, cm/s. A choice, range 10 to 30. The rising water of a
/// plume goes with the cube root of its air.
const AIR_CM_PER_S: f64 = 20.0;
/// What a filter still lets through when it is clogged.
const CLOGGED_FLOW: f64 = 0.15;

/// How fast the water at the surface moves, in cm/s, by what the filter still lets out and by the air.
///
/// A round jet slows down with the way it has gone: on its axis to 6.2 pipe widths over the distance, as any handbook
/// has it. At the far end of the tank that is about the mean of the whole surface. Air and filter add up in what they
/// stir, which goes with the cube of the speed.
pub fn surface_speed_cm_per_s(state: &TankState) -> f64 {
    stirred(state).cbrt()
}

/// The cube of that speed.
fn stirred(state: &TankState) -> f64 {
    let filter = &state.hardware.filter;
    let jet = if filter.enabled {
        let out_cm3_per_s =
            filter.flow_lph / 3.6 * filter.cleanliness_index.clamp(CLOGGED_FLOW, 1.0);
        let way = OUTFLOW_PIPE_CM * state.geometry.length_cm;
        6.2 * 4.0 / std::f64::consts::PI * out_cm3_per_s / way.max(f64::EPSILON)
    } else {
        0.0
    };
    let air = &state.hardware.aeration;
    let air = if air.enabled { air.intensity } else { 0.0 };
    jet.powi(3) + AIR_CM_PER_S.powi(3) * air.clamp(0.0, 1.0)
}

/// Grams of film on each m² of the surface.
pub fn film_g_per_m2(state: &TankState) -> f64 {
    let area_m2 = state.geometry.surface_area_cm2() / 1e4;
    if area_m2 > 0.0 {
        state.microbe.surface_film_biomass_g / area_m2
    } else {
        0.0
    }
}

/// Tear `share` of the film off. It drifts in the water as flakes.
pub(crate) fn tear(state: &mut TankState, share: f64) {
    let torn_g = state.microbe.surface_film_biomass_g * share.clamp(0.0, 1.0);
    state.microbe.surface_film_biomass_g -= torn_g;
    state.detritus.fine_detritus += OrganicMass::microbe(torn_g);
}

pub(crate) fn step_hourly_surface_film(state: &mut TankState) {
    let volume_l = state.water_volume_l();
    if volume_l <= f64::EPSILON {
        return;
    }
    let area_cm2 = state.geometry.surface_area_cm2();
    let decay = state.process_params.decomposer_decay_rate_per_hour;

    let torn_per_hour = TORN_PER_HOUR * stirred(state) / RIPPLED_CM_PER_S.powi(3);

    // As many decomposers let go each hour as decay, and drift to all surfaces by their area.
    let others: f64 = state
        .habitat_registry
        .iter()
        .map(|h| h.colonizable_area_cm2)
        .sum();
    let settling =
        decay * area_cm2 / (area_cm2 + others.max(0.0)) * (-HOURS_TO_HOLD * torn_per_hour).exp();
    for biomass_g in state.microbe.decomposer_by_habitat.values_mut() {
        let settled_g = *biomass_g * settling;
        *biomass_g -= settled_g;
        state.microbe.surface_film_biomass_g += settled_g;
    }
    state.microbe.sync_decomposer_total();

    let params = &state.process_params;
    let doc_mg_per_l = state.water.doc_mg_c_per_l(volume_l);
    let oxygen = monod_factor(
        state.water.do_mg_per_l(volume_l),
        params.decomposer_k_do_mg_per_l.max(0.01),
    );
    let wanted_mg = params.decomposer_vmax_per_hour
        * 1000.0
        * state.microbe.surface_film_biomass_g
        * temperature_factor(state.water.temperature_c)
        * oxygen;
    // 1 mg/L is 1000 mg/m³.
    let arrives_mg = ARRIVAL_M_PER_HOUR * area_cm2 / 1e4 * doc_mg_per_l * 1000.0;
    if wanted_mg > 0.0 && arrives_mg > 0.0 {
        let eaten_mg = arrives_mg * wanted_mg / (arrives_mg + wanted_mg);
        let growth_yield = params.decomposer_growth_yield;
        let (growth_g, alkalinity_meq) = take_up_organics(state, eaten_mg, growth_yield);
        state.microbe.surface_film_biomass_g += growth_g;
        state.water.alkalinity_meq_total += alkalinity_meq;
    }

    let decayed_g = state.microbe.surface_film_biomass_g * decay;
    state.microbe.surface_film_biomass_g -= decayed_g;
    route_live_biomass_to_dissolved_organics(state, decayed_g);
    tear(state, 1.0 - (-torn_per_hour).exp());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nitrogen that comes out of organics as ammonium takes a proton along.
    #[test]
    fn ammonium_of_the_film_comes_with_its_alkalinity() {
        let mut state = TankState::new(crate::SimSeed(1));
        state.microbe.surface_film_biomass_g = 0.2;
        state.water.dissolved_organic_carbon_mg_c_total = 200.0;
        state.water.dissolved_organic_nitrogen_mg_n_total = 40.0;
        let before = state.water.clone();
        step_hourly_surface_film(&mut state);
        let tan = state.water.ammonia_total_mg_n_total - before.ammonia_total_mg_n_total;
        let alkalinity = state.water.alkalinity_meq_total - before.alkalinity_meq_total;
        assert!(tan > 0.01);
        assert!((alkalinity - tan / crate::MG_N_PER_MEQ_AMMONIA).abs() < 1e-9);
    }
}
