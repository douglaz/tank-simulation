use crate::systems::chemistry::{
    resolve_carbonate_state, tracked_carbon_pools_mg_c, ProducerCarbonBudget,
};
use crate::types::{
    plant_carbon_mg, PlantGuild, ProcessParams, TankState, PLANT_N_MG_PER_G_BIOMASS,
};

/// Advance plant growth for one daily tick.
///
/// ## Nutrient and inorganic carbon source assumptions
///
/// Stem plants draw mostly from the water column. The starting-tank N and P
/// allocation heuristic weights rosette leaf and root uptake by each
/// pathway's contribution to nutrient availability.
///
/// Inorganic carbon access distinguishes dissolved molecular CO₂(aq) from
/// bicarbonate (HCO₃⁻) via per-guild bicarbonate utilization efficiencies
/// (`plant_bicarbonate_efficiency_fast_stem` and
/// `plant_bicarbonate_efficiency_root_rosette`; Iversen et al. 2019;
/// Maberly & Madsen 2002). Both CO₂ and electroneutral HCO₃⁻ fixation
/// remove DIC while conserving total alkalinity (Brewer & Goldman 1976).
///
/// Half-saturation constants are concentration-based:
///   - Water-column Ks: mg nutrient / L  (volumetric)
///   - Substrate Ks:    mg nutrient / m²  (areal density)
pub fn step_daily_plants(state: &mut TankState) {
    let mut carbon_budget = tracked_carbon_pools_mg_c(state);
    step_plants(
        state,
        1.0,
        1.0,
        1.0,
        carbon_budget,
        &mut carbon_budget,
        |_, _| {},
    );
}

/// pH above which active bicarbonate uptake begins tapering due to rising
/// external \[OH⁻\] opposition to boundary-layer H⁺ extrusion (heuristic;
/// reflects high-pH drift slowdown in Maberly & Spence 1983).
pub const BICARBONATE_PH_TAPER_START: f64 = 8.30;
/// pH at which bicarbonate uptake reaches its compensation limit in the
/// model, staying below the solver's `CARBONATE_PH_MAX = 9.0` ceiling.
pub const BICARBONATE_PH_COMPENSATION: f64 = 8.75;

