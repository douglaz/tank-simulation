use crate::{
    systems::{
        chemistry::{photosynthetic_biomass_g, respiring_biomass_g},
        temperature::do_sat_mg_l,
    },
    types::TankState,
};

pub fn step_dissolved_oxygen(state: &mut TankState, light_on: bool) {
    step_dissolved_oxygen_with_exposure(state, if light_on { 1.0 } else { 0.0 });
}

pub(crate) fn step_dissolved_oxygen_with_exposure(state: &mut TankState, light_fraction: f64) {
    let volume_l = state.geometry.water_volume_l();
    if volume_l <= f64::EPSILON {
        return;
    }

    let do_sat_mg_l = do_sat_mg_l(state.water.temperature_c);
    let do_mg_l = state.water.dissolved_oxygen_mg_total / volume_l;
    let aeration_intensity = if state.hardware.aeration.enabled {
        state.hardware.aeration.intensity
    } else {
        0.0
    };
    let filter_kla_boost = if state.hardware.filter.enabled {
        0.02 * (state.hardware.filter.flow_lph / 200.0).min(2.0)
    } else {
        0.0
    };
    // The baseline coefficient describes the 22 cm reference fill. At the
    // same volume, exposing more surface increases passive exchange.
    let surface_factor = 22.0 / state.geometry.mean_depth_cm();
    let passive = state.process_params.reaeration_kla_base
        * surface_factor
        * state.geometry.top_exchange_factor();
    let k_la =
        passive + (state.process_params.aeration_kla_boost * aeration_intensity) + filter_kla_boost;
    // Cap k_la at 1.0 so the explicit Euler step cannot overshoot saturation.
    // With k_la <= 1.0, gas exchange moves DO at most 100% toward the
    // saturation target per hour, asymptotically approaching but never crossing.
    let delta_do_reaeration_mg = k_la.min(1.0) * (do_sat_mg_l - do_mg_l) * volume_l;

    let background_bod_mg = state
        .process_params
        .background_bod_mg_o2_per_g_biomass_per_hour
        * respiring_biomass_g(state);
    let photosynthetic_o2_mg = state
        .process_params
        .plant_photosynthesis_o2_mg_per_g_per_hour
        * photosynthetic_biomass_g(state)
        * state.hardware.light.intensity_index
        * light_fraction;

    state.water.dissolved_oxygen_mg_total +=
        delta_do_reaeration_mg + photosynthetic_o2_mg - background_bod_mg;
    // Floor at zero so downstream stress/event paths never see negative DO.
    state.water.dissolved_oxygen_mg_total = state.water.dissolved_oxygen_mg_total.max(0.0);
}
