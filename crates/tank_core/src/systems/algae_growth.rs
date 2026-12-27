use crate::{
    systems::chemistry::{
        consume_producer_carbon, resolve_carbonate_state, tracked_carbon_pools_mg_c,
        ProducerCarbonBudget,
    },
    systems::events,
    systems::plant_growth::bicarbonate_ph_taper,
    types::{
        algae_carbon_mg, find_habitat,
        glass::{algae_surfaces, store_algae, Surface},
        TankState, ALGAE_N_MG_PER_G_BIOMASS,
    },
};

/// Free CO₂ at which drifting algae grow at half their full rate, mg C/L (5 µM).
///
/// The middle, by ratio, of 2 to 12.7 µM for small algae of acid lakes (Diaz and Maberly 2009). They
/// take nothing else here, though most kinds can use bicarbonate.
const DRIFTING_HALF_SATURATION_C_MG_C_PER_L: f64 = 0.06;
/// Carbon, as CO₂, at which attached algae grow at half their full rate, mg C/L (17 µM).
///
/// A choice between two kinds that make up such growth: 2 to 12.7 µM for small algae of acid lakes
/// (Diaz and Maberly 2009) and 25 to 40 µM for *Cladophora* and two other plants of a stream (Raven et
/// al. 1982, for photosynthesis).
const ATTACHED_HALF_SATURATION_C_MG_C_PER_L: f64 = 0.2;
/// What bicarbonate is worth to attached algae beside CO₂. *Cladophora* can use it. That it is worth
/// as much as to stem plants (`plant_bicarbonate_efficiency_fast_stem`) is a choice.
const ATTACHED_BICARBONATE_EFFICIENCY: f64 = 0.25;

/// Daily algae growth step for both suspended (planktonic) and periphyton
/// (surface-attached) pools.
///
/// # Interactions modelled
///
/// Growth is the product of independent limitation factors (Monod kinetics
/// with Liebig's Law of the Minimum for nutrients):
///
/// - **Light**: combined photoperiod duration and hardware intensity through
///   a half-saturation curve.  Plants compete for the same light via a
///   shading term that reduces available light as crowding increases.
/// - **Nutrients (N, P)**: dissolved inorganic nitrogen (TAN + NO₃⁻) and
///   phosphorus (PO₄³⁻) each produce a Monod limitation factor; the
///   minimum of the two applies (Liebig's Law).  All half-saturation
///   constants are expressed in mg-element / L (concentration-based).
/// - **Temperature**: a Gaussian response centred on an optimum, with a
///   configurable sigma controlling the breadth of the thermal window.
/// - **Carbon**: DIC availability caps realised growth after gross growth
///   is computed (post-hoc nutrient cap), ensuring carbon mass balance.
///
/// # Light attenuation
///
/// Light available to algae is attenuated by depth and turbidity using
/// Beer-Lambert: I(z) = I₀ × exp(−k×z).  The extinction coefficient k
/// combines pure-water PAR absorption, suspended algae self-shading,
/// dissolved organic carbon (tannins), and fine detritus.  Suspended
/// algae use the column-average PAR; this creates a self-shading feedback
/// where denser blooms reduce their own light supply.
///
/// # Intentionally abstracted
///
/// - Planktonic and periphyton algae still share nutrient and temperature
///   limitation factors, but periphyton now uses habitat-specific light
///   exposure and carrying capacity while nutrient access remains bulk-water.
/// - P cycling is not fully closed; the model over-indexes on N limitation.
///   This is acceptable until the P cycle is closed in a later phase.
/// - The engine apportions growth to lit hours. Algae share the hour's carbon
///   with the plants and slow down as it runs short. Attached ones also use
///   bicarbonate in the way of stem plants.
pub fn step_daily_algae(state: &mut TankState) {
    let mut carbon = tracked_carbon_pools_mg_c(state);
    let pace = Pace::of(state, 1.0);
    step_algae(state, pace, 1.0, &mut carbon);
}

