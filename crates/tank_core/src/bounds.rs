//! Admission bounds for saved and staged simulation states.

use std::ops::RangeInclusive;

use crate::{
    rng::SimRng,
    save::{LEGACY_AOB_BIOMASS_SCALE, LEGACY_NOB_BIOMASS_SCALE},
    systems::temperature,
    types::*,
};

pub(crate) const FRACTION: RangeInclusive<f64> = 0.0..=1.0;
pub(crate) const PHOTOPERIOD: RangeInclusive<f64> = 0.0..=24.0;
pub(crate) const MAX_TEMPERATURE_C: f64 = 40.0;
const ABOVE_FREEZING: f64 = f64::from_bits(1);
const INPUT_TEMPERATURE: RangeInclusive<f64> = ABOVE_FREEZING..=MAX_TEMPERATURE_C;
// Legacy ambient, setpoint and water temperatures can exceed the action limit.
pub(crate) const RECORDED_TEMPERATURE: RangeInclusive<f64> = ABOVE_FREEZING..=100.0_f64.next_down();
pub(crate) const MAX_CONSTITUENT_PER_L: f64 = 10_000.0;
const POSITIVE_CM: RangeInclusive<f64> = ABOVE_FREEZING..=10_000.0;
pub(crate) const MODEL_PH: RangeInclusive<f64> = 5.5..=8.5;
const POOL_MG: RangeInclusive<f64> = 0.0..=1.0e15;
// A metric tonne per organic or biomass pool accommodates large tanks.
pub(crate) const POOL_G: RangeInclusive<f64> = 0.0..=1.0e6;
// Preserve the prior admissible oxidation potential through the pool conversion.
const AOB_POOL_G: RangeInclusive<f64> = 0.0..=1.0e6 / LEGACY_AOB_BIOMASS_SCALE;
const NOB_POOL_G: RangeInclusive<f64> = 0.0..=1.0e6 / LEGACY_NOB_BIOMASS_SCALE;
const POPULATION: RangeInclusive<f64> = 0.0..=MAX_SHRIMP as f64;

fn check(
    field: &'static str,
    value: impl Into<f64>,
    bounds: RangeInclusive<f64>,
) -> Result<(), SimError> {
    let value = value.into();
    if bounds.contains(&value) {
        Ok(())
    } else {
        Err(SimError::InvariantViolation { field, value })
    }
}

// Exhaustive patterns require an explicit decision for every added field.
// Ignored fields are enums, booleans or checked in the enclosing state.
macro_rules! bounded_fields {
    ($type:ident, $prefix:literal, { $($field:ident: $bounds:expr,)* }
        optional { $($option:ident: $option_bounds:expr,)* }
        ignore { $($other:ident),* $(,)? }) => {
        impl $type {
            pub(crate) fn validate_bounds(&self) -> Result<(), SimError> {
                let Self { $($field,)* $($option,)* $($other: _,)* } = self;
                $(check(concat!($prefix, stringify!($field)), *$field, $bounds)?;)*
                $(if let Some(value) = $option {
                    check(concat!($prefix, stringify!($option)), *value, $option_bounds)?;
                })*
                Ok(())
            }
        }
    }
}

