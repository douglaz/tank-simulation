use std::ops::RangeInclusive;

use crate::{
    invariants::MAX_ORGANIC_GRAMS,
    rng::SimRng,
    systems::chemistry::{bicarbonate_mass_upper_bound_mg, resolve_carbonate_state},
    types::{PlantGuild, ProcessParams, SimError, TankState, MAX_SHRIMP, MAX_SIMULATION_DAY},
};

const FRACTION: RangeInclusive<f64> = 0.0..=1.0;
/// Shrimp eat the more of a thing the less it is worth, so nothing is worth next to nothing.
const WORTH: RangeInclusive<f64> = 0.01..=1.0;
pub(crate) const MAX_HOURLY_HEAT_STRESS: f64 = 100.0;
pub(crate) const MASS_MG: RangeInclusive<f64> = 0.0..=1.0e15;
pub(crate) const MAX_ACCLIMATED_IONIC_BASELINE: f64 = 1.0e32;
const BIOMASS_G: RangeInclusive<f64> = 0.0..=MAX_ORGANIC_GRAMS;
const DIMENSION_CM: RangeInclusive<f64> = f64::from_bits(1)..=10_000.0;
const TEMPERATURE_C: RangeInclusive<f64> = f64::from_bits(1)..=100.0_f64.next_down();

pub(crate) fn check_range(
    field: &'static str,
    value: f64,
    bounds: RangeInclusive<f64>,
) -> Result<(), SimError> {
    if bounds.contains(&value) {
        Ok(())
    } else {
        Err(SimError::InvariantViolation { field, value })
    }
}

pub(crate) fn check_length(field: &'static str, length: usize, max: usize) -> Result<(), SimError> {
    if length <= max {
        Ok(())
    } else {
        Err(SimError::TooLong { field, length, max })
    }
}

/// Every hour works through these lists. Ages and shells have bounds of their own, and a list of habitats that is a
/// map has one entry for each. `docs/API.md` says how long they get in a tank.
fn validate_lengths(state: &TankState) -> Result<(), SimError> {
    let plants = &state.plant_guilds;
    let of = |guild| plants.iter().filter(|p| p.guild == guild).count();
    let params = &state.shrimp_params;
    for (field, length, max) in [
        ("plant_guilds of one guild", of(PlantGuild::FastStem), 1),
        (
            "plant_guilds of one guild",
            of(PlantGuild::RootFeedingRosette),
            1,
        ),
        ("plant_guilds of one guild", of(PlantGuild::Moss), 1),
        ("substrate_layers", state.substrate_layers.len(), 16),
        ("habitat_registry", state.habitat_registry.len(), 64),
        ("source_water_catalog", state.source_water_catalog.len(), 64),
        // One of each night. No eggs take more than 3660 days.
        ("animal.egg_cohorts", state.animal.egg_cohorts.len(), 4000),
        // Kinds of events, and those of a failed molt for each cause.
        ("last_event_day", state.last_event_day.len(), 128),
        ("shrimp_params.species_name", params.species_name.len(), 100),
    ] {
        check_length(field, length, max)?;
    }
    for name in state.source_water_catalog.keys() {
        check_length("source_water_catalog name", name.len(), 64)?;
    }
    for kind in state.last_event_day.keys() {
        check_length("last_event_day name", kind.len(), 100)?;
    }
    Ok(())
}

