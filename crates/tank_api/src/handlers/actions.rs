use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use tank_core::PlayerAction;

use crate::{error::ApiError, state::AppState};

#[derive(Serialize)]
struct ActionResponse {
    status: &'static str,
}

pub async fn post_action(
    State(state): State<AppState>,
    Json(action): Json<PlayerAction>,
) -> Result<impl IntoResponse, ApiError> {
    state.lock().apply_action(action)?;
    Ok((StatusCode::OK, Json(ActionResponse { status: "queued" })))
}
