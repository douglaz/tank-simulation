use crate::systems::chemistry::{
    alkalinity_meq_at_ph, bicarbonate_mass_upper_bound_mg, resolve_carbonate_state,
    CARBONATE_PH_MAX,
};
use crate::systems::microfauna::{
    microfauna_periphyton_accessibility, MICROFAUNA_DETRITUS_DAILY_FRACTION,
    MICROFAUNA_O2_PER_MG_C_RESPIRED,
};
use crate::types::{
    algae_carbon_mg, compute_habitat_registry, find_habitat, HabitatEntry, HabitatKind, PlantGuild,
    SoilAcidity, TankState, WaterState,
};
use crate::MG_N_PER_MEQ_AMMONIA;

/// Free-water O₂ diffusion coefficient at 20 °C (cm²/s).
///
/// Temperature dependence is approximated linearly: +1.5 %/°C above 20 °C.
/// Source: Broecker & Peng, *Tracers in the Sea*, 1982.
const D_O2_FREE_20C_CM2_PER_S: f64 = 2.0e-5;
const SECONDS_PER_DAY: f64 = 86_400.0;

/// Minimum volumetric O₂ consumption rate (mg O₂ cm⁻³ s⁻¹) to avoid
/// division-by-zero in the Bouldin penetration model. When biological
/// demand is below this floor the entire substrate is treated as oxic.
const MIN_R_TOTAL_MG_PER_CM3_PER_S: f64 = 1e-12;
/// Fraction of the background BOD rate used as a first-pass proxy for
/// substrate-side root respiration from active rooted biomass.
const ROOT_RESPIRATION_SUBSTRATE_DEMAND_FRACTION: f64 = 0.1;

/// Inspectable breakdown of the substrate O₂ penetration calculation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SubstrateOxygenationBreakdown {
    pub base_penetration_cm: f64,
    pub root_oxygenation_bonus_cm: f64,
    pub effective_penetration_cm: f64,
    pub active_root_biomass_g: f64,
}

impl SubstrateOxygenationBreakdown {
    const fn zero() -> Self {
        Self {
            base_penetration_cm: 0.0,
            root_oxygenation_bonus_cm: 0.0,
            effective_penetration_cm: 0.0,
            active_root_biomass_g: 0.0,
        }
    }
}

/// Update `o2_penetration_depth_cm` on every substrate layer from the
/// Bouldin (1968) one-dimensional steady-state diffusion model:
///
///   z = sqrt(2 × D_eff × \[O₂\]_surface / R_total)
///
/// where
///   D_eff = D_free × porosity²  (tortuosity correction)
///   \[O₂\]_surface = water-column dissolved oxygen (mg cm⁻³)
///   R_total = biological O₂ demand per cm³ of bulk substrate (mg cm⁻³ s⁻¹)
pub fn step_substrate_zones(state: &mut TankState) -> SubstrateOxygenationBreakdown {
    let total_depth_cm = state.substrate_depth_cm();
    if state.water_volume_l() <= f64::EPSILON || total_depth_cm <= f64::EPSILON {
        return SubstrateOxygenationBreakdown::zero();
    }

    let breakdown = substrate_oxygenation_breakdown_with_registry(state, &state.habitat_registry);

    tracing::debug!(
        base_penetration_cm = breakdown.base_penetration_cm,
        root_oxygenation_bonus_cm = breakdown.root_oxygenation_bonus_cm,
        active_root_biomass_g = breakdown.active_root_biomass_g,
        effective_penetration_cm = breakdown.effective_penetration_cm,
        "substrate O₂ penetration: base {:.4} + ROL {:.4} = {:.4} cm (active roots {:.4} g)",
        breakdown.base_penetration_cm,
        breakdown.root_oxygenation_bonus_cm,
        breakdown.effective_penetration_cm,
        breakdown.active_root_biomass_g,
    );

    for layer in &mut state.substrate_layers {
        layer.o2_penetration_depth_cm = breakdown.effective_penetration_cm;
    }

    breakdown
}

/// Net hourly ammonium exchange between substrate CEC sites and water.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct SubstrateCecExchangeOutput {
    /// Positive when substrate desorbs / leaches NH₄⁺ into the water column,
    /// negative when substrate adsorbs NH₄⁺ from the water column.
    pub net_desorbed_mg_n: f64,
    /// Matching alkalinity delta (meq) from proton-ammonium / ammonification
    /// exchange (`+net_desorbed_mg_n / MG_N_PER_MEQ_AMMONIA`).
    pub alkalinity_delta_meq: f64,
}

/// Hourly reversible ammonium cation-exchange and finite initial aquasoil
/// leaching across substrate layers.
///
/// Grounded in linear sediment ammonium sorption (Rosenfeld 1979) and
/// volcanic-ash soil ammonium exchange (Okamura & Wada 1984). Desorption
/// releases NH₄⁺ from `layer.exchangeable_ammonia_mg_n_total` into
/// `water.ammonia_total_mg_n_total` with `+ΔN / 14.007` meq alkalinity;
/// adsorption onto vacant CEC sites removes water TAN with `-ΔN / 14.007` meq
/// alkalinity (proton release, capped by available alkalinity). Both
/// directions conserve total tank nitrogen and the closed-system
/// alkalinity-inorganic-nitrogen charge balance within floating-point rounding.
pub fn step_substrate_cec_exchange(state: &mut TankState) -> SubstrateCecExchangeOutput {
    let volume_l = state.water_volume_l();
    let footprint_cm2 = state.geometry.footprint_area_cm2();
    let rate = state
        .process_params
        .substrate_cec_exchange_rate_per_hour
        .max(0.0);
    if volume_l <= f64::EPSILON || footprint_cm2 <= f64::EPSILON || rate <= f64::EPSILON {
        return SubstrateCecExchangeOutput::default();
    }

    let k_cec = state
        .process_params
        .substrate_cec_nh4_partition_l_per_l
        .max(0.0);
    let max_mg_n_per_l = state.process_params.substrate_cec_max_mg_n_per_l.max(0.0);
    let alpha = (-(-rate).exp_m1()).clamp(0.0, 1.0);
    let max_mass_mg = *crate::bounds::MASS_MG.end();

    let mut output = SubstrateCecExchangeOutput::default();

    for layer in &mut state.substrate_layers {
        // Inert mineral substrates (quartz sand, river gravel) do not provide
        // reactive ammonium cation-exchange sites (Okamura & Wada 1984).
        if !layer.kind.is_cec_reactive_substrate() {
            continue;
        }
        let cec = layer.cation_exchange_capacity_index.clamp(0.0, 1.0);
        let layer_vol_l = (footprint_cm2 * layer.depth_cm.max(0.0)) / 1000.0;
        let q = layer.exchangeable_ammonia_mg_n_total.max(0.0);
        if layer_vol_l <= f64::EPSILON || (cec <= f64::EPSILON && q <= f64::EPSILON) {
            continue;
        }

        let w = state.water.ammonia_total_mg_n_total.max(0.0);
        let r = (k_cec * cec * layer_vol_l) / volume_l;
        let q_cap = (max_mg_n_per_l * cec * layer_vol_l).min(max_mass_mg);
        let q_star = if r > 0.0 {
            ((r / (1.0 + r)) * (w + q)).min(q_cap)
        } else {
            0.0
        };

        let alk = state.water.alkalinity_meq_total;
        let request = if q > q_star {
            (alpha * (q - q_star))
                .min(q)
                .min(max_mass_mg - w)
                .min((max_mass_mg - alk) * MG_N_PER_MEQ_AMMONIA)
        } else if cec > f64::EPSILON {
            -(alpha * (q_star - q))
                .min(w)
                .min(q_cap - q)
                .min(alk * MG_N_PER_MEQ_AMMONIA)
        } else {
            continue;
        };

        let delta = cap_cec_exchange(&state.water, volume_l, q.max(w), request);
        let d_alk = delta / MG_N_PER_MEQ_AMMONIA;
        let new_alk = (alk + d_alk).max(0.0);
        let new_q = q - delta;
        let new_w = w + delta;
        // No one-sided exchange, even if only the charge change vanished.
        if new_q == q || new_w == w || new_alk == alk {
            continue;
        }
        layer.exchangeable_ammonia_mg_n_total = new_q;
        state.water.ammonia_total_mg_n_total = new_w;
        state.water.alkalinity_meq_total = new_alk;
        output.net_desorbed_mg_n += delta;
        output.alkalinity_delta_meq += d_alk;
    }

    output
}

