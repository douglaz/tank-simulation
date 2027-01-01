use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tank_core::{Engine, SimSeed, SimulationEngine};
use tank_scenarios::{
    seeded_state_with_full_overrides, startup_defaults_for_scenario, startup_shrimp_suitability,
    StartupMoss, StartupOverrides,
};

use crate::json_body::JsonBody;
use crate::{
    error::ApiError,
    handlers::snapshot::snapshot_response_json,
    state::{AppState, Tank},
};

#[derive(Serialize)]
pub struct ScenarioInfo {
    pub id: &'static str,
}

pub async fn list_scenarios() -> Json<Vec<ScenarioInfo>> {
    let scenarios: Vec<_> = tank_data::scenario_ids()
        .iter()
        .map(|id| ScenarioInfo { id })
        .collect();
    Json(scenarios)
}

pub async fn list_source_water(State(state): State<AppState>) -> Json<Vec<String>> {
    let tank = state.lock();
    let engine = tank.engine();
    let catalog_ids: Vec<String> = engine
        .full_state()
        .source_water_catalog
        .keys()
        .cloned()
        .collect();
    Json(catalog_ids)
}

#[derive(Serialize)]
pub struct ShrimpProfileInfo {
    id: String,
    name: String,
    species: String,
    saltwater_development: bool,
}

pub async fn list_shrimp() -> Result<Json<Vec<ShrimpProfileInfo>>, ApiError> {
    let species = tank_data::shrimp_ids()
        .iter()
        .map(|id| {
            tank_data::load_shrimp(id).map(|preset| ShrimpProfileInfo {
                id: preset.id,
                name: preset.name,
                species: preset.species,
                saltwater_development: preset.saltwater_development,
            })
        })
        .collect::<Result<_, _>>()
        .map_err(|e| ApiError::bad_request(e.to_string()))?;
    Ok(Json(species))
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoadScenarioRequest {
    pub scenario_id: String,
    pub seed: Option<u64>,
    pub shrimp_profile_id: Option<String>,
    pub source_water_profile_id: Option<String>,
    pub fresh_exchange_acidity: Option<bool>,
    pub moss: Option<StartupMoss>,
}

impl LoadScenarioRequest {
    fn overrides(&self) -> Result<StartupOverrides, ApiError> {
        let mut overrides = startup_defaults_for_scenario(&self.scenario_id)
            .map_err(|e| ApiError::bad_request(e.to_string()))?;
        if let Some(id) = &self.shrimp_profile_id {
            overrides.shrimp_profile_id = Some(id.clone());
        }
        if let Some(id) = &self.source_water_profile_id {
            overrides.source_water_profile_id = Some(id.clone());
        }
        if let Some(fresh) = self.fresh_exchange_acidity {
            overrides.fresh_exchange_acidity = Some(fresh);
        }
        if let Some(moss) = self.moss {
            overrides.moss = Some(moss);
        }
        Ok(overrides)
    }
}

pub async fn suitability(
    JsonBody(req): JsonBody<LoadScenarioRequest>,
) -> Result<Json<Value>, ApiError> {
    let reasons = startup_shrimp_suitability(&req.scenario_id, req.overrides()?)
        .map_err(|e| ApiError::bad_request(e.to_string()))?;
    Ok(Json(
        serde_json::json!({ "suitable": reasons.is_empty(), "reasons": reasons }),
    ))
}

#[derive(Serialize)]
pub struct LoadScenarioResponse {
    pub status: &'static str,
    pub snapshot: Value,
}

pub async fn load_scenario(
    State(state): State<AppState>,
    JsonBody(req): JsonBody<LoadScenarioRequest>,
) -> Result<impl IntoResponse, ApiError> {
    let seed = SimSeed(req.seed.unwrap_or_else(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or(Duration::from_secs(0))
            .as_secs()
    }));

    let overrides = req.overrides()?;
    let tank_state = seeded_state_with_full_overrides(seed, &req.scenario_id, overrides)
        .map_err(|e| ApiError::bad_request(e.to_string()))?;

    let engine = Engine::from_parts(tank_state, vec![]);
    let snapshot = engine.snapshot();
    let loaded = Tank::new(engine)?;
    state
        .change(|tank| {
            *tank = loaded;
            Ok(())
        })
        .await?;

    Ok((
        StatusCode::OK,
        Json(LoadScenarioResponse {
            status: "loaded",
            snapshot: snapshot_response_json(&snapshot),
        }),
    ))
}