/// High-pH attenuation factor in \[0, 1\] applied to guild bicarbonate
/// efficiency as bulk pH rises toward the compensation endpoint.
pub fn bicarbonate_ph_taper(ph: f64) -> f64 {
    if !ph.is_finite() {
        return 0.0;
    }
    ((BICARBONATE_PH_COMPENSATION - ph)
        / (BICARBONATE_PH_COMPENSATION - BICARBONATE_PH_TAPER_START))
        .clamp(0.0, 1.0)
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PlantBalance {
    pub growth_g: f64,
    pub tissue_loss_g: f64,
    pub turnover_share_g: f64,
}

// The fully rooted leaf fraction comes from one Vallisneria stand in
// Caraco & Cole (2002), Table 1.
const ROSETTE_LEAF_MASS_FRACTION: f64 = 0.7;
// Canopy height ceiling selected by screening against starting-tank targets.
const PLANT_CANOPY_HEIGHT_CM: f64 = 30.0;

pub(crate) fn step_hourly_plants(
    state: &mut TankState,
    light_fraction: f64,
    daily: bool,
    carbon_budget: &mut ProducerCarbonBudget,
    record_balance: impl FnMut(PlantGuild, PlantBalance),
) {
    let lit_share = super::light::daily_light_share(state, light_fraction);
    // Compare growth with one hour of turnover even when the light is off.
    step_plants(
        state,
        lit_share,
        f64::from(u8::from(daily)),
        1.0 / 24.0,
        *carbon_budget,
        carbon_budget,
        record_balance,
    );
}

/// Effective inorganic carbon concentration (mg C/L) accessible to a plant
/// guild given water-column dissolved molecular CO₂(aq) and bicarbonate
/// (HCO₃⁻) concentrations (both in mg C/L).
pub fn effective_plant_carbon_mg_c_per_l(
    co2_aq_mg_c_per_l: f64,
    hco3_mg_c_per_l: f64,
    bicarbonate_efficiency: f64,
) -> f64 {
    co2_aq_mg_c_per_l.max(0.0) + bicarbonate_efficiency.clamp(0.0, 1.0) * hco3_mg_c_per_l.max(0.0)
}

fn guild_bicarbonate_efficiency(state: &TankState, guild: PlantGuild) -> f64 {
    match guild {
        PlantGuild::FastStem => state.process_params.plant_bicarbonate_efficiency_fast_stem,
        PlantGuild::RootFeedingRosette => {
            state
                .process_params
                .plant_bicarbonate_efficiency_root_rosette
        }
    }
    .clamp(0.0, 1.0)
}

fn step_plants(
    state: &mut TankState,
    lit_share: f64,
    day_share: f64,
    health_share: f64,
    initial_carbon: ProducerCarbonBudget,
    carbon_budget: &mut ProducerCarbonBudget,
    mut record_balance: impl FnMut(PlantGuild, PlantBalance),
) {
    let volume_l = state.water_volume_l();
    let (co2_aq_mg_c_per_l, hco3_mg_c_per_l) = if volume_l > f64::EPSILON {
        (
            initial_carbon.co2_aq_mg_c / volume_l,
            initial_carbon.hco3_mg_c / volume_l,
        )
    } else {
        (0.0, 0.0)
    };

    // Concentration-based half-saturation constants — used directly,
    // no legacy total-to-concentration conversion needed.
    let ks_n_per_l = state.process_params.plant_half_saturation_n_mg_n_per_l;
    let ks_p_per_l = state.process_params.plant_half_saturation_p_mg_p_per_l;
    let ks_c_per_l = state.process_params.plant_half_saturation_c_mg_c_per_l;
    let ks_n_per_m2 = state
        .process_params
        .plant_half_saturation_n_substrate_mg_n_per_m2;
    let ks_p_per_m2 = state
        .process_params
        .plant_half_saturation_p_substrate_mg_p_per_m2;

    let health_only = lit_share == 0.0 && day_share == 0.0;
    let crowding_index = state.derived_plant_crowding_index();
    let f_light = plant_light_factor(state);
    let f_temp = gaussian_response(
        state.water.temperature_c,
        state.process_params.plant_temp_optimum_c,
        state.process_params.plant_temp_sigma_c,
    );

    for index in 0..state.plant_guilds.len() {
        let guild = state.plant_guilds[index].guild;
        let biomass_g = state.plant_guilds[index].biomass_g;
        let health_index = state.plant_guilds[index].health_index;
        let habitat_index = habitat_factor(state, guild);
        let water_bias = state.plant_guilds[index].water_column_uptake_bias();
        let substrate_bias = state.plant_guilds[index].substrate_uptake_bias();
        // Normalize biases so presets that sum above 1.0 do not inflate
        // nutrient availability or anchorage.
        let bias_sum = (water_bias + substrate_bias).max(f64::MIN_POSITIVE);
        let w_norm = water_bias / bias_sum;
        let s_norm = substrate_bias / bias_sum;
        // Screened anchorage heuristic. Full depth support starts at 3 cm,
        // the shallowest packaged bed. The divisor scales habitat access.
        let rooted_fraction = match guild {
            PlantGuild::FastStem => 0.0,
            PlantGuild::RootFeedingRosette => {
                (state.substrate_depth_cm() / 3.0).clamp(0.0, 1.0)
                    * (s_norm * habitat_index / 0.65).min(1.0)
            }
        };
        let shoot_attrition =
            state.process_params.plant_respiration_fraction_per_day * (1.0 - rooted_fraction);
        let leaf_fraction = 1.0 - rooted_fraction * (1.0 - ROSETTE_LEAF_MASS_FRACTION);
        let senescence = state.process_params.plant_senescence_fraction_per_day
            * leaf_fraction
            * (1.0 + 0.5 * (1.0 - health_index));
        let daily_turnover_g = biomass_g * (shoot_attrition + senescence);
        let turnover_share_g = daily_turnover_g * health_share;
        if health_only {
            // Substrate oxygenation uses the cached habitat. Refresh it at
            // the same time as growth or daily turnover.
            state.plant_guilds[index].health_index = health_after_balance(
                health_index,
                0.0,
                turnover_share_g,
                health_share,
                &state.process_params,
            );
            record_balance(
                guild,
                PlantBalance {
                    growth_g: 0.0,
                    tissue_loss_g: 0.0,
                    turnover_share_g,
                },
            );
            continue;
        }

        let bicarb_eff = guild_bicarbonate_efficiency(state, guild)
            * bicarbonate_ph_taper(initial_carbon.equilibrium_ph);
        let effective_c_mg_c_per_l =
            effective_plant_carbon_mg_c_per_l(co2_aq_mg_c_per_l, hco3_mg_c_per_l, bicarb_eff);
        let f_c = half_saturation(effective_c_mg_c_per_l, ks_c_per_l);

        state.plant_guilds[index].crowding_index = crowding_index;
        state.plant_guilds[index].habitat_index = habitat_index;

        let substrate_n = state.substrate_n_mg_n_per_m2();
        let substrate_p = state.substrate_p_mg_p_per_m2();
        let (tan_mg_n_per_l, nitrate_mg_n_per_l, phosphate_mg_p_per_l) = {
            let chemistry = state.concentrations();
            (
                chemistry.tan_mg_n_per_l(),
                chemistry.nitrate_mg_n_per_l(),
                chemistry.phosphate_mg_p_per_l(),
            )
        };
        // Water-column limitation uses volumetric concentration (mg/L).
        let water_n_factor = half_saturation(tan_mg_n_per_l + nitrate_mg_n_per_l, ks_n_per_l);
        let water_p_factor = half_saturation(phosphate_mg_p_per_l, ks_p_per_l);
        // Substrate limitation uses areal density (mg/m²).
        let substrate_n_factor = half_saturation(substrate_n, ks_n_per_m2);
        let substrate_p_factor = half_saturation(substrate_p, ks_p_per_m2);
        let n_supply = [w_norm * water_n_factor, s_norm * substrate_n_factor];
        let p_supply = [w_norm * water_p_factor, s_norm * substrate_p_factor];
        let f_n = (n_supply[0] + n_supply[1]).clamp(0.0, 1.0);
        let f_p = (p_supply[0] + p_supply[1]).clamp(0.0, 1.0);
        let (n_shares, p_shares) = match guild {
            PlantGuild::FastStem => ([w_norm, s_norm], [w_norm, s_norm]),
            PlantGuild::RootFeedingRosette => (uptake_shares(n_supply), uptake_shares(p_supply)),
        };
        let nutrient_limitation = f_n.min(f_p).min(f_c);
        let max_rate = match guild {
            PlantGuild::FastStem => state.process_params.plant_max_growth_rate_fast_stem_per_day,
            PlantGuild::RootFeedingRosette => {
                state
                    .process_params
                    .plant_max_growth_rate_root_rosette_per_day
            }
        };
        let gross_growth_g = biomass_g
            * max_rate
            * lit_share
            * f_light
            * f_temp
            * nutrient_limitation
            * habitat_index
            * (1.0 - crowding_index);
        let realized_growth_g = gross_growth_g.max(0.0);

        let n_demand = realized_growth_g * PLANT_N_MG_PER_G_BIOMASS;
        let p_demand = realized_growth_g * crate::PLANT_P_MG_PER_G_BIOMASS;
        let c_demand = plant_carbon_mg(realized_growth_g);
        let (nh3_removed, no3_removed, sub_n_removals, water_p_removed, sub_p_removals) =
            remove_plant_nutrients(state, n_demand, p_demand, n_shares, p_shares);
        let p_removed = water_p_removed + sub_p_removals.iter().sum::<f64>();
        let n_removed = nh3_removed + no3_removed + sub_n_removals.iter().sum::<f64>();
        // Cap growth by what nutrients were actually available, and refund
        // the non-limiting nutrient so mass balance is maintained.
        let cap_frac = if realized_growth_g > f64::EPSILON {
            let n_frac = if n_demand > f64::EPSILON {
                n_removed / n_demand
            } else {
                1.0
            };
            let p_frac = if p_demand > f64::EPSILON {
                p_removed / p_demand
            } else {
                1.0
            };
            let accessible_c_mg = carbon_budget.accessible_mg_c(bicarb_eff);
            let c_frac = if c_demand > f64::EPSILON {
                accessible_c_mg / c_demand
            } else {
                1.0
            };
            n_frac.min(p_frac).min(c_frac).min(1.0)
        } else {
            0.0
        };
        let nutrient_cap_g = realized_growth_g * cap_frac;

        // Refund the over-removed non-limiting nutrient only.
        // n_used/p_used = what the capped growth actually consumed.
        let n_used = n_demand * cap_frac;
        let p_used = p_demand * cap_frac;
        let n_refund = (n_removed - n_used).max(0.0);
        let p_refund = (p_removed - p_used).max(0.0);
        // Split N refund proportionally across the pools it was removed from.
        let n_refund_frac = if n_removed > f64::EPSILON {
            n_refund / n_removed
        } else {
            0.0
        };
        refund_plant_nutrients(
            state,
            n_refund_frac,
            nh3_removed,
            no3_removed,
            &sub_n_removals,
        );
        if p_refund > 0.0 {
            let refund_frac = p_refund / p_removed;
            state.water.phosphate_mg_p_total += water_p_removed * refund_frac;
            for (layer, removed) in state.substrate_layers.iter_mut().zip(sub_p_removals) {
                layer.nutrient_store_mg_p_total += removed * refund_frac;
            }
        }
        let c_used = plant_carbon_mg(nutrient_cap_g);
        super::chemistry::consume_plant_growth_carbon(state, carbon_budget, c_used);
        let charge = super::chemistry::nitrogen_uptake_alkalinity_meq(
            nh3_removed * (1.0 - n_refund_frac),
            no3_removed * (1.0 - n_refund_frac),
        );
        state.water.alkalinity_meq_total = (state.water.alkalinity_meq_total + charge).max(0.0);

        let biomass_after_growth_g = biomass_g + nutrient_cap_g;
        let tissue_loss_g = (daily_turnover_g * day_share).min(biomass_after_growth_g);
        state.plant_guilds[index].biomass_g = biomass_after_growth_g - tissue_loss_g;
        // Particulate loss is tissue turnover. Hourly water chemistry and
        // dissolved oxygen already account for metabolic gas exchange.
        route_plant_loss_to_fine_detritus(state, tissue_loss_g);

        state.plant_guilds[index].health_index = health_after_balance(
            health_index,
            nutrient_cap_g,
            turnover_share_g,
            health_share,
            &state.process_params,
        );
        record_balance(
            guild,
            PlantBalance {
                growth_g: nutrient_cap_g,
                tissue_loss_g,
                turnover_share_g,
            },
        );
    }

    if !health_only {
        resolve_carbonate_state(&mut state.water, volume_l);
    }
}

fn health_after_balance(
    health: f64,
    growth_g: f64,
    turnover_g: f64,
    day_share: f64,
    params: &ProcessParams,
) -> f64 {
    let target = if turnover_g > 0.0 {
        growth_g / turnover_g
    } else if growth_g > 0.0 {
        1.0
    } else {
        health
    };
    let rate = params.plant_health_response_per_day;
    // Keep growth above replacement available to offset less productive
    // hours. Bound the health state after applying the balance.
    let response = -(-rate * day_share).exp_m1();
    if response == 0.0 {
        return health;
    }
    (health + (target - health) * response).clamp(0.0, 1.0)
}

fn uptake_shares(supply: [f64; 2]) -> [f64; 2] {
    let total = supply[0] + supply[1];
    if total > 0.0 {
        supply.map(|amount| amount / total)
    } else {
        [0.0; 2]
    }
}

fn plant_light_factor(state: &TankState) -> f64 {
    if !state.hardware.light.enabled {
        return 0.0;
    }

    let photoperiod_factor = (state.hardware.light.photoperiod_hours / 10.0).clamp(0.0, 1.0);
    let k = state.extinction_coefficient();
    let h = state.water_depth_above_substrate_cm();
    // Only the occupied canopy contributes to the leaf-area average. The
    // overlying water attenuates the incident light before it reaches leaves.
    let canopy_height_cm = h.min(PLANT_CANOPY_HEIGHT_CM);
    let canopy_top_light = super::light::beer_lambert_at_depth(k, h - canopy_height_cm);
    let depth_factor =
        canopy_top_light * super::light::column_average_attenuation_factor(k, canopy_height_cm);
    half_saturation(
        state.hardware.light.intensity_index * depth_factor,
        state.process_params.plant_light_half_saturation,
    ) * photoperiod_factor
}

fn habitat_factor(state: &TankState, guild: PlantGuild) -> f64 {
    match guild {
        PlantGuild::FastStem => 0.95,
        PlantGuild::RootFeedingRosette => {
            if state.substrate_layers.is_empty() {
                return 0.2;
            }

            let total_depth_cm: f64 = state
                .substrate_layers
                .iter()
                .map(|layer| layer.depth_cm)
                .sum();
            let depth_factor = (total_depth_cm / 5.0).clamp(0.0, 1.0);
            let weighted_cec = state
                .substrate_layers
                .iter()
                .map(|layer| layer.cation_exchange_capacity_index * layer.depth_cm.max(0.1))
                .sum::<f64>()
                / total_depth_cm.max(0.1);
            let active_bonus = if state
                .substrate_layers
                .iter()
                .any(|layer| matches!(layer.kind, crate::types::SubstrateKind::ActivePlanted))
            {
                0.15
            } else {
                0.0
            };

            (0.2 + (0.35 * depth_factor) + (0.3 * weighted_cec) + active_bonus).clamp(0.0, 1.0)
        }
    }
}

/// Return excess nutrients proportionally to the pools they were removed from.
fn refund_plant_nutrients(
    state: &mut TankState,
    refund_frac: f64,
    ammonia_removed: f64,
    nitrate_removed: f64,
    substrate_n_removals: &[f64],
) {
    if refund_frac > f64::EPSILON {
        state.water.ammonia_total_mg_n_total += ammonia_removed * refund_frac;
        state.water.nitrate_mg_n_total += nitrate_removed * refund_frac;
        for (layer, removed) in state.substrate_layers.iter_mut().zip(substrate_n_removals) {
            layer.nutrient_store_mg_n_total += removed * refund_frac;
        }
    }
}

/// Track the nitrogen and phosphorus withdrawals by pool for refunds.
fn remove_plant_nutrients(
    state: &mut TankState,
    n_demand_mg: f64,
    p_demand_mg: f64,
    [water_n_share, substrate_n_share]: [f64; 2],
    [water_p_share, substrate_p_share]: [f64; 2],
) -> (f64, f64, Vec<f64>, f64, Vec<f64>) {
    let water_n_target = n_demand_mg * water_n_share;
    let substrate_n_target = n_demand_mg * substrate_n_share;
    let water_p_target = p_demand_mg * water_p_share;
    let substrate_p_target = p_demand_mg * substrate_p_share;

    let (ammonia_removed, nitrate_removed) = remove_water_n(state, water_n_target);
    let water_n_removed = ammonia_removed + nitrate_removed;
    let substrate_n_removed = remove_substrate_n(
        state,
        if substrate_n_share > 0.0 {
            substrate_n_target + (water_n_target - water_n_removed).max(0.0)
        } else {
            0.0
        },
    );

    let water_p_removed = remove_water_p(state, water_p_target);
    let substrate_p_removed = remove_substrate_p(
        state,
        if substrate_p_share > 0.0 {
            substrate_p_target + (water_p_target - water_p_removed).max(0.0)
        } else {
            0.0
        },
    );

    (
        ammonia_removed,
        nitrate_removed,
        substrate_n_removed,
        water_p_removed,
        substrate_p_removed,
    )
}

/// Returns (ammonia_removed, nitrate_removed) so callers can track pool sources.
fn remove_water_n(state: &mut TankState, target_mg: f64) -> (f64, f64) {
    let ammonia_removed = state
        .water
        .ammonia_total_mg_n_total
        .min(target_mg)
        .min(state.water.alkalinity_meq_total * crate::MG_N_PER_MEQ_AMMONIA);
    state.water.ammonia_total_mg_n_total -= ammonia_removed;

    let remaining = (target_mg - ammonia_removed).max(0.0);
    let nitrate_removed = state.water.nitrate_mg_n_total.min(remaining);
    state.water.nitrate_mg_n_total -= nitrate_removed;

    (ammonia_removed, nitrate_removed)
}

fn remove_water_p(state: &mut TankState, target_mg: f64) -> f64 {
    let removed = state.water.phosphate_mg_p_total.min(target_mg);
    state.water.phosphate_mg_p_total -= removed;
    removed
}

fn remove_substrate_n(state: &mut TankState, target_mg: f64) -> Vec<f64> {
    remove_substrate_pool(state, target_mg, true)
}

fn remove_substrate_p(state: &mut TankState, target_mg: f64) -> Vec<f64> {
    remove_substrate_pool(state, target_mg, false)
}

fn remove_substrate_pool(state: &mut TankState, target_mg: f64, is_nitrogen: bool) -> Vec<f64> {
    if target_mg <= f64::EPSILON || state.substrate_layers.is_empty() {
        return Vec::new();
    }

    let weights: Vec<f64> = state
        .substrate_layers
        .iter()
        .map(|layer| {
            let store = if is_nitrogen {
                layer.nutrient_store_mg_n_total
            } else {
                layer.nutrient_store_mg_p_total
            };
            store * (0.4 + (0.6 * layer.cation_exchange_capacity_index))
        })
        .collect();
    let total_weight: f64 = weights.iter().sum();
    if total_weight <= f64::EPSILON {
        return Vec::new();
    }

    let mut removals = Vec::with_capacity(weights.len());
    for (layer, weight) in state.substrate_layers.iter_mut().zip(weights) {
        let share = target_mg * (weight / total_weight);
        let pool = if is_nitrogen {
            &mut layer.nutrient_store_mg_n_total
        } else {
            &mut layer.nutrient_store_mg_p_total
        };
        let removed = (*pool).min(share);
        *pool -= removed;
        removals.push(removed);
    }

    let mut remainder = (target_mg - removals.iter().sum::<f64>()).max(0.0);
    if remainder > f64::EPSILON {
        for (layer, removed_total) in state.substrate_layers.iter_mut().zip(&mut removals) {
            if remainder <= f64::EPSILON {
                break;
            }
            let pool = if is_nitrogen {
                &mut layer.nutrient_store_mg_n_total
            } else {
                &mut layer.nutrient_store_mg_p_total
            };
            let removed = (*pool).min(remainder);
            *pool -= removed;
            remainder -= removed;
            *removed_total += removed;
        }
    }

    removals
}

/// Route detached tissue to the same decomposition pathway as feed residue.
fn route_plant_loss_to_fine_detritus(state: &mut TankState, biomass_g: f64) {
    state.detritus.fine_detritus += crate::OrganicMass::plant(biomass_g);
}

fn half_saturation(value: f64, half_sat: f64) -> f64 {
    let half_sat = half_sat.max(f64::MIN_POSITIVE);
    (value / (value + half_sat)).clamp(0.0, 1.0)
}

fn gaussian_response(value: f64, optimum: f64, sigma: f64) -> f64 {
    let sigma = sigma.max(0.1);
    let diff = value - optimum;
    (-(diff * diff) / (2.0 * sigma * sigma))
        .exp()
        .clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{SimSeed, SubstrateLayerState};

    #[test]
    fn health_tracks_the_fraction_of_turnover_replaced() {
        let params = ProcessParams::default();
        let health = |current, growth, loss, share| {
            health_after_balance(current, growth, loss, share, &params)
        };
        assert_eq!(health(1.0, 1.0, 1.0, 1.0), 1.0);
        assert!(health(0.0, 1.0, 1.0, 1.0) > 0.0);
        assert!(health(0.8, 2.0, 1.0, 1.0) > health(0.8, 1.0, 1.0, 1.0));
        assert!(health(0.8, 0.0, 1.0, 1.0) < health(0.8, 0.5, 1.0, 1.0));
        assert!(health(0.8, 0.5, 1.0, 1.0) < 0.8);
        let half = health(0.8, 0.25, 0.5, 0.5);
        assert!((health(half, 0.25, 0.5, 0.5) - health(0.8, 0.5, 1.0, 1.0)).abs() < 1e-14);
    }

    #[test]
    fn legacy_health_stays_near_full_daily_replacement() {
        let params = crate::SaveFile::from_json(include_str!("../../tests/fixtures/schema19.json"))
            .unwrap()
            .state
            .process_params;
        for lit_hours in [2, 6, 10] {
            let mut health = 0.0;
            for _ in 0..365 {
                for hour in 0..24 {
                    let growth = if hour < lit_hours {
                        1.0 / f64::from(lit_hours)
                    } else {
                        0.0
                    };
                    health = health_after_balance(health, growth, 1.0 / 24.0, 1.0 / 24.0, &params);
                }
            }
            assert!(health > 0.94, "{lit_hours} lit hours: {health}");
        }
    }

    #[test]
    fn dark_non_turnover_hour_changes_only_health() {
        let mut state = TankState::new(SimSeed(42));
        state.plant_guilds[0].guild = PlantGuild::RootFeedingRosette;
        state.plant_guilds[0].habitat_index = 0.9;
        state.substrate_layers[0].o2_penetration_depth_cm = 0.1;
        let before = state.clone();
        let mut carbon = ProducerCarbonBudget::default();
        step_hourly_plants(&mut state, 0.0, false, &mut carbon, |_, _| {});
        for (plant, original) in state.plant_guilds.iter_mut().zip(&before.plant_guilds) {
            assert!(plant.health_index < original.health_index);
            plant.health_index = original.health_index;
        }
        assert!(
            state == before,
            "dark plant step changed state outside health"
        );
        assert_eq!(carbon, ProducerCarbonBudget::default());
    }

    #[test]
    fn health_and_turnover_share_cover_one_day_when_light_changes() {
        let run = |changes: &[(u8, f64, f64, bool)]| {
            let mut state = TankState::new(SimSeed(42));
            state.plant_guilds.truncate(1);
            // Hold growth at zero to isolate the time charged to the deficit.
            state.process_params.plant_max_growth_rate_fast_stem_per_day = 0.0;
            state.hardware.light.photoperiod_hours = 10.0;
            let initial_health = state.plant_guilds[0].health_index;
            let params = &state.process_params;
            let rate = params.plant_health_response_per_day;
            let one_day_loss = initial_health * -(-rate).exp_m1();
            let mass = state.plant_guilds[0].biomass_g;
            let expected_turnover = |hour: u8| {
                let health = initial_health * (-rate * f64::from(hour) / 24.0).exp();
                mass * (params.plant_respiration_fraction_per_day
                    + params.plant_senescence_fraction_per_day * (1.0 + 0.5 * (1.0 - health)))
            };
            let expected_charge = (0..24).map(expected_turnover).sum::<f64>() / 24.0;
            let expected_loss = expected_turnover(23);
            let mut turnover_g = 0.0;
            for hour in 0..24 {
                let light = &mut state.hardware.light;
                if let Some(&(_, period, intensity, enabled)) =
                    changes.iter().find(|change| change.0 == hour)
                {
                    light.photoperiod_hours = period;
                    light.intensity_index = intensity;
                    light.enabled = enabled;
                }
                let fraction = if light.enabled {
                    crate::systems::light::hourly_light_fraction(hour, light.photoperiod_hours)
                } else {
                    0.0
                };
                let mut carbon = tracked_carbon_pools_mg_c(&state);
                step_hourly_plants(
                    &mut state,
                    fraction,
                    hour == 23,
                    &mut carbon,
                    |_, balance| {
                        turnover_g += balance.turnover_share_g;
                    },
                );
            }
            let health_loss = initial_health - state.plant_guilds[0].health_index;
            assert!(
                (health_loss - one_day_loss).abs() < 1e-12,
                "{health_loss} vs {one_day_loss}"
            );
            assert!((turnover_g - expected_charge).abs() < 1e-12);
            assert!((mass - state.plant_guilds[0].biomass_g - expected_loss).abs() < 1e-12);
        };
        run(&[]);
        run(&[(19, 0.0, 0.4, false)]);
        run(&[(0, 0.0, 0.0, false), (19, 10.0, 0.7, true)]);
        run(&[
            (8, 7.5, 0.3, true),
            (11, 0.0, 0.0, false),
            (13, 12.0, 0.8, true),
        ]);
    }

    #[test]
    fn rosette_turnover_approaches_unanchored_rate_as_bed_depth_goes_to_zero() {
        let mut bare = TankState::new(SimSeed(42));
        bare.hardware.light.enabled = false;
        bare.plant_guilds.truncate(1);
        bare.plant_guilds[0].guild = PlantGuild::RootFeedingRosette;
        bare.plant_guilds[0].water_column_uptake_bias = None;
        bare.plant_guilds[0].substrate_uptake_bias = None;
        let plant = &bare.plant_guilds[0];
        let params = &bare.process_params;
        let shoot_loss = plant.biomass_g * params.plant_respiration_fraction_per_day;
        let leaf_loss = plant.biomass_g
            * params.plant_senescence_fraction_per_day
            * (1.0 + 0.5 * (1.0 - plant.health_index));
        let substrate_share = plant.substrate_uptake_bias()
            / (plant.water_column_uptake_bias() + plant.substrate_uptake_bias());
        let unanchored_loss = shoot_loss + leaf_loss;
        bare.substrate_layers.clear();
        let loss = |mut state: TankState| {
            let before = state.plant_guilds[0].biomass_g;
            step_daily_plants(&mut state);
            before - state.plant_guilds[0].biomass_g
        };
        assert!((loss(bare.clone()) - unanchored_loss).abs() < 1e-12);
        bare.substrate_layers.push(SubstrateLayerState {
            depth_cm: 1e-6,
            ..Default::default()
        });
        for (depth, support) in [
            (1e-6, 1e-6 / 3.0),
            (0.5, 1.0 / 6.0),
            (1.0, 1.0 / 3.0),
            (2.0, 2.0 / 3.0),
            (5.0, 1.0),
        ] {
            bare.substrate_layers[0].depth_cm = depth;
            let habitat = habitat_factor(&bare, PlantGuild::RootFeedingRosette);
            let anchored = support * (substrate_share * habitat / 0.65).min(1.0);
            let expected = unanchored_loss - anchored * (shoot_loss + 0.3 * leaf_loss);
            assert!((loss(bare.clone()) - expected).abs() < 1e-12, "{depth} cm");
        }
    }

    #[test]
    fn rosette_can_replace_spent_root_nitrogen_with_water_column_nitrogen() {
        let mut state = TankState::new(SimSeed(42));
        state.plant_guilds.truncate(1);
        let rosette = &mut state.plant_guilds[0];
        rosette.guild = PlantGuild::RootFeedingRosette;
        rosette.water_column_uptake_bias = Some(0.25);
        rosette.substrate_uptake_bias = Some(0.75);
        let before_biomass = rosette.biomass_g;
        for layer in &mut state.substrate_layers {
            layer.nutrient_store_mg_n_total = 0.0;
        }
        state.water.ammonia_total_mg_n_total = 0.0;
        state.water.nitrate_mg_n_total = 10.0;
        state.water.phosphate_mg_p_total = 2.0;
        let mut carbon = tracked_carbon_pools_mg_c(&state);
        step_plants(&mut state, 1.0, 0.0, 1.0, carbon, &mut carbon, |_, _| {});
        let growth = state.plant_guilds[0].biomass_g - before_biomass;
        assert!(
            growth > 0.005,
            "rosette grew only {growth} g with nitrate available"
        );
        assert!(
            (10.0 - state.water.nitrate_mg_n_total - PLANT_N_MG_PER_G_BIOMASS * growth).abs()
                < 1e-10
        );
    }

    #[test]
    fn carbon_limited_rosette_returns_phosphorus_to_each_source() {
        let mut state = TankState::new(SimSeed(42));
        state.plant_guilds.truncate(1);
        state.plant_guilds[0].guild = PlantGuild::RootFeedingRosette;
        state.water.nitrate_mg_n_total = 2.0;
        state.water.phosphate_mg_p_total = 0.5;
        state.plant_guilds[0].water_column_uptake_bias = Some(0.25);
        state.plant_guilds[0].substrate_uptake_bias = Some(0.75);
        state.substrate_layers[0].nutrient_store_mg_p_total = 3.0;
        state.substrate_layers.push(SubstrateLayerState {
            nutrient_store_mg_p_total: 1.0,
            ..Default::default()
        });
        let before_water = state.water.phosphate_mg_p_total;
        let before_layers = state.substrate_layers.clone();

        // DIC gives positive potential growth, but the shared hourly carbon
        // supply has already been spent on other producers.
        let initial_carbon = tracked_carbon_pools_mg_c(&state);
        step_plants(
            &mut state,
            1.0,
            0.0,
            1.0,
            initial_carbon,
            &mut ProducerCarbonBudget::default(),
            |_, _| {},
        );

        assert!((state.water.phosphate_mg_p_total - before_water).abs() < 1e-12);
        for (after, before) in state.substrate_layers.iter().zip(before_layers) {
            assert!(
                (after.nutrient_store_mg_p_total - before.nutrient_store_mg_p_total).abs() < 1e-12
            );
        }
    }
}