bounded_fields!(ProcessParams, "process_params.", {
    mineralization_rate_per_day: FRACTION,
    feed_leach_rate_per_hour: FRACTION,
    fine_detritus_dissolution_rate_per_hour: FRACTION,
    feed_n_to_c_ratio: FRACTION,
    decomposer_vmax_per_hour: FRACTION,
    decomposer_growth_yield: FRACTION,
    decomposer_decay_rate_per_hour: FRACTION,
    aob_decay_rate_per_hour: FRACTION,
    nob_decay_rate_per_hour: FRACTION,
    comammox_vmax_fraction: FRACTION,
    comammox_decay_rate_per_hour: FRACTION,
    plant_max_growth_rate_fast_stem_per_day: FRACTION,
    plant_max_growth_rate_root_rosette_per_day: FRACTION,
    plant_respiration_fraction_per_day: FRACTION,
    // Poor health can multiply baseline senescence by 1.5.
    plant_senescence_fraction_per_day: 0.0..=2.0 / 3.0,
    plant_health_recovery_per_day: FRACTION,
    plant_health_decline_per_day: FRACTION,
    plant_light_half_saturation: FRACTION,
    algae_respiration_fraction_per_day: FRACTION,
    algae_light_half_saturation: FRACTION,
    shrimp_base_mortality_per_day: FRACTION,
    shrimp_stress_mortality_scale: FRACTION,
    shrimp_condition_smoothing: FRACTION,
    microfauna_mineralization_boost: FRACTION,
    microfauna_periphyton_consumption: FRACTION,
    microfauna_population_smoothing: FRACTION,
    reaeration_kla_base: 0.0..=10.0,
    aeration_kla_boost: 0.0..=10.0,
    o2_per_mg_n_nitrified: 0.0..=10.0,
    alkalinity_meq_per_mg_n_nitrified: 0.0..=10.0,
    algae_bloom_threshold_g_per_l: 0.0..=10.0,
    aob_growth_yield: 0.0..=0.1,
    nob_growth_yield: 0.0..=0.1,
    comammox_growth_yield: 0.0..=0.1,
    plant_temp_sigma_c: 0.0..=100.0,
    algae_temp_sigma_c: 0.0..=100.0,
    algae_max_growth_rate_per_day: 0.0..=100.0,
    periphyton_max_growth_rate_per_day: 0.0..=100.0,
    shrimp_periphyton_grazing_g_per_shrimp_per_day: 0.0..=100.0,
    nitrification_vmax: 0.0..=10_000.0,
    background_bod_mg_o2_per_g_biomass_per_hour: 0.0..=10_000.0,
    plant_photosynthesis_o2_mg_per_g_per_hour: 0.0..=10_000.0,
    respiration_dic_rate_mg_c_per_g_per_hour: 0.0..=10_000.0,
    photosynthesis_dic_rate_mg_c_per_g_per_hour: 0.0..=10_000.0,
    k_surface_w_per_m2_k: 0.0..=10_000.0,
    k_wall_w_per_m2_k: 0.0..=10_000.0,
    aob_vmax_mg_n_per_g_per_hour: 0.0..=10_000.0 * LEGACY_AOB_BIOMASS_SCALE,
    nob_vmax_mg_n_per_g_per_hour: 0.0..=10_000.0 * LEGACY_NOB_BIOMASS_SCALE,
    plant_crowding_biomass_g_per_m2: 0.0..=10_000.0,
    periphyton_capacity_g_per_m2: 0.0..=10_000.0,
    algae_nuisance_biomass_g_per_m2: 0.0..=10_000.0,
    microfauna_shrimp_pressure_threshold: 0.0..=10_000.0,
    decomposer_k_doc_mg: 0.0..=1.0e9,
    aob_k_tan_mg: 0.0..=1.0e9,
    aob_k_do_mg: 0.0..=1.0e9,
    nob_k_nitrite_mg: 0.0..=1.0e9,
    nob_k_do_mg: 0.0..=1.0e9,
    comammox_k_tan_mg: 0.0..=1.0e9,
    comammox_k_do_mg: 0.0..=1.0e9,
    plant_half_saturation_n_mg_total: 0.0..=1.0e9,
    plant_half_saturation_p_mg_total: 0.0..=1.0e9,
    plant_half_saturation_c_mg_total: 0.0..=1.0e9,
    algae_half_saturation_n_mg_total: 0.0..=1.0e9,
    algae_half_saturation_p_mg_total: 0.0..=1.0e9,
    plant_temp_optimum_c: RECORDED_TEMPERATURE,
    algae_temp_optimum_c: RECORDED_TEMPERATURE,
    shrimp_juvenile_maturation_days: 1.0..=3660.0,
} optional {  } ignore {  });

bounded_fields!(ShrimpRuntimeParams, "shrimp_params.", {
    optimal_temp_min_c: RECORDED_TEMPERATURE,
    optimal_temp_max_c: RECORDED_TEMPERATURE,
    high_temp_repro_penalty_start_c: RECORDED_TEMPERATURE,
    high_temp_repro_penalty_full_c: RECORDED_TEMPERATURE,
    gh_min_d: 0.0..=100.0,
    gh_max_d: 0.0..=100.0,
    juvenile_sensitivity: 0.0..=100.0,
    base_spawn_rate: FRACTION,
    hatch_success_base: FRACTION,
    egg_duration_days: 1.0..=3660.0,
} optional {  } ignore {  });

