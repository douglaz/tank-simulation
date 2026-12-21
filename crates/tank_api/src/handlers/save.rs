use axum::{
    extract::State,
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::Serialize;
use tank_core::{Engine, SaveFile, SimulationEngine, TankSnapshot};

use crate::{
    error::ApiError,
    state::{AppState, Tank},
};

pub async fn get_save(State(state): State<AppState>) -> Result<impl IntoResponse, ApiError> {
    Ok((
        [(header::CONTENT_TYPE, "application/json")],
        state.lock().save_json()?,
    ))
}

#[derive(Serialize)]
pub struct LoadResponse {
    pub status: &'static str,
    pub snapshot: TankSnapshot,
}

pub async fn post_load(
    State(state): State<AppState>,
    Json(save): Json<SaveFile>,
) -> Result<impl IntoResponse, ApiError> {
    let engine: Engine = save
        .into_engine()
        .map_err(|error| ApiError::bad_request(error.to_string()))?;
    let snapshot: TankSnapshot = engine.snapshot();
    *state.lock() = Tank::new(engine)?;

    Ok((
        StatusCode::OK,
        Json(LoadResponse {
            status: "loaded",
            snapshot,
        }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tank_core::{PlayerAction, SimSeed, SourceWaterProfile};

    #[tokio::test]
    async fn overflowing_thermal_geometry_cannot_replace_active_tank() {
        let original = Engine::new(SimSeed(42));
        let mut save = SaveFile::from_engine(&original);
        let geometry = &mut save.state.geometry;
        geometry.length_cm = 1e154;
        geometry.width_cm = 1e154;
        geometry.height_cm = 1.0;
        geometry.fill_height_cm = 1.0;
        assert!(geometry.surface_area_cm2().is_finite());
        assert!(geometry.wall_area_cm2().is_finite());
        assert!(geometry.water_volume_l().is_finite());
        assert!(!(geometry.water_volume_l() * 4186.0).is_finite());
        assert!(!(geometry.surface_area_cm2() / 10_000.0 * 10.0 * 3600.0).is_finite());

        let app = AppState::new(original.clone()).unwrap();
        let result = post_load(State(app.clone()), Json(save)).await;
        assert!(matches!(result, Err(error) if error.status == StatusCode::BAD_REQUEST));
        assert_eq!(*app.lock().engine(), original);
    }

    #[tokio::test]
    async fn overflowing_water_change_cannot_replace_active_tank() {
        let mut original = Engine::new(SimSeed(42));
        original
            .apply_action(PlayerAction::Feed { grams: 0.1 })
            .unwrap();
        let mut save = SaveFile::from_engine(&original);
        let geometry = &mut save.state.geometry;
        geometry.length_cm = 1e102;
        geometry.width_cm = 1e102;
        geometry.height_cm = 3e103;
        geometry.fill_height_cm = 3e103;
        let mut water = SourceWaterProfile::zero();
        water.calcium_mg_per_l = 10_000.0;
        water.validate("custom").unwrap();
        assert!((geometry.water_volume_l() * 4186.0).is_finite());
        assert!(!(geometry.water_volume_l() * water.calcium_mg_per_l).is_finite());
        save.state
            .source_water_catalog
            .insert("custom".into(), water);

        let app = AppState::new(original.clone()).unwrap();
        let result = post_load(State(app.clone()), Json(save.clone())).await;
        assert!(matches!(result, Err(error) if error.status == StatusCode::BAD_REQUEST));
        save.queued_actions.push(PlayerAction::WaterChangePercent {
            percent: 100.0,
            source_profile_id: "custom".into(),
        });
        let result = post_load(State(app.clone()), Json(save)).await;
        assert!(matches!(result, Err(error) if error.status == StatusCode::BAD_REQUEST));
        assert_eq!(*app.lock().engine(), original);
    }

    #[tokio::test]
    async fn excessive_senescence_after_midnight_cannot_replace_active_tank() {
        let mut original = Engine::new(SimSeed(42));
        original
            .apply_action(PlayerAction::Feed { grams: 0.1 })
            .unwrap();
        let mut save = SaveFile::from_engine(&original);
        save.state.environment.hour_of_day = 1;
        save.state.process_params.plant_senescence_fraction_per_day = f64::MAX;
        let app = AppState::new(original.clone()).unwrap();

        let error = post_load(State(app.clone()), Json(save))
            .await
            .err()
            .unwrap();
        assert_eq!(error.status, StatusCode::BAD_REQUEST);
        assert!(error.error.contains("plant_senescence_fraction_per_day"));
        assert_eq!(*app.lock().engine(), original);
    }

    #[tokio::test]
    async fn every_saved_scalar_bound_returns_bad_request() {
        use serde_json::{from_value, json, to_value};
        use tank_core::{EggCohort, EventKind, EventSeverity, SimEvent};

        let mut original = Engine::new(SimSeed(42));
        original
            .apply_action(PlayerAction::Feed { grams: 0.1 })
            .unwrap();
        let app = AppState::new(original.clone()).unwrap();
        let mut save = SaveFile::from_engine(&original);
        save.state.animal.adults_count = 1;
        save.state.animal.berried_females_count = 1;
        save.state.animal.egg_cohorts.push(EggCohort {
            count: 1,
            progress_days: 1.0,
        });
        save.state
            .source_water_catalog
            .insert("test".into(), SourceWaterProfile::zero());
        save.state.event_log.push(SimEvent::new(
            0,
            0,
            EventSeverity::Info,
            EventKind::Feeding,
            vec![],
            "test",
        ));
        save.state.last_event_day.insert("test".into(), 0);
        assert!(save.clone().into_engine().is_ok());
        let valid = to_value(save).unwrap();

        macro_rules! cases {
            ($($section:literal ($low:expr, $high:expr) => [$($field:ident),+ $(,)?];)+) => {
                &[$($((concat!("/state/", $section, "/", stringify!($field)), $low, $high),)+)+]
            };
        }
        let cases: &[(&str, f64, f64)] = cases! {
            "process_params" (0.0, 1.0) => [
                mineralization_rate_per_day, feed_leach_rate_per_hour, fine_detritus_dissolution_rate_per_hour,
                feed_n_to_c_ratio, decomposer_vmax_per_hour, decomposer_growth_yield,
                decomposer_decay_rate_per_hour, aob_decay_rate_per_hour, nob_decay_rate_per_hour,
                comammox_vmax_fraction, comammox_decay_rate_per_hour, plant_max_growth_rate_fast_stem_per_day,
                plant_max_growth_rate_root_rosette_per_day, plant_respiration_fraction_per_day, plant_health_recovery_per_day,
                plant_health_decline_per_day, plant_light_half_saturation, algae_respiration_fraction_per_day,
                algae_light_half_saturation, shrimp_base_mortality_per_day, shrimp_stress_mortality_scale,
                shrimp_condition_smoothing, microfauna_mineralization_boost, microfauna_periphyton_consumption,
                microfauna_population_smoothing,
            ];
            "process_params" (0.0, 2.0 / 3.0) => [plant_senescence_fraction_per_day];
            "process_params" (0.0, 10.0) => [
                reaeration_kla_base, aeration_kla_boost, o2_per_mg_n_nitrified,
                alkalinity_meq_per_mg_n_nitrified, algae_bloom_threshold_g_per_l,
            ];
            "process_params" (0.0, 0.1) => [aob_growth_yield, nob_growth_yield, comammox_growth_yield];
            "process_params" (0.0, 100.0) => [
                plant_temp_sigma_c, algae_temp_sigma_c, algae_max_growth_rate_per_day,
                periphyton_max_growth_rate_per_day, shrimp_periphyton_grazing_g_per_shrimp_per_day,
            ];
            "process_params" (0.0, 10_000.0) => [
                nitrification_vmax, background_bod_mg_o2_per_g_biomass_per_hour, plant_photosynthesis_o2_mg_per_g_per_hour,
                respiration_dic_rate_mg_c_per_g_per_hour, photosynthesis_dic_rate_mg_c_per_g_per_hour, k_surface_w_per_m2_k,
                k_wall_w_per_m2_k,
                plant_crowding_biomass_g_per_m2, periphyton_capacity_g_per_m2, algae_nuisance_biomass_g_per_m2,
                microfauna_shrimp_pressure_threshold,
            ];
            "process_params" (0.0, 2.0e6) => [aob_vmax_mg_n_per_g_per_hour];
            "process_params" (0.0, 4.0e6) => [nob_vmax_mg_n_per_g_per_hour];
            "process_params" (0.0, 1.0e9) => [
                decomposer_k_doc_mg, aob_k_tan_mg, aob_k_do_mg,
                nob_k_nitrite_mg, nob_k_do_mg, comammox_k_tan_mg,
                comammox_k_do_mg, plant_half_saturation_n_mg_total, plant_half_saturation_p_mg_total,
                plant_half_saturation_c_mg_total, algae_half_saturation_n_mg_total, algae_half_saturation_p_mg_total,
            ];
            "process_params" (f64::from_bits(1), 100.0_f64.next_down()) => [
                plant_temp_optimum_c, algae_temp_optimum_c,
            ];
            "process_params" (1.0, 3660.0) => [shrimp_juvenile_maturation_days];
            "shrimp_params" (f64::from_bits(1), 100.0_f64.next_down()) => [
                optimal_temp_min_c, optimal_temp_max_c, high_temp_repro_penalty_start_c,
                high_temp_repro_penalty_full_c,
            ];
            "shrimp_params" (0.0, 100.0) => [gh_min_d, gh_max_d, juvenile_sensitivity];
            "shrimp_params" (0.0, 1.0) => [base_spawn_rate, hatch_success_base];
            "shrimp_params" (1.0, 3660.0) => [egg_duration_days];
            "geometry" (f64::from_bits(1), 10_000.0) => [length_cm, width_cm, height_cm, fill_height_cm];
            "geometry" (0.0, 1000.0) => [glass_thickness_mm];
            "geometry" (0.0, 1.0) => [lid_exchange_factor];
            "environment" (f64::from_bits(1), 100.0_f64.next_down()) => [ambient_temp_c];
            "environment" (0.0, 23.0) => [hour_of_day];
            "environment" (0.0, f64::from(tank_core::MAX_SIMULATION_DAY)) => [day];
            "hardware/light" (0.0, 24.0) => [photoperiod_hours];
            "hardware/light" (0.0, 1.0) => [intensity_index];
            "hardware/heater" (f64::from_bits(1), 100.0_f64.next_down()) => [setpoint_c];
            "hardware/heater" (0.0, 100.0) => [deadband_c];
            "hardware/heater" (0.0, 100_000.0) => [max_watts, last_output_w];
            "hardware/heater" (0.0, 1.0) => [efficiency];
            "hardware/filter" (0.0, 1.0e7) => [flow_lph];
            "hardware/filter" (0.0, 1.0) => [cleanliness_index];
            "hardware/aeration" (0.0, 1.0) => [intensity];
            "filter_state" (0.0, 1.0) => [
                biofilter_maturity_index, clogging_index, seeded_biomass_index,
            ];
            "water" (f64::from_bits(1), 100.0_f64.next_down()) => [temperature_c];
            "water" (5.5, 8.5) => [ph];
            "water" (0.0, 1.0e15) => [
                ammonia_total_mg_n_total, nitrite_mg_n_total, nitrate_mg_n_total,
                phosphate_mg_p_total, dissolved_oxygen_mg_total, dissolved_inorganic_carbon_mg_c_total,
                dissolved_organic_carbon_mg_c_total, dissolved_organic_nitrogen_mg_n_total, alkalinity_meq_total,
                calcium_mg_total, magnesium_mg_total, sodium_mg_total,
                potassium_mg_total, bicarbonate_mg_total, chloride_mg_total,
                sulfate_mg_total,
            ];
            "substrate_layers/0" (0.0, 10_000.0) => [depth_cm];
            "substrate_layers/0" (0.0, 1.0e15) => [nutrient_store_mg_n_total, nutrient_store_mg_p_total];
            "substrate_layers/0" (0.0, 1.0e10) => [colonizable_area_cm2];
            "substrate_layers/0" (0.0, 1.0) => [
                cation_exchange_capacity_index, detritus_trapping_index, low_oxygen_tendency_index,
                grazing_surface_index,
            ];
            "plant_guilds/0" (0.0, 1.0e6) => [biomass_g];
            "plant_guilds/0" (0.0, 1.0) => [
                health_index, crowding_index, habitat_index,
                water_column_uptake_bias, substrate_uptake_bias,
            ];
            "algae" (0.0, 1.0e6) => [suspended_biomass_g, periphyton_biomass_g];
            "algae" (0.0, 1.0) => [nuisance_index];
            "microbe" (0.0, 1.0e6) => [decomposer_biomass_g];
            "microbe" (0.0, 5_000.0) => [ammonia_oxidizer_biomass_g, comammox_biomass_g];
            "microbe" (0.0, 2_500.0) => [nitrite_oxidizer_biomass_g];
            "microbe" (0.0, 1.0) => [maturity_index];
            "microfauna" (0.0, 1.0) => [population_index, grazing_pressure_index];
            "animal" (0.0, 10_000.0) => [adults_count, juveniles_count, berried_females_count];
            "animal" (0.0, 1.0) => [
                condition_index, molt_stress_index, reproductive_readiness_index,
                maturation_accum,
            ];
            "animal" (0.0, 3660.0) => [egg_progress_days];
            "animal" (0.0, 1.0e6) => [daily_food_consumed_g];
            "animal" (0.0, 1.0e32) => [hourly_nh3_stress_accum, hourly_nitrite_stress_accum];
            "animal" (0.0, 100.0) => [
                hourly_low_do_stress_accum, hourly_heat_stress_accum, hourly_cold_stress_accum,
                hourly_instability_stress_accum,
            ];
            "animal/egg_cohorts/0" (0.0, 10_000.0) => [count];
            "animal/egg_cohorts/0" (0.0, 3660.0) => [progress_days];
            "detritus" (0.0, 1.0e6) => [
                particulate_organics_g_total, fine_detritus_g_total, plant_litter_g,
                dissolved_feed_residue_g_total,
            ];
            "stability_tracker" (f64::from_bits(1), 100.0_f64.next_down()) => [prev_temp_c];
            "stability_tracker" (5.5, 8.5) => [prev_ph];
            "stability_tracker" (0.0, 1.0e32) => [prev_gh_d, prev_do_mg_l];
            "stability_tracker" (0.0, 1.0) => [instability_index];
            "source_water_catalog/test" (f64::from_bits(1), 40.0) => [temperature_c];
            "source_water_catalog/test" (0.0, 10_000.0) => [
                ammonia_mg_n_per_l, nitrite_mg_n_per_l, nitrate_mg_n_per_l,
                phosphate_mg_p_per_l, dic_mg_c_per_l, doc_mg_c_per_l,
                don_mg_n_per_l, alkalinity_meq_per_l, calcium_mg_per_l,
                magnesium_mg_per_l, sodium_mg_per_l, potassium_mg_per_l,
                bicarbonate_mg_per_l, chloride_mg_per_l, sulfate_mg_per_l,
            ];
            "event_log/0" (0.0, 23.0) => [hour];
            "event_log/0" (0.0, 0.0) => [day];
            "last_event_day" (0.0, 0.0) => [test];
        };
        for &(path, lower, upper) in cases {
            let valid_field = valid
                .pointer(path)
                .unwrap_or_else(|| panic!("missing {path}"));
            // Unsigned fields already reject negatives in the JSON extractor.
            let invalid_values = if valid_field.is_u64() {
                [
                    (lower as u64).checked_sub(1).map(|below| json!(below)),
                    Some(json!(upper as u64 + 1)),
                ]
            } else {
                [Some(json!(lower.next_down())), Some(json!(upper.next_up()))]
            };
            for invalid in invalid_values.into_iter().flatten() {
                let mut save = valid.clone();
                *save.pointer_mut(path).unwrap() = invalid.clone();
                let error = post_load(
                    State(app.clone()),
                    Json(from_value::<SaveFile>(save).unwrap()),
                )
                .await
                .err()
                .unwrap_or_else(|| panic!("accepted {path} = {invalid}"));
                assert_eq!(error.status, StatusCode::BAD_REQUEST, "{path} = {invalid}");
                let expected = if path == "/state/last_event_day/test" {
                    "last_event_day"
                } else {
                    path.rsplit('/').next().unwrap()
                };
                assert!(error.error.contains(expected), "{path}: {}", error.error);
            }
        }
        assert_eq!(*app.lock().engine(), original);
    }
}
