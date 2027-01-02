use crate::bounds::{check_length, check_range};
use crate::systems::chemistry::{CARBONATE_PH_MAX, CARBONATE_PH_MIN};
use crate::types::{
    glass,
    growing::{MANY_MOLTS, MAX_STAGE_DAYS, MOST_NIGHTS_OF_SHELLS},
    ShrimpRuntimeParams, SimError, TankState, MAX_SHRIMP,
};

pub(crate) const MAX_ORGANIC_GRAMS: f64 = 1.0e6;
// Schema 19 uses a separate limit for the juvenile reserve.
const MAX_JUVENILE_RESERVE_G: f64 = MAX_ORGANIC_GRAMS + 498.0;
const MAX_JUVENILE_RESERVE_COMPONENT_MG: f64 = *crate::bounds::MASS_MG.end() + 498_000.0;

pub const MAX_EVENT_LOG_ENTRIES: usize = 200;

const SHRIMP_ROUTE_SUM_TOLERANCE: f64 = 1e-9;

pub fn validate_invariants(state: &TankState) -> Result<(), SimError> {
    validate_mutable_state(state)?;
    validate_configuration(state)?;
    validate_sums(state)
}

/// A caller may write a total without its habitats. Loading a save spreads the total over them instead.
fn validate_sums(state: &TankState) -> Result<(), SimError> {
    let (algae, microbe) = (&state.algae, &state.microbe);
    for (field, total, pools) in [
        (
            "algae.periphyton_biomass_g (sum of its habitats)",
            algae.periphyton_biomass_g,
            &algae.periphyton_by_habitat,
        ),
        (
            "microbe.decomposer_biomass_g (sum of its habitats)",
            microbe.decomposer_biomass_g,
            &microbe.decomposer_by_habitat,
        ),
    ] {
        let sum: f64 = pools.values().sum();
        let rounding = 1e-9 * total.max(sum);
        check_range(field, total, sum - rounding..=sum + rounding)?;
    }
    Ok(())
}

pub(crate) fn validate_stored_state(state: &TankState) -> Result<(), SimError> {
    // An hour drops what is over [`MAX_EVENT_LOG_ENTRIES`], so only a file can bring a long log.
    check_length(
        "event_log",
        state.event_log.len(),
        5 * MAX_EVENT_LOG_ENTRIES,
    )?;
    validate_mutable_state(state)?;
    validate_storage_ranges(state)?;
    validate_shells(state)
}

pub fn enforce_invariants(state: &mut TankState) -> Result<(), SimError> {
    validate_configuration(state)?;
    enforce_mutable_invariants(state)?;
    validate_shells(state)?;
    validate_sums(state)
}

pub(crate) fn enforce_mutable_invariants(state: &mut TankState) -> Result<(), SimError> {
    validate_mutable_state(state)?;

    if state.water.dissolved_oxygen_mg_total < 0.0 {
        tracing::warn!(
            metric = "clamp:do_floor_debt",
            value_mg = state.water.dissolved_oxygen_mg_total,
            day = state.environment.day,
            hour = state.environment.hour_of_day,
            "normalized negative dissolved oxygen"
        );
    }
    state.water.dissolved_oxygen_mg_total =
        normalized_non_negative_if_finite(state.water.dissolved_oxygen_mg_total);
    state.water.ph = state.water.ph.clamp(CARBONATE_PH_MIN, CARBONATE_PH_MAX);
    state.filter_state.biofilter_maturity_index =
        state.filter_state.biofilter_maturity_index.clamp(0.0, 1.0);
    state.filter_state.clogging_index = state.filter_state.clogging_index.clamp(0.0, 1.0);
    state.filter_state.seeded_biomass_index =
        state.filter_state.seeded_biomass_index.clamp(0.0, 1.0);
    state.algae.nuisance_index = state.algae.nuisance_index.clamp(0.0, 1.0);
    state.microbe.maturity_index = state.microbe.maturity_index.clamp(0.0, 1.0);
    state.microfauna.population_index = state.microfauna.population_index.clamp(0.0, 1.0);
    state.microfauna.grazing_pressure_index =
        state.microfauna.grazing_pressure_index.clamp(0.0, 1.0);
    state.animal.adult.condition_index = state.animal.adult.condition_index.clamp(0.0, 1.0);
    state.animal.sub_adult.condition_index = state.animal.sub_adult.condition_index.clamp(0.0, 1.0);
    state.animal.juvenile.condition_index = state.animal.juvenile.condition_index.clamp(0.0, 1.0);
    state.animal.molt_stress_index = state.animal.molt_stress_index.clamp(0.0, 1.0);
    state.animal.reproductive_readiness_index =
        state.animal.reproductive_readiness_index.clamp(0.0, 1.0);
    state.animal.failed_molt_accum = state.animal.failed_molt_accum.clamp(0.0, 1.0);
    let most_waiting = state.animal.most_waiting();
    state.animal.spawn_progress_accum = state.animal.spawn_progress_accum.clamp(-1.0, most_waiting);
    state.animal.hatch_success_carry = state.animal.hatch_success_carry.clamp(-1.0, 1.0);
    state.animal.egg_progress_days = state.animal.egg_progress_days.max(0.0);
    state.animal.egg_cohorts.retain(|c| c.count > 0);
    state.animal.adult.fit_ages();
    state.animal.sub_adult.fit_ages();
    state.animal.juvenile.fit_ages();
    state.stability_tracker.instability_index =
        state.stability_tracker.instability_index.clamp(0.0, 1.0);
    state.microbe.denitrifier_activity_index =
        state.microbe.denitrifier_activity_index.clamp(0.0, 1.0);

    for plant in &mut state.plant_guilds {
        plant.health_index = plant.health_index.clamp(0.0, 1.0);
        plant.crowding_index = plant.crowding_index.clamp(0.0, 1.0);
        plant.habitat_index = plant.habitat_index.clamp(0.0, 1.0);
    }
    let substrate_depth_cm = state.substrate_depth_cm();
    for layer in &mut state.substrate_layers {
        layer.cation_exchange_capacity_index = layer.cation_exchange_capacity_index.clamp(0.0, 1.0);
        layer.detritus_trapping_index = layer.detritus_trapping_index.clamp(0.0, 1.0);
        layer.low_oxygen_tendency_index = layer.low_oxygen_tendency_index.clamp(0.0, 1.0);
        layer.grazing_surface_index = layer.grazing_surface_index.clamp(0.0, 1.0);
        if layer.has_computed_o2_penetration_depth() {
            layer.o2_penetration_depth_cm = layer.o2_penetration_depth_cm.min(substrate_depth_cm);
        }
    }
    for habitat in &mut state.habitat_registry {
        habitat.colonizable_area_cm2 = habitat.colonizable_area_cm2.max(0.0);
        habitat.flow_exposure = habitat.flow_exposure.clamp(0.0, 1.0);
        habitat.oxygen_exposure = habitat.oxygen_exposure.clamp(0.0, 1.0);
        habitat.light_exposure = habitat.light_exposure.clamp(0.0, 1.0);
    }

    if state.event_log.len() > MAX_EVENT_LOG_ENTRIES {
        let keep_from = state.event_log.len() - MAX_EVENT_LOG_ENTRIES;
        state.event_log.drain(0..keep_from);
    }

    validate_storage_ranges(state)
}

