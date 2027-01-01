use crate::systems::chemistry::{resolve_carbonate_state, Headroom};
use crate::systems::shared_carbon::{share_carbon, Background, Taker};
use crate::types::habitat::light_in_moss;
use crate::types::{
    plant_carbon_mg, PlantGuild, PlantGuildState, ProcessParams, TankState, FULL_PLANT_TISSUE,
    LEAST_PLANT_TISSUE, PLANT_N_MG_PER_G_BIOMASS,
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
/// What leaves and roots find goes into the tissue, and growth follows what the tissue holds (Droop). A plant
/// that finds little thins its nitrogen and phosphorus over more mass before growth ends.
///
/// Half-saturation constants are concentration-based:
///   - Water-column Ks: mg nutrient / L  (volumetric)
///   - Substrate Ks:    mg nutrient / m²  (areal density)
pub fn step_daily_plants(state: &mut TankState) {
    let mut canopy = Canopy::of(state, 1.0);
    let mut headroom = share_carbon(state, &mut canopy.takers(), Background::default()).headroom;
    step_plants(state, &canopy, 1.0, 1.0, &mut headroom, |_, _| {});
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
// Moss, by what docs/REALISM_M48.md names as its sources.
/// 0.049 a day net in temporary immersion (Taxiphyllum barbieri or Leptodictyum riparium), and what dies.
const MOSS_MAX_GROWTH_PER_DAY: f64 = 0.055;
/// Derived from how much slower moss grew in flasks than in air. Water in balance with air has 0.17 mg C/L.
const MOSS_HALF_SATURATION_C_MG_C_PER_L: f64 = 0.4;
/// Most water mosses live on CO2 alone. Fontinalis was found to use a little. A choice between.
const MOSS_BICARBONATE_EFFICIENCY: f64 = 0.02;
/// Mosses live in shade. A choice, for the lamp of the model has no unit of light.
const MOSS_LIGHT_HALF_SATURATION: f64 = 0.25;
/// Keepers see it grow best near 24 °C and live from 12 to 34.
const MOSS_TEMP_OPTIMUM_C: f64 = 24.0;
const MOSS_TEMP_SIGMA_C: f64 = 5.0;
/// Light that a crowded bed takes from what stands between its plants, as it does from algae.
const CANOPY_SHADE: f64 = 0.7;

// Canopy height ceiling selected by screening against starting-tank targets.
const PLANT_CANOPY_HEIGHT_CM: f64 = 30.0;

pub(crate) fn step_hourly_plants(
    state: &mut TankState,
    canopy: &Canopy,
    daily: bool,
    headroom: &mut Headroom,
    record_balance: impl FnMut(PlantGuild, PlantBalance),
) {
    // Compare growth with one hour of turnover even when the light is off.
    step_plants(
        state,
        canopy,
        f64::from(u8::from(daily)),
        1.0 / 24.0,
        headroom,
        record_balance,
    );
}

fn guild_bicarbonate_efficiency(state: &TankState, guild: PlantGuild) -> f64 {
    match guild {
        PlantGuild::FastStem => state.process_params.plant_bicarbonate_efficiency_fast_stem,
        PlantGuild::RootFeedingRosette => {
            state
                .process_params
                .plant_bicarbonate_efficiency_root_rosette
        }
        PlantGuild::Moss => MOSS_BICARBONATE_EFFICIENCY,
    }
    .clamp(0.0, 1.0)
}

/// The plants at the start of a step.
pub(crate) struct Canopy {
    lit_share: f64,
    crowding_index: f64,
    /// Growth of each guild. None in the dark.
    guilds: Vec<GuildGrowth>,
}

#[derive(Default)]
struct GuildGrowth {
    carbon: Taker,
    /// Nitrogen and phosphorus that it finds in the step, mg.
    found_mg: [f64; 2],
    n_shares: [f64; 2],
    p_shares: [f64; 2],
}

impl Canopy {
    pub(crate) fn of(state: &TankState, lit_share: f64) -> Self {
        let crowding_index = state.derived_plant_crowding_index();
        let guilds = if lit_share == 0.0 {
            Vec::new()
        } else {
            let params = &state.process_params;
            let light_and_warmth = lit_share
                * plant_light_factor(state, 1.0, params.plant_light_half_saturation)
                * gaussian_response(
                    state.water.temperature_c,
                    params.plant_temp_optimum_c,
                    params.plant_temp_sigma_c,
                );
            let plants = state.plant_guilds.iter();
            plants
                .map(|plant| {
                    let room = match plant.guild {
                        PlantGuild::Moss => {
                            lit_share * moss_room(state, plant.biomass_g, crowding_index)
                        }
                        _ => light_and_warmth * (1.0 - crowding_index),
                    };
                    GuildGrowth::of(state, plant, room)
                })
                .collect()
        };
        Self {
            lit_share,
            crowding_index,
            guilds,
        }
    }

    pub(crate) fn takers(&mut self) -> Vec<&mut Taker> {
        self.guilds.iter_mut().map(|g| &mut g.carbon).collect()
    }
}

/// Share of its full growth that light, warmth and the free stone and wood leave to moss.
fn moss_room(state: &TankState, biomass_g: f64, crowding_index: f64) -> f64 {
    let light = light_in_moss(state, biomass_g) * (1.0 - CANOPY_SHADE * crowding_index);
    plant_light_factor(state, light, MOSS_LIGHT_HALF_SATURATION)
        * gaussian_response(
            state.water.temperature_c,
            MOSS_TEMP_OPTIMUM_C,
            MOSS_TEMP_SIGMA_C,
        )
        * (1.0 - biomass_g / state.full_moss_g()).max(0.0)
}

impl GuildGrowth {
    /// Of a guild that light, warmth and the other plants leave `room` of its full growth.
    fn of(state: &TankState, plant: &PlantGuildState, room: f64) -> Self {
        let params = &state.process_params;
        let [w_norm, s_norm] = uptake_bias(plant);

        // Water-column limitation uses volumetric concentration (mg/L).
        let chemistry = state.concentrations();
        let water_n_factor = half_saturation(
            chemistry.tan_mg_n_per_l() + chemistry.nitrate_mg_n_per_l(),
            params.plant_half_saturation_n_mg_n_per_l,
        );
        let water_p_factor = half_saturation(
            chemistry.phosphate_mg_p_per_l(),
            params.plant_half_saturation_p_mg_p_per_l,
        );
        // Substrate limitation uses areal density (mg/m²).
        let substrate_n_factor = half_saturation(
            state.substrate_n_mg_n_per_m2(),
            params.plant_half_saturation_n_substrate_mg_n_per_m2,
        );
        let substrate_p_factor = half_saturation(
            state.substrate_p_mg_p_per_m2(),
            params.plant_half_saturation_p_substrate_mg_p_per_m2,
        );
        let n_supply = [w_norm * water_n_factor, s_norm * substrate_n_factor];
        let p_supply = [w_norm * water_p_factor, s_norm * substrate_p_factor];
        let f_n = (n_supply[0] + n_supply[1]).clamp(0.0, 1.0);
        let f_p = (p_supply[0] + p_supply[1]).clamp(0.0, 1.0);
        let (max_rate, n_shares, p_shares) = match plant.guild {
            PlantGuild::FastStem => (
                params.plant_max_growth_rate_fast_stem_per_day,
                [w_norm, s_norm],
                [w_norm, s_norm],
            ),
            PlantGuild::RootFeedingRosette => (
                params.plant_max_growth_rate_root_rosette_per_day,
                uptake_shares(n_supply),
                uptake_shares(p_supply),
            ),
            PlantGuild::Moss => (MOSS_MAX_GROWTH_PER_DAY, [w_norm, s_norm], [w_norm, s_norm]),
        };
        let half_saturation_c = match plant.guild {
            PlantGuild::Moss => MOSS_HALF_SATURATION_C_MG_C_PER_L,
            _ => params.plant_half_saturation_c_mg_c_per_l,
        };
        let full_g =
            (plant.biomass_g * max_rate * room * habitat_factor(state, plant.guild)).max(0.0);
        let [full_n, full_p] = FULL_PLANT_TISSUE;
        // No more than thins the tissue to its least. That binds in a whole day at once, not in an hour.
        let tissue = plant.tissue_mg_per_g;
        let spare = [0, 1].map(|x| tissue[x] / LEAST_PLANT_TISSUE[x] - 1.0);
        let most =
            plant.biomass_g * spare[0].min(spare[1]).max(0.0) / full_g.max(f64::MIN_POSITIVE);
        Self {
            carbon: Taker {
                full_mg_c: plant_carbon_mg(full_g),
                nutrients: growth_by_tissue(tissue).min(most),
                half_saturation_mg_c_per_l: half_saturation_c.max(f64::MIN_POSITIVE),
                bicarbonate: guild_bicarbonate_efficiency(state, plant.guild),
                nitrogen: n_shares[0] * PLANT_N_MG_PER_G_BIOMASS / plant_carbon_mg(1.0),
                most_from_tan: 1.0,
                taken_mg_c: 0.0,
            },
            found_mg: [full_g * full_n * f_n, full_g * full_p * f_p],
            n_shares,
            p_shares,
        }
    }
}

/// Share of its full growth that a plant with this tissue reaches, by the element it is shorter of.
fn growth_by_tissue(tissue_mg_per_g: [f64; 2]) -> f64 {
    let of = |x: usize| {
        let least = LEAST_PLANT_TISSUE[x];
        (1.0 - least / tissue_mg_per_g[x]) / (1.0 - least / FULL_PLANT_TISSUE[x])
    };
    of(0).min(of(1)).clamp(0.0, 1.0)
}

fn step_plants(
    state: &mut TankState,
    canopy: &Canopy,
    day_share: f64,
    health_share: f64,
    headroom: &mut Headroom,
    mut record_balance: impl FnMut(PlantGuild, PlantBalance),
) {
    let volume_l = state.water_volume_l();
    let health_only = canopy.lit_share == 0.0 && day_share == 0.0;

    for index in 0..state.plant_guilds.len() {
        let guild = state.plant_guilds[index].guild;
        let biomass_g = state.plant_guilds[index].biomass_g;
        let tissue = state.plant_guilds[index].tissue_mg_per_g;
        let health_index = state.plant_guilds[index].health_index;
        let habitat_index = habitat_factor(state, guild);
        let [_, s_norm] = uptake_bias(&state.plant_guilds[index]);
        // Screened anchorage heuristic. Full depth support starts at 3 cm,
        // the shallowest packaged bed. The divisor scales habitat access.
        let rooted_fraction = match guild {
            PlantGuild::FastStem => 0.0,
            // It holds on to stone and bark.
            PlantGuild::Moss => 1.0,
            PlantGuild::RootFeedingRosette => {
                (state.substrate_depth_cm() / 3.0).clamp(0.0, 1.0)
                    * (s_norm * habitat_index / 0.65).min(1.0)
            }
        };
        let shoot_attrition =
            state.process_params.plant_respiration_fraction_per_day * (1.0 - rooted_fraction);
        let leaf_fraction = match guild {
            PlantGuild::Moss => 1.0,
            _ => 1.0 - rooted_fraction * (1.0 - ROSETTE_LEAF_MASS_FRACTION),
        };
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

        state.plant_guilds[index].crowding_index = canopy.crowding_index;
        state.plant_guilds[index].habitat_index = habitat_index;

        let dark = GuildGrowth::default();
        let growth = canopy.guilds.get(index).unwrap_or(&dark);
        let (n_shares, p_shares) = (growth.n_shares, growth.p_shares);
        let c_demand = growth.carbon.taken_mg_c;
        let realized_growth_g = c_demand / plant_carbon_mg(1.0);

        // It takes what it finds, up to full tissue.
        let [n_demand, p_demand] = [0, 1].map(|x| {
            let lacks =
                FULL_PLANT_TISSUE[x] * (biomass_g + realized_growth_g) - tissue[x] * biomass_g;
            growth.found_mg[x].min(lacks).max(0.0)
        });
        let (nh3_removed, no3_removed, sub_n_removals, water_p_removed, sub_p_removals) =
            remove_plant_nutrients(state, n_demand, p_demand, n_shares, p_shares);
        let p_removed = water_p_removed + sub_p_removals.iter().sum::<f64>();
        let n_removed = nh3_removed + no3_removed + sub_n_removals.iter().sum::<f64>();
        let charge = super::chemistry::nitrogen_uptake_alkalinity_meq(nh3_removed, no3_removed);
        // Give back what pH leaves no room for.
        let share = headroom.claim(c_demand, charge);
        let refund_frac = 1.0 - share;
        refund_plant_nutrients(
            state,
            refund_frac,
            nh3_removed,
            no3_removed,
            &sub_n_removals,
        );
        state.water.phosphate_mg_p_total += water_p_removed * refund_frac;
        for (layer, removed) in state.substrate_layers.iter_mut().zip(sub_p_removals) {
            layer.nutrient_store_mg_p_total += removed * refund_frac;
        }
        let grown_g = realized_growth_g * share;
        let c_used = plant_carbon_mg(grown_g);
        super::chemistry::consume_producer_carbon(state, headroom, c_used, charge * share);

        let biomass_after_growth_g = biomass_g + grown_g;
        let tissue_loss_g = (daily_turnover_g * day_share).min(biomass_after_growth_g);
        let plant = &mut state.plant_guilds[index];
        plant.biomass_g = biomass_after_growth_g - tissue_loss_g;
        if biomass_after_growth_g > 0.0 {
            let taken = [n_removed, p_removed];
            // Growth and uptake stay within both, so this only cuts off rounding.
            plant.tissue_mg_per_g = [0, 1].map(|x| {
                let held = tissue[x] * biomass_g + taken[x] * share;
                (held / biomass_after_growth_g).clamp(LEAST_PLANT_TISSUE[x], FULL_PLANT_TISSUE[x])
            });
        }
        // Particulate loss is tissue turnover. Hourly water chemistry and
        // dissolved oxygen already account for metabolic gas exchange.
        let lost = crate::OrganicMass::plant(tissue_loss_g, plant.tissue_mg_per_g);
        state.detritus.fine_detritus += lost;

        state.plant_guilds[index].health_index = health_after_balance(
            health_index,
            grown_g,
            turnover_share_g,
            health_share,
            &state.process_params,
        );
        record_balance(
            guild,
            PlantBalance {
                growth_g: grown_g,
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

/// Bias to the water and to the substrate, normalized so that presets that sum above 1.0 do not inflate
/// nutrient availability or anchorage. Moss has no roots, whatever a save says.
fn uptake_bias(plant: &PlantGuildState) -> [f64; 2] {
    if plant.guild == PlantGuild::Moss {
        return [1.0, 0.0];
    }
    let [water, substrate] = [
        plant.water_column_uptake_bias(),
        plant.substrate_uptake_bias(),
    ];
    let sum = (water + substrate).max(f64::MIN_POSITIVE);
    [water / sum, substrate / sum]
}

fn uptake_shares(supply: [f64; 2]) -> [f64; 2] {
    let total = supply[0] + supply[1];
    if total > 0.0 {
        supply.map(|amount| amount / total)
    } else {
        [0.0; 2]
    }
}

/// By the light that reaches a canopy, or the `share` of it that reaches the leaves in question.
fn plant_light_factor(state: &TankState, share: f64, half_sat: f64) -> f64 {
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
        state.hardware.light.intensity_index * depth_factor * share,
        half_sat,
    ) * photoperiod_factor
}

fn habitat_factor(state: &TankState, guild: PlantGuild) -> f64 {
    match guild {
        PlantGuild::FastStem => 0.95,
        PlantGuild::Moss => 1.0,
        PlantGuild::RootFeedingRosette => rosette_habitat_index(state.substrate_depth_cm()),
    }
}

/// How well a bed holds roots by its depth, by which rosettes grow and lose tissue.
///
/// What it feeds them is no part of it: that goes into the tissue, and growth follows from there. Plants on
/// sand fall short for want of nutrients (Barko and Smart 1986), and roots hold best where there is little
/// organic matter (Sand-Jensen and Møller 2014), so inert grains are no worse than soil of the same depth.
pub fn rosette_habitat_index(bed_depth_cm: f64) -> f64 {
    if bed_depth_cm <= 0.0 {
        return 0.2;
    }
    0.65 + 0.35 * (bed_depth_cm / 5.0).min(1.0)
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
    use crate::{Engine, PlayerAction, SimError, SimSeed, SimulationEngine, SubstrateLayerState};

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
    fn dark_non_turnover_hour_changes_only_health() {
        let mut state = TankState::new(SimSeed(42));
        state.plant_guilds[0].guild = PlantGuild::RootFeedingRosette;
        state.plant_guilds[0].habitat_index = 0.9;
        state.substrate_layers[0].o2_penetration_depth_cm = 0.1;
        let before = state.clone();
        let mut headroom = Headroom::default();
        let dark = Canopy::of(&state, 0.0);
        step_hourly_plants(&mut state, &dark, false, &mut headroom, |_, _| {});
        for (plant, original) in state.plant_guilds.iter_mut().zip(&before.plant_guilds) {
            assert!(plant.health_index < original.health_index);
            plant.health_index = original.health_index;
        }
        assert!(
            state == before,
            "dark plant step changed state outside health"
        );
        assert_eq!(headroom, Headroom::default());
    }

    #[test]
    fn health_and_turnover_share_cover_one_day_when_light_changes() -> Result<(), SimError> {
        let mut state = TankState::new(SimSeed(42));
        state.plant_guilds.truncate(1);
        // Hold growth at zero to isolate the time charged to turnover.
        state.process_params.plant_max_growth_rate_fast_stem_per_day = 0.0;
        let plant = &state.plant_guilds[0];
        let initial_health = plant.health_index;
        let mass = plant.biomass_g;
        let params = &state.process_params;
        let rate = params.plant_health_response_per_day;
        let expected_health = |hours| initial_health * (-rate * f64::from(hours) / 24.0).exp();
        let expected_turnover = |hour| {
            mass * (params.plant_respiration_fraction_per_day
                + params.plant_senescence_fraction_per_day
                    * (1.0 + 0.5 * (1.0 - expected_health(hour))))
        };
        let expected_charge = (0..24).map(expected_turnover).sum::<f64>() / 24.0;
        let expected_loss = expected_turnover(23);

        let mut engine = Engine::from_parts(state, vec![]);
        engine.enable_budget_tracking();
        engine.step_hours(11)?;
        engine.apply_action(PlayerAction::ChangePhotoperiod { hours: 0.0 })?;
        engine.step_hours(2)?;
        assert_eq!(engine.full_state().hardware.light.photoperiod_hours, 0.0);
        engine.apply_action(PlayerAction::ChangePhotoperiod { hours: 24.0 })?;
        engine.step_hours(11)?;
        assert_eq!(engine.full_state().hardware.light.photoperiod_hours, 24.0);

        let charged = engine
            .budget_ledger()
            .unwrap()
            .ticks
            .iter()
            .flat_map(|tick| &tick.entries)
            .filter(|entry| entry.label == "system:hourly_plants")
            .map(|entry| entry.metric("plants.stem.turnover_share_g").unwrap().value)
            .sum::<f64>();
        let plant = &engine.full_state().plant_guilds[0];
        assert!((plant.health_index - expected_health(24)).abs() < 1e-12);
        assert!((charged - expected_charge).abs() < 1e-12);
        assert!((mass - plant.biomass_g - expected_loss).abs() < 1e-12);
        Ok(())
    }

    #[test]
    fn a_day_of_growth_leaves_each_guild_its_least_tissue() {
        let mut state = TankState::new(SimSeed(42));
        state.water.ammonia_total_mg_n_total = 0.0;
        state.water.nitrate_mg_n_total = 0.0;
        state.water.dissolved_inorganic_carbon_mg_c_total *= 100.0;
        for layer in &mut state.substrate_layers {
            layer.nutrient_store_mg_n_total = 0.0;
        }
        state.process_params.plant_light_half_saturation = 0.0;
        state.process_params.plant_max_growth_rate_fast_stem_per_day = 1.0;
        state
            .process_params
            .plant_max_growth_rate_root_rosette_per_day = 1.0;
        for plant in &mut state.plant_guilds {
            plant.biomass_g = 0.5;
            plant.tissue_mg_per_g[0] = 1.05 * LEAST_PLANT_TISSUE[0];
        }
        let before = crate::total_nitrogen_mg(&state);
        step_daily_plants(&mut state);
        for plant in &state.plant_guilds {
            assert!(plant.tissue_mg_per_g[0] < 1.01 * LEAST_PLANT_TISSUE[0]);
        }
        assert!((crate::total_nitrogen_mg(&state) - before).abs() < 1e-9 * before);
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
        bare.substrate_layers.push(SubstrateLayerState::default());
        // A layer without depth is no bed.
        bare.substrate_layers[0].depth_cm = 0.0;
        assert_eq!(habitat_factor(&bare, PlantGuild::RootFeedingRosette), 0.2);
        for (depth, support) in [(0.5, 1.0 / 6.0), (5.0, 1.0)] {
            bare.substrate_layers[0].depth_cm = depth;
            let habitat = habitat_factor(&bare, PlantGuild::RootFeedingRosette);
            let anchored = support * (substrate_share * habitat / 0.65).min(1.0);
            let expected = unanchored_loss - anchored * (shoot_loss + 0.3 * leaf_loss);
            assert!((loss(bare.clone()) - expected).abs() < 1e-12, "{depth} cm");
            // Grains that feed nothing hold as well as soil.
            let mut soil = bare.clone();
            soil.substrate_layers[0].kind = crate::types::SubstrateKind::ActivePlanted;
            soil.substrate_layers[0].cation_exchange_capacity_index = 0.8;
            assert_eq!(loss(soil), loss(bare.clone()), "{depth} cm of soil");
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
        let mut day = Canopy::of(&state, 1.0);
        let mut headroom = share_carbon(&state, &mut day.takers(), Background::default()).headroom;
        step_plants(&mut state, &day, 0.0, 1.0, &mut headroom, |_, _| {});
        let growth = state.plant_guilds[0].biomass_g - before_biomass;
        assert!(
            growth > 0.005,
            "rosette grew only {growth} g with nitrate available"
        );
        let plant = &state.plant_guilds[0];
        let taken =
            plant.biomass_g * plant.tissue_mg_per_g[0] - before_biomass * PLANT_N_MG_PER_G_BIOMASS;
        assert!(taken > 0.0);
        assert!((10.0 - state.water.nitrate_mg_n_total - taken).abs() < 1e-10);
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
        let mut day = Canopy::of(&state, 1.0);
        share_carbon(&state, &mut day.takers(), Background::default());
        assert!(day.guilds[0].carbon.taken_mg_c > 0.0);
        let mut spent = Headroom::default();
        step_plants(&mut state, &day, 0.0, 1.0, &mut spent, |_, _| {});

        assert!((state.water.phosphate_mg_p_total - before_water).abs() < 1e-12);
        for (after, before) in state.substrate_layers.iter().zip(before_layers) {
            assert!(
                (after.nutrient_store_mg_p_total - before.nutrient_store_mg_p_total).abs() < 1e-12
            );
        }
    }
}