/// Hourly exchange of base cations for soil protons, in either direction. Each
/// equivalent retained costs one equivalent of both soil acidity and water
/// alkalinity, and each equivalent the soil gives back returns both. Returns the
/// alkalinity the water lost, negative when it gained.
pub(crate) fn step_substrate_acidity(state: &mut TankState) -> f64 {
    // Soil exchange is limited by the carbonate equilibrium at this pH, the
    // middle of the 6.0–6.5 that a shrimp soil is sold to hold (Dennerle Shrimp
    // King Active Soil). The rate represents transport into wetted granules.
    const SOIL_TARGET_PH: f64 = 6.25;
    const HOURLY_EXCHANGE_FRACTION: f64 = 0.20;

    let volume_l = state.water_volume_l();
    if volume_l <= f64::EPSILON {
        return 0.0;
    }
    let water = &mut state.water;
    let initial_alk = water.alkalinity_meq_total;
    for layer in &mut state.substrate_layers {
        let soil = &mut layer.acidity;
        let alk = water.alkalinity_meq_total;
        let gap = alk - alkalinity_meq_at_ph(water, SOIL_TARGET_PH, volume_l);
        let releasing = gap < 0.0;
        let dissolved = [
            water.calcium_mg_total,
            water.magnesium_mg_total,
            water.sodium_mg_total,
            water.potassium_mg_total,
        ];
        let retained = [
            soil.calcium_mg,
            soil.magnesium_mg,
            soil.sodium_mg,
            soil.potassium_mg,
        ];
        let (source, limit) = if releasing {
            let headroom = *crate::bounds::MASS_MG.end() - alk.max(soil.remaining_meq);
            (retained, headroom)
        } else {
            (dissolved, soil.remaining_meq)
        };
        let cation_meq: f64 = source
            .iter()
            .zip(SoilAcidity::MG_PER_MEQ)
            .map(|(mass, weight)| mass / weight)
            .sum();
        let requested = (gap.abs() * HOURLY_EXCHANGE_FRACTION)
            .min(limit)
            .min(cation_meq);
        if requested <= 0.0 {
            continue;
        }
        // Reuse the bicarbonate storage guard for the charge transfer.
        let direction = if releasing { 1.0 } else { -1.0 };
        let allowed = (direction
            * cap_cec_exchange(
                water,
                volume_l,
                alk.max(soil.remaining_meq) * MG_N_PER_MEQ_AMMONIA,
                direction * requested * MG_N_PER_MEQ_AMMONIA,
            )
            / MG_N_PER_MEQ_AMMONIA)
            .min(requested);
        let ions = [
            &mut water.calcium_mg_total,
            &mut water.magnesium_mg_total,
            &mut water.sodium_mg_total,
            &mut water.potassium_mg_total,
        ];
        let bound = [
            &mut soil.calcium_mg,
            &mut soil.magnesium_mg,
            &mut soil.sodium_mg,
            &mut soil.potassium_mg,
        ];
        let (from, to) = if releasing {
            (bound, ions)
        } else {
            (ions, bound)
        };
        let mut transfers = [0.0; 4];
        for ((transfer, from), to) in transfers.iter_mut().zip(&from).zip(&to) {
            let headroom = *crate::bounds::MASS_MG.end() - **to;
            let requested = (**from * (allowed / cation_meq)).min(headroom);
            // At large inventories, share the coarser rounding grid and skip
            // unrepresentable transfers on either side of the exchange.
            let scale = from.max(**to);
            *transfer = if precision_limited(scale, requested) {
                let quantum = scale.next_up() - scale;
                (requested / quantum).trunc() * quantum
            } else {
                requested
            };
        }
        let moved_meq: f64 = transfers
            .iter()
            .zip(SoilAcidity::MG_PER_MEQ)
            .map(|(mass, weight)| mass / weight)
            .sum();
        let remaining = (soil.remaining_meq + direction * moved_meq).max(0.0);
        let new_alk = (alk + direction * moved_meq).max(0.0);
        if remaining == soil.remaining_meq || new_alk == alk {
            continue;
        }
        for ((from, to), transfer) in from.into_iter().zip(to).zip(transfers) {
            *from -= transfer;
            *to += transfer;
        }
        soil.remaining_meq = remaining;
        water.alkalinity_meq_total = new_alk;
    }
    initial_alk - water.alkalinity_meq_total
}

/// Share of the organic matter of a soil that rots in a day at [`SOIL_ROT_C`]: 0.5 to 2.9% in 120 days in six
/// volcanic soils (SOIL 9, 443, 2023), at its middle.
pub(crate) const SOIL_ROT_PER_DAY: f64 = 1.43e-4;
const SOIL_ROT_C: f64 = 25.0;
/// A bed of a lake gave twice the CO₂ at 10 °C more (Biogeosciences 17, 5057, 2020).
const SOIL_ROT_Q10: f64 = 2.0;
/// Beds give 0.63 to 1.17 CO₂ for each O₂ that they take. At the middle, 0.9, that is this much O₂ for a mg of carbon.
const SOIL_O2_PER_MG_C: f64 = 32.0 / 12.0 / 0.9;

/// Share of the organic matter of the soil that rots in this hour, and the O₂ that takes from the water, mg.
fn soil_rot(state: &TankState) -> (f64, f64) {
    let carbon_mg: f64 = state
        .substrate_layers
        .iter()
        .map(|layer| layer.organic_matter.c_mg)
        .sum();
    let oxygen = state.do_mg_per_l();
    if carbon_mg <= 0.0 || oxygen <= 0.0 {
        return (0.0, 0.0);
    }
    let warmth = SOIL_ROT_Q10.powf((state.water.temperature_c - SOIL_ROT_C) / 10.0);
    let enough = oxygen / (oxygen + state.process_params.decomposer_k_do_mg_per_l.max(0.01));
    let share = -(-SOIL_ROT_PER_DAY / 24.0 * warmth * enough).exp_m1();
    let most = state.water.dissolved_oxygen_mg_total / (carbon_mg * SOIL_O2_PER_MG_C);
    let share = share.min(most);
    (share, share * carbon_mg * SOIL_O2_PER_MG_C)
}

/// An hour of the breath of the bed: microbes rot the organic matter of the soil, take O₂ from the water and give
/// it CO₂. Its nitrogen stays on the exchange sites as ammonium, from where the exchange brings it to the water
/// with its alkalinity. Its phosphorus, which soil binds, stays for the roots.
///
/// Denitrification lives on organic carbon from the water instead. Returns the O₂ taken, mg.
pub(crate) fn step_soil_breath(state: &mut TankState) -> f64 {
    let (share, oxygen_mg) = soil_rot(state);
    if share > 0.0 {
        for layer in &mut state.substrate_layers {
            let rotted = layer.organic_matter.take_fraction(share);
            state.water.dissolved_inorganic_carbon_mg_c_total += rotted.c_mg;
            layer.exchangeable_ammonia_mg_n_total += rotted.n_mg;
            layer.nutrient_store_mg_p_total += rotted.p_mg;
        }
        let oxygen = &mut state.water.dissolved_oxygen_mg_total;
        *oxygen = (*oxygen - oxygen_mg).max(0.0);
    }
    oxygen_mg
}

// Preserve the usual rounding of well-resolved fluxes. Use whole steps
// of the larger pool when an ULP reaches the budget trace floor
// or subtracting the flux would lose at least half its significant bits.
fn precision_limited(scale: f64, delta: f64) -> bool {
    let step = scale.next_up() - scale;
    step >= 1e-12 || delta.abs() * f64::EPSILON.sqrt() <= step
}

// In the quadratic solve the bicarbonate fraction is
// 1 / (1 + H/Ka1 + Ka2/H), maximal at H² = Ka1 Ka2 or Alk = C.
// Search around that point, excluding the separate rising pH 9 projection
// (Alk/C > 1.03 over the supported temperatures). Rounded evaluations
// can disagree even on the flat top, so retain every improvement.
fn bicarbonate_peak(carbon_mmol: f64, mass: &mut impl FnMut(f64) -> f64) -> (f64, f64) {
    let mut best = (carbon_mmol, mass(carbon_mmol));
    let mut left = carbon_mmol * 0.99;
    let mut right = carbon_mmol * 1.01;
    for _ in 0..60 {
        let third = (right - left) / 3.0;
        let a = left + third;
        let b = right - third;
        let ma = mass(a);
        let mb = mass(b);
        if ma > best.1 {
            best = (a, ma);
        }
        if mb > best.1 {
            best = (b, mb);
        }
        if ma < mb {
            left = a;
        } else {
            right = b;
        }
    }
    let center = best.0.to_bits();
    for bits in center - 6..=center + 6 {
        let a = f64::from_bits(bits);
        let m = mass(a);
        if m > best.1 {
            best = (a, m);
        }
    }
    best
}

fn cap_cec_exchange(water: &WaterState, volume_l: f64, scale: f64, requested_n: f64) -> f64 {
    let transfer = |n: f64| {
        if precision_limited(scale, n) {
            let step = scale.next_up() - scale;
            (n / step).trunc() * step
        } else {
            n
        }
    };
    let ceiling = *crate::bounds::MASS_MG.end();
    let alk = water.alkalinity_meq_total;
    let mut projected = water.clone();
    projected.alkalinity_meq_total = alk + requested_n.max(0.0) / MG_N_PER_MEQ_AMMONIA;
    if requested_n == 0.0 || bicarbonate_mass_upper_bound_mg(&projected) < ceiling * 0.5 {
        return transfer(requested_n);
    }

    let mut project = |a: f64| {
        projected.alkalinity_meq_total = a;
        resolve_carbonate_state(&mut projected, volume_l);
        (
            projected.bicarbonate_mg_total,
            projected.ph == CARBONATE_PH_MAX,
        )
    };
    let direction = requested_n.signum();
    let carbon = water.dissolved_inorganic_carbon_mg_c_total / 12.0;
    let peak_safe = ceiling * (1.0 - 1e-12);
    // A near-tangent maximum can hide isolated violations between samples.
    // Pick the same barrier for every request in this direction. A clearly
    // supercritical peak has a resolved crossing on its flank, where we can
    // retain the full storage precision.
    let barrier = (carbon * 61.0 >= ceiling * 0.5)
        .then(|| bicarbonate_peak(carbon, &mut |a| project(a).0))
        .filter(|&(peak, mass)| direction * (peak - alk) > 0.0 && mass > peak_safe);
    let guard = if barrier.is_some_and(|(_, mass)| mass <= ceiling * (1.0 + 1e-12)) {
        peak_safe
    } else {
        ceiling
    };
    // Keep the fast path away from rounding noise at either end of the
    // quadratic. The only interior maximum is already guarded above.
    // The pH 9 projection is monotone even in floating-point arithmetic.
    let clearance = ceiling * 1e-12;
    let (start_mass, start_ph_nine) = project(alk);
    let mut fits = |n: f64, margin: f64| {
        let a = (alk + transfer(direction * n) / MG_N_PER_MEQ_AMMONIA).max(0.0);
        if barrier.is_some_and(|(peak, _)| direction * (a - peak) >= 0.0) {
            return false;
        }
        let (mass, ph_nine) = project(a);
        // Adsorption on the pH 9 projection lowers bicarbonate all the
        // way to the valley, even when starting inside the safety margin.
        if ph_nine && direction < 0.0 {
            mass <= ceiling
        } else {
            mass <= guard - margin
        }
    };
    if (start_ph_nine || start_mass <= guard - clearance) && fits(requested_n.abs(), clearance) {
        return transfer(requested_n);
    }

    // Search ordered positive floats in a fixed tree. A larger request can
    // only take the upper branch at the first differing decision, even
    // when solver roundoff makes neighboring projections disagree.
    let mut low = 0_u64;
    let mut high = ceiling.to_bits() + 1;
    while high - low > 1 {
        let mid = low.midpoint(high);
        let n = f64::from_bits(mid);
        if n <= requested_n.abs() && fits(n, 0.0) {
            low = mid;
        } else {
            high = mid;
        }
    }
    transfer(direction * f64::from_bits(low))
}

