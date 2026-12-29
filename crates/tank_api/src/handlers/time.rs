use axum::{extract::State, response::IntoResponse, Json};
use serde::Deserialize;
use serde_json::Value;
use tank_core::SimulationEngine;

use crate::json_body::JsonBody;
use crate::{error::ApiError, handlers::snapshot::snapshot_response_json, state::AppState};

const MAX_STEP_HOURS: u32 = 24 * 365; // 1 year

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StepRequest {
    pub hours: u32,
}

pub async fn post_step(
    State(state): State<AppState>,
    JsonBody(req): JsonBody<StepRequest>,
) -> Result<impl IntoResponse, ApiError> {
    if !(1..=MAX_STEP_HOURS).contains(&req.hours) {
        return Err(ApiError::bad_request(format!(
            "hours must be in 1..={MAX_STEP_HOURS}, got {}",
            req.hours
        )));
    }
    let snapshot = state
        .change(move |tank| {
            tank.step_hours(req.hours)?;
            Ok(tank.engine().snapshot())
        })
        .await?;
    let response: Value = snapshot_response_json(&snapshot);
    Ok(Json(response))
}