pub(crate) fn step_hourly_algae(
    state: &mut TankState,
    pace: Pace,
    daily: bool,
    carbon: &mut ProducerCarbonBudget,
) {
    step_algae(state, pace, f64::from(u8::from(daily)), carbon);
}

fn step_algae(
    state: &mut TankState,
    pace: Pace,
    day_share: f64,
    carbon: &mut ProducerCarbonBudget,
) {
    let concentrations = state.concentrations();
    let volume_l = concentrations.volume_l();
    if volume_l <= f64::EPSILON {
        return;
    }
    let previous_nuisance_index = state.algae.nuisance_index;
    let attached_expected = pace.attached_carbon_wanted_mg_c(state, carbon);

    let microfauna_grazing = (state.microfauna.population_index
        * (0.3 + 0.7 * state.microfauna.grazing_pressure_index))
        .clamp(0.0, 1.0);

    let suspended_gross_growth_g = pace.suspended_growth_g(state, carbon);
    let suspended_respiration_g = state.algae.suspended_biomass_g
        * state.process_params.algae_respiration_fraction_per_day
        * day_share;
    let suspended_grazing_g =
        state.algae.suspended_biomass_g * 0.03 * microfauna_grazing * day_share;
    let (susp_nh3_removed, susp_no3_removed, susp_p_removed) = consume_algae_nutrients(
        state,
        suspended_gross_growth_g * ALGAE_N_MG_PER_G_BIOMASS,
        suspended_gross_growth_g * crate::ALGAE_P_MG_PER_G_BIOMASS,
    );
    let susp_n_removed = susp_nh3_removed + susp_no3_removed;
    let susp_n_demand = suspended_gross_growth_g * ALGAE_N_MG_PER_G_BIOMASS;
    let susp_p_demand = suspended_gross_growth_g * crate::ALGAE_P_MG_PER_G_BIOMASS;
    let susp_cap_frac = if suspended_gross_growth_g > f64::EPSILON {
        let n_frac = if susp_n_demand > f64::EPSILON {
            susp_n_removed / susp_n_demand
        } else {
            1.0
        };
        let p_frac = if susp_p_demand > f64::EPSILON {
            susp_p_removed / susp_p_demand
        } else {
            1.0
        };
        let charge =
            super::chemistry::nitrogen_uptake_alkalinity_meq(susp_nh3_removed, susp_no3_removed);
        let c_frac = carbon.claim(
            0.0,
            algae_carbon_mg(suspended_gross_growth_g),
            charge / n_frac.max(f64::EPSILON),
        );
        n_frac.min(p_frac).min(c_frac)
    } else {
        0.0
    };
    let susp_cap = suspended_gross_growth_g * susp_cap_frac;
    // Refund only the non-limiting nutrient's excess.
    let susp_n_used = susp_n_demand * susp_cap_frac;
    let susp_p_used = susp_p_demand * susp_cap_frac;
    let susp_n_refund = (susp_n_removed - susp_n_used).max(0.0);
    let susp_p_refund = (susp_p_removed - susp_p_used).max(0.0);
    // Split N refund proportionally across ammonia/nitrate.
    let susp_n_frac = if susp_n_removed > f64::EPSILON {
        susp_n_refund / susp_n_removed
    } else {
        0.0
    };
    refund_algae_nutrients(
        state,
        susp_nh3_removed * susp_n_frac,
        susp_no3_removed * susp_n_frac,
        susp_p_refund,
    );
    let charge = super::chemistry::nitrogen_uptake_alkalinity_meq(
        susp_nh3_removed * (1.0 - susp_n_frac),
        susp_no3_removed * (1.0 - susp_n_frac),
    );
    consume_producer_carbon(state, carbon, algae_carbon_mg(susp_cap), charge);
    let suspended_available_after_growth_g = (state.algae.suspended_biomass_g + susp_cap).max(0.0);
    let suspended_realized_loss_g = (suspended_respiration_g + suspended_grazing_g)
        .max(0.0)
        .min(suspended_available_after_growth_g);
    let suspended_new_g = (suspended_available_after_growth_g - suspended_realized_loss_g).max(0.0);
    state.algae.suspended_biomass_g = suspended_new_g;
    // Daily algae-loss fractions are modeled as particulate turnover here;
    // the separate hourly chemistry/DO passes own explicit respiration.
    route_algae_loss_to_fine_detritus(state, suspended_realized_loss_g);

    // ── Habitat-based periphyton growth ────────────────────────────────────
    //
    // Each habitat independently computes periphyton capacity, growth, loss,
    // and excess shedding. The habitat registry provides colonizable area and
    // light exposure; nutrients and temperature are shared (well-mixed water).
    // Dedicated shrimp and microfauna feeding passes later in the tick remove
    // periphyton with habitat-aware accessibility weighting.
    let capacity_g_per_m2 = state.process_params.periphyton_capacity_g_per_m2;
    let respiration_frac = state.process_params.algae_respiration_fraction_per_day;

    // Attached algae slow down by the carbon that plants and drifting algae have left in this hour.
    let bicarbonate_access = attached_bicarbonate_access(carbon);
    let attached_rate = pace.attached_rate(state, carbon, bicarbonate_access);
    // So they share by what they want now, not by what they wanted before the others drew.
    let attached_wanted = pace.attached_carbon_wanted_mg_c(state, carbon);
    carbon.replace_expected(attached_expected, attached_wanted);

    // Aggregate accumulators across all habitats.
    let mut total_periphyton_loss_g = 0.0_f64;
    let mut total_periphyton_capacity_g = 0.0_f64;

    let mut surfaces = pace.surfaces;

    // The panes and the hardscape draw on the water as one surface, in proportion to their growth,
    // so that none of them is served first when nutrients run out.
    for group in surfaces.chunk_by_mut(one_group) {
        let group_area_m2 = group_area_m2(group);
        let mut gross_growth_g = 0.0;
        let mut habitats = Vec::with_capacity(group.len());
        for surface in group {
            let Some(growth_g) = attached_growth_g(state, surface, group_area_m2, attached_rate)
            else {
                continue;
            };
            let current_g = surface.algae_g;
            let habitat_capacity_g = surface.area_m2.max(0.0) * capacity_g_per_m2;
            total_periphyton_capacity_g += habitat_capacity_g;

            gross_growth_g += growth_g;
            habitats.push((surface, current_g, habitat_capacity_g, growth_g));
        }

        // Nutrient consumption for the group's growth.
        let (hab_nh3_removed, hab_no3_removed, hab_p_removed) = consume_algae_nutrients(
            state,
            gross_growth_g * ALGAE_N_MG_PER_G_BIOMASS,
            gross_growth_g * crate::ALGAE_P_MG_PER_G_BIOMASS,
        );
        let hab_n_removed = hab_nh3_removed + hab_no3_removed;
        let hab_n_demand = gross_growth_g * ALGAE_N_MG_PER_G_BIOMASS;
        let hab_p_demand = gross_growth_g * crate::ALGAE_P_MG_PER_G_BIOMASS;
        let cap_frac = if gross_growth_g > f64::EPSILON {
            let n_frac = if hab_n_demand > f64::EPSILON {
                hab_n_removed / hab_n_demand
            } else {
                1.0
            };
            let p_frac = if hab_p_demand > f64::EPSILON {
                hab_p_removed / hab_p_demand
            } else {
                1.0
            };
            let charge =
                super::chemistry::nitrogen_uptake_alkalinity_meq(hab_nh3_removed, hab_no3_removed);
            let c_frac = carbon.claim(
                bicarbonate_access,
                algae_carbon_mg(gross_growth_g),
                charge / n_frac.max(f64::EPSILON),
            );
            n_frac.min(p_frac).min(c_frac)
        } else {
            0.0
        };
        let realized_growth_g = gross_growth_g * cap_frac;

        // Refund excess nutrients.
        let n_used = hab_n_demand * cap_frac;
        let p_used = hab_p_demand * cap_frac;
        let n_refund = (hab_n_removed - n_used).max(0.0);
        let p_refund = (hab_p_removed - p_used).max(0.0);
        let n_frac = if hab_n_removed > f64::EPSILON {
            n_refund / hab_n_removed
        } else {
            0.0
        };
        refund_algae_nutrients(
            state,
            hab_nh3_removed * n_frac,
            hab_no3_removed * n_frac,
            p_refund,
        );
        let charge = super::chemistry::nitrogen_uptake_alkalinity_meq(
            hab_nh3_removed * (1.0 - n_frac),
            hab_no3_removed * (1.0 - n_frac),
        );
        consume_producer_carbon(state, carbon, algae_carbon_mg(realized_growth_g), charge);

        for (surface, current_g, habitat_capacity_g, growth_g) in habitats {
            let respiration_g = current_g * respiration_frac * day_share;
            let grazing_g = current_g * 0.06 * microfauna_grazing * day_share;
            let available_after_growth = (current_g + growth_g * cap_frac).max(0.0);
            let realized_loss_g = (respiration_g + grazing_g)
                .max(0.0)
                .min(available_after_growth);
            let post_loss_g = (available_after_growth - realized_loss_g).max(0.0);
            let excess_g = (post_loss_g - habitat_capacity_g).max(0.0) * day_share;
            let new_g = (post_loss_g - excess_g).max(0.0);

            total_periphyton_loss_g += realized_loss_g + excess_g;
            surface.algae_g = new_g;
        }
    }

    store_algae(
        &mut state.algae.periphyton_by_habitat,
        &mut state.glass_patches,
        &surfaces,
    );
    // Sync total from per-habitat pools.
    state.algae.sync_periphyton_total();
    route_algae_loss_to_fine_detritus(state, total_periphyton_loss_g);

    let suspended_pressure = (state.algae.suspended_biomass_g / volume_l)
        / state
            .process_params
            .algae_bloom_threshold_g_per_l
            .max(f64::MIN_POSITIVE);
    let periphyton_capacity_g = total_periphyton_capacity_g;
    let periphyton_pressure = if periphyton_capacity_g <= f64::EPSILON {
        0.0
    } else {
        state.algae.periphyton_biomass_g / periphyton_capacity_g
    };
    state.algae.nuisance_index =
        (0.55 * suspended_pressure + 0.45 * periphyton_pressure).clamp(0.0, 1.0);

    events::emit_daily_algae_events(state, previous_nuisance_index, periphyton_capacity_g);
    resolve_carbonate_state(&mut state.water, volume_l);
}

