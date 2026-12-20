use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde::Serialize;
use tank_core::{Engine, SaveFile, SimulationEngine, TankSnapshot};

use crate::{error::ApiError, state::AppState};

pub async fn get_save(State(state): State<AppState>) -> Json<SaveFile> {
    let engine = state.engine.lock().unwrap();
    Json(SaveFile::from_engine(&engine))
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
    *state.engine.lock().unwrap() = engine;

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
    use tank_core::SimSeed;

    #[tokio::test]
    async fn invalid_saved_state_returns_bad_request_and_keeps_active_tank() {
        let original = Engine::new(SimSeed(42));
        let mut invalid = SaveFile::from_engine(&original);
        invalid.state.water.calcium_mg_total = -1.0;
        let app = AppState::new(original.clone(), "test".into());
        let result = post_load(State(app.clone()), Json(invalid)).await;
        assert_eq!(result.err().unwrap().status, StatusCode::BAD_REQUEST);
        assert_eq!(*app.engine.lock().unwrap(), original);
    }
}