pub(crate) fn validate_mutable_state(state: &TankState) -> Result<(), SimError> {
    check_non_negative(
        "ammonia_total_mg_n_total",
        state.water.ammonia_total_mg_n_total,
    )?;
    check_non_negative("nitrite_mg_n_total", state.water.nitrite_mg_n_total)?;
    check_non_negative("nitrate_mg_n_total", state.water.nitrate_mg_n_total)?;
    check_non_negative("phosphate_mg_p_total", state.water.phosphate_mg_p_total)?;
    check_non_negative(
        "dissolved_oxygen_mg_total",
        normalized_non_negative_if_finite(state.water.dissolved_oxygen_mg_total),
    )?;
    check_non_negative(
        "dissolved_inorganic_carbon_mg_c_total",
        state.water.dissolved_inorganic_carbon_mg_c_total,
    )?;
    check_non_negative(
        "dissolved_organic_carbon_mg_c_total",
        state.water.dissolved_organic_carbon_mg_c_total,
    )?;
    check_non_negative(
        "dissolved_organic_nitrogen_mg_n_total",
        state.water.dissolved_organic_nitrogen_mg_n_total,
    )?;
    check_non_negative("alkalinity_meq_total", state.water.alkalinity_meq_total)?;
    check_non_negative("calcium_mg_total", state.water.calcium_mg_total)?;
    check_non_negative("magnesium_mg_total", state.water.magnesium_mg_total)?;
    check_non_negative("sodium_mg_total", state.water.sodium_mg_total)?;
    check_non_negative("potassium_mg_total", state.water.potassium_mg_total)?;
    check_non_negative("bicarbonate_mg_total", state.water.bicarbonate_mg_total)?;
    check_non_negative("chloride_mg_total", state.water.chloride_mg_total)?;
    check_non_negative("sulfate_mg_total", state.water.sulfate_mg_total)?;
    check_organic(
        "detritus.particulate_organics",
        state.detritus.particulate_organics,
    )?;
    check_organic("detritus.fine_detritus", state.detritus.fine_detritus)?;
    let origins = &state.detritus.origins;
    for part in [origins.food, origins.bodies, origins.feces] {
        check_organic("detritus.origins", part)?;
    }
    check_unit_interval("detritus.origins.feces_worth", origins.feces_worth)?;
    check_non_negative(
        "dissolved_feed_residue_g_total",
        state.detritus.dissolved_feed_residue_g_total,
    )?;
    check_non_negative("decomposer_biomass_g", state.microbe.decomposer_biomass_g)?;
    check_non_negative(
        "ammonia_oxidizer_biomass_g",
        state.microbe.ammonia_oxidizer_biomass_g,
    )?;
    check_non_negative(
        "nitrite_oxidizer_biomass_g",
        state.microbe.nitrite_oxidizer_biomass_g,
    )?;
    check_non_negative("comammox_biomass_g", state.microbe.comammox_biomass_g)?;
    check_non_negative("cumulative_n2_export_mg_n", state.cumulative_n2_export_mg_n)?;
    for plant in &state.plant_guilds {
        check_non_negative("plant.biomass_g", plant.biomass_g)?;
    }
    for biomass in state.algae.periphyton_by_habitat.values() {
        check_range(
            "algae.periphyton_by_habitat[*]",
            *biomass,
            0.0..=MAX_ORGANIC_GRAMS,
        )?;
    }
    for biomass in state.microbe.decomposer_by_habitat.values() {
        check_range(
            "microbe.decomposer_by_habitat[*]",
            *biomass,
            0.0..=MAX_ORGANIC_GRAMS,
        )?;
    }
    glass::validate(&state.glass_patches)?;
    for layer in &state.substrate_layers {
        check_non_negative("substrate.colonizable_area_cm2", layer.colonizable_area_cm2)?;
    }
    check_non_negative("water.temperature_c", state.water.temperature_c)?;
    if state.water.temperature_c <= 0.0 {
        return Err(SimError::TemperatureTooLow {
            field: "water.temperature_c",
            value: state.water.temperature_c,
        });
    }
    if !state.water.ph.is_finite() {
        return Err(SimError::InvariantViolation {
            field: "water.ph",
            value: state.water.ph,
        });
    }

    check_non_negative("animal.fed.most", state.animal.fed.most)?;
    check_organic("microfauna.reserve", state.microfauna.reserve)?;
    check_organic("microfauna.digesting", state.microfauna.digesting)?;
    check_organic("animal.digesting", state.animal.digesting)?;
    check_organic("animal.digesting_given", state.animal.digesting_given)?;
    if state.animal.total_count() == 0 {
        // The next hour makes crumbs of a meal without shrimp.
        let crumbs = state.detritus.fine_detritus + state.animal.meal();
        check_organic("detritus.fine_detritus", crumbs)?;
    }
    check_organic("animal.adult.reserve", state.animal.adult.reserve)?;
    check_organic("animal.sub_adult.reserve", state.animal.sub_adult.reserve)?;
    check_organic_with_limits(
        "animal.juvenile.reserve",
        state.animal.juvenile.reserve,
        MAX_JUVENILE_RESERVE_G,
        MAX_JUVENILE_RESERVE_COMPONENT_MG,
    )?;
    if state.animal.berried_females_count > state.animal.adult.count {
        return Err(SimError::InvariantViolation {
            field: "animal.berried_females_count",
            value: f64::from(state.animal.berried_females_count),
        });
    }
    let egg_cohort_total: u64 = state
        .animal
        .egg_cohorts
        .iter()
        .map(|cohort| u64::from(cohort.count))
        .sum();
    if egg_cohort_total != u64::from(state.animal.berried_females_count) {
        return Err(SimError::InvariantViolation {
            field: "animal.egg_cohort_count_total",
            value: egg_cohort_total as f64,
        });
    }

    crate::bounds::validate_state_bounds(state)
}

