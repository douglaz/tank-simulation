use axum::{
    extract::State,
    http::{header, StatusCode},
    response::IntoResponse,
    Json,
};
use serde::Serialize;
use serde_json::Value;
use tank_core::{Engine, SaveFile, SimulationEngine};

use crate::json_body::JsonBody;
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
    JsonBody(payload): JsonBody<Value>,
) -> Result<impl IntoResponse, ApiError> {
    // Migration and admission errors describe the submitted save.
    let engine: Engine = SaveFile::from_value(payload)
        .and_then(SaveFile::into_engine)
        .map_err(|err| ApiError::bad_request(err.to_string()))?;
    let snapshot = engine.snapshot();
    *state.lock() = Tank::new(engine)?;

    Ok((
        StatusCode::OK,
        Json(LoadResponse {
            status: "loaded",
            snapshot: snapshot_response_json(&snapshot),
        }),
    ))
}