bounded_fields!(TankGeometry, "geometry.", {
    length_cm: POSITIVE_CM,
    width_cm: POSITIVE_CM,
    height_cm: POSITIVE_CM,
    fill_height_cm: POSITIVE_CM,
    glass_thickness_mm: 0.0..=1000.0,
    lid_exchange_factor: FRACTION,
} optional {  } ignore { open_top });

bounded_fields!(EnvironmentState, "environment.", {
    ambient_temp_c: RECORDED_TEMPERATURE,
    hour_of_day: 0.0..=23.0,
} optional {  } ignore { day });

bounded_fields!(LightState, "hardware.light.", {
    photoperiod_hours: PHOTOPERIOD,
    intensity_index: FRACTION,
} optional {  } ignore { enabled });

bounded_fields!(HeaterState, "hardware.heater.", {
    setpoint_c: RECORDED_TEMPERATURE,
    deadband_c: 0.0..=100.0,
    max_watts: 0.0..=100_000.0,
    last_output_w: 0.0..=100_000.0,
    efficiency: FRACTION,
} optional {  } ignore { enabled });

bounded_fields!(FilterHardware, "hardware.filter.", {
    flow_lph: 0.0..=1.0e7,
    cleanliness_index: FRACTION,
} optional {  } ignore { enabled });

bounded_fields!(AerationState, "hardware.aeration.", {
    intensity: FRACTION,
} optional {  } ignore { enabled });

bounded_fields!(FilterState, "filter_state.", {
    biofilter_maturity_index: FRACTION,
    clogging_index: FRACTION,
    seeded_biomass_index: FRACTION,
} optional {  } ignore {  });

bounded_fields!(WaterState, "water.", {
    temperature_c: RECORDED_TEMPERATURE,
    ph: MODEL_PH,
    ammonia_total_mg_n_total: POOL_MG,
    nitrite_mg_n_total: POOL_MG,
    nitrate_mg_n_total: POOL_MG,
    phosphate_mg_p_total: POOL_MG,
    dissolved_oxygen_mg_total: POOL_MG,
    dissolved_inorganic_carbon_mg_c_total: POOL_MG,
    dissolved_organic_carbon_mg_c_total: POOL_MG,
    dissolved_organic_nitrogen_mg_n_total: POOL_MG,
    alkalinity_meq_total: POOL_MG,
    calcium_mg_total: POOL_MG,
    magnesium_mg_total: POOL_MG,
    sodium_mg_total: POOL_MG,
    potassium_mg_total: POOL_MG,
    bicarbonate_mg_total: POOL_MG,
    chloride_mg_total: POOL_MG,
    sulfate_mg_total: POOL_MG,
} optional {  } ignore {  });

bounded_fields!(SubstrateLayerState, "substrate_layers.", {
    depth_cm: 0.0..=10_000.0,
    nutrient_store_mg_n_total: POOL_MG,
    nutrient_store_mg_p_total: POOL_MG,
    colonizable_area_cm2: 0.0..=1.0e10,
    cation_exchange_capacity_index: FRACTION,
    detritus_trapping_index: FRACTION,
    low_oxygen_tendency_index: FRACTION,
    grazing_surface_index: FRACTION,
} optional {  } ignore { kind });

bounded_fields!(PlantGuildState, "plant_guilds.", {
    biomass_g: POOL_G,
    health_index: FRACTION,
    crowding_index: FRACTION,
    habitat_index: FRACTION,
} optional { water_column_uptake_bias: FRACTION, substrate_uptake_bias: FRACTION, } ignore { guild });

bounded_fields!(AlgaeState, "algae.", {
    suspended_biomass_g: POOL_G,
    periphyton_biomass_g: POOL_G,
    nuisance_index: FRACTION,
} optional {  } ignore {  });

bounded_fields!(MicrobeState, "microbe.", {
    decomposer_biomass_g: POOL_G,
    ammonia_oxidizer_biomass_g: AOB_POOL_G,
    nitrite_oxidizer_biomass_g: NOB_POOL_G,
    comammox_biomass_g: AOB_POOL_G,
    maturity_index: FRACTION,
} optional {  } ignore {  });