/// How fast algae grow by the light, the warmth and the nutrients at the start of a step.
pub(crate) struct Pace {
    /// Growth of drifting algae in a step at a rate of 1.
    suspended_growth_g: f64,
    /// Share of a day's full growth that shade by plants and warmth allow attached algae, before their
    /// own light, nutrients and carbon.
    shade_and_warmth: f64,
    nutrient_factor: f64,
    /// A pane that was cleaned in part counts as one surface per patch, for growth bends with how
    /// thick it lies.
    surfaces: Vec<Surface>,
    /// What all surfaces together would grow in a step at a rate of 1, each by itself.
    attached_growth_g: f64,
}

impl Pace {
    pub(crate) fn of(state: &TankState, lit_share: f64) -> Self {
        // Plant shading reduces available light in proportion to average crowding, by up to 70%.
        let plant_shading = (1.0
            - state
                .plant_guilds
                .iter()
                .map(|plant| plant.crowding_index)
                .sum::<f64>()
                / state.plant_guilds.len().max(1) as f64
                * 0.7)
            .clamp(0.2, 1.0);
        let shade_and_warmth = if lit_share == 0.0 {
            0.0
        } else {
            lit_share
                * plant_shading
                * gaussian_response(
                    state.water.temperature_c,
                    state.process_params.algae_temp_optimum_c,
                    state.process_params.algae_temp_sigma_c,
                )
        };
        // Dissolved inorganic nitrogen = TAN + NO₃⁻ (mg N / L), phosphorus = PO₄³⁻ (mg P / L).
        // Liebig's Law: the more limiting nutrient sets the factor.
        let water = state.concentrations();
        let nutrient_factor = half_saturation(
            water.tan_mg_n_per_l() + water.nitrate_mg_n_per_l(),
            state.process_params.algae_half_saturation_n_mg_n_per_l,
        )
        .min(half_saturation(
            water.phosphate_mg_p_per_l(),
            state.process_params.algae_half_saturation_p_mg_p_per_l,
        ));
        let suspended_growth_g = if shade_and_warmth == 0.0 {
            0.0
        } else {
            let seed_g = 0.02 * state.water_volume_l() / 10.0;
            state.algae.suspended_biomass_g.max(seed_g)
                * state.process_params.algae_max_growth_rate_per_day
                * algae_light_factor(state)
                * shade_and_warmth
        };
        let surfaces = algae_surfaces(
            &state.algae.periphyton_by_habitat,
            &state.glass_patches,
            &state.habitat_registry,
        );
        let attached_growth_g = if shade_and_warmth == 0.0 {
            0.0
        } else {
            surfaces
                .chunk_by(one_group)
                .map(|group| {
                    let area_m2 = group_area_m2(group);
                    group
                        .iter()
                        .filter_map(|surface| attached_growth_g(state, surface, area_m2, 1.0))
                        .sum::<f64>()
                })
                .sum()
        };
        Self {
            suspended_growth_g,
            shade_and_warmth,
            nutrient_factor,
            surfaces,
            attached_growth_g,
        }
    }