/// Every hour adds to the crumbs, so their sum with the shells is for every hour too.
pub(crate) fn validate_shells(state: &TankState) -> Result<(), SimError> {
    let fields = [
        "animal.adult.shells",
        "animal.sub_adult.shells",
        "animal.juvenile.shells",
    ];
    // All of them may fall into it as crumbs.
    let mut crumbs = state.detritus.fine_detritus;
    for (field, shells) in fields.into_iter().zip(state.animal.shells()) {
        check_range(
            field,
            shells.len() as f64,
            0.0..=MOST_NIGHTS_OF_SHELLS as f64,
        )?;
        for shell in shells {
            check_organic(field, shell.shed)?;
            check_range(field, shell.body_g, 0.0..=MAX_ORGANIC_GRAMS)?;
            // Those of nobody, and what is all gone, no tank holds. Siphons may leave as little as a number can be.
            check_range(field, f64::from(shell.count), 1.0..=f64::from(u32::MAX))?;
            check_range(field, shell.left, f64::from_bits(1)..=1.0)?;
            crumbs += shell.matter();
        }
        check_organic(field, crumbs)?;
    }
    Ok(())
}

// Check stored projections before load can rebuild them, and before boundary
// enforcement can clamp an out-of-range index.
fn validate_storage_ranges(state: &TankState) -> Result<(), SimError> {
    check_range(
        "water.ph",
        state.water.ph,
        CARBONATE_PH_MIN..=CARBONATE_PH_MAX,
    )?;
    for (field, value) in [
        (
            "filter_state.biofilter_maturity_index",
            state.filter_state.biofilter_maturity_index,
        ),
        (
            "filter_state.clogging_index",
            state.filter_state.clogging_index,
        ),
        (
            "filter_state.seeded_biomass_index",
            state.filter_state.seeded_biomass_index,
        ),
        ("algae.nuisance_index", state.algae.nuisance_index),
        ("microbe.maturity_index", state.microbe.maturity_index),
        (
            "microbe.denitrifier_activity_index",
            state.microbe.denitrifier_activity_index,
        ),
        (
            "microfauna.population_index",
            state.microfauna.population_index,
        ),
        (
            "microfauna.grazing_pressure_index",
            state.microfauna.grazing_pressure_index,
        ),
        ("animal.molt_stress_index", state.animal.molt_stress_index),
        (
            "animal.reproductive_readiness_index",
            state.animal.reproductive_readiness_index,
        ),
        ("animal.fed.given", state.animal.fed.given),
        ("animal.fed.found", state.animal.fed.found),
        ("animal.fed.worth", state.animal.fed.worth),
        ("animal.failed_molt_accum", state.animal.failed_molt_accum),
        (
            "stability_tracker.instability_index",
            state.stability_tracker.instability_index,
        ),
    ] {
        check_unit_interval(field, value)?;
    }

    let animal = &state.animal;
    let params = &state.shrimp_params;
    check_non_negative("animal.egg_progress_days", animal.egg_progress_days)?;
    for (field, value, most) in [
        (
            "animal.spawn_progress_accum",
            animal.spawn_progress_accum,
            animal.most_waiting(),
        ),
        (
            "animal.hatch_success_carry",
            animal.hatch_success_carry,
            1.0,
        ),
    ] {
        check_range(field, value, -1.0..=most)?;
    }
    for (stage, [condition, reserve, ages], full_days) in [
        (
            &animal.adult,
            [
                "animal.adult.condition_index",
                "animal.adult.reserve",
                "animal.adult.ages",
            ],
            0.0,
        ),
        (
            &animal.sub_adult,
            [
                "animal.sub_adult.condition_index",
                "animal.sub_adult.reserve",
                "animal.sub_adult.ages",
            ],
            params.subadult_to_adult_days,
        ),
        (
            &animal.juvenile,
            [
                "animal.juvenile.condition_index",
                "animal.juvenile.reserve",
                "animal.juvenile.ages",
            ],
            params.juvenile_to_subadult_days,
        ),
    ] {
        check_unit_interval(condition, stage.condition_index)?;
        // One brood may come to hold all that its stage has.
        if stage.count > 0 {
            let store_g = stage.reserve.shrimp_body_g(params);
            check_range(reserve, store_g, 0.0..=MAX_ORGANIC_GRAMS)?;
        }
        // A file may name no brood of nobody.
        if stage.ages.iter().any(|group| group.count == 0) {
            return Err(SimError::InvariantViolation {
                field: ages,
                value: 0.0,
            });
        }
        let mut held = 0;
        for group in &stage.ages {
            held += u64::from(group.count);
            let days = (0.0..=full_days.max(MAX_STAGE_DAYS)).contains(&group.days);
            let store = (group.stored_g >= 0.0) & (group.stored_g <= MAX_ORGANIC_GRAMS);
            let molts = (0.0..=MANY_MOLTS + 1.0).contains(&group.molts);
            if !(days & store & molts) {
                let wrong = match (days, store) {
                    (false, _) => group.days,
                    (_, false) => group.stored_g,
                    _ => group.molts,
                };
                return Err(SimError::InvariantViolation {
                    field: ages,
                    value: wrong,
                });
            }
        }
        check_range(ages, held as f64, 0.0..=f64::from(stage.count))?;
    }
    for plant in &state.plant_guilds {
        check_unit_interval("plant.health_index", plant.health_index)?;
        check_unit_interval("plant.crowding_index", plant.crowding_index)?;
        check_unit_interval("plant.habitat_index", plant.habitat_index)?;
    }
    let substrate_depth_cm = state.substrate_depth_cm();
    for layer in &state.substrate_layers {
        // Negative values mark an uncomputed boundary in schema 19.
        check_range(
            "substrate.o2_penetration_depth_cm",
            layer.o2_penetration_depth_cm,
            f64::MIN..=substrate_depth_cm,
        )?;
        check_unit_interval(
            "substrate.cation_exchange_capacity_index",
            layer.cation_exchange_capacity_index,
        )?;
        check_unit_interval(
            "substrate.detritus_trapping_index",
            layer.detritus_trapping_index,
        )?;
        check_unit_interval(
            "substrate.low_oxygen_tendency_index",
            layer.low_oxygen_tendency_index,
        )?;
        check_unit_interval(
            "substrate.grazing_surface_index",
            layer.grazing_surface_index,
        )?;
    }
    for habitat in &state.habitat_registry {
        check_non_negative("habitat.colonizable_area_cm2", habitat.colonizable_area_cm2)?;
        check_unit_interval("habitat.flow_exposure", habitat.flow_exposure)?;
        check_unit_interval("habitat.oxygen_exposure", habitat.oxygen_exposure)?;
        check_unit_interval("habitat.light_exposure", habitat.light_exposure)?;
    }
    Ok(())
}