bounded_fields!(MicrofaunaState, "microfauna.", {
    population_index: FRACTION,
    grazing_pressure_index: FRACTION,
} optional {  } ignore {  });

bounded_fields!(AnimalState, "animal.", {
    adults_count: POPULATION,
    juveniles_count: POPULATION,
    berried_females_count: POPULATION,
    condition_index: FRACTION,
    molt_stress_index: FRACTION,
    reproductive_readiness_index: FRACTION,
    egg_progress_days: 0.0..=3660.0,
    daily_food_consumed_g: POOL_G,
    hourly_nh3_stress_accum: 0.0..=1.0e32,
    hourly_nitrite_stress_accum: 0.0..=1.0e32,
    hourly_low_do_stress_accum: 0.0..=100.0,
    hourly_heat_stress_accum: 0.0..=100.0,
    hourly_cold_stress_accum: 0.0..=100.0,
    hourly_instability_stress_accum: 0.0..=100.0,
    maturation_accum: 0.0..=1.0,
} optional {  } ignore { egg_cohorts });

bounded_fields!(EggCohort, "animal.egg_cohorts.", {
    count: 1.0..=MAX_SHRIMP as f64,
    progress_days: 0.0..=3660.0,
} optional {  } ignore {  });

bounded_fields!(DetritusState, "detritus.", {
    particulate_organics_g_total: POOL_G,
    fine_detritus_g_total: POOL_G,
    plant_litter_g: POOL_G,
    dissolved_feed_residue_g_total: POOL_G,
} optional {  } ignore {  });

bounded_fields!(StabilityTracker, "stability_tracker.", {
    prev_temp_c: RECORDED_TEMPERATURE,
    prev_ph: MODEL_PH,
    prev_gh_d: 0.0..=1.0e32,
    prev_do_mg_l: 0.0..=1.0e32,
    instability_index: FRACTION,
} optional {  } ignore {  });

bounded_fields!(SourceWaterProfile, "", {
    temperature_c: INPUT_TEMPERATURE,
    ammonia_mg_n_per_l: 0.0..=MAX_CONSTITUENT_PER_L,
    nitrite_mg_n_per_l: 0.0..=MAX_CONSTITUENT_PER_L,
    nitrate_mg_n_per_l: 0.0..=MAX_CONSTITUENT_PER_L,
    phosphate_mg_p_per_l: 0.0..=MAX_CONSTITUENT_PER_L,
    dic_mg_c_per_l: 0.0..=MAX_CONSTITUENT_PER_L,
    doc_mg_c_per_l: 0.0..=MAX_CONSTITUENT_PER_L,
    don_mg_n_per_l: 0.0..=MAX_CONSTITUENT_PER_L,
    alkalinity_meq_per_l: 0.0..=MAX_CONSTITUENT_PER_L,
    calcium_mg_per_l: 0.0..=MAX_CONSTITUENT_PER_L,
    magnesium_mg_per_l: 0.0..=MAX_CONSTITUENT_PER_L,
    sodium_mg_per_l: 0.0..=MAX_CONSTITUENT_PER_L,
    potassium_mg_per_l: 0.0..=MAX_CONSTITUENT_PER_L,
    bicarbonate_mg_per_l: 0.0..=MAX_CONSTITUENT_PER_L,
    chloride_mg_per_l: 0.0..=MAX_CONSTITUENT_PER_L,
    sulfate_mg_per_l: 0.0..=MAX_CONSTITUENT_PER_L,
} optional {  } ignore {  });

impl ProcessParams {
    pub fn validate(&self) -> Result<(), SimError> {
        self.validate_bounds()
    }
}

impl ShrimpRuntimeParams {
    pub fn validate(&self) -> Result<(), SimError> {
        self.validate_bounds()?;
        for (field, min, max) in [
            (
                "shrimp_params.optimal_temp_max_c",
                self.optimal_temp_min_c,
                self.optimal_temp_max_c,
            ),
            ("shrimp_params.gh_max_d", self.gh_min_d, self.gh_max_d),
            (
                "shrimp_params.high_temp_repro_penalty_full_c",
                self.high_temp_repro_penalty_start_c,
                self.high_temp_repro_penalty_full_c,
            ),
        ] {
            if min >= max {
                return Err(SimError::InvariantViolation { field, value: max });
            }
        }
        Ok(())
    }
}