/// Return the base diffusive depth, active rooted biomass, and saturated ROL bonus.
///
/// This read-only accessor recomputes habitat geometry from the raw state
/// instead of trusting `state.habitat_registry`. That keeps inspectors and
/// tests accurate after direct topology edits, but it can diverge from
/// `step_substrate_zones()` until `TankState::refresh_habitat_registry()` is
/// called to refresh the cached registry used on the simulation hot path.
pub fn substrate_oxygenation_breakdown(state: &TankState) -> SubstrateOxygenationBreakdown {
    let habitat_registry = compute_habitat_registry(state);
    substrate_oxygenation_breakdown_with_registry(state, &habitat_registry)
}

fn substrate_oxygenation_breakdown_with_registry(
    state: &TankState,
    habitat_registry: &[HabitatEntry],
) -> SubstrateOxygenationBreakdown {
    let volume_l = state.water_volume_l();
    let total_depth_cm = state.substrate_depth_cm();
    if volume_l <= f64::EPSILON || total_depth_cm <= f64::EPSILON {
        return SubstrateOxygenationBreakdown::zero();
    }

    let do_mg_per_cm3 = (state.water.dissolved_oxygen_mg_total / volume_l) / 1000.0;
    let temperature_c = state.water.temperature_c;
    let active_root_biomass_g =
        root_oxygenation_active_biomass_g_with_registry(state, habitat_registry);
    let r_total = estimate_substrate_o2_demand_rate(state, habitat_registry, active_root_biomass_g);
    let effective_porosity = effective_substrate_porosity(state);
    let base_penetration_cm = compute_o2_penetration_depth_cm(
        effective_porosity,
        total_depth_cm,
        do_mg_per_cm3,
        temperature_c,
        r_total,
    );
    let rol_rate_cm_per_g = state.process_params.rol_rate_cm_per_g.max(0.0);
    let remaining_depth_cm = (total_depth_cm - base_penetration_cm).max(0.0);
    let root_oxygenation_bonus_cm = if active_root_biomass_g <= f64::EPSILON
        || rol_rate_cm_per_g <= f64::EPSILON
        || remaining_depth_cm <= f64::EPSILON
    {
        0.0
    } else {
        // Preserve the low-biomass cm/g slope while saturating smoothly against
        // the remaining available substrate depth so extreme biomass cannot
        // create absurd penetration or report phantom bonus beyond a fully
        // oxic bed.
        remaining_depth_cm
            * (1.0
                - (-(active_root_biomass_g * rol_rate_cm_per_g)
                    / remaining_depth_cm.max(f64::MIN_POSITIVE))
                .exp())
    };
    let effective_penetration_cm =
        (base_penetration_cm + root_oxygenation_bonus_cm).min(total_depth_cm);

    SubstrateOxygenationBreakdown {
        base_penetration_cm,
        root_oxygenation_bonus_cm,
        effective_penetration_cm,
        active_root_biomass_g,
    }
}

/// Root-zone oxygenation bonus from radial oxygen loss (ROL).
///
/// Rooted plants (RootFeedingRosette) transport O₂ from photosynthesis
/// through their roots into the substrate, creating micro-oxic zones. Only
/// substrate-active rooted guild biomass contributes; floating or epiphytic
/// guilds do not. The low-biomass slope is linear in `rol_rate_cm_per_g`,
/// while an exponential cap keeps the bonus bounded by the remaining substrate
/// depth below the diffusive oxic front.
pub fn root_oxygenation_bonus_cm(state: &TankState) -> f64 {
    substrate_oxygenation_breakdown(state).root_oxygenation_bonus_cm
}

/// Habitat-aware rooted biomass that actively reaches the substrate matrix.
pub fn root_oxygenation_active_biomass_g(state: &TankState) -> f64 {
    let registry = compute_habitat_registry(state);
    root_oxygenation_active_biomass_g_with_registry(state, &registry)
}

fn root_oxygenation_active_biomass_g_with_registry(
    state: &TankState,
    habitat_registry: &[HabitatEntry],
) -> f64 {
    let substrate_access = substrate_root_activity_factor(state, habitat_registry);
    if substrate_access <= f64::EPSILON {
        return 0.0;
    }

    state
        .plant_guilds
        .iter()
        .filter(|plant| matches!(plant.guild, PlantGuild::RootFeedingRosette))
        .map(|plant| {
            let biomass_g = plant.biomass_g.max(0.0);
            if biomass_g <= f64::EPSILON {
                return 0.0;
            }

            let water_bias = plant.water_column_uptake_bias().max(0.0);
            let substrate_bias = plant.substrate_uptake_bias().max(0.0);
            let substrate_share =
                substrate_bias / (water_bias + substrate_bias).max(f64::MIN_POSITIVE);

            biomass_g * plant.habitat_index.clamp(0.0, 1.0) * substrate_share * substrate_access
        })
        .sum()
}

/// Bouldin penetration depth for the full stacked substrate bed.
fn compute_o2_penetration_depth_cm(
    porosity: f64,
    substrate_depth_cm: f64,
    do_mg_per_cm3: f64,
    temperature_c: f64,
    r_total_mg_per_cm3_per_s: f64,
) -> f64 {
    let substrate_depth_cm = substrate_depth_cm.max(0.0);
    if substrate_depth_cm <= f64::EPSILON {
        return 0.0;
    }

    let d_free = d_o2_free_cm2_per_s(temperature_c);
    let d_eff = d_free * porosity * porosity;

    if do_mg_per_cm3 <= 0.0 {
        return 0.0;
    }
    if r_total_mg_per_cm3_per_s < MIN_R_TOTAL_MG_PER_CM3_PER_S {
        return substrate_depth_cm;
    }

    let penetration = (2.0 * d_eff * do_mg_per_cm3.max(0.0) / r_total_mg_per_cm3_per_s).sqrt();

    penetration.clamp(0.0, substrate_depth_cm)
}

/// Temperature-adjusted free-water O₂ diffusion coefficient (cm²/s).
fn d_o2_free_cm2_per_s(temperature_c: f64) -> f64 {
    let t = temperature_c.clamp(0.0, 40.0);
    D_O2_FREE_20C_CM2_PER_S * (1.0 + 0.015 * (t - 20.0))
}

/// Estimate the volumetric biological O₂ demand rate in the substrate
/// (mg O₂ cm⁻³ s⁻¹) from decomposer activity and substrate-associated
/// microfauna respiration, while preserving the legacy rooted-plant demand
/// baseline.
///
/// The demand is derived from:
///   1. Decomposer biomass × BOD rate × substrate habitat fraction
///   2. Root respiration from substrate-active rooted biomass
///   3. Microfauna respiration tied to substrate periphyton/detritus use
///   4. Rot of the organic matter of the soil
///
/// Root-zone plant oxygenation is then modeled as a separate additive ROL
/// bonus on top of this diffusive-demand baseline.
///
/// The total demand is distributed over the bulk substrate volume.
fn estimate_substrate_o2_demand_rate(
    state: &TankState,
    habitat_registry: &[HabitatEntry],
    active_root_biomass_g: f64,
) -> f64 {
    let footprint_cm2 = state.geometry.footprint_area_cm2();
    let total_depth_cm: f64 = state
        .substrate_layers
        .iter()
        .map(|l| l.depth_cm.max(0.0))
        .sum();
    let substrate_bulk_volume_cm3 = footprint_cm2 * total_depth_cm;
    if substrate_bulk_volume_cm3 <= f64::EPSILON {
        return 0.0;
    }

    let bod_rate_per_s = state
        .process_params
        .background_bod_mg_o2_per_g_biomass_per_hour
        / 3600.0;

    // Fraction of decomposer biomass residing in substrate habitats,
    // estimated from colonizable area distribution.
    let substrate_fraction = substrate_habitat_area_fraction(habitat_registry);

    let decomposer_demand =
        state.microbe.decomposer_biomass_g * bod_rate_per_s * substrate_fraction;

    let root_demand =
        active_root_biomass_g * bod_rate_per_s * ROOT_RESPIRATION_SUBSTRATE_DEMAND_FRACTION;

    let microfauna_demand =
        estimate_substrate_microfauna_o2_demand_mg_per_s(state, habitat_registry);

    let soil_demand = soil_rot(state).1 / 3600.0;

    (decomposer_demand + root_demand + microfauna_demand + soil_demand) / substrate_bulk_volume_cm3
}