pub(crate) fn validate_configuration(state: &TankState) -> Result<(), SimError> {
    validate_process_params(&state.process_params)?;
    validate_shrimp_runtime_params(&state.shrimp_params)?;
    for (id, profile) in state.source_water_catalog.iter() {
        profile.validate(id)?;
    }
    Ok(())
}

pub fn validate_process_params(pp: &crate::ProcessParams) -> Result<(), SimError> {
    // Process parameters: reject negative coefficients that would produce
    // nonsensical physics (negative heat transfer, negative reaeration, etc.).
    check_positive("process.feed_n_to_c_ratio", pp.feed_n_to_c_ratio)?;
    if !(0.0..=1000.0).contains(&pp.feed_phosphorus_mg_per_g) {
        return Err(SimError::InvariantViolation {
            field: "process.feed_phosphorus_mg_per_g",
            value: pp.feed_phosphorus_mg_per_g,
        });
    }
    check_non_negative("process.o2_per_mg_n_nitrified", pp.o2_per_mg_n_nitrified)?;
    // Each nitrifier routes this fraction of its starting biomass to
    // dissolved organics. A larger debit would exceed the source pool.
    check_unit_interval(
        "process.aob_decay_rate_per_hour",
        pp.aob_decay_rate_per_hour,
    )?;
    check_unit_interval(
        "process.nob_decay_rate_per_hour",
        pp.nob_decay_rate_per_hour,
    )?;
    check_unit_interval(
        "process.comammox_decay_rate_per_hour",
        pp.comammox_decay_rate_per_hour,
    )?;
    check_non_negative("process.reaeration_kla_base", pp.reaeration_kla_base)?;
    check_non_negative("process.aeration_kla_boost", pp.aeration_kla_boost)?;
    check_non_negative("process.k_surface_w_per_m2_k", pp.k_surface_w_per_m2_k)?;
    check_non_negative("process.k_wall_w_per_m2_k", pp.k_wall_w_per_m2_k)?;
    check_non_negative(
        "process.background_bod_mg_o2_per_g_biomass_per_hour",
        pp.background_bod_mg_o2_per_g_biomass_per_hour,
    )?;
    check_non_negative(
        "process.decomposer_vmax_per_hour",
        pp.decomposer_vmax_per_hour,
    )?;
    check_non_negative(
        "process.aob_vmax_mg_n_per_g_per_hour",
        pp.aob_vmax_mg_n_per_g_per_hour,
    )?;
    check_non_negative(
        "process.nob_vmax_mg_n_per_g_per_hour",
        pp.nob_vmax_mg_n_per_g_per_hour,
    )?;
    check_non_negative(
        "process.respiration_dic_rate_mg_c_per_g_per_hour",
        pp.respiration_dic_rate_mg_c_per_g_per_hour,
    )?;
    check_non_negative(
        "process.photosynthesis_dic_rate_mg_c_per_g_per_hour",
        pp.photosynthesis_dic_rate_mg_c_per_g_per_hour,
    )?;
    check_non_negative(
        "process.plant_photosynthesis_o2_mg_per_g_per_hour",
        pp.plant_photosynthesis_o2_mg_per_g_per_hour,
    )?;
    check_non_negative(
        "process.denitrification_vmax_mg_n_per_l_per_hour",
        pp.denitrification_vmax_mg_n_per_l_per_hour,
    )?;
    check_non_negative(
        "process.denitrification_k_no3_mg_n_per_l",
        pp.denitrification_k_no3_mg_n_per_l,
    )?;
    check_non_negative(
        "process.denitrification_k_doc_mg_c_per_l",
        pp.denitrification_k_doc_mg_c_per_l,
    )?;
    check_non_negative(
        "process.denitrification_pore_water_mixing_factor",
        pp.denitrification_pore_water_mixing_factor,
    )?;
    check_non_negative(
        "process.denitrification_activity_maturation_days",
        pp.denitrification_activity_maturation_days,
    )?;
    check_non_negative("process.rol_rate_cm_per_g", pp.rol_rate_cm_per_g)?;
    check_open_unit_interval(
        "process.shrimp_assimilation_efficiency",
        pp.shrimp_assimilation_efficiency,
    )?;
    check_unit_interval(
        "process.shrimp_respiration_fraction_of_assimilated",
        pp.shrimp_respiration_fraction_of_assimilated,
    )?;
    check_unit_interval(
        "process.shrimp_excretion_fraction_of_assimilated",
        pp.shrimp_excretion_fraction_of_assimilated,
    )?;
    check_unit_interval(
        "process.shrimp_growth_fraction_of_assimilated",
        pp.shrimp_growth_fraction_of_assimilated,
    )?;
    check_unit_interval(
        "process.death_biomass_to_detritus_fraction",
        pp.death_biomass_to_detritus_fraction,
    )?;
    // Mortality routing stays closed-loop until the engine has an explicit
    // export destination for carcass removal.
    check_sum_close_to_one(
        "process.death_biomass_to_detritus_fraction",
        pp.death_biomass_to_detritus_fraction,
    )?;
    check_positive(
        "process.shrimp_o2_per_mg_c_respired",
        pp.shrimp_o2_per_mg_c_respired,
    )?;
    check_sum_close_to_one(
        "process.shrimp_assimilated_partition_sum",
        pp.shrimp_respiration_fraction_of_assimilated
            + pp.shrimp_excretion_fraction_of_assimilated
            + pp.shrimp_growth_fraction_of_assimilated,
    )?;
    check_open_unit_interval(
        "process.microfauna_assimilation_efficiency",
        pp.microfauna_assimilation_efficiency,
    )?;
    check_unit_interval(
        "process.microfauna_respiration_fraction_of_assimilated",
        pp.microfauna_respiration_fraction_of_assimilated,
    )?;
    check_unit_interval(
        "process.microfauna_excretion_fraction_of_assimilated",
        pp.microfauna_excretion_fraction_of_assimilated,
    )?;
    check_unit_interval(
        "process.microfauna_growth_fraction_of_assimilated",
        pp.microfauna_growth_fraction_of_assimilated,
    )?;
    check_sum_close_to_one(
        "process.microfauna_assimilated_partition_sum",
        pp.microfauna_respiration_fraction_of_assimilated
            + pp.microfauna_excretion_fraction_of_assimilated
            + pp.microfauna_growth_fraction_of_assimilated,
    )?;
    pp.validate_bounds()
}