pub(crate) fn validate_state_bounds(state: &TankState) -> Result<(), SimError> {
    let geometry = &state.geometry;
    let clock = &state.environment;
    let hardware = &state.hardware;
    let water = &state.water;
    let animal = &state.animal;
    if clock.day > MAX_SIMULATION_DAY {
        return Err(SimError::ClockExhausted);
    }

    for (field, value, bounds) in [
        ("geometry.length_cm", geometry.length_cm, DIMENSION_CM),
        ("geometry.width_cm", geometry.width_cm, DIMENSION_CM),
        ("geometry.height_cm", geometry.height_cm, DIMENSION_CM),
        (
            "geometry.fill_height_cm",
            geometry.fill_height_cm,
            *DIMENSION_CM.start()..=geometry.height_cm,
        ),
        (
            "geometry.glass_thickness_mm",
            geometry.glass_thickness_mm,
            0.0..=1000.0,
        ),
        (
            "geometry.lid_exchange_factor",
            geometry.lid_exchange_factor,
            FRACTION,
        ),
        (
            "geometry.hardscape_area_cm2",
            geometry.hardscape_area_cm2,
            0.0..=1.0e10,
        ),
        (
            "geometry.water_volume_l",
            state.water_volume_l(),
            f64::EPSILON.next_up()..=1.0e9,
        ),
        (
            "environment.hour_of_day",
            f64::from(clock.hour_of_day),
            0.0..=23.0,
        ),
        (
            "environment.ambient_temp_c",
            clock.ambient_temp_c,
            TEMPERATURE_C,
        ),
        (
            "rng.draws",
            state.rng.draws() as f64,
            0.0..=SimRng::max_draws_at_day(clock.day) as f64,
        ),
        (
            "hardware.light.intensity_index",
            hardware.light.intensity_index,
            FRACTION,
        ),
        (
            "hardware.filter.cleanliness_index",
            hardware.filter.cleanliness_index,
            FRACTION,
        ),
        (
            "hardware.aeration.intensity",
            hardware.aeration.intensity,
            FRACTION,
        ),
        (
            "hardware.light.photoperiod_hours",
            hardware.light.photoperiod_hours,
            0.0..=24.0,
        ),
        (
            "hardware.heater.setpoint_c",
            hardware.heater.setpoint_c,
            TEMPERATURE_C,
        ),
        (
            "hardware.heater.deadband_c",
            hardware.heater.deadband_c,
            0.0..=100.0,
        ),
        (
            "hardware.heater.max_watts",
            hardware.heater.max_watts,
            0.0..=100_000.0,
        ),
        (
            "hardware.heater.last_output_w",
            hardware.heater.last_output_w,
            0.0..=100_000.0,
        ),
        (
            "hardware.heater.efficiency",
            hardware.heater.efficiency,
            FRACTION,
        ),
        (
            "hardware.filter.flow_lph",
            hardware.filter.flow_lph,
            0.0..=crate::types::actions::MAX_FILTER_FLOW_LPH,
        ),
        (
            "hardware.filter.media_area_cm2",
            hardware.filter.media_area_cm2,
            0.0..=1.0e10,
        ),
        ("water.temperature_c", water.temperature_c, TEMPERATURE_C),
        (
            "water.ammonia_total_mg_n_total",
            water.ammonia_total_mg_n_total,
            MASS_MG,
        ),
        (
            "water.nitrite_mg_n_total",
            water.nitrite_mg_n_total,
            MASS_MG,
        ),
        (
            "water.nitrate_mg_n_total",
            water.nitrate_mg_n_total,
            MASS_MG,
        ),
        (
            "water.phosphate_mg_p_total",
            water.phosphate_mg_p_total,
            MASS_MG,
        ),
        (
            "water.dissolved_inorganic_carbon_mg_c_total",
            water.dissolved_inorganic_carbon_mg_c_total,
            MASS_MG,
        ),
        (
            "water.dissolved_organic_carbon_mg_c_total",
            water.dissolved_organic_carbon_mg_c_total,
            MASS_MG,
        ),
        (
            "water.dissolved_organic_nitrogen_mg_n_total",
            water.dissolved_organic_nitrogen_mg_n_total,
            MASS_MG,
        ),
        (
            "water.alkalinity_meq_total",
            water.alkalinity_meq_total,
            MASS_MG,
        ),
        ("water.calcium_mg_total", water.calcium_mg_total, MASS_MG),
        (
            "water.magnesium_mg_total",
            water.magnesium_mg_total,
            MASS_MG,
        ),
        ("water.sodium_mg_total", water.sodium_mg_total, MASS_MG),
        (
            "water.potassium_mg_total",
            water.potassium_mg_total,
            MASS_MG,
        ),
        (
            "water.bicarbonate_mg_total",
            water.bicarbonate_mg_total,
            MASS_MG,
        ),
        ("water.chloride_mg_total", water.chloride_mg_total, MASS_MG),
        ("water.sulfate_mg_total", water.sulfate_mg_total, MASS_MG),
        (
            "water.dissolved_oxygen_mg_total",
            water.dissolved_oxygen_mg_total.abs(),
            MASS_MG,
        ),
        (
            "detritus.dissolved_feed_residue_g_total",
            state.detritus.dissolved_feed_residue_g_total,
            BIOMASS_G,
        ),
        (
            "algae.suspended_biomass_g",
            state.algae.suspended_biomass_g,
            BIOMASS_G,
        ),
        (
            "algae.periphyton_biomass_g",
            state.algae.periphyton_biomass_g,
            BIOMASS_G,
        ),
        (
            "microbe.decomposer_biomass_g",
            state.microbe.decomposer_biomass_g,
            BIOMASS_G,
        ),
        (
            "microbe.surface_film_biomass_g",
            state.microbe.surface_film_biomass_g,
            BIOMASS_G,
        ),
        (
            "microbe.ammonia_oxidizer_biomass_g",
            state.microbe.ammonia_oxidizer_biomass_g,
            BIOMASS_G,
        ),
        (
            "microbe.nitrite_oxidizer_biomass_g",
            state.microbe.nitrite_oxidizer_biomass_g,
            BIOMASS_G,
        ),
        (
            "microbe.comammox_biomass_g",
            state.microbe.comammox_biomass_g,
            BIOMASS_G,
        ),
        (
            "animal.juvenile_pace",
            animal.juvenile_pace,
            3660.0_f64.recip()..=3660.0,
        ),
        (
            "animal.hourly_nh3_stress_accum",
            animal.hourly_nh3_stress_accum,
            0.0..=1.0e40,
        ),
        (
            "animal.hourly_nitrite_stress_accum",
            animal.hourly_nitrite_stress_accum,
            0.0..=1.0e40,
        ),
        (
            "animal.hourly_low_do_stress_accum",
            animal.hourly_low_do_stress_accum,
            0.0..=100.0,
        ),
        (
            "animal.hourly_heat_stress_accum",
            animal.hourly_heat_stress_accum,
            0.0..=MAX_HOURLY_HEAT_STRESS,
        ),
        (
            "animal.hourly_cold_stress_accum",
            animal.hourly_cold_stress_accum,
            0.0..=100.0,
        ),
        (
            "animal.hourly_instability_stress_accum",
            animal.hourly_instability_stress_accum,
            0.0..=100.0,
        ),
        (
            "animal.osmotic_stress_index",
            animal.osmotic_stress_index,
            FRACTION,
        ),
        (
            "animal.hourly_osmotic_stress_accum",
            animal.hourly_osmotic_stress_accum,
            0.0..=100.0,
        ),
        (
            "animal.acclimated_gh_d",
            animal.acclimated_gh_d,
            0.0..=MAX_ACCLIMATED_IONIC_BASELINE,
        ),
        (
            "animal.acclimated_kh_d",
            animal.acclimated_kh_d,
            0.0..=MAX_ACCLIMATED_IONIC_BASELINE,
        ),
        (
            "animal.acclimated_tds_mg_per_l",
            animal.acclimated_tds_mg_per_l,
            0.0..=MAX_ACCLIMATED_IONIC_BASELINE,
        ),
        (
            "stability_tracker.prev_temp_c",
            state.stability_tracker.prev_temp_c,
            TEMPERATURE_C,
        ),
        (
            "stability_tracker.prev_ph",
            state.stability_tracker.prev_ph,
            0.0..=14.0,
        ),
        (
            "stability_tracker.prev_gh_d",
            state.stability_tracker.prev_gh_d,
            0.0..=1.0e32,
        ),
        (
            "stability_tracker.prev_do_mg_l",
            state.stability_tracker.prev_do_mg_l,
            0.0..=1.0e32,
        ),
        (
            "stability_tracker.last_temp_swing_c",
            state.stability_tracker.last_temp_swing_c,
            0.0..=100.0,
        ),
    ] {
        check_range(field, value, bounds)?;
    }
    check_range(
        "animal.daily_water_mismatch",
        animal.daily_water_mismatch,
        FRACTION,
    )?;
    for eaten_g in animal.given_by_hour {
        check_range("animal.given_by_hour", eaten_g, BIOMASS_G)?;
    }
    let larvae_max = if state.shrimp_params.saltwater_development {
        MAX_SHRIMP
    } else {
        0
    };
    check_range(
        "animal.saltwater_larvae count",
        f64::from(animal.saltwater_larvae_count()),
        0.0..=f64::from(larvae_max),
    )?;
    validate_lengths(state)?;
    if animal.total_count() > MAX_SHRIMP {
        return Err(SimError::ShrimpCapacityExceeded);
    }
    // Leave room for rounding in the bound. Only near the ceiling do we
    // need the exact projection the save loader will reconstruct.
    if bicarbonate_mass_upper_bound_mg(water) >= *MASS_MG.end() * 0.5 {
        let mut projected = water.clone();
        resolve_carbonate_state(&mut projected, state.water_volume_l());
        check_range(
            "water.bicarbonate_mg_total",
            projected.bicarbonate_mg_total,
            MASS_MG,
        )?;
    }
    for cohort in &animal.egg_cohorts {
        check_range(
            "animal.egg_cohorts.progress_days",
            cohort.progress_days,
            0.0..=3660.0,
        )?;
        check_range(
            "animal.egg_cohorts.eggs",
            f64::from(cohort.eggs),
            f64::from(state.shrimp_params.base_clutch_size.min(1))
                ..=f64::from(state.shrimp_params.base_clutch_size),
        )?;
        if let Some(ripened_c) = cohort.ripened_c {
            check_range("animal.egg_cohorts.ripened_c", ripened_c, TEMPERATURE_C)?;
        }
    }
    for plant in &state.plant_guilds {
        check_range("plant.biomass_g", plant.biomass_g, BIOMASS_G)?;
        for (x, field) in ["plant.tissue_mg_per_g[0]", "plant.tissue_mg_per_g[1]"]
            .into_iter()
            .enumerate()
        {
            let range = crate::LEAST_PLANT_TISSUE[x]..=crate::FULL_PLANT_TISSUE[x];
            check_range(field, plant.tissue_mg_per_g[x], range)?;
        }
        for (field, bias) in [
            (
                "plant.water_column_uptake_bias",
                plant.water_column_uptake_bias,
            ),
            ("plant.substrate_uptake_bias", plant.substrate_uptake_bias),
        ] {
            if let Some(bias) = bias {
                check_range(field, bias, FRACTION)?;
            }
        }
    }
    for layer in &state.substrate_layers {
        check_range("substrate.depth_cm", layer.depth_cm, 0.0..=10_000.0)?;
        check_range(
            "substrate.nutrient_store_mg_n_total",
            layer.nutrient_store_mg_n_total,
            MASS_MG,
        )?;
        check_range(
            "substrate.nutrient_store_mg_p_total",
            layer.nutrient_store_mg_p_total,
            MASS_MG,
        )?;
        check_range(
            "substrate.exchangeable_ammonia_mg_n_total",
            layer.exchangeable_ammonia_mg_n_total,
            MASS_MG,
        )?;
        if !layer.kind.is_cec_reactive_substrate() {
            check_range(
                "substrate.exchangeable_ammonia_mg_n_total (inert substrate)",
                layer.exchangeable_ammonia_mg_n_total,
                0.0..=0.0,
            )?;
        }
        // Only a planted soil has humus to rot.
        let humus = if layer.kind == crate::SubstrateKind::ActivePlanted {
            MASS_MG
        } else {
            0.0..=0.0
        };
        for (field, value) in [
            ("substrate.organic_matter.n_mg", layer.organic_matter.n_mg),
            ("substrate.organic_matter.c_mg", layer.organic_matter.c_mg),
            ("substrate.organic_matter.p_mg", layer.organic_matter.p_mg),
        ] {
            check_range(field, value, humus.clone())?;
        }
        let acidity_bounds = if layer.kind == crate::SubstrateKind::ActivePlanted {
            MASS_MG
        } else {
            0.0..=0.0
        };
        for (field, value) in [
            (
                "substrate.acidity.remaining_meq",
                layer.acidity.remaining_meq,
            ),
            ("substrate.acidity.calcium_mg", layer.acidity.calcium_mg),
            ("substrate.acidity.magnesium_mg", layer.acidity.magnesium_mg),
            ("substrate.acidity.sodium_mg", layer.acidity.sodium_mg),
            ("substrate.acidity.potassium_mg", layer.acidity.potassium_mg),
        ] {
            check_range(field, value, acidity_bounds.clone())?;
        }
        check_range(
            "substrate.colonizable_area_factor",
            layer.colonizable_area_factor,
            0.0..=10_000.0,
        )?;
        check_range("substrate.porosity", layer.porosity, FRACTION)?;
    }
    validate_events(state)?;
    for day in state.last_event_day.values() {
        check_range(
            "last_event_day",
            f64::from(*day),
            0.0..=f64::from(clock.day),
        )?;
    }
    Ok(())
}