    fn suspended_growth_g(&self, state: &TankState, carbon: &ProducerCarbonBudget) -> f64 {
        let carbon_factor = half_saturation(
            carbon.co2_aq_mg_c / state.water_volume_l(),
            DRIFTING_HALF_SATURATION_C_MG_C_PER_L,
        );
        self.suspended_growth_g * self.nutrient_factor.min(carbon_factor)
    }

    fn attached_rate(
        &self,
        state: &TankState,
        carbon: &ProducerCarbonBudget,
        bicarbonate_access: f64,
    ) -> f64 {
        let carbon_factor = half_saturation(
            carbon.accessible_mg_c(bicarbonate_access) / state.water_volume_l(),
            ATTACHED_HALF_SATURATION_C_MG_C_PER_L,
        );
        state.process_params.periphyton_max_growth_rate_per_day
            * self.shade_and_warmth
            * self.nutrient_factor.min(carbon_factor)
    }

    /// Carbon that all algae would take if nobody else drew on the water, mg C.
    pub(crate) fn carbon_wanted_mg_c(
        &self,
        state: &TankState,
        carbon: &ProducerCarbonBudget,
    ) -> f64 {
        carbon.attainable_mg_c(0.0, algae_carbon_mg(self.suspended_growth_g(state, carbon)))
            + self.attached_carbon_wanted_mg_c(state, carbon)
    }