pub fn validate_shrimp_runtime_params(params: &ShrimpRuntimeParams) -> Result<(), SimError> {
    check_positive(
        "shrimp_params.optimal_temp_min_c",
        params.optimal_temp_min_c,
    )?;
    check_positive(
        "shrimp_params.optimal_temp_max_c",
        params.optimal_temp_max_c,
    )?;
    check_strictly_increasing(
        "shrimp_params.optimal_temp_min_c",
        params.optimal_temp_min_c,
        "shrimp_params.optimal_temp_max_c",
        params.optimal_temp_max_c,
    )?;
    for (field, mass) in [
        ("shrimp_params.juvenile_mass_g", params.juvenile_mass_g),
        ("shrimp_params.sub_adult_mass_g", params.sub_adult_mass_g),
        ("shrimp_params.mature_mass_g", params.mature_mass_g),
        ("shrimp_params.adult_mass_g", params.adult_mass_g),
    ] {
        check_range(field, mass, 1e-9..=100.0)?;
    }
    check_strictly_increasing(
        "shrimp_params.juvenile_mass_g",
        params.juvenile_mass_g,
        "shrimp_params.sub_adult_mass_g",
        params.sub_adult_mass_g,
    )?;
    check_strictly_increasing(
        "shrimp_params.sub_adult_mass_g",
        params.sub_adult_mass_g,
        "shrimp_params.mature_mass_g",
        params.mature_mass_g,
    )?;
    check_strictly_increasing(
        "shrimp_params.mature_mass_g",
        params.mature_mass_g,
        "shrimp_params.adult_mass_g",
        params.adult_mass_g,
    )?;
    // The curve of growth divides by the way from here to the full body, so that has to be more than rounding.
    check_strictly_increasing(
        "shrimp_params.sub_adult_mass_g",
        params.sub_adult_mass_g,
        "shrimp_params.adult_mass_g",
        params.adult_mass_g * (1.0 - 1e-9),
    )?;
    for (low_name, low, high_name, high, max) in [
        (
            "shrimp_params.ph_min",
            params.ph_min,
            "shrimp_params.ph_max",
            params.ph_max,
            14.0,
        ),
        (
            "shrimp_params.kh_min_d",
            params.kh_min_d,
            "shrimp_params.kh_max_d",
            params.kh_max_d,
            f64::MAX,
        ),
    ] {
        check_range(low_name, low, 0.0..=max)?;
        check_range(high_name, high, 0.0..=max)?;
        check_strictly_increasing(low_name, low, high_name, high)?;
    }
    check_non_negative("shrimp_params.gh_min_d", params.gh_min_d)?;
    check_non_negative("shrimp_params.gh_max_d", params.gh_max_d)?;
    check_strictly_increasing(
        "shrimp_params.gh_min_d",
        params.gh_min_d,
        "shrimp_params.gh_max_d",
        params.gh_max_d,
    )?;
    check_range(
        "shrimp_params.base_mortality_factor",
        params.base_mortality_factor,
        0.0..=10.0,
    )?;
    check_unit_interval("shrimp_params.base_spawn_rate", params.base_spawn_rate)?;
    crate::bounds::check_range(
        "shrimp_params.egg_duration_days",
        f64::from(params.egg_duration_days),
        1.0..=3660.0,
    )?;
    let eggs = |temp_c| f64::from(params.egg_duration_days) / params.egg_pace(temp_c);
    let young = |temp_c| params.juvenile_to_subadult_days / params.juvenile_pace(temp_c);
    let curves: [(_, _, &dyn Fn(f64) -> f64); 2] = [
        ("shrimp_params.egg_days_at_c", params.egg_days_at_c, &eggs),
        (
            "shrimp_params.juvenile_days_at_c",
            params.juvenile_days_at_c,
            &young,
        ),
    ];
    for (field, curve, days_at) in curves {
        let Some([[a, _], [b, _], [c, _]]) = curve else {
            continue;
        };
        for [temp_c, days] in curve.into_iter().flatten() {
            check_positive(field, temp_c)?;
            check_range(field, days, 1.0..=3660.0)?;
        }
        check_strictly_increasing(field, a, field, b)?;
        check_strictly_increasing(field, b, field, c)?;
        // The curve only shares out the days of the profile, so a steep one could take for ever. That of the eggs
        // goes on into the cold below its first point.
        for temp_c in [0.0, a, b, c] {
            check_range(field, days_at(temp_c), 0.0..=3660.0)?;
        }
    }
    check_unit_interval(
        "shrimp_params.high_temp_repro_shoulder",
        params.high_temp_repro_shoulder.unwrap_or_default(),
    )?;
    check_unit_interval(
        "shrimp_params.hatch_success_base",
        params.hatch_success_base,
    )?;
    check_non_negative(
        "shrimp_params.juvenile_sensitivity",
        params.juvenile_sensitivity,
    )?;
    check_positive(
        "shrimp_params.high_temp_repro_penalty_start_c",
        params.high_temp_repro_penalty_start_c,
    )?;
    check_positive(
        "shrimp_params.high_temp_repro_penalty_full_c",
        params.high_temp_repro_penalty_full_c,
    )?;
    check_strictly_increasing(
        "shrimp_params.high_temp_repro_penalty_start_c",
        params.high_temp_repro_penalty_start_c,
        "shrimp_params.high_temp_repro_penalty_full_c",
        params.high_temp_repro_penalty_full_c,
    )?;
    if let Some(no_hatch_from_c) = params.no_hatch_from_c {
        check_positive("shrimp_params.no_hatch_from_c", no_hatch_from_c)?;
        for (field, below) in [
            (
                "shrimp_params.optimal_temp_max_c",
                params.optimal_temp_max_c,
            ),
            (
                "shrimp_params.high_temp_repro_penalty_start_c",
                params.high_temp_repro_penalty_start_c,
            ),
        ] {
            check_strictly_increasing(
                field,
                below,
                "shrimp_params.no_hatch_from_c",
                no_hatch_from_c,
            )?;
        }
    }
    check_positive(
        "shrimp_params.low_temp_repro_ramp_width_c",
        params.low_temp_repro_ramp_width_c,
    )?;
    check_positive(
        "shrimp_params.body_nitrogen_mg_per_g_wet_mass",
        params.body_nitrogen_mg_per_g_wet_mass,
    )?;
    check_positive(
        "shrimp_params.body_carbon_mg_per_g_wet_mass",
        params.body_carbon_mg_per_g_wet_mass,
    )?;
    check_positive(
        "shrimp_params.body_phosphorus_mg_per_g_wet_mass",
        params.body_phosphorus_mg_per_g_wet_mass,
    )?;
    crate::bounds::check_range(
        "shrimp_params.total_body_composition_mg_per_g_wet_mass",
        params.body_nitrogen_mg_per_g_wet_mass
            + params.body_carbon_mg_per_g_wet_mass
            + params.body_phosphorus_mg_per_g_wet_mass,
        // Reserves are divided by it. An animal holds some 200.
        1.0..=1000.0,
    )?;
    for (field, days) in [
        (
            "shrimp_params.juvenile_to_subadult_days",
            params.juvenile_to_subadult_days,
        ),
        (
            "shrimp_params.subadult_to_adult_days",
            params.subadult_to_adult_days,
        ),
    ] {
        check_positive(field, days)?;
    }
    check_unit_interval(
        "shrimp_params.juvenile_maturation_condition_threshold",
        params.juvenile_maturation_condition_threshold,
    )?;
    check_unit_interval(
        "shrimp_params.subadult_maturation_condition_threshold",
        params.subadult_maturation_condition_threshold,
    )?;
    check_positive(
        "shrimp_params.base_molt_interval_days",
        params.base_molt_interval_days,
    )?;
    check_non_negative(
        "shrimp_params.failed_molt_mortality_scale",
        params.failed_molt_mortality_scale,
    )?;
    check_non_negative(
        "shrimp_params.failed_molt_accum_increase_per_failed_stage",
        params.failed_molt_accum_increase_per_failed_stage,
    )?;
    check_non_negative(
        "shrimp_params.failed_molt_accum_recovery_per_successful_stage",
        params.failed_molt_accum_recovery_per_successful_stage,
    )?;
    check_unit_interval(
        "shrimp_params.failed_molt_stress_blend",
        params.failed_molt_stress_blend,
    )?;
    check_non_negative(
        "shrimp_params.sub_adult_sensitivity",
        params.sub_adult_sensitivity,
    )?;
    crate::bounds::check_range(
        "shrimp_params.base_clutch_size",
        f64::from(params.base_clutch_size),
        1.0..=f64::from(MAX_SHRIMP),
    )?;
    check_unit_interval(
        "shrimp_params.min_clutch_condition",
        params.min_clutch_condition,
    )?;
    check_positive("shrimp_params.ca_min_mg_per_l", params.ca_min_mg_per_l)?;
    check_positive("shrimp_params.mg_min_mg_per_l", params.mg_min_mg_per_l)?;
    check_positive(
        "shrimp_params.molt_reserve_fraction",
        params.molt_reserve_fraction,
    )?;
    check_unit_interval(
        "shrimp_params.molt_reserve_factor_floor",
        params.molt_reserve_factor_floor,
    )?;
    check_unit_interval(
        "shrimp_params.molt_condition_weight",
        params.molt_condition_weight,
    )?;
    check_unit_interval(
        "shrimp_params.molt_reserve_weight",
        params.molt_reserve_weight,
    )?;
    check_unit_interval(
        "shrimp_params.molt_failure_poor_condition_threshold",
        params.molt_failure_poor_condition_threshold,
    )?;
    check_unit_interval(
        "shrimp_params.molt_failure_instability_threshold",
        params.molt_failure_instability_threshold,
    )?;
    check_positive(
        "shrimp_params.temp_condition_low_divisor_c",
        params.temp_condition_low_divisor_c,
    )?;
    check_positive(
        "shrimp_params.temp_condition_high_divisor_c",
        params.temp_condition_high_divisor_c,
    )?;
    check_unit_interval(
        "shrimp_params.temp_condition_min_factor",
        params.temp_condition_min_factor,
    )?;
    check_unit_interval(
        "shrimp_params.molt_stress_warning_threshold",
        params.molt_stress_warning_threshold,
    )?;
    check_unit_interval(
        "shrimp_params.molt_stress_mortality_threshold",
        params.molt_stress_mortality_threshold,
    )?;
    check_unit_interval(
        "shrimp_params.molt_stress_mineral_gh_weight",
        params.molt_stress_mineral_gh_weight,
    )?;
    check_unit_interval(
        "shrimp_params.molt_stress_mineral_ca_weight",
        params.molt_stress_mineral_ca_weight,
    )?;
    check_unit_interval(
        "shrimp_params.molt_stress_mineral_mg_weight",
        params.molt_stress_mineral_mg_weight,
    )?;
    check_sum_close_to_one(
        "shrimp_params.molt_stress_mineral_gh_weight + shrimp_params.molt_stress_mineral_ca_weight + shrimp_params.molt_stress_mineral_mg_weight",
        params.molt_stress_mineral_gh_weight
            + params.molt_stress_mineral_ca_weight
            + params.molt_stress_mineral_mg_weight,
    )?;
    check_unit_interval(
        "shrimp_params.molt_stress_pressure_mineral_weight",
        params.molt_stress_pressure_mineral_weight,
    )?;
    check_unit_interval(
        "shrimp_params.molt_stress_pressure_instability_weight",
        params.molt_stress_pressure_instability_weight,
    )?;
    check_unit_interval(
        "shrimp_params.molt_stress_pressure_condition_weight",
        params.molt_stress_pressure_condition_weight,
    )?;
    check_unit_interval(
        "shrimp_params.molt_stress_condition_midpoint",
        params.molt_stress_condition_midpoint,
    )?;
    check_unit_interval(
        "shrimp_params.molt_stress_pressure_thermal_weight",
        params.molt_stress_pressure_thermal_weight,
    )?;
    check_unit_interval(
        "shrimp_params.molt_stress_thermal_cap",
        params.molt_stress_thermal_cap,
    )?;
    check_unit_interval(
        "shrimp_params.molt_stress_pressure_hourly_weight",
        params.molt_stress_pressure_hourly_weight,
    )?;
    check_unit_interval(
        "shrimp_params.molt_stress_rise_smoothing",
        params.molt_stress_rise_smoothing,
    )?;
    check_unit_interval(
        "shrimp_params.molt_stress_decay_smoothing",
        params.molt_stress_decay_smoothing,
    )?;
    check_positive(
        "shrimp_params.molt_gh_excess_penalty_divisor",
        params.molt_gh_excess_penalty_divisor,
    )?;
    check_unit_interval(
        "shrimp_params.molt_mineral_factor_floor",
        params.molt_mineral_factor_floor,
    )?;
    check_sum_close_to_one(
        "shrimp_params.molt_condition_weight + shrimp_params.molt_reserve_weight",
        params.molt_condition_weight + params.molt_reserve_weight,
    )?;
    check_positive(
        "shrimp_params.juvenile_molt_interval_days",
        params.juvenile_molt_interval_days,
    )?;
    check_positive(
        "shrimp_params.sub_adult_molt_interval_days",
        params.sub_adult_molt_interval_days,
    )?;
    check_unit_interval(
        "shrimp_params.molt_success_threshold",
        params.molt_success_threshold,
    )?;
    check_unit_interval(
        "shrimp_params.critical_molt_gh_ratio",
        params.critical_molt_gh_ratio,
    )?;
    check_non_negative(
        "shrimp_params.chloride_protection_factor",
        params.chloride_protection_factor,
    )?;
    check_non_negative(
        "shrimp_params.nh3_stress_threshold_mg_n_per_l",
        params.nh3_stress_threshold_mg_n_per_l,
    )?;
    check_non_negative(
        "shrimp_params.nh3_stress_response_scale",
        params.nh3_stress_response_scale,
    )?;
    check_positive(
        "shrimp_params.condition_do_reference_mg_l",
        params.condition_do_reference_mg_l,
    )?;
    check_non_negative(
        "shrimp_params.condition_nh3_sensitivity",
        params.condition_nh3_sensitivity,
    )?;
    check_non_negative(
        "shrimp_params.condition_nitrite_sensitivity",
        params.condition_nitrite_sensitivity,
    )?;
    check_unit_interval(
        "shrimp_params.condition_hourly_stress_penalty_weight",
        params.condition_hourly_stress_penalty_weight,
    )?;
    check_non_negative(
        "shrimp_params.density_repro_threshold_per_l",
        params.density_repro_threshold_per_l,
    )?;
    check_positive(
        "shrimp_params.density_repro_half_suppression_per_l",
        params.density_repro_half_suppression_per_l,
    )?;
    check_strictly_increasing(
        "shrimp_params.density_repro_threshold_per_l",
        params.density_repro_threshold_per_l,
        "shrimp_params.density_repro_half_suppression_per_l",
        params.density_repro_half_suppression_per_l,
    )?;
    check_non_negative(
        "shrimp_params.hatchling_loss_cm2_per_day",
        params.hatchling_loss_cm2_per_day,
    )?;
    check_non_negative(
        "shrimp_params.tan_repro_threshold_mg_n_per_l",
        params.tan_repro_threshold_mg_n_per_l,
    )?;
    check_positive(
        "shrimp_params.tan_repro_full_suppression_mg_n_per_l",
        params.tan_repro_full_suppression_mg_n_per_l,
    )?;
    check_strictly_increasing(
        "shrimp_params.tan_repro_threshold_mg_n_per_l",
        params.tan_repro_threshold_mg_n_per_l,
        "shrimp_params.tan_repro_full_suppression_mg_n_per_l",
        params.tan_repro_full_suppression_mg_n_per_l,
    )?;
    check_non_negative(
        "shrimp_params.no2_repro_threshold_mg_n_per_l",
        params.no2_repro_threshold_mg_n_per_l,
    )?;
    check_positive(
        "shrimp_params.no2_repro_full_suppression_mg_n_per_l",
        params.no2_repro_full_suppression_mg_n_per_l,
    )?;
    check_strictly_increasing(
        "shrimp_params.no2_repro_threshold_mg_n_per_l",
        params.no2_repro_threshold_mg_n_per_l,
        "shrimp_params.no2_repro_full_suppression_mg_n_per_l",
        params.no2_repro_full_suppression_mg_n_per_l,
    )?;
    check_positive(
        "shrimp_params.egg_drop_temp_swing_c",
        params.egg_drop_temp_swing_c,
    )?;
    check_unit_interval(
        "shrimp_params.egg_drop_instability_threshold",
        params.egg_drop_instability_threshold,
    )?;
    check_unit_interval(
        "shrimp_params.egg_drop_max_probability",
        params.egg_drop_max_probability,
    )?;
    check_positive(
        "shrimp_params.egg_oxygen_reference_mg_l",
        params.egg_oxygen_reference_mg_l,
    )?;
    check_unit_interval(
        "shrimp_params.reproductive_readiness_smoothing",
        params.reproductive_readiness_smoothing,
    )?;
    check_unit_interval(
        "shrimp_params.full_clutch_condition_threshold",
        params.full_clutch_condition_threshold,
    )?;
    check_strictly_increasing(
        "shrimp_params.min_clutch_condition",
        params.min_clutch_condition,
        "shrimp_params.full_clutch_condition_threshold",
        params.full_clutch_condition_threshold,
    )?;
    check_positive(
        "shrimp_params.instability_temp_swing_c",
        params.instability_temp_swing_c,
    )?;
    check_positive(
        "shrimp_params.instability_ph_swing",
        params.instability_ph_swing,
    )?;
    check_positive(
        "shrimp_params.instability_gh_swing_d",
        params.instability_gh_swing_d,
    )?;
    check_positive(
        "shrimp_params.instability_do_swing_mg_l",
        params.instability_do_swing_mg_l,
    )?;
    check_unit_interval(
        "shrimp_params.instability_rise_smoothing",
        params.instability_rise_smoothing,
    )?;
    check_unit_interval(
        "shrimp_params.instability_decay_smoothing",
        params.instability_decay_smoothing,
    )?;
    check_range(
        "shrimp_params.osmotic_acclimation_tau_days",
        params.osmotic_acclimation_tau_days,
        0.1..=365.0,
    )?;
    check_range(
        "shrimp_params.osmotic_shock_gh_scale_d",
        params.osmotic_shock_gh_scale_d,
        0.01..=100.0,
    )?;
    check_range(
        "shrimp_params.osmotic_shock_kh_scale_d",
        params.osmotic_shock_kh_scale_d,
        0.01..=100.0,
    )?;
    check_range(
        "shrimp_params.osmotic_shock_tds_scale_mg_per_l",
        params.osmotic_shock_tds_scale_mg_per_l,
        1.0..=10_000.0,
    )?;
    check_range(
        "shrimp_params.osmotic_shock_deadband",
        params.osmotic_shock_deadband,
        0.0..=0.95,
    )?;
    check_range(
        "shrimp_params.osmotic_stress_response_scale",
        params.osmotic_stress_response_scale,
        0.0..=10.0,
    )?;
    check_unit_interval(
        "shrimp_params.osmotic_molt_risk_weight",
        params.osmotic_molt_risk_weight,
    )?;
    check_strictly_increasing(
        "shrimp_params.juvenile_molt_interval_days",
        params.juvenile_molt_interval_days,
        "shrimp_params.sub_adult_molt_interval_days",
        params.sub_adult_molt_interval_days,
    )?;
    check_strictly_increasing(
        "shrimp_params.sub_adult_molt_interval_days",
        params.sub_adult_molt_interval_days,
        "shrimp_params.base_molt_interval_days",
        params.base_molt_interval_days,
    )?;

    Ok(())
}