fn effective_substrate_porosity(state: &TankState) -> f64 {
    // The penetration model currently treats the top substrate layer as the
    // controlling diffusion bottleneck for the full stack. That is a
    // conservative simplification when deeper layers are more porous.
    state
        .substrate_layers
        .iter()
        .find(|layer| layer.depth_cm > f64::EPSILON)
        .map(|layer| layer.resolved_porosity())
        .unwrap_or(0.0)
}

fn estimate_substrate_microfauna_o2_demand_mg_per_s(
    state: &TankState,
    habitat_registry: &[HabitatEntry],
) -> f64 {
    let population_index = state.microfauna.population_index.clamp(0.0, 1.0);
    if population_index <= f64::EPSILON {
        return 0.0;
    }

    let substrate_surface_access = (0.6
        + 0.4 * state.avg_substrate_index(|layer| layer.grazing_surface_index))
    .clamp(0.0, 1.0);
    let periphyton_consumption_fraction = state
        .process_params
        .microfauna_periphyton_consumption
        .max(0.0)
        * population_index;
    let requested_periphyton_g =
        state.algae.periphyton_biomass_g.max(0.0) * periphyton_consumption_fraction;

    let (accessible_substrate_periphyton_g, total_accessible_periphyton_g) = state
        .algae
        .periphyton_by_habitat
        .iter()
        .fold((0.0, 0.0), |(substrate, total), (kind, biomass_g)| {
            let accessibility =
                microfauna_periphyton_accessibility(substrate_surface_access, *kind);
            let accessible_biomass_g = biomass_g.max(0.0) * accessibility;
            let substrate = if *kind == HabitatKind::SubstrateSurface {
                substrate + accessible_biomass_g
            } else {
                substrate
            };
            (substrate, total + accessible_biomass_g)
        });

    let substrate_periphyton_consumed_g = if total_accessible_periphyton_g <= f64::EPSILON {
        0.0
    } else {
        requested_periphyton_g.min(total_accessible_periphyton_g)
            * accessible_substrate_periphyton_g
            / total_accessible_periphyton_g
    };

    let substrate_detritus_c_mg = state.detritus.fine_detritus.c_mg.max(0.0)
        * MICROFAUNA_DETRITUS_DAILY_FRACTION
        * population_index
        * substrate_habitat_area_fraction(habitat_registry);

    let consumed_c_mg = algae_carbon_mg(substrate_periphyton_consumed_g) + substrate_detritus_c_mg;
    if consumed_c_mg <= f64::EPSILON {
        return 0.0;
    }

    let assimilated_c_mg = consumed_c_mg
        * state
            .process_params
            .microfauna_assimilation_efficiency
            .clamp(0.0, 1.0);
    let respired_c_mg_per_day = assimilated_c_mg
        * state
            .process_params
            .microfauna_respiration_fraction_of_assimilated
            .clamp(0.0, 1.0);

    respired_c_mg_per_day * MICROFAUNA_O2_PER_MG_C_RESPIRED / SECONDS_PER_DAY
}

/// Fraction of total colonizable area that belongs to substrate habitats.
fn substrate_habitat_area_fraction(habitat_registry: &[HabitatEntry]) -> f64 {
    let total_area: f64 = habitat_registry
        .iter()
        .map(|h| h.colonizable_area_cm2)
        .sum();
    if total_area <= f64::EPSILON {
        return 0.3;
    }
    let substrate_area: f64 = habitat_registry
        .iter()
        .filter(|h| {
            matches!(
                h.kind,
                HabitatKind::SubstrateSurface | HabitatKind::SubstrateDeep
            )
        })
        .map(|h| h.colonizable_area_cm2)
        .sum();
    (substrate_area / total_area).clamp(0.0, 1.0)
}