    fn attached_carbon_wanted_mg_c(&self, state: &TankState, carbon: &ProducerCarbonBudget) -> f64 {
        let access = attached_bicarbonate_access(carbon);
        let rate = self.attached_rate(state, carbon, access);
        carbon.attainable_mg_c(access, algae_carbon_mg(rate * self.attached_growth_g))
    }
}

/// The panes and the hardscape grow as one group, every other surface by itself.
fn one_group(a: &Surface, b: &Surface) -> bool {
    a.kind.is_hard() && b.kind.is_hard()
}

fn group_area_m2(group: &[Surface]) -> f64 {
    group.iter().map(|surface| surface.area_m2).sum()
}

fn attached_bicarbonate_access(carbon: &ProducerCarbonBudget) -> f64 {
    ATTACHED_BICARBONATE_EFFICIENCY * bicarbonate_ph_taper(carbon.equilibrium_ph)
}

/// Growth on one surface at `rate`, by its own light and by the room that is left on it. None for a
/// surface that the tank does not have.
fn attached_growth_g(
    state: &TankState,
    surface: &Surface,
    group_area_m2: f64,
    rate: f64,
) -> Option<f64> {
    let habitat = find_habitat(&state.habitat_registry, surface.kind)?;
    // The habitat's structural light exposure replaces the column average of drifting algae.
    let light_factor = half_saturation(
        habitat.light_exposure * (state.hardware.light.photoperiod_hours / 9.0).clamp(0.0, 1.0),
        state.process_params.algae_light_half_saturation,
    );
    let area_m2 = surface.area_m2.max(0.0);
    let capacity_g = area_m2 * state.process_params.periphyton_capacity_g_per_m2;
    let room = if capacity_g <= f64::EPSILON {
        0.0
    } else {
        (1.0 - surface.algae_g / capacity_g).clamp(0.0, 1.0)
    };
    // Spores settle on at least 10 cm² of a group, which its members share by area.
    let seeded_m2 = area_m2.max(0.001 * area_m2 / group_area_m2.max(f64::MIN_POSITIVE));
    Some(surface.algae_g.max(0.01 * seeded_m2) * rate * light_factor * room)
}