impl TankState {
    /// Checks whether the state can be loaded or committed by a tick.
    pub fn validate_input(&self) -> Result<(), SimError> {
        let Self {
            meta: _,
            geometry,
            environment,
            hardware,
            water,
            substrate_layers,
            filter_state,
            plant_guilds,
            algae,
            microbe,
            microfauna,
            animal,
            detritus,
            event_log,
            last_event_day,
            rng,
            source_water_catalog,
            process_params,
            shrimp_params,
            stability_tracker,
        } = self;
        geometry.validate_bounds()?;
        environment.validate_bounds()?;
        if environment.day > MAX_SIMULATION_DAY {
            return Err(SimError::ClockExhausted);
        }
        if rng.draws() > SimRng::max_draws_at_day(environment.day) {
            return Err(SimError::InvariantViolation {
                field: "rng.draws",
                value: rng.draws() as f64,
            });
        }
        let HardwareState {
            light,
            heater,
            filter,
            aeration,
        } = hardware;
        light.validate_bounds()?;
        heater.validate_bounds()?;
        filter.validate_bounds()?;
        aeration.validate_bounds()?;
        water.validate_bounds()?;
        filter_state.validate_bounds()?;
        algae.validate_bounds()?;
        microbe.validate_bounds()?;
        microfauna.validate_bounds()?;
        animal.validate_bounds()?;
        detritus.validate_bounds()?;
        stability_tracker.validate_bounds()?;
        process_params.validate()?;
        shrimp_params.validate()?;
        for plant in plant_guilds {
            plant.validate_bounds()?;
        }
        for layer in substrate_layers {
            layer.validate_bounds()?;
        }
        for (id, profile) in source_water_catalog {
            profile.validate(id)?;
        }

        check(
            "geometry.fill_height_cm",
            geometry.fill_height_cm,
            ABOVE_FREEZING..=geometry.height_cm,
        )?;
        let volume_l = geometry.water_volume_l();
        check(
            "geometry.water_volume_l",
            volume_l,
            f64::EPSILON.next_up()..=f64::MAX,
        )?;
        check(
            "geometry.passive_heat_transfer_j_per_k",
            temperature::passive_heat_transfer_j_per_k(self),
            0.0..=f64::MAX,
        )?;
        let population = f64::from(animal.adults_count) + f64::from(animal.juveniles_count);
        if !POPULATION.contains(&population) {
            return Err(SimError::ShrimpCapacityExceeded);
        }
        check(
            "animal.berried_females_count",
            f64::from(animal.berried_females_count),
            0.0..=f64::from(animal.adults_count),
        )?;
        // Spawning adds at most one cohort per day. Allow finer groupings
        // in saved states, up to one cohort per hour of gestation.
        check(
            "animal.egg_cohorts.len",
            animal.egg_cohorts.len() as f64,
            0.0..=f64::from(shrimp_params.egg_duration_days * 24),
        )?;
        let mut count = 0_u64;
        for cohort in &animal.egg_cohorts {
            cohort.validate_bounds()?;
            count += u64::from(cohort.count);
        }
        let berried = f64::from(animal.berried_females_count);
        check("animal.egg_cohorts", count as f64, berried..=berried)?;
        check(
            "detritus.plant_litter_g",
            detritus.plant_litter_g,
            0.0..=detritus.fine_detritus_g_total,
        )?;

        for SimEvent {
            day,
            hour,
            severity: _,
            kind: _,
            cause_codes: _,
            summary: _,
        } in event_log
        {
            check(
                "event_log.day",
                f64::from(*day),
                0.0..=f64::from(environment.day),
            )?;
            check("event_log.hour", f64::from(*hour), 0.0..=23.0)?;
        }
        for day in last_event_day.values() {
            check(
                "last_event_day",
                f64::from(*day),
                0.0..=f64::from(environment.day),
            )?;
        }
        Ok(())
    }
}