pub(crate) fn validate_events(state: &TankState) -> Result<(), SimError> {
    let today = state.environment.day;
    for event in &state.event_log {
        let (text, causes) = (event.summary.len(), event.cause_codes.len());
        // Every hour looks at the whole log, so what is wrong is asked only of one that is.
        if event.day <= today && event.hour <= 23 && text <= 1000 && causes <= 32 {
            continue;
        }
        check_range(
            "event_log.day",
            f64::from(event.day),
            0.0..=f64::from(today),
        )?;
        check_range("event_log.hour", f64::from(event.hour), 0.0..=23.0)?;
        check_length("event_log.summary", text, 1000)?;
        check_length("event_log.cause_codes", causes, 32)?;
    }
    Ok(())
}

// Keep this list exhaustive so new parameters must get an admission rule.
macro_rules! process_bounds {
    ($($field:ident: $bounds:expr,)*) => {
        impl ProcessParams {
            pub(crate) fn validate_bounds(&self) -> Result<(), SimError> {
                let Self { $($field,)* } = self;
                $(check_range(concat!("process.", stringify!($field)), *$field, $bounds)?;)*
                Ok(())
            }
        }
    };
}

process_bounds! {
    mineralization_rate_per_day: FRACTION,
    nitrification_vmax: 0.0..=10_000.0,
    reaeration_kla_base: 0.0..=10.0,
    aeration_kla_boost: 0.0..=10.0,
    background_bod_mg_o2_per_g_biomass_per_hour: 0.0..=10_000.0,
    plant_photosynthesis_o2_mg_per_g_per_hour: 0.0..=10_000.0,
    respiration_dic_rate_mg_c_per_g_per_hour: 0.0..=10_000.0,
    photosynthesis_dic_rate_mg_c_per_g_per_hour: 0.0..=10_000.0,
    k_surface_w_per_m2_k: 0.0..=10_000.0,
    k_wall_w_per_m2_k: 0.0..=10_000.0,
    feed_leach_rate_per_hour: FRACTION,
    fine_detritus_dissolution_rate_per_hour: FRACTION,
    litter_dissolution_rate_per_hour: FRACTION,
    body_dissolution_rate_per_hour: FRACTION,
    drifting_crumb_share: FRACTION,
    feed_n_to_c_ratio: FRACTION,
    feed_phosphorus_mg_per_g: 0.0..=1000.0,
    decomposer_vmax_per_hour: FRACTION,
    decomposer_k_doc_mg_c_per_l: 0.0..=1.0e9,
    decomposer_k_do_mg_per_l: 0.0..=1.0e9,
    decomposer_growth_yield: FRACTION,
    decomposer_decay_rate_per_hour: FRACTION,
    aob_vmax_mg_n_per_g_per_hour: 0.0..=10_000.0,
    aob_k_tan_mg_n_per_l: 0.0..=1.0e9,
    aob_k_do_mg_per_l: 0.0..=1.0e9,
    aob_growth_yield: 0.0..=0.1,
    aob_decay_rate_per_hour: FRACTION,
    nob_vmax_mg_n_per_g_per_hour: 0.0..=10_000.0,
    nob_k_nitrite_mg_n_per_l: 0.0..=1.0e9,
    nob_k_do_mg_per_l: 0.0..=1.0e9,
    nob_growth_yield: 0.0..=0.1,
    nob_decay_rate_per_hour: FRACTION,
    comammox_vmax_fraction: FRACTION,
    comammox_k_tan_mg_n_per_l: 0.0..=1.0e9,
    comammox_k_do_mg_per_l: 0.0..=1.0e9,
    comammox_growth_yield: 0.0..=0.1,
    comammox_decay_rate_per_hour: FRACTION,
    denitrification_vmax_mg_n_per_l_per_hour: 0.0..=10_000.0,
    denitrification_k_no3_mg_n_per_l: 0.0..=1.0e9,
    denitrification_k_doc_mg_c_per_l: 0.0..=1.0e9,
    denitrification_pore_water_mixing_factor: FRACTION,
    denitrification_activity_maturation_days: 0.0..=3660.0,
    rol_rate_cm_per_g: 0.0..=10_000.0,
    substrate_cec_exchange_rate_per_hour: 0.0..=0.5,
    substrate_cec_nh4_partition_l_per_l: 0.0..=50.0,
    substrate_cec_max_mg_n_per_l: 0.0..=5_000.0,
    nitrifier_base_density_g_per_cm2: 0.0..=1.0,
    o2_per_mg_n_nitrified: 0.0..=10.0,
    alkalinity_meq_per_mg_n_nitrified: 0.0..=10.0,
    plant_max_growth_rate_fast_stem_per_day: FRACTION,
    plant_max_growth_rate_root_rosette_per_day: FRACTION,
    plant_respiration_fraction_per_day: FRACTION,
    plant_senescence_fraction_per_day: FRACTION,
    plant_health_response_per_day: FRACTION,
    plant_half_saturation_n_mg_n_per_l: 0.0..=1.0e9,
    plant_half_saturation_p_mg_p_per_l: 0.0..=1.0e9,
    plant_half_saturation_c_mg_c_per_l: 0.0..=1.0e9,
    plant_bicarbonate_efficiency_fast_stem: FRACTION,
    plant_bicarbonate_efficiency_root_rosette: FRACTION,
    plant_half_saturation_n_substrate_mg_n_per_m2: 0.0..=1.0e9,
    plant_half_saturation_p_substrate_mg_p_per_m2: 0.0..=1.0e9,
    plant_light_half_saturation: FRACTION,
    plant_temp_optimum_c: TEMPERATURE_C,
    plant_temp_sigma_c: 0.0..=100.0,
    plant_crowding_biomass_g_per_m2: 0.0..=10_000.0,
    algae_max_growth_rate_per_day: 0.0..=100.0,
    periphyton_max_growth_rate_per_day: 0.0..=100.0,
    algae_respiration_fraction_per_day: FRACTION,
    algae_half_saturation_n_mg_n_per_l: 0.0..=1.0e9,
    algae_half_saturation_p_mg_p_per_l: 0.0..=1.0e9,
    algae_light_half_saturation: FRACTION,
    algae_temp_optimum_c: TEMPERATURE_C,
    algae_temp_sigma_c: 0.0..=100.0,
    periphyton_capacity_g_per_m2: 0.0..=10_000.0,
    algae_bloom_threshold_g_per_l: 0.0..=10.0,
    algae_nuisance_biomass_g_per_m2: 0.0..=10_000.0,
    base_extinction_coeff_per_cm: 0.0..=10_000.0,
    algae_extinction_coeff_per_cm_per_g_l: 0.0..=10_000.0,
    doc_extinction_coeff_per_cm_per_mg_c_l: 0.0..=10_000.0,
    detritus_extinction_coeff_per_cm_per_g_l: 0.0..=10_000.0,
    shrimp_base_mortality_per_day: FRACTION,
    shrimp_stress_mortality_scale: FRACTION,
    shrimp_juvenile_maturation_days: 1.0..=3660.0,
    shrimp_periphyton_grazing_g_per_shrimp_per_day: 0.0..=100.0,
    shrimp_condition_smoothing: FRACTION,
    shrimp_assimilation_efficiency: FRACTION,
    litter_worth: WORTH,
    feces_worth: WORTH,
    shrimp_most_food_mg_per_day: 0.0..=10_000.0,
    shrimp_scarce_nutrient_kept: FRACTION,
    shrimp_respiration_fraction_of_assimilated: FRACTION,
    shrimp_excretion_fraction_of_assimilated: FRACTION,
    shrimp_growth_fraction_of_assimilated: FRACTION,
    shrimp_o2_per_mg_c_respired: 0.0..=10_000.0,
    death_biomass_to_detritus_fraction: FRACTION,
    microfauna_mineralization_boost: FRACTION,
    microfauna_periphyton_consumption: FRACTION,
    microfauna_population_smoothing: FRACTION,
    microfauna_shrimp_pressure_threshold: 0.0..=10_000.0,
    microfauna_assimilation_efficiency: FRACTION,
    microfauna_respiration_fraction_of_assimilated: FRACTION,
    microfauna_excretion_fraction_of_assimilated: FRACTION,
    microfauna_growth_fraction_of_assimilated: FRACTION,
}