fn normalized_non_negative_if_finite(value: f64) -> f64 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        value
    }
}

fn check_organic(field: &'static str, pool: crate::OrganicMass) -> Result<(), SimError> {
    check_organic_with_limits(
        field,
        pool,
        MAX_ORGANIC_GRAMS,
        *crate::bounds::MASS_MG.end(),
    )
}

fn check_organic_with_limits(
    field: &'static str,
    pool: crate::OrganicMass,
    max_mass_g: f64,
    max_component_mg: f64,
) -> Result<(), SimError> {
    for amount in [pool.n_mg, pool.c_mg, pool.p_mg] {
        crate::bounds::check_range(field, amount, 0.0..=max_component_mg)?;
    }
    crate::bounds::check_range(field, pool.dry_mass_g(), 0.0..=max_mass_g)
}

fn check_non_negative(field: &'static str, value: f64) -> Result<(), SimError> {
    if !value.is_finite() || value < 0.0 {
        Err(SimError::InvariantViolation { field, value })
    } else {
        Ok(())
    }
}

fn check_positive(field: &'static str, value: f64) -> Result<(), SimError> {
    if !value.is_finite() || value <= 0.0 {
        Err(SimError::InvariantViolation { field, value })
    } else {
        Ok(())
    }
}

fn check_unit_interval(field: &'static str, value: f64) -> Result<(), SimError> {
    if !value.is_finite() || !(0.0..=1.0).contains(&value) {
        Err(SimError::InvariantViolation { field, value })
    } else {
        Ok(())
    }
}

fn check_open_unit_interval(field: &'static str, value: f64) -> Result<(), SimError> {
    if !value.is_finite() || value <= 0.0 || value >= 1.0 {
        Err(SimError::InvariantViolation { field, value })
    } else {
        Ok(())
    }
}

fn check_sum_close_to_one(field: &'static str, value: f64) -> Result<(), SimError> {
    if !value.is_finite() || (value - 1.0).abs() > SHRIMP_ROUTE_SUM_TOLERANCE {
        Err(SimError::InvariantViolation { field, value })
    } else {
        Ok(())
    }
}

fn check_strictly_increasing(
    lower_field: &'static str,
    lower_value: f64,
    upper_field: &'static str,
    upper_value: f64,
) -> Result<(), SimError> {
    if lower_value >= upper_value {
        Err(SimError::OrderingViolation {
            lower_field,
            lower_value,
            upper_field,
            upper_value,
        })
    } else {
        Ok(())
    }
}
