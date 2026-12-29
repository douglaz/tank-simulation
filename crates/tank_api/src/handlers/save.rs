use axum::{
    extract::State,
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::Serialize;
use serde_json::Value;
use tank_core::{SaveFile, SimulationEngine};

use crate::json_body::JsonValue;
use crate::{
    error::ApiError,
    handlers::snapshot::snapshot_response_json,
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
    pub snapshot: Value,
}

pub async fn post_load(
    State(state): State<AppState>,
    JsonValue(payload): JsonValue,
) -> Result<impl IntoResponse, ApiError> {
    let snapshot = state
        .change(|tank| {
            // Migration and admission errors describe the submitted save.
            let engine = SaveFile::load_engine_value(payload)
                .map_err(|err| ApiError::bad_request(err.to_string()))?;
            *tank = Tank::new(engine)?;
            Ok(tank.engine().snapshot())
        })
        .await?;

    Ok((
        StatusCode::OK,
        Json(LoadResponse {
            status: "loaded",
            snapshot: snapshot_response_json(&snapshot),
        }),
    ))
}
