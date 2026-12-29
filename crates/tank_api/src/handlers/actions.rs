use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use tank_core::PlayerAction;

use crate::json_body::JsonBody;
use crate::{error::ApiError, state::AppState};

#[derive(Serialize)]
struct ActionResponse {
    status: &'static str,
}

pub async fn post_action(
    State(state): State<AppState>,
    JsonBody(action): JsonBody<PlayerAction>,
) -> Result<impl IntoResponse, ApiError> {
    state.change(|tank| tank.apply_action(action)).await?;
    Ok((StatusCode::OK, Json(ActionResponse { status: "queued" })))
}