/// Compute the effective light limitation factor for algae growth.
///
/// Combines three dimensionless drivers into a single [0, 1] factor:
/// 1. **Photoperiod**: hours of light per day normalised to a 9-hour
///    reference (longer days → more growth, capped at 1.0).
/// 2. **Intensity**: hardware light intensity index (0–1).
/// 3. **Depth/turbidity attenuation**: Beer-Lambert column-average factor
///    that reduces effective PAR in deeper or more turbid water.
///
/// The product of these three is the effective light dose; a
/// half-saturation curve then converts it to a limitation factor.
fn algae_light_factor(state: &TankState) -> f64 {
    if !state.hardware.light.enabled {
        return 0.0;
    }

    let photoperiod_factor = (state.hardware.light.photoperiod_hours / 9.0).clamp(0.0, 1.0);
    let k = state.extinction_coefficient();
    let h = state.water_depth_above_substrate_cm();
    let depth_factor = super::light::column_average_attenuation_factor(k, h);
    half_saturation(
        state.hardware.light.intensity_index * photoperiod_factor * depth_factor,
        state.process_params.algae_light_half_saturation,
    )
}

fn refund_algae_nutrients(
    state: &mut TankState,
    ammonia_refund_mg: f64,
    nitrate_refund_mg: f64,
    p_refund_mg: f64,
) {
    if ammonia_refund_mg > f64::EPSILON {
        state.water.ammonia_total_mg_n_total += ammonia_refund_mg;
    }
    if nitrate_refund_mg > f64::EPSILON {
        state.water.nitrate_mg_n_total += nitrate_refund_mg;
    }
    state.water.phosphate_mg_p_total += p_refund_mg;
}

/// Returns (ammonia_removed, nitrate_removed, phosphate_removed) so
/// refunds can go back to the correct nitrogen pool.
fn consume_algae_nutrients(
    state: &mut TankState,
    n_demand_mg: f64,
    p_demand_mg: f64,
) -> (f64, f64, f64) {
    let ammonia_removed = state
        .water
        .ammonia_total_mg_n_total
        .min(n_demand_mg * 0.6)
        .min(state.water.alkalinity_meq_total * crate::MG_N_PER_MEQ_AMMONIA);
    state.water.ammonia_total_mg_n_total -= ammonia_removed;

    let remaining_n = (n_demand_mg - ammonia_removed).max(0.0);
    let nitrate_removed = state.water.nitrate_mg_n_total.min(remaining_n);
    state.water.nitrate_mg_n_total -= nitrate_removed;

    let phosphate_removed = state.water.phosphate_mg_p_total.min(p_demand_mg);
    state.water.phosphate_mg_p_total -= phosphate_removed;

    (ammonia_removed, nitrate_removed, phosphate_removed)
}

/// C7 death/senescence interface for algae: respiration, microfauna
/// grazing, and excess shedding all enter fine_detritus_g_total,
/// joining feed-derived waste in the same downstream dissolution ->
/// mineralization path.  See docs/MASS_FLOW.md, section 9.
fn route_algae_loss_to_fine_detritus(state: &mut TankState, biomass_g: f64) {
    state.detritus.fine_detritus += crate::OrganicMass::algae(biomass_g);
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