fn substrate_root_activity_factor(
    state: &TankState,
    habitat_registry: &[crate::types::HabitatEntry],
) -> f64 {
    let footprint_area_cm2 = state.geometry.footprint_area_cm2().max(f64::MIN_POSITIVE);
    let surface_area_cm2 = find_habitat(habitat_registry, HabitatKind::SubstrateSurface)
        .map(|entry| entry.colonizable_area_cm2.max(0.0))
        .unwrap_or(0.0);
    let deep_area_cm2 = find_habitat(habitat_registry, HabitatKind::SubstrateDeep)
        .map(|entry| entry.colonizable_area_cm2.max(0.0))
        .unwrap_or(0.0);
    // SubstrateSurface area includes footprint top surface; subtract it to get
    // only interstitial grain-matrix area available for root colonization.
    let rootable_matrix_area_cm2 = (surface_area_cm2 - footprint_area_cm2).max(0.0) + deep_area_cm2;
    if rootable_matrix_area_cm2 <= f64::EPSILON {
        return 0.0;
    }

    (rootable_matrix_area_cm2 / (footprint_area_cm2 + rootable_matrix_area_cm2)).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use crate::{
        compute_habitat_registry, find_habitat, rng::SimSeed, HabitatKind, HabitatMap,
        SubstrateKind, SubstrateLayerState, TankState,
    };

    use super::*;

    fn make_state() -> TankState {
        TankState::new(SimSeed(70_001))
    }

    #[test]
    fn acid_exchange_can_exhaust_the_last_available_cation() {
        let mut state = TankState::seeded_example(SimSeed(42));
        state.substrate_layers[0].acidity.remaining_meq = 100.0;
        state.water.calcium_mg_total = 0.21;
        state.water.magnesium_mg_total = 0.0;
        state.water.sodium_mg_total = 0.0;
        state.water.potassium_mg_total = 0.0;

        let spent = super::step_substrate_acidity(&mut state);
        assert_eq!(state.water.calcium_mg_total, 0.0);
        assert_eq!(state.substrate_layers[0].acidity.calcium_mg, 0.21);
        assert!((spent - 0.21 / 20.039).abs() < 1e-10);
    }

    #[test]
    fn acid_exchange_retains_ions_and_balances_charge() {
        let mut state = TankState::seeded_example(SimSeed(42));
        state.substrate_layers[0].acidity.remaining_meq = 0.25;
        let before = state.water.clone();
        let spent = super::step_substrate_acidity(&mut state);
        let captured = &state.substrate_layers[0].acidity;
        assert!((spent - 0.25).abs() < 1e-10);
        assert!(captured.remaining_meq < 1e-10);
        let ions = [
            (
                before.calcium_mg_total,
                state.water.calcium_mg_total,
                captured.calcium_mg,
                20.039,
            ),
            (
                before.magnesium_mg_total,
                state.water.magnesium_mg_total,
                captured.magnesium_mg,
                12.1525,
            ),
            (
                before.sodium_mg_total,
                state.water.sodium_mg_total,
                captured.sodium_mg,
                22.98977,
            ),
            (
                before.potassium_mg_total,
                state.water.potassium_mg_total,
                captured.potassium_mg,
                39.0983,
            ),
        ];
        for (prior, after, bound, _) in ions {
            assert!(bound > 0.0 && (prior - after - bound).abs() < 1e-10);
        }
        let released: f64 = ions
            .into_iter()
            .map(|(_, _, bound, weight)| bound / weight)
            .sum();
        assert!((released - spent).abs() < 1e-10);
        assert_eq!(
            state.water.dissolved_inorganic_carbon_mg_c_total,
            before.dissolved_inorganic_carbon_mg_c_total
        );
        assert_eq!(super::step_substrate_acidity(&mut state), 0.0);
    }

    #[test]
    fn soil_returns_retained_cations_to_water_below_its_ph() {
        let mut state = TankState::seeded_example(SimSeed(42));
        state.water.alkalinity_meq_total = 0.0;
        let aged = super::step_substrate_acidity(&mut state);
        assert_eq!(aged, 0.0, "a soil that holds nothing gives nothing back");

        let soil = &mut state.substrate_layers[0].acidity;
        (soil.remaining_meq, soil.calcium_mg) = (10.0, 1_000.0);
        let calcium = state.water.calcium_mg_total + 1_000.0;
        for _ in 0..200 {
            super::step_substrate_acidity(&mut state);
        }
        let volume_l = state.water_volume_l();
        super::resolve_carbonate_state(&mut state.water, volume_l);
        let soil = &state.substrate_layers[0].acidity;
        assert!((state.water.ph - 6.25).abs() < 0.01, "{}", state.water.ph);
        assert!((state.water.calcium_mg_total + soil.calcium_mg - calcium).abs() < 1e-9);
        let returned = (1_000.0 - soil.calcium_mg) / 20.039;
        assert!((state.water.alkalinity_meq_total - returned).abs() < 1e-9);
        assert!((soil.remaining_meq - 10.0 - returned).abs() < 1e-9);
    }

    #[test]
    fn high_do_low_demand_yields_deep_penetration() -> Result<(), Box<dyn std::error::Error>> {
        let mut state = make_state();
        // Use porous substrate with 5 cm depth so penetration can exceed 3 cm.
        state.substrate_layers = vec![crate::types::SubstrateLayerState {
            kind: SubstrateKind::CoarsePorous,
            depth_cm: 5.0,
            porosity: SubstrateKind::CoarsePorous.default_porosity(),
            o2_penetration_depth_cm: 5.0,
            ..crate::types::SubstrateLayerState::default()
        }];
        state.refresh_habitat_registry();
        // High DO: 8 mg/L
        let volume_l = state.water_volume_l();
        state.water.dissolved_oxygen_mg_total = 8.0 * volume_l;
        // Very low decomposer biomass → minimal demand
        state.microbe.decomposer_biomass_g = 0.001;
        state.plant_guilds.clear();
        step_substrate_zones(&mut state);

        let pen = state.substrate_layers[0].o2_penetration_depth_cm;
        assert!(
            pen > 3.0,
            "expected deep penetration (> 3 cm) in porous substrate with high DO and low demand, got {pen:.4} cm",
        );
        Ok(())
    }

    #[test]
    fn low_do_high_demand_yields_shallow_penetration() -> Result<(), Box<dyn std::error::Error>> {
        let mut state = make_state();
        let volume_l = state.water_volume_l();
        // Low DO: 2 mg/L
        state.water.dissolved_oxygen_mg_total = 2.0 * volume_l;
        // High decomposer biomass → strong substrate O2 demand
        state.microbe.decomposer_biomass_g = 10.0;
        // Clear plants so ROL bonus doesn't add to penetration
        state.plant_guilds.clear();
        step_substrate_zones(&mut state);

        for layer in &state.substrate_layers {
            assert!(
                layer.o2_penetration_depth_cm < 1.0,
                "expected shallow penetration (< 1 cm) with low DO and high demand, got {:.4} cm",
                layer.o2_penetration_depth_cm
            );
        }
        Ok(())
    }

    #[test]
    fn zero_demand_yields_full_depth_penetration() -> Result<(), Box<dyn std::error::Error>> {
        let mut state = make_state();
        let volume_l = state.water_volume_l();
        state.water.dissolved_oxygen_mg_total = 8.0 * volume_l;
        // Zero biological activity
        state.microbe.decomposer_biomass_g = 0.0;
        state.plant_guilds.clear();
        step_substrate_zones(&mut state);

        let total_depth = state.substrate_depth_cm();
        assert!(
            (state.substrate_o2_penetration_depth_cm() - total_depth).abs() < f64::EPSILON,
            "expected full-depth penetration ({total_depth} cm) with zero demand, got {:.4} cm",
            state.substrate_o2_penetration_depth_cm()
        );
        Ok(())
    }

    #[test]
    fn zone_volumes_sum_to_total_pore_volume() -> Result<(), Box<dyn std::error::Error>> {
        let mut state = make_state();
        let volume_l = state.water_volume_l();
        state.water.dissolved_oxygen_mg_total = 5.0 * volume_l;
        state.microbe.decomposer_biomass_g = 0.5;
        step_substrate_zones(&mut state);

        let footprint = state.geometry.footprint_area_cm2();
        let total_pore_volume: f64 = state
            .substrate_layers
            .iter()
            .map(|layer| layer.total_pore_volume_cm3(footprint))
            .sum();
        let zoned_pore_volume =
            state.substrate_oxic_pore_volume_cm3() + state.substrate_suboxic_pore_volume_cm3();
        assert!(
            (zoned_pore_volume - total_pore_volume).abs() < 1e-9,
            "zone pore volumes ({zoned_pore_volume:.6}) should equal total ({total_pore_volume:.6})",
        );
        Ok(())
    }

    #[test]
    fn changing_porosity_changes_penetration() -> Result<(), Box<dyn std::error::Error>> {
        let mut state = make_state();
        state.substrate_layers = vec![SubstrateLayerState {
            kind: SubstrateKind::CoarsePorous,
            depth_cm: 8.0,
            porosity: 0.2,
            ..SubstrateLayerState::default()
        }];
        state.refresh_habitat_registry();
        let volume_l = state.water_volume_l();
        state.water.dissolved_oxygen_mg_total = 6.0 * volume_l;
        state.microbe.decomposer_biomass_g = 1.5;
        state.plant_guilds.clear();

        // Low porosity
        for layer in &mut state.substrate_layers {
            layer.porosity = 0.2;
        }
        step_substrate_zones(&mut state);
        let low_porosity_penetration = state.substrate_layers[0].o2_penetration_depth_cm;

        // High porosity
        for layer in &mut state.substrate_layers {
            layer.porosity = 0.6;
        }
        step_substrate_zones(&mut state);
        let high_porosity_penetration = state.substrate_layers[0].o2_penetration_depth_cm;

        assert!(
            high_porosity_penetration > low_porosity_penetration,
            "higher porosity should yield deeper penetration: high={high_porosity_penetration:.4}, low={low_porosity_penetration:.4}"
        );
        Ok(())
    }

    #[test]
    fn surface_layer_porosity_limits_heterogeneous_stack_penetration(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut low_porosity_cap = make_state();
        low_porosity_cap.substrate_layers = vec![
            SubstrateLayerState {
                kind: SubstrateKind::InertSand,
                depth_cm: 2.0,
                porosity: 0.25,
                ..SubstrateLayerState::default()
            },
            SubstrateLayerState {
                kind: SubstrateKind::CoarsePorous,
                depth_cm: 2.0,
                porosity: 0.55,
                ..SubstrateLayerState::default()
            },
        ];
        low_porosity_cap.refresh_habitat_registry();
        let volume_l = low_porosity_cap.water_volume_l();
        low_porosity_cap.water.dissolved_oxygen_mg_total = 4.0 * volume_l;
        low_porosity_cap.microbe.decomposer_biomass_g = 2.0;
        low_porosity_cap.plant_guilds.clear();
        low_porosity_cap.microfauna.population_index = 0.0;
        step_substrate_zones(&mut low_porosity_cap);

        let mut high_porosity_cap = low_porosity_cap.clone();
        high_porosity_cap.substrate_layers = vec![
            SubstrateLayerState {
                kind: SubstrateKind::CoarsePorous,
                depth_cm: 2.0,
                porosity: 0.55,
                ..SubstrateLayerState::default()
            },
            SubstrateLayerState {
                kind: SubstrateKind::InertSand,
                depth_cm: 2.0,
                porosity: 0.25,
                ..SubstrateLayerState::default()
            },
        ];
        high_porosity_cap.refresh_habitat_registry();
        step_substrate_zones(&mut high_porosity_cap);

        let low_cap_penetration = low_porosity_cap.substrate_o2_penetration_depth_cm();
        let high_cap_penetration = high_porosity_cap.substrate_o2_penetration_depth_cm();

        assert!(
            low_cap_penetration < high_cap_penetration,
            "a low-porosity surface cap should bottleneck diffusion: low_cap={low_cap_penetration:.4}, high_cap={high_cap_penetration:.4}"
        );

        Ok(())
    }

    #[test]
    fn penetration_depth_decreases_with_bioload() -> Result<(), Box<dyn std::error::Error>> {
        let mut state = make_state();
        // Use deeper substrate so penetration doesn't clamp at layer depth.
        state.substrate_layers = vec![crate::types::SubstrateLayerState {
            kind: SubstrateKind::CoarsePorous,
            depth_cm: 8.0,
            porosity: SubstrateKind::CoarsePorous.default_porosity(),
            o2_penetration_depth_cm: 8.0,
            ..crate::types::SubstrateLayerState::default()
        }];
        state.refresh_habitat_registry();
        let volume_l = state.water_volume_l();
        state.water.dissolved_oxygen_mg_total = 5.0 * volume_l;

        state.microbe.decomposer_biomass_g = 0.5;
        step_substrate_zones(&mut state);
        let low_load = state.substrate_layers[0].o2_penetration_depth_cm;

        state.microbe.decomposer_biomass_g = 5.0;
        step_substrate_zones(&mut state);
        let high_load = state.substrate_layers[0].o2_penetration_depth_cm;

        assert!(
            low_load > high_load,
            "higher bioload should reduce penetration: low_load={low_load:.4}, high_load={high_load:.4}"
        );
        Ok(())
    }

    #[test]
    fn microfauna_respiration_shallows_penetration() -> Result<(), Box<dyn std::error::Error>> {
        let mut without_microfauna = make_state();
        without_microfauna.substrate_layers = vec![SubstrateLayerState {
            kind: SubstrateKind::CoarsePorous,
            depth_cm: 5.0,
            porosity: SubstrateKind::CoarsePorous.default_porosity(),
            ..SubstrateLayerState::default()
        }];
        without_microfauna.refresh_habitat_registry();
        let volume_l = without_microfauna.water_volume_l();
        without_microfauna.water.dissolved_oxygen_mg_total = 7.0 * volume_l;
        without_microfauna.microbe.decomposer_biomass_g = 0.0;
        without_microfauna.plant_guilds.clear();
        without_microfauna.detritus.fine_detritus = crate::OrganicMass::from_grams(3.0, 0.16);
        without_microfauna.algae.periphyton_by_habitat = HabitatMap::from([
            (HabitatKind::SubstrateSurface, 10.0),
            (HabitatKind::PlantSurfaces, 0.0),
            (HabitatKind::FilterMedia, 0.0),
        ]);
        without_microfauna.algae.sync_periphyton_total();
        without_microfauna.microfauna.population_index = 0.0;
        step_substrate_zones(&mut without_microfauna);

        let mut with_microfauna = without_microfauna.clone();
        with_microfauna.microfauna.population_index = 1.0;
        step_substrate_zones(&mut with_microfauna);

        let no_microfauna_penetration = without_microfauna.substrate_o2_penetration_depth_cm();
        let high_microfauna_penetration = with_microfauna.substrate_o2_penetration_depth_cm();

        assert!(
            high_microfauna_penetration < no_microfauna_penetration,
            "substrate microfauna respiration should shallow penetration: no_microfauna={no_microfauna_penetration:.4}, high_microfauna={high_microfauna_penetration:.4}"
        );

        Ok(())
    }

    #[test]
    fn initial_zone_proportions_by_substrate_kind() -> Result<(), Box<dyn std::error::Error>> {
        // Fine sand has lower porosity → shallower oxic zone under equal conditions.
        // Coarse porous has higher porosity → deeper oxic zone.
        let do_mg_per_cm3 = 0.007; // 7 mg/L
        let r_total = 5e-8; // moderate demand
        let temp = 25.0;
        let depth = 5.0;

        let pen_sand = compute_o2_penetration_depth_cm(
            SubstrateKind::InertSand.default_porosity(),
            depth,
            do_mg_per_cm3,
            temp,
            r_total,
        );
        let pen_gravel = compute_o2_penetration_depth_cm(
            SubstrateKind::InertGravel.default_porosity(),
            depth,
            do_mg_per_cm3,
            temp,
            r_total,
        );
        let pen_coarse = compute_o2_penetration_depth_cm(
            SubstrateKind::CoarsePorous.default_porosity(),
            depth,
            do_mg_per_cm3,
            temp,
            r_total,
        );

        assert!(
            pen_sand < pen_gravel,
            "sand ({pen_sand:.4}) should have shallower penetration than gravel ({pen_gravel:.4})"
        );
        assert!(
            pen_gravel < pen_coarse,
            "gravel ({pen_gravel:.4}) should have shallower penetration than coarse ({pen_coarse:.4})"
        );
        Ok(())
    }

    #[test]
    fn zone_habitat_integration_oxic_maps_to_surface_suboxic_maps_to_deep(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut state = make_state();
        // Set up a substrate with partial O₂ penetration.
        state.substrate_layers = vec![SubstrateLayerState {
            kind: SubstrateKind::CoarsePorous,
            depth_cm: 5.0,
            porosity: SubstrateKind::CoarsePorous.default_porosity(),
            o2_penetration_depth_cm: 2.0, // 2 cm oxic, 3 cm suboxic
            ..SubstrateLayerState::default()
        }];
        state.refresh_habitat_registry();

        let footprint = state.geometry.footprint_area_cm2();
        let oxic = state.substrate_oxic_zone_geometry();
        let suboxic = state.substrate_suboxic_zone_geometry();

        // Verify zone depths.
        assert!(
            (oxic.depth_cm - 2.0).abs() < 1e-9,
            "oxic depth should be 2.0 cm"
        );
        assert!(
            (suboxic.depth_cm - 3.0).abs() < 1e-9,
            "suboxic depth should be 3.0 cm"
        );

        // SubstrateSurface habitat area = footprint + oxic interstitial.
        let surface = find_habitat(&state.habitat_registry, HabitatKind::SubstrateSurface)
            .expect("SubstrateSurface should exist");
        let expected_surface_area = footprint + oxic.colonizable_area_cm2;
        assert!(
            (surface.colonizable_area_cm2 - expected_surface_area).abs() < 1e-6,
            "SubstrateSurface area ({}) should equal footprint + oxic interstitial ({})",
            surface.colonizable_area_cm2,
            expected_surface_area,
        );

        // SubstrateDeep habitat area = suboxic interstitial.
        let deep = find_habitat(&state.habitat_registry, HabitatKind::SubstrateDeep)
            .expect("SubstrateDeep should exist");
        let expected_deep_area = suboxic.colonizable_area_cm2;
        assert!(
            (deep.colonizable_area_cm2 - expected_deep_area).abs() < 1e-6,
            "SubstrateDeep area ({}) should equal suboxic interstitial ({})",
            deep.colonizable_area_cm2,
            expected_deep_area,
        );

        // Deep > 0 since we have 3 cm of suboxic zone.
        assert!(
            deep.colonizable_area_cm2 > 0.0,
            "SubstrateDeep area should be positive with partial penetration"
        );

        Ok(())
    }

    #[test]
    fn anoxic_water_yields_zero_penetration_and_positive_suboxic_volume(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut state = make_state();
        state.water.dissolved_oxygen_mg_total = 0.0;
        state.microbe.decomposer_biomass_g = 2.0;
        // Clear plants so ROL bonus doesn't create penetration under anoxic water
        state.plant_guilds.clear();

        step_substrate_zones(&mut state);
        state.refresh_habitat_registry();

        assert!(
            state.substrate_o2_penetration_depth_cm().abs() < 1e-12,
            "anoxic water should produce zero penetration, got {:.6} cm",
            state.substrate_o2_penetration_depth_cm()
        );
        assert!(
            state.substrate_oxic_zone_geometry().volume_cm3.abs() < 1e-12,
            "anoxic water should leave no oxic substrate volume"
        );
        assert!(
            state.substrate_suboxic_zone_geometry().volume_cm3 > 0.0,
            "anoxic water should leave positive suboxic substrate volume"
        );

        Ok(())
    }

    #[test]
    fn stacked_layers_use_single_shared_penetration_boundary(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut state = make_state();
        state.substrate_layers = vec![
            SubstrateLayerState {
                kind: SubstrateKind::InertSand,
                depth_cm: 1.5,
                o2_penetration_depth_cm: 1.0,
                ..SubstrateLayerState::default()
            },
            SubstrateLayerState {
                kind: SubstrateKind::CoarsePorous,
                depth_cm: 3.0,
                o2_penetration_depth_cm: 1.0,
                ..SubstrateLayerState::default()
            },
        ];
        state.refresh_habitat_registry();

        let boundary = state.substrate_o2_penetration_depth_cm();
        let top = &state.substrate_layers[0];
        let bottom = &state.substrate_layers[1];

        assert!((boundary - 1.0).abs() < 1e-12);
        assert!((top.oxic_depth_cm(0.0, boundary) - 1.0).abs() < 1e-12);
        assert!((top.suboxic_depth_cm(0.0, boundary) - 0.5).abs() < 1e-12);
        assert!((bottom.oxic_depth_cm(1.5, boundary) - 0.0).abs() < 1e-12);
        assert!((bottom.suboxic_depth_cm(1.5, boundary) - 3.0).abs() < 1e-12);
        assert!(
            (state.substrate_oxic_zone_geometry().depth_cm - 1.0).abs() < 1e-12,
            "only the uppermost 1 cm should be oxic"
        );
        assert!(
            (state.substrate_suboxic_zone_geometry().depth_cm - 3.5).abs() < 1e-12,
            "the remainder of the stacked bed should be suboxic"
        );

        Ok(())
    }

    #[test]
    fn shallow_substrate_has_no_deep_zone() -> Result<(), Box<dyn std::error::Error>> {
        let mut state = make_state();
        state.substrate_layers = vec![SubstrateLayerState {
            depth_cm: 0.1,
            kind: SubstrateKind::CoarsePorous,
            porosity: SubstrateKind::CoarsePorous.default_porosity(),
            ..SubstrateLayerState::default()
        }];
        state.refresh_habitat_registry();
        let volume_l = state.water_volume_l();
        state.water.dissolved_oxygen_mg_total = 8.0 * volume_l;
        state.microbe.decomposer_biomass_g = 0.0;
        state.plant_guilds.clear();

        step_substrate_zones(&mut state);
        state.refresh_habitat_registry();

        assert!(
            state.substrate_suboxic_zone_geometry().volume_cm3.abs() < 1e-12,
            "1 mm substrate should have no meaningful deep zone"
        );
        assert!(
            find_habitat(&state.habitat_registry, HabitatKind::SubstrateDeep)
                .expect("deep habitat")
                .colonizable_area_cm2
                .abs()
                < 1e-12,
            "shallow substrate should leave no deep habitat area"
        );

        Ok(())
    }

    #[test]
    fn zone_depths_sum_to_total_substrate_depth() -> Result<(), Box<dyn std::error::Error>> {
        let mut state = make_state();
        state.substrate_layers = vec![
            SubstrateLayerState {
                depth_cm: 2.0,
                o2_penetration_depth_cm: 1.2,
                ..SubstrateLayerState::default()
            },
            SubstrateLayerState {
                depth_cm: 1.0,
                o2_penetration_depth_cm: 1.2,
                ..SubstrateLayerState::default()
            },
        ];

        let total_depth = state.substrate_depth_cm();
        let oxic_depth = state.substrate_oxic_zone_geometry().depth_cm;
        let suboxic_depth = state.substrate_suboxic_zone_geometry().depth_cm;
        assert!(
            (oxic_depth + suboxic_depth - total_depth).abs() < 1e-12,
            "oxic + suboxic depths should equal total depth: oxic={oxic_depth}, suboxic={suboxic_depth}, total={total_depth}"
        );

        Ok(())
    }

    #[test]
    fn zone_nutrient_availability_sums_to_total_store() -> Result<(), Box<dyn std::error::Error>> {
        let mut state = make_state();
        state.substrate_layers = vec![SubstrateLayerState {
            depth_cm: 5.0,
            nutrient_store_mg_n_total: 50.0,
            nutrient_store_mg_p_total: 10.0,
            o2_penetration_depth_cm: 2.0,
            ..SubstrateLayerState::default()
        }];

        let oxic = state.substrate_oxic_nutrient_availability();
        let suboxic = state.substrate_suboxic_nutrient_availability();

        assert!((oxic.nitrogen_mg_total - 20.0).abs() < 1e-12);
        assert!((suboxic.nitrogen_mg_total - 30.0).abs() < 1e-12);
        assert!((oxic.phosphorus_mg_total - 4.0).abs() < 1e-12);
        assert!((suboxic.phosphorus_mg_total - 6.0).abs() < 1e-12);
        assert!((oxic.nitrogen_mg_total + suboxic.nitrogen_mg_total - 50.0).abs() < 1e-12);
        assert!((oxic.phosphorus_mg_total + suboxic.phosphorus_mg_total - 10.0).abs() < 1e-12);
        assert!(
            ((oxic.nitrogen_mg_per_m2 + suboxic.nitrogen_mg_per_m2)
                - state.substrate_n_mg_n_per_m2())
            .abs()
                < 1e-12
        );
        assert!(
            ((oxic.phosphorus_mg_per_m2 + suboxic.phosphorus_mg_per_m2)
                - state.substrate_p_mg_p_per_m2())
            .abs()
                < 1e-12
        );

        Ok(())
    }

    // -- Root-zone oxygenation (ROL) tests --

    fn make_rooted_plant(biomass_g: f64) -> crate::types::PlantGuildState {
        crate::types::PlantGuildState {
            guild: PlantGuild::RootFeedingRosette,
            biomass_g,
            tissue_mg_per_g: crate::FULL_PLANT_TISSUE,
            health_index: 0.8,
            crowding_index: 0.0,
            habitat_index: 0.7,
            water_column_uptake_bias: None,
            substrate_uptake_bias: None,
        }
    }

    fn make_rooted_plant_with_access(
        biomass_g: f64,
        habitat_index: f64,
        substrate_uptake_bias: f64,
    ) -> crate::types::PlantGuildState {
        crate::types::PlantGuildState {
            habitat_index,
            substrate_uptake_bias: Some(substrate_uptake_bias),
            ..make_rooted_plant(biomass_g)
        }
    }

    fn make_floating_plant(biomass_g: f64) -> crate::types::PlantGuildState {
        crate::types::PlantGuildState {
            guild: PlantGuild::FastStem,
            biomass_g,
            tissue_mg_per_g: crate::FULL_PLANT_TISSUE,
            health_index: 0.8,
            crowding_index: 0.0,
            habitat_index: 0.95,
            water_column_uptake_bias: None,
            substrate_uptake_bias: None,
        }
    }

    #[test]
    fn rooted_plants_increase_o2_penetration() -> Result<(), Box<dyn std::error::Error>> {
        let mut unplanted = make_state();
        unplanted.substrate_layers = vec![SubstrateLayerState {
            kind: SubstrateKind::ActivePlanted,
            depth_cm: 8.0,
            porosity: SubstrateKind::ActivePlanted.default_porosity(),
            ..SubstrateLayerState::default()
        }];
        unplanted.refresh_habitat_registry();
        let volume_l = unplanted.water_volume_l();
        unplanted.water.dissolved_oxygen_mg_total = 7.0 * volume_l;
        // High decomposer demand keeps the diffusive baseline shallow so the
        // explicit ROL bonus is easy to observe.
        unplanted.microbe.decomposer_biomass_g = 10.0;
        unplanted.plant_guilds.clear();
        unplanted.microfauna.population_index = 0.0;

        let mut planted = unplanted.clone();
        planted.plant_guilds = vec![make_rooted_plant(10.0)];
        planted.refresh_habitat_registry();

        step_substrate_zones(&mut unplanted);
        step_substrate_zones(&mut planted);

        let pen_unplanted = unplanted.substrate_o2_penetration_depth_cm();
        let pen_planted = planted.substrate_o2_penetration_depth_cm();

        assert!(
            pen_planted > pen_unplanted,
            "rooted plants should deepen O₂ penetration: planted={pen_planted:.4}, unplanted={pen_unplanted:.4}"
        );
        Ok(())
    }

    #[test]
    fn root_oxygenation_proportional_to_biomass_with_diminishing_returns(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut state = make_state();
        state.substrate_layers = vec![SubstrateLayerState {
            kind: SubstrateKind::ActivePlanted,
            depth_cm: 8.0,
            porosity: SubstrateKind::ActivePlanted.default_porosity(),
            ..SubstrateLayerState::default()
        }];
        state.refresh_habitat_registry();
        let volume_l = state.water_volume_l();
        state.water.dissolved_oxygen_mg_total = 7.0 * volume_l;
        state.microbe.decomposer_biomass_g = 10.0;
        state.microfauna.population_index = 0.0;

        state.plant_guilds = vec![make_rooted_plant(2.0)];
        let bonus_low = root_oxygenation_bonus_cm(&state);
        let active_low = root_oxygenation_active_biomass_g(&state);

        state.plant_guilds = vec![make_rooted_plant(10.0)];
        let bonus_mid = root_oxygenation_bonus_cm(&state);

        state.plant_guilds = vec![make_rooted_plant(20.0)];
        let bonus_high = root_oxygenation_bonus_cm(&state);
        let active_high = root_oxygenation_active_biomass_g(&state);

        assert!(
            bonus_mid > bonus_low,
            "more root biomass should yield larger bonus: mid={bonus_mid:.4}, low={bonus_low:.4}"
        );
        assert!(
            bonus_high > bonus_low,
            "more root biomass should yield larger bonus: high={bonus_high:.4}, low={bonus_low:.4}"
        );

        assert!(
            bonus_high / active_high.max(f64::MIN_POSITIVE)
                < bonus_low / active_low.max(f64::MIN_POSITIVE),
            "bonus per gram of active root biomass should fall as biomass rises: low={:.4}, high={:.4}",
            bonus_low / active_low.max(f64::MIN_POSITIVE),
            bonus_high / active_high.max(f64::MIN_POSITIVE)
        );

        // Also verify via effective penetration with a shallow diffusive base.
        let mut base = make_state();
        base.substrate_layers = vec![SubstrateLayerState {
            kind: SubstrateKind::ActivePlanted,
            depth_cm: 8.0,
            porosity: SubstrateKind::ActivePlanted.default_porosity(),
            ..SubstrateLayerState::default()
        }];
        base.refresh_habitat_registry();
        let volume_l = base.water_volume_l();
        base.water.dissolved_oxygen_mg_total = 7.0 * volume_l;
        base.microbe.decomposer_biomass_g = 10.0;
        base.microfauna.population_index = 0.0;

        let mut low_biomass = base.clone();
        low_biomass.plant_guilds = vec![make_rooted_plant(2.0)];
        low_biomass.refresh_habitat_registry();

        let mut high_biomass = base.clone();
        high_biomass.plant_guilds = vec![make_rooted_plant(20.0)];
        high_biomass.refresh_habitat_registry();

        step_substrate_zones(&mut low_biomass);
        step_substrate_zones(&mut high_biomass);

        let pen_low = low_biomass.substrate_o2_penetration_depth_cm();
        let pen_high = high_biomass.substrate_o2_penetration_depth_cm();

        assert!(
            pen_high > pen_low,
            "more root biomass should deepen penetration: high={pen_high:.4}, low={pen_low:.4}"
        );
        Ok(())
    }

    #[test]
    fn zero_rol_rate_zeroes_root_bonus_but_preserves_root_demand_baseline(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut base = make_state();
        base.substrate_layers = vec![SubstrateLayerState {
            kind: SubstrateKind::ActivePlanted,
            depth_cm: 8.0,
            porosity: SubstrateKind::ActivePlanted.default_porosity(),
            ..SubstrateLayerState::default()
        }];
        base.refresh_habitat_registry();
        let volume_l = base.water_volume_l();
        base.water.dissolved_oxygen_mg_total = 7.0 * volume_l;
        base.microbe.decomposer_biomass_g = 10.0;
        base.process_params.rol_rate_cm_per_g = 0.0;
        base.microfauna.population_index = 0.0;

        let mut unplanted = base.clone();
        unplanted.plant_guilds.clear();

        let mut rooted = base.clone();
        rooted.plant_guilds = vec![make_rooted_plant(12.0)];
        rooted.refresh_habitat_registry();

        assert!(
            root_oxygenation_bonus_cm(&rooted).abs() < 1e-12,
            "zero rol rate should zero the rooted bonus"
        );

        step_substrate_zones(&mut unplanted);
        step_substrate_zones(&mut rooted);

        assert!(
            rooted.substrate_o2_penetration_depth_cm()
                < unplanted.substrate_o2_penetration_depth_cm(),
            "rol_rate_cm_per_g=0 should still preserve the rooted-demand baseline: rooted={}, unplanted={}",
            rooted.substrate_o2_penetration_depth_cm(),
            unplanted.substrate_o2_penetration_depth_cm(),
        );

        Ok(())
    }

    #[test]
    fn root_oxygenation_requires_rootable_substrate_habitats(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut no_substrate = make_state();
        no_substrate.substrate_layers.clear();
        no_substrate.plant_guilds = vec![make_rooted_plant_with_access(12.0, 1.0, 1.0)];

        let registry = compute_habitat_registry(&no_substrate);
        assert!(
            find_habitat(&registry, HabitatKind::SubstrateSurface)
                .expect("surface habitat")
                .colonizable_area_cm2
                .abs()
                < 1e-12
        );
        assert!(
            find_habitat(&registry, HabitatKind::SubstrateDeep)
                .expect("deep habitat")
                .colonizable_area_cm2
                .abs()
                < 1e-12
        );
        assert!(
            root_oxygenation_active_biomass_g(&no_substrate).abs() < 1e-12,
            "without rootable substrate habitats, rooted biomass should not count as active"
        );
        assert!(
            root_oxygenation_bonus_cm(&no_substrate).abs() < 1e-12,
            "without rootable substrate habitats, rooted plants should not oxygenate the bed"
        );

        let mut low_access = make_state();
        low_access.plant_guilds = vec![make_rooted_plant_with_access(12.0, 0.0, 1.0)];
        assert!(
            root_oxygenation_active_biomass_g(&low_access).abs() < 1e-12,
            "near-zero habitat access should zero the active rooted biomass"
        );

        Ok(())
    }

    #[test]
    fn floating_plant_biomass_does_not_increase_penetration(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut base = make_state();
        base.substrate_layers = vec![SubstrateLayerState {
            kind: SubstrateKind::ActivePlanted,
            depth_cm: 8.0,
            porosity: SubstrateKind::ActivePlanted.default_porosity(),
            ..SubstrateLayerState::default()
        }];
        base.refresh_habitat_registry();
        let volume_l = base.water_volume_l();
        base.water.dissolved_oxygen_mg_total = 7.0 * volume_l;
        base.microbe.decomposer_biomass_g = 10.0;
        base.plant_guilds.clear();
        base.microfauna.population_index = 0.0;

        let mut with_floating = base.clone();
        with_floating.plant_guilds = vec![make_floating_plant(20.0)];
        with_floating.refresh_habitat_registry();

        step_substrate_zones(&mut base);
        step_substrate_zones(&mut with_floating);

        let bonus = root_oxygenation_bonus_cm(&with_floating);
        assert!(
            bonus.abs() < f64::EPSILON,
            "floating plants should produce zero ROL bonus: {bonus}"
        );

        let pen_base = base.substrate_o2_penetration_depth_cm();
        let pen_floating = with_floating.substrate_o2_penetration_depth_cm();
        assert!(
            (pen_base - pen_floating).abs() < 0.1,
            "floating plants should not meaningfully change penetration: base={pen_base:.4}, floating={pen_floating:.4}"
        );
        Ok(())
    }

    #[test]
    fn zero_root_biomass_yields_zero_oxygenation_bonus() -> Result<(), Box<dyn std::error::Error>> {
        let mut state = make_state();
        state.plant_guilds.clear();
        let bonus = root_oxygenation_bonus_cm(&state);
        assert!(
            bonus.abs() < f64::EPSILON,
            "zero root biomass should yield zero bonus: {bonus}"
        );

        // Also check with a rooted guild at zero biomass
        state.plant_guilds = vec![make_rooted_plant(0.0)];
        let bonus = root_oxygenation_bonus_cm(&state);
        assert!(
            bonus.abs() < f64::EPSILON,
            "zero-biomass rooted guild should yield zero bonus: {bonus}"
        );
        Ok(())
    }

    #[test]
    fn root_oxygenation_uses_named_parameter() -> Result<(), Box<dyn std::error::Error>> {
        let mut state = make_state();
        state.substrate_layers = vec![SubstrateLayerState {
            kind: SubstrateKind::ActivePlanted,
            depth_cm: 8.0,
            porosity: SubstrateKind::ActivePlanted.default_porosity(),
            ..SubstrateLayerState::default()
        }];
        state.refresh_habitat_registry();
        let volume_l = state.water_volume_l();
        state.water.dissolved_oxygen_mg_total = 7.0 * volume_l;
        state.microbe.decomposer_biomass_g = 10.0;
        state.microfauna.population_index = 0.0;
        state.plant_guilds = vec![make_rooted_plant(0.1)];

        let default_rate = state.process_params.rol_rate_cm_per_g;
        let bonus_default = root_oxygenation_bonus_cm(&state);

        state.process_params.rol_rate_cm_per_g = default_rate * 2.0;
        let bonus_doubled = root_oxygenation_bonus_cm(&state);

        assert!(
            bonus_doubled > bonus_default,
            "higher rol_rate_cm_per_g should increase the bonus: default={bonus_default:.6}, doubled={bonus_doubled:.6}"
        );
        let ratio = bonus_doubled / bonus_default.max(f64::MIN_POSITIVE);
        assert!(
            (1.8..=2.2).contains(&ratio),
            "low-biomass bonus should scale approximately linearly with rol_rate_cm_per_g: ratio={ratio:.4}"
        );
        Ok(())
    }

    #[test]
    fn fully_oxic_bed_reports_zero_root_oxygenation_bonus() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut state = make_state();
        state.substrate_layers = vec![SubstrateLayerState {
            kind: SubstrateKind::CoarsePorous,
            depth_cm: 6.0,
            porosity: SubstrateKind::CoarsePorous.default_porosity(),
            ..SubstrateLayerState::default()
        }];
        state.refresh_habitat_registry();
        let volume_l = state.water_volume_l();
        state.water.dissolved_oxygen_mg_total = 8.0 * volume_l;
        state.microbe.decomposer_biomass_g = 0.0;
        state.microfauna.population_index = 0.0;
        state.plant_guilds = vec![make_rooted_plant(20.0)];

        let breakdown = substrate_oxygenation_breakdown(&state);
        let total_depth = state.substrate_depth_cm();

        assert!(
            (breakdown.base_penetration_cm - total_depth).abs() < 1e-12,
            "low-demand substrate should already be fully oxic before ROL: base={:.6}, depth={total_depth:.6}",
            breakdown.base_penetration_cm
        );
        assert!(
            breakdown.root_oxygenation_bonus_cm.abs() < 1e-12,
            "once the diffusive front already spans the full bed, ROL should report zero remaining-depth bonus: {}",
            breakdown.root_oxygenation_bonus_cm
        );
        assert!(
            (breakdown.effective_penetration_cm - total_depth).abs() < 1e-12,
            "effective penetration should remain at the full bed depth: effective={:.6}, depth={total_depth:.6}",
            breakdown.effective_penetration_cm
        );

        Ok(())
    }

    #[test]
    fn root_oxygenation_dynamic_tracks_biomass_growth_and_decline(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let mut state = make_state();
        state.substrate_layers = vec![SubstrateLayerState {
            kind: SubstrateKind::ActivePlanted,
            depth_cm: 8.0,
            porosity: SubstrateKind::ActivePlanted.default_porosity(),
            ..SubstrateLayerState::default()
        }];
        state.refresh_habitat_registry();
        let volume_l = state.water_volume_l();
        state.water.dissolved_oxygen_mg_total = 7.0 * volume_l;
        state.microbe.decomposer_biomass_g = 10.0;
        state.microfauna.population_index = 0.0;

        state.plant_guilds = vec![make_rooted_plant(2.0)];
        step_substrate_zones(&mut state);
        let initial_penetration = state.substrate_o2_penetration_depth_cm();

        state.plant_guilds = vec![make_rooted_plant(12.0)];
        step_substrate_zones(&mut state);
        let grown_penetration = state.substrate_o2_penetration_depth_cm();

        state.plant_guilds = vec![make_rooted_plant(3.0)];
        step_substrate_zones(&mut state);
        let trimmed_penetration = state.substrate_o2_penetration_depth_cm();

        assert!(
            grown_penetration > initial_penetration,
            "more rooted biomass should deepen penetration as plants grow: initial={initial_penetration:.4}, grown={grown_penetration:.4}"
        );
        assert!(
            trimmed_penetration < grown_penetration,
            "reduced rooted biomass should shallow penetration after decline: grown={grown_penetration:.4}, trimmed={trimmed_penetration:.4}"
        );

        Ok(())
    }

    #[test]
    fn soil_rots_by_kind_warmth_and_oxygen_and_each_pool_gets_its_part() {
        // An hour of 10 liters of bed, in mg of C. 0.0143% of 55.1 g C a kg rot in a day, and a liter weighs 0.74 kg.
        let most = 10.0 * 0.74 * 55_100.0 * 1.43e-4 / 24.0;
        let soil = SubstrateKind::ActivePlanted;
        for (kind, left, celsius, oxygen, rots) in [
            (soil, 1.0, 25.0, 8.0, most * 8.0 / 8.5),
            (soil, 1.0, 15.0, 8.0, most * 4.0 / 8.5),
            (soil, 0.25, 25.0, 8.0, most * 2.0 / 8.5),
            (soil, 1.0, 25.0, 0.5, most / 2.0),
            (soil, 1.0, 25.0, 0.0, 0.0),
            (SubstrateKind::InertSand, 1.0, 25.0, 8.0, 0.0),
            (SubstrateKind::InertGravel, 1.0, 25.0, 8.0, 0.0),
            (SubstrateKind::CoarsePorous, 1.0, 25.0, 8.0, 0.0),
        ] {
            let mut state = TankState::new(SimSeed(49));
            state.substrate_layers[0].kind = kind;
            state.substrate_layers[0].organic_matter = kind.fresh_organic_matter(10.0 * left);
            state.water.temperature_c = celsius;
            state.water.dissolved_oxygen_mg_total = oxygen * state.water_volume_l();
            let pools = |state: &TankState| {
                let (water, bed) = (&state.water, &state.substrate_layers[0]);
                [
                    bed.organic_matter.c_mg,
                    water.dissolved_inorganic_carbon_mg_c_total,
                    bed.exchangeable_ammonia_mg_n_total,
                    bed.nutrient_store_mg_p_total,
                    water.dissolved_oxygen_mg_total,
                ]
            };
            let before = pools(&state);
            step_soil_breath(&mut state);
            let parts = [-1.0, 1.0, 3.55 / 55.1, 1.0 / 72.0, -32.0 / 12.0 / 0.9];
            for ((old, new), part) in before.into_iter().zip(pools(&state)).zip(parts) {
                let moved = new - old;
                assert!(
                    (moved - part * rots).abs() < 1e-4 * most,
                    "{kind:?} {moved} for {}",
                    part * rots
                );
            }
        }
    }
}
